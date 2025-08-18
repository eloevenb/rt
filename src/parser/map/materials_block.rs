use std::collections::HashMap;

use super::pattern_block::parse_pattern_block;
use crate::material::Material;
use crate::parser::map::{AttrItem, AttrValue, BlockKind, BlockReader};
use crate::parser::{CommonToken, ParseError, ParseResult, Position};

#[derive(Debug, Default)]
pub struct MaterialBlockSpec {
    name: Option<String>,
    ambient: Option<(f64, f64, f64)>,
    diffuse: Option<(f64, f64, f64)>,
    specular: Option<(f64, f64, f64)>,
    shininess: Option<f64>,
    transparency: Option<f64>,
    refraction_index: Option<f64>,
    reflective: Option<f64>,
    emission: Option<(f64, f64, f64)>,
    color: Option<(f64, f64, f64)>,
    pattern: Option<Box<dyn crate::patterns::Pattern>>,
}

impl MaterialBlockSpec {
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
    fn as_tuple3(key: &str, v: AttrValue, pos: Position) -> ParseResult<(f64, f64, f64)> {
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
                reason: format!("expected tuple (x,y,z) at {}", pos.offset),
            }),
        }
    }

    fn on_attribute(&mut self, key: &str, value: AttrValue, key_pos: Position) -> ParseResult<()> {
        match key {
            "name" => {
                match value {
                    AttrValue::String(s) | AttrValue::Ident(s) => {
                        self.name = Some(s);
                    }
                    _ => {
                        return Err(ParseError::InvalidValue {
                            property: key.into(),
                            value: format!("{:?}", value),
                            reason: "expected string or ident".into(),
                        });
                    }
                }
                Ok(())
            }
            "ambient" => {
                self.ambient = Some(Self::as_tuple3(key, value, key_pos)?);
                Ok(())
            }
            "diffuse" => {
                self.diffuse = Some(Self::as_tuple3(key, value, key_pos)?);
                Ok(())
            }
            "specular" => {
                self.specular = Some(Self::as_tuple3(key, value, key_pos)?);
                Ok(())
            }
            "shininess" => {
                self.shininess = Some(Self::as_f64(key, value, key_pos)?);
                Ok(())
            }
            "transparency" => {
                self.transparency = Some(Self::as_f64(key, value, key_pos)?);
                Ok(())
            }
            "refraction_index" => {
                self.refraction_index = Some(Self::as_f64(key, value, key_pos)?);
                Ok(())
            }
            "reflective" => {
                self.reflective = Some(Self::as_f64(key, value, key_pos)?);
                Ok(())
            }
            "emission" => {
                self.emission = Some(Self::as_tuple3(key, value, key_pos)?);
                Ok(())
            }
            "color" => {
                self.color = Some(Self::as_tuple3(key, value, key_pos)?);
                Ok(())
            }
            other => Err(ParseError::UnexpectedToken {
                expected: "known material attribute".into(),
                found: other.into(),
                position: key_pos.offset,
            }),
        }
    }

    fn build(self) -> ParseResult<(String, Material)> {
        let name = self
            .name
            .ok_or_else(|| ParseError::MissingProperty("name".into()))?;
        let mut m = Material::new();
        if let Some((r, g, b)) = self.ambient {
            m.ambient = crate::color::Color::new(r, g, b);
        }
        if let Some((r, g, b)) = self.diffuse {
            m.diffuse = crate::color::Color::new(r, g, b);
        }
        if let Some((r, g, b)) = self.specular {
            m.specular = crate::color::Color::new(r, g, b);
        }
        if let Some(sh) = self.shininess {
            m.shininess = sh;
        }
        if let Some(t) = self.transparency {
            m.transparency = t;
        }
        if let Some(r) = self.reflective {
            m.reflective = r;
        }
        if let Some(ri) = self.refraction_index {
            m.refractive_index = ri;
        }
        if let Some((r, g, b)) = self.emission {
            m.emission = crate::color::Color::new(r, g, b);
        }
        if let Some(p) = self.pattern {
            m.pattern = Some(p);
        }
        Ok((name, m))
    }
}

pub struct MaterialsBlock;

impl MaterialsBlock {
    /// Parse `materials { material { ... } ... }` into a HashMap<String, Material>
    pub fn parse_block(
        tokens: &[(CommonToken, Position)],
        start_index: usize,
    ) -> ParseResult<(HashMap<String, Material>, usize)> {
        let mut rdr = BlockReader::new(tokens, start_index);
        let mut map: HashMap<String, Material> = HashMap::new();

        loop {
            match rdr.next_item()? {
                AttrItem::End => break,
                AttrItem::Attribute { key, key_pos, .. } => {
                    return Err(ParseError::UnexpectedToken {
                        expected: "material { ... }".into(),
                        found: key,
                        position: key_pos.offset,
                    });
                }
                AttrItem::SubBlockStart { kind, .. } => {
                    if !matches!(kind, BlockKind::Material) {
                        return Err(ParseError::UnexpectedToken {
                            expected: "material".into(),
                            found: format!("{:?}", kind),
                            position: tokens.get(rdr.index()).map(|t| t.1.offset).unwrap_or(0),
                        });
                    }
                    // expect '{'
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
                    let (name, material, end_i) = Self::parse_material(tokens, rdr.index() + 1)?;
                    map.insert(name, material);
                    rdr = BlockReader::new(tokens, end_i);
                }
            }
        }

        Ok((map, rdr.index()))
    }

    fn parse_material(
        tokens: &[(CommonToken, Position)],
        start_index: usize,
    ) -> ParseResult<(String, Material, usize)> {
        let mut rdr = BlockReader::new(tokens, start_index);
        let mut spec = MaterialBlockSpec::default();

        loop {
            match rdr.next_item()? {
                AttrItem::End => break,
                AttrItem::Attribute {
                    key,
                    value,
                    key_pos,
                } => {
                    spec.on_attribute(&key, value, key_pos)?;
                }
                AttrItem::SubBlockStart { kind, .. } => {
                    match kind {
                        BlockKind::Pattern => {
                            // expect '{'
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
                                    position: tokens
                                        .get(rdr.index())
                                        .map(|t| t.1.offset)
                                        .unwrap_or(0),
                                });
                            }
                            let (p, end_i) = parse_pattern_block(tokens, rdr.index() + 1)?;
                            spec.pattern = Some(p);
                            rdr = BlockReader::new(tokens, end_i);
                        }
                        other => {
                            return Err(ParseError::UnexpectedToken {
                                expected: "pattern".into(),
                                found: format!("{:?}", other),
                                position: tokens.get(rdr.index()).map(|t| t.1.offset).unwrap_or(0),
                            });
                        }
                    }
                }
            }
        }

        let (name, m) = spec.build()?;
        Ok((name, m, rdr.index()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{CommonTokenizer, TokenizeOptions};

    fn tokenize(input: &str) -> Vec<(CommonToken, Position)> {
        let mut opts = TokenizeOptions::default();
        for kw in [
            "materials",
            "material",
            "pattern",
            "solid",
            "stripe",
            "gradient",
            "ring",
            "checker",
            "radial_gradient",
            "blended",
            "perlin_noise",
            "outline",
        ] {
            opts.keywords.insert(kw.to_string());
        }
        CommonTokenizer::with_options(opts)
            .tokenize_with_positions(input)
            .unwrap()
    }

    #[test]
    fn parses_simple_material_with_solid_pattern() {
        let input = r#"
            materials {
                material {
                    name = "mat1";
            ambient = (0.2, 0.2, 0.2);
            diffuse = (0.7, 0.7, 0.7);
                    pattern { solid { color = (1, 0, 0); } }
                }
            }
        "#;
        let tokens = tokenize(input);
        // find materials
        let mut i = 0;
        while i < tokens.len() {
            if matches!(&tokens[i].0, CommonToken::Keyword(k) if k == "materials") {
                break;
            }
            i += 1;
        }
        assert!(i + 1 < tokens.len() && matches!(tokens[i + 1].0, CommonToken::LeftBrace));
        let (map, end_i) = MaterialsBlock::parse_block(&tokens, i + 2).unwrap();
        assert!(end_i > i);
        assert!(map.contains_key("mat1"));
        let m = map.get("mat1").unwrap();
        assert_eq!(m.ambient, crate::color::Color::new(0.2, 0.2, 0.2));
        assert!(m.pattern.is_some());
    }
}
