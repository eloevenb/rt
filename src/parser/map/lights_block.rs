use super::light_block::LightBlock;
use crate::light::PointLight;
use crate::parser::map::BlockKind;
use crate::parser::map::{AttrItem, BlockReader};
use crate::parser::{CommonToken, ParseError, ParseResult, Position};

#[derive(Debug, Default)]
pub struct LightsBlock;

impl LightsBlock {
    /// Parse `lights { light { ... } light { ... } }` into a Vec<PointLight>.
    /// `start_index` must point to the first token after the opening '{' of the lights block.
    pub fn parse_block(
        tokens: &[(CommonToken, Position)],
        start_index: usize,
    ) -> ParseResult<(Vec<PointLight>, usize)> {
        let mut rdr = BlockReader::new(tokens, start_index);
        let mut lights: Vec<PointLight> = Vec::new();

        loop {
            match rdr.next_item()? {
                AttrItem::SubBlockStart { kind, .. } => {
                    if !matches!(kind, BlockKind::Light) {
                        return Err(ParseError::UnexpectedToken {
                            expected: "light {".into(),
                            found: format!("{:?}", kind),
                            position: tokens[rdr.index()].1.offset,
                        });
                    }
                    // Expect '{' at the current reader index
                    if !matches!(
                        tokens.get(rdr.index()).map(|t| &t.0),
                        Some(CommonToken::LeftBrace)
                    ) {
                        return Err(ParseError::UnexpectedToken {
                            expected: "'{'".into(),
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
                    // Parse the inner light block, starting after '{'
                    let (spec, end_i) = LightBlock::parse_block(tokens, rdr.index() + 1)?;
                    lights.push(spec);

                    // Recreate the reader at the end position to continue scanning the parent block
                    rdr = BlockReader::new(tokens, end_i);
                }
                AttrItem::Attribute { key, key_pos, .. } => {
                    return Err(ParseError::UnexpectedToken {
                        expected: "light { ... } block".into(),
                        found: key,
                        position: key_pos.offset,
                    });
                }
                AttrItem::End => break,
            }
        }

        Ok((lights, rdr.index()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::parser::{CommonToken, CommonTokenizer, TokenizeOptions};
    use crate::tuple::Tuple;

    fn tokenize(input: &str) -> Vec<(CommonToken, Position)> {
        let mut opts = TokenizeOptions::default();
        opts.keywords
            .extend(["lights", "light"].into_iter().map(str::to_string));
        CommonTokenizer::with_options(opts)
            .tokenize_with_positions(input)
            .unwrap()
    }

    #[test]
    fn parses_multiple_lights() {
        let input = r#"
            lights {
                light { position = (0, 1, -2); intensity = (1, 1, 1); }
                light { position = (2, 3, 4);  intensity = (0.5, 0.4, 0.3); }
            }
        "#;
        let tokens = tokenize(input);

        // find "lights" and its '{'
        let mut i = 0;
        while i < tokens.len() {
            match &tokens[i].0 {
                CommonToken::Keyword(k) | CommonToken::Identifier(k) if k == "lights" => break,
                _ => i += 1,
            }
        }
        assert!(i + 1 < tokens.len() && matches!(tokens[i + 1].0, CommonToken::LeftBrace));

        let (lights, end_i) = LightsBlock::parse_block(&tokens, i + 2).unwrap();
        assert!(end_i > i);
        assert_eq!(lights.len(), 2);

        assert_eq!(lights[0].position, Tuple::new_point(0.0, 1.0, -2.0));
        assert_eq!(lights[0].intensity, Color::new(1.0, 1.0, 1.0));
        assert_eq!(lights[1].position, Tuple::new_point(2.0, 3.0, 4.0));
        assert_eq!(lights[1].intensity, Color::new(0.5, 0.4, 0.3));
    }
}
