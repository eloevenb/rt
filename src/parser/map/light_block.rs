use crate::color::Color;
use crate::light::PointLight;
use crate::parser::map::BlockKind;
use crate::parser::map::{AttrItem, AttrValue, BlockReader, MapBlock};
use crate::parser::{ParseError, ParseResult, Position};
use crate::tuple::Tuple;

#[derive(Debug, Default)]
pub struct LightBlock {
    position: Option<Tuple>,
    intensity: Option<Color>,
}

impl LightBlock {
    pub fn new() -> Self {
        Self::default()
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
                reason: format!("expected tuple (x, y, z) at offset {}", pos.offset),
            }),
        }
    }

    /// Parse a light block starting at the first token after the opening '{'.
    pub fn parse_block(
        tokens: &[(crate::parser::CommonToken, Position)],
        start_index: usize,
    ) -> ParseResult<(PointLight, usize)> {
        let mut rdr = BlockReader::new(tokens, start_index);
        let mut blk = LightBlock::new();

        loop {
            match rdr.next_item()? {
                AttrItem::Attribute {
                    key,
                    value,
                    key_pos,
                } => {
                    blk.on_attribute(&key, value, key_pos)?;
                }
                AttrItem::SubBlockStart { kind, pos } => {
                    return Err(ParseError::UnexpectedToken {
                        expected: "no nested block inside light".into(),
                        found: format!("{:?}", kind),
                        position: pos.offset,
                    });
                }
                AttrItem::End => break,
            }
        }

        let out = blk.finish()?;
        Ok((out, rdr.index()))
    }
}

impl MapBlock for LightBlock {
    const KIND: BlockKind = BlockKind::Light;
    type Output = PointLight;

    fn on_attribute(&mut self, key: &str, value: AttrValue, key_pos: Position) -> ParseResult<()> {
        match key {
            "position" => {
                let (x, y, z) = Self::as_tuple3(key, value, key_pos)?;
                self.position = Some(Tuple::new_point(x, y, z));
            }
            "intensity" => {
                let (r, g, b) = Self::as_tuple3(key, value, key_pos)?;
                self.intensity = Some(Color::new(r, g, b));
            }
            other => {
                return Err(ParseError::UnexpectedToken {
                    expected: "known light attribute (position, intensity)".into(),
                    found: other.into(),
                    position: key_pos.offset,
                });
            }
        }
        Ok(())
    }

    fn finish(self) -> ParseResult<Self::Output> {
        let position = self
            .position
            .ok_or_else(|| ParseError::MissingProperty("position".into()))?;
        let intensity = self
            .intensity
            .ok_or_else(|| ParseError::MissingProperty("intensity".into()))?;
        Ok(PointLight::new(position, intensity))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{CommonToken, CommonTokenizer, TokenizeOptions};

    fn tokenize(input: &str) -> Vec<(CommonToken, Position)> {
        let mut opts = TokenizeOptions::default();
        opts.keywords
            .extend(["light"].into_iter().map(str::to_string));
        CommonTokenizer::with_options(opts)
            .tokenize_with_positions(input)
            .unwrap()
    }

    #[test]
    fn parses_single_light_block() {
        let input = r#"
            light {
                position = (1, 2, 3);
                intensity = (0.9, 0.8, 0.7);
            }
        "#;
        let tokens = tokenize(input);

        // find "light" and its '{'
        let mut i = 0;
        while i < tokens.len() {
            match &tokens[i].0 {
                CommonToken::Keyword(k) | CommonToken::Identifier(k) if k == "light" => break,
                _ => i += 1,
            }
        }
        assert!(i + 1 < tokens.len() && matches!(tokens[i + 1].0, CommonToken::LeftBrace));
        let (spec, end_i) = LightBlock::parse_block(&tokens, i + 2).unwrap();
        assert!(end_i > i);

        assert_eq!(spec.position, Tuple::new_point(1.0, 2.0, 3.0));
        assert_eq!(spec.intensity, Color::new(0.9, 0.8, 0.7));
    }
}
