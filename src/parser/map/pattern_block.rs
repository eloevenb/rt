use crate::color::Color;
use crate::matrix::Matrix;
use crate::parser::map::{AttrItem, AttrValue, BlockKind, BlockReader, PatternKind};
use crate::parser::{CommonToken, ParseError, ParseResult, Position};
use crate::patterns::blended::BlendedPattern;
use crate::patterns::checker::CheckerPattern;
use crate::patterns::gradient::GradientPattern;
use crate::patterns::outline::OutlinePattern;
use crate::patterns::perlin_noise::PerlinNoisePattern;
use crate::patterns::radial_gradient::RadialGradientPattern;
use crate::patterns::ring::RingPattern;
use crate::patterns::solid::SolidPattern;
use crate::patterns::stripe::StripePattern;
use crate::patterns::Pattern;

#[derive(Debug, Default)]
struct TransformBuilder {
    translate: Option<(f64, f64, f64)>,
    scale: Option<(f64, f64, f64)>,
    rotate: Option<(f64, f64, f64)>, // radians
}

impl TransformBuilder {
    fn to_matrix(&self) -> Matrix {
        let mut m = Matrix::identity(4, 4);
        if let Some((sx, sy, sz)) = self.scale {
            m = Matrix::scaling(sx, sy, sz) * m;
        }
        if let Some((rx, ry, rz)) = self.rotate {
            m = Matrix::rotation_z(rz) * Matrix::rotation_y(ry) * Matrix::rotation_x(rx) * m;
        }
        if let Some((tx, ty, tz)) = self.translate {
            m = Matrix::translation(tx, ty, tz) * m;
        }
        m
    }
}

fn tuple3(key: &str, v: AttrValue, pos: Position) -> ParseResult<(f64, f64, f64)> {
    match v {
        AttrValue::Tuple(xs) if xs.len() == 3 => Ok((xs[0], xs[1], xs[2])),
        AttrValue::Tuple(xs) => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", AttrValue::Tuple(xs)),
            reason: "expected 3 components".into(),
        }),
        _ => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", v),
            reason: format!("expected tuple (x, y, z) at offset {}", pos.offset),
        }),
    }
}

fn as_f64(key: &str, v: AttrValue, pos: Position) -> ParseResult<f64> {
    match v {
        AttrValue::Float(f) => Ok(f),
        AttrValue::Int(i) => Ok(i as f64),
        _ => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", v),
            reason: format!("expected number at offset {}", pos.offset),
        }),
    }
}

fn as_color(key: &str, v: AttrValue, pos: Position) -> ParseResult<Color> {
    let (r, g, b) = tuple3(key, v, pos)?;
    Ok(Color::new(r, g, b))
}

/// Parse a `pattern { <pattern-kind> { ... } }` block, returning a constructed Pattern box and the index after the closing '}'.
pub fn parse_pattern_block(
    tokens: &[(CommonToken, Position)],
    start_index: usize,
) -> ParseResult<(Box<dyn Pattern>, usize)> {
    // Inside pattern { ... }, we expect exactly one sub-block start that is a pattern kind
    let mut rdr = BlockReader::new(tokens, start_index);
    let first = rdr.next_item()?;
    match first {
        AttrItem::SubBlockStart {
            kind: BlockKind::PatternKind(pk),
            ..
        } => {
            // expect '{' at rdr.index()
            if !matches!(
                tokens.get(rdr.index()).map(|t| &t.0),
                Some(CommonToken::LeftBrace)
            ) {
                return Err(ParseError::UnexpectedToken {
                    expected: "'{".into(),
                    found: format!(
                        "{}",
                        tokens
                            .get(rdr.index())
                            .map(|t| &t.0)
                            .unwrap_or(&CommonToken::Eof)
                    ),
                    position: tokens.get(rdr.index()).map(|t| t.1.offset).unwrap_or(0),
                });
            }
            let (p, end_i) = parse_pattern_kind(pk, tokens, rdr.index() + 1)?;
            // After building the kind block, we expect the closing '}' of the outer pattern block next
            let mut rdr2 = BlockReader::new(tokens, end_i);
            // Consume until end of outer pattern block
            loop {
                match rdr2.next_item()? {
                    AttrItem::End => break,
                    AttrItem::Attribute { key, key_pos, .. } => {
                        return Err(ParseError::UnexpectedToken {
                            expected: "no attributes after pattern kind".into(),
                            found: key,
                            position: key_pos.offset,
                        })
                    }
                    AttrItem::SubBlockStart { kind, pos } => {
                        return Err(ParseError::UnexpectedToken {
                            expected: "no nested blocks after pattern kind".into(),
                            found: format!("{:?}", kind),
                            position: pos.offset,
                        })
                    }
                }
            }
            Ok((p, rdr2.index()))
        }
        AttrItem::Attribute { key, key_pos, .. } => Err(ParseError::UnexpectedToken {
            expected: "pattern kind block (e.g., solid { ... })".into(),
            found: key,
            position: key_pos.offset,
        }),
        AttrItem::SubBlockStart { kind, pos } => Err(ParseError::UnexpectedToken {
            expected: "pattern kind".into(),
            found: format!("{:?}", kind),
            position: pos.offset,
        }),
        AttrItem::End => Err(ParseError::Custom("empty pattern block".into())),
    }
}

fn parse_pattern_kind(
    kind: PatternKind,
    tokens: &[(CommonToken, Position)],
    start_index: usize,
) -> ParseResult<(Box<dyn Pattern>, usize)> {
    // We read attributes and possible nested subpattern kind blocks depending on the kind
    let mut rdr = BlockReader::new(tokens, start_index);
    let mut tf = TransformBuilder::default();

    // holders
    let mut color: Option<Color> = None; // for solid or defaults
    let mut a: Option<Box<dyn Pattern>> = None;
    let mut b: Option<Box<dyn Pattern>> = None;
    let mut frequency: f64 = 1.0;
    let mut seed: u32 = 0;
    let mut outline_color: Option<Color> = None;
    let mut outline_width: f64 = 0.05;

    loop {
        match rdr.next_item()? {
            AttrItem::End => break,
            AttrItem::Attribute {
                key,
                value,
                key_pos,
            } => {
                match key.as_str() {
                    // shared transform keys
                    "translate" => {
                        tf.translate = Some(tuple3(&key, value, key_pos)?);
                    }
                    "scale" => {
                        tf.scale = Some(tuple3(&key, value, key_pos)?);
                    }
                    "rotate" => {
                        tf.rotate = Some(tuple3(&key, value, key_pos)?);
                    }

                    // colors and numeric parameters
                    "color" | "a_color" => {
                        color = Some(as_color(&key, value, key_pos)?);
                    }
                    "a" => {
                        color = Some(as_color(&key, value, key_pos)?);
                    }
                    "b_color" => {
                        b = Some(Box::new(SolidPattern::new(as_color(&key, value, key_pos)?)));
                    }
                    "frequency" => {
                        frequency = as_f64(&key, value, key_pos)?;
                    }
                    "seed" => {
                        let v = match value {
                            AttrValue::Int(i) => i,
                            AttrValue::Float(f) => f as i64,
                            _ => {
                                return Err(ParseError::InvalidValue {
                                    property: key,
                                    value: format!("{:?}", value),
                                    reason: "expected integer".into(),
                                })
                            }
                        };
                        seed = u32::try_from(v).map_err(|_| ParseError::InvalidValue {
                            property: "seed".into(),
                            value: v.to_string(),
                            reason: "expected non-negative".into(),
                        })?;
                    }
                    "outline_color" => {
                        outline_color = Some(as_color(&key, value, key_pos)?);
                    }
                    "outline_width" => {
                        outline_width = as_f64(&key, value, key_pos)?;
                    }
                    other => {
                        return Err(ParseError::UnexpectedToken {
                            expected: "known pattern attribute".into(),
                            found: other.into(),
                            position: key_pos.offset,
                        });
                    }
                }
            }
            AttrItem::SubBlockStart {
                kind: BlockKind::PatternKind(pk),
                ..
            } => {
                // nested subpattern
                if a.is_none() {
                    let (p, end_i) = parse_pattern_kind(pk, tokens, rdr.index() + 1)?;
                    a = Some(p);
                    rdr = BlockReader::new(tokens, end_i);
                } else if b.is_none() {
                    let (p, end_i) = parse_pattern_kind(pk, tokens, rdr.index() + 1)?;
                    b = Some(p);
                    rdr = BlockReader::new(tokens, end_i);
                } else {
                    return Err(ParseError::Custom(
                        "too many nested subpatterns; expected at most two".into(),
                    ));
                }
            }
            AttrItem::SubBlockStart { kind, pos } => {
                return Err(ParseError::UnexpectedToken {
                    expected: "pattern kind sub-block".into(),
                    found: format!("{:?}", kind),
                    position: pos.offset,
                });
            }
        }
    }

    let transform = tf.to_matrix();
    let make_two = |a: Option<Box<dyn Pattern>>,
                    b: Option<Box<dyn Pattern>>,
                    default_color: Option<Color>|
     -> (Box<dyn Pattern>, Box<dyn Pattern>) {
        let a_pat: Box<dyn Pattern> = if let Some(p) = a {
            p
        } else {
            Box::new(SolidPattern::new(default_color.unwrap_or(Color::WHITE)))
        };
        let b_pat: Box<dyn Pattern> = if let Some(p) = b {
            p
        } else {
            Box::new(SolidPattern::new(Color::BLACK))
        };
        (a_pat, b_pat)
    };

    let pattern: Box<dyn Pattern> = match kind {
        PatternKind::Solid => {
            let c = color.ok_or_else(|| ParseError::MissingProperty("color".into()))?;
            Box::new(SolidPattern::new_with_transform(c, transform))
        }
        PatternKind::Stripe => {
            let (pa, pb) = make_two(a, b, color);
            let mut pat = StripePattern::new(pa, pb);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::Gradient => {
            let (pa, pb) = make_two(a, b, color);
            let mut pat = GradientPattern::new(pa, pb);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::Ring => {
            let (pa, pb) = make_two(a, b, color);
            let mut pat = RingPattern::new(pa, pb);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::Checker => {
            let (pa, pb) = make_two(a, b, color);
            let mut pat = CheckerPattern::new(pa, pb);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::RadialGradient => {
            let (pa, pb) = make_two(a, b, color);
            let mut pat = RadialGradientPattern::new(pa, pb);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::Blended => {
            let (pa, pb) = make_two(a, b, color);
            let mut pat = BlendedPattern::new(pa, pb);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::PerlinNoise => {
            let inner = a.ok_or_else(|| ParseError::MissingProperty("subpattern".into()))?;
            let mut pat = PerlinNoisePattern::new(inner, frequency, seed);
            pat.set_transform(transform);
            Box::new(pat)
        }
        PatternKind::Outline => {
            let inner = a.ok_or_else(|| ParseError::MissingProperty("subpattern".into()))?;
            let col =
                outline_color.ok_or_else(|| ParseError::MissingProperty("outline_color".into()))?;
            Box::new(OutlinePattern::new(inner, col, outline_width))
        }
    };

    Ok((pattern, rdr.index()))
}
