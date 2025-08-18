use crate::parser::map::BlockKind;
use crate::parser::{CommonToken, ParseError, ParseResult, Position};

/// Value types for attributes inside blocks.
#[derive(Debug, Clone, PartialEq)]
pub enum AttrValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Ident(String),
    Tuple(Vec<f64>),
    Array(Vec<AttrValue>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AttrItem {
    Attribute {
        key: String,
        value: AttrValue,
        key_pos: Position,
    },
    SubBlockStart {
        kind: BlockKind,
        pos: Position,
    },
    End,
}

pub trait MapBlock {
    const KIND: BlockKind;

    /// The final output type for this block
    type Output;

    fn on_attribute(&mut self, key: &str, value: AttrValue, key_pos: Position) -> ParseResult<()>;

    fn on_subblock_start(&mut self, _kind: BlockKind, _pos: Position) -> ParseResult<()> {
        Err(ParseError::Custom("unexpected nested block".into()))
    }

    fn finish(self) -> ParseResult<Self::Output>;
}

/// A small helper for scanning attributes inside a single block. It reads tokens until it
/// reaches the matching '}' or a nested sub-block opener like `pattern {`.
pub struct BlockReader<'a> {
    tokens: &'a [(CommonToken, Position)],
    i: usize,
}

impl<'a> BlockReader<'a> {
    pub fn new(tokens: &'a [(CommonToken, Position)], start_index: usize) -> Self {
        Self {
            tokens,
            i: start_index,
        }
    }

    pub fn index(&self) -> usize {
        self.i
    }

    fn peek(&self) -> Option<&(CommonToken, Position)> {
        self.tokens.get(self.i)
    }
    fn next(&mut self) -> Option<(CommonToken, Position)> {
        if let Some((t, p)) = self.tokens.get(self.i) {
            self.i += 1;
            Some((t.clone(), *p))
        } else {
            None
        }
    }

    fn skip_separators(&mut self) {
        loop {
            match self.peek().map(|(t, _)| t) {
                Some(CommonToken::Comma) | Some(CommonToken::Semicolon) => {
                    self.i += 1;
                }
                _ => break,
            }
        }
    }

    /// Read the next item: either an attribute, a sub-block start, or the end of this block.
    /// It does not descend into sub-blocks; it stops at the '{' and lets the outer parser handle it.
    pub fn next_item(&mut self) -> ParseResult<AttrItem> {
        self.skip_separators();

        let (tok, pos) = match self.next() {
            Some(tp) => tp,
            None => return Err(ParseError::UnexpectedEof),
        };

        match tok {
            CommonToken::RightBrace => return Ok(AttrItem::End),

            CommonToken::Keyword(ref k) | CommonToken::Identifier(ref k) => {
                if matches!(self.peek().map(|(t, _)| t), Some(CommonToken::LeftBrace)) {
                    if let Some(kind) = BlockKind::from_ident(k) {
                        return Ok(AttrItem::SubBlockStart { kind, pos });
                    } else {
                        return Err(ParseError::UnexpectedToken {
                            expected: "known block name".into(),
                            found: format!("{}", CommonToken::Keyword(k.clone())),
                            position: pos.offset,
                        });
                    }
                }

                let key = k.clone();
                if matches!(self.peek().map(|(t, _)| t), Some(CommonToken::Equals)) {
                    self.i += 1;
                } else if matches!(self.peek().map(|(t, _)| t), Some(CommonToken::Colon)) {
                    return Err(ParseError::UnexpectedToken {
                        expected: "'='".into(),
                        found: ":".into(),
                        position: self.peek().map(|(_, p)| p.offset).unwrap_or(pos.offset),
                    });
                }

                let value = self.read_value()?;
                self.skip_separators();

                Ok(AttrItem::Attribute {
                    key,
                    value,
                    key_pos: pos,
                })
            }

            other => Err(ParseError::UnexpectedToken {
                expected: "attribute key or '}'".into(),
                found: format!("{}", other),
                position: pos.offset,
            }),
        }
    }

    fn read_value(&mut self) -> ParseResult<AttrValue> {
        let (tok, pos) = self.next().ok_or(ParseError::UnexpectedEof)?;
        match tok {
            CommonToken::Boolean(b) => Ok(AttrValue::Bool(b)),
            CommonToken::Integer(i) => Ok(AttrValue::Int(i)),
            CommonToken::Number(n) => Ok(AttrValue::Float(n)),
            CommonToken::String(s) => Ok(AttrValue::String(s)),
            CommonToken::Identifier(s) | CommonToken::Keyword(s) => Ok(AttrValue::Ident(s)),

            CommonToken::LeftParen => {
                // Tuple of floats: (a, b, c)
                let mut vals = Vec::new();
                loop {
                    let (t, p) = self.next().ok_or(ParseError::UnexpectedEof)?;
                    match t {
                        CommonToken::RightParen => break,
                        CommonToken::Integer(i) => vals.push(i as f64),
                        CommonToken::Number(n) => vals.push(n),
                        CommonToken::Comma => continue,
                        _ => {
                            return Err(ParseError::UnexpectedToken {
                                expected: "number or ')'".into(),
                                found: format!("{}", t),
                                position: p.offset,
                            })
                        }
                    }
                    match self.peek().map(|(t, _)| t) {
                        Some(CommonToken::Comma) => {
                            self.i += 1;
                        }
                        Some(CommonToken::RightParen) => {
                            self.i += 1;
                            break;
                        }
                        _ => {}
                    }
                }
                Ok(AttrValue::Tuple(vals))
            }

            CommonToken::LeftBracket => {
                // Array: [ v, v, v ]
                let mut vals = Vec::new();
                loop {
                    if let Some((t, _)) = self.tokens.get(self.i) {
                        match t.clone() {
                            CommonToken::RightBracket => {
                                self.i += 1;
                                break;
                            }
                            _ => {
                                let v = self.read_value()?;
                                vals.push(v);
                                if matches!(self.peek().map(|(t, _)| t), Some(CommonToken::Comma)) {
                                    self.i += 1;
                                }
                            }
                        }
                    } else {
                        return Err(ParseError::UnexpectedEof);
                    }
                }
                Ok(AttrValue::Array(vals))
            }

            other => Err(ParseError::UnexpectedToken {
                expected: "value".into(),
                found: format!("{}", other),
                position: pos.offset,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{CommonTokenizer, TokenizeOptions};

    fn tokenize(input: &str) -> Vec<(CommonToken, Position)> {
        let mut opts = TokenizeOptions::default();
        opts.keep_comments = false;
        opts.keep_whitespace = false;
        let t = CommonTokenizer::with_options(opts);
        t.tokenize_with_positions(input).unwrap()
    }

    #[test]
    fn reads_simple_attributes_and_end() {
        let tokens = tokenize("{ width = 800; height = 600 }");
        // Start index is after '{'
        let mut i = 0;
        // find '{'
        while !matches!(tokens[i].0, CommonToken::LeftBrace) {
            i += 1;
        }
        let mut rdr = BlockReader::new(&tokens, i + 1);

        match rdr.next_item().unwrap() {
            AttrItem::Attribute { key, value, .. } => {
                assert_eq!(key, "width");
                assert_eq!(value, AttrValue::Int(800));
            }
            _ => panic!("expected attribute"),
        }
        match rdr.next_item().unwrap() {
            AttrItem::Attribute { key, value, .. } => {
                assert_eq!(key, "height");
                assert_eq!(value, AttrValue::Int(600));
            }
            _ => panic!("expected attribute"),
        }
        assert!(matches!(rdr.next_item().unwrap(), AttrItem::End));
    }

    #[test]
    fn reads_tuples_and_arrays() {
        let tokens = tokenize("{ from = (0, 1.5, -5); list = [1, 2, (3,4)] }");
        let mut i = 0;
        while !matches!(tokens[i].0, CommonToken::LeftBrace) {
            i += 1;
        }
        let mut rdr = BlockReader::new(&tokens, i + 1);

        match rdr.next_item().unwrap() {
            AttrItem::Attribute { key, value, .. } => {
                assert_eq!(key, "from");
                assert_eq!(value, AttrValue::Tuple(vec![0.0, 1.5, -5.0]));
            }
            _ => panic!("expected attribute"),
        }
        match rdr.next_item().unwrap() {
            AttrItem::Attribute { key, value, .. } => {
                assert_eq!(key, "list");
                assert_eq!(
                    value,
                    AttrValue::Array(vec![
                        AttrValue::Int(1),
                        AttrValue::Int(2),
                        AttrValue::Tuple(vec![3.0, 4.0]),
                    ])
                );
            }
            _ => panic!("expected attribute"),
        }
        assert!(matches!(rdr.next_item().unwrap(), AttrItem::End));
    }

    #[test]
    fn detects_subblock_start_without_consuming_brace() {
        let tokens = tokenize("{ pattern { ambient = 0.1 } }");
        // tokens: {, pattern, {, ambient, =, 0.1, }, }
        let mut i = 0;
        while !matches!(tokens[i].0, CommonToken::LeftBrace) {
            i += 1;
        }
        let mut rdr = BlockReader::new(&tokens, i + 1);

        match rdr.next_item().unwrap() {
            AttrItem::SubBlockStart { kind, .. } => {
                assert!(matches!(kind, BlockKind::Pattern));
            }
            other => panic!("expected SubBlockStart, got {:?}", other),
        }

        // Ensure the '{' is still at rdr.index()
        assert!(matches!(tokens[rdr.index()].0, CommonToken::LeftBrace));
    }
}
