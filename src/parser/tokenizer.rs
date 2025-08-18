use std::collections::HashSet;

use crate::parser::{CommonToken, ParseError, ParseResult, Position, Tokenizer};

#[derive(Debug, Clone)]
pub struct TokenizeOptions {
    /// Preserve whitespace as tokens
    pub keep_whitespace: bool,
    /// Preserve comments as tokens
    pub keep_comments: bool,
    /// Recognize `//` and `/* ... */` comments in addition to `#`
    pub c_style_comments: bool,
    /// Recognize .5 as a number (not just 0.5)
    pub numbers_starting_with_dot: bool,
    /// Map these identifiers to Keyword tokens
    pub keywords: HashSet<String>,
    /// Treat keywords as case-sensitive
    pub keywords_case_sensitive: bool,
    /// Recognize boolean literals (true/false) and emit CommonToken::Boolean
    pub recognize_booleans: bool,
}

impl Default for TokenizeOptions {
    fn default() -> Self {
        Self {
            keep_whitespace: false,
            keep_comments: false,
            c_style_comments: true,
            numbers_starting_with_dot: true,
            keywords: HashSet::new(),
            keywords_case_sensitive: true,
            recognize_booleans: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CommonTokenizer {
    opts: TokenizeOptions,
}

impl CommonTokenizer {
    pub fn new() -> Self {
        Self {
            opts: TokenizeOptions::default(),
        }
    }

    pub fn with_options(opts: TokenizeOptions) -> Self {
        Self { opts }
    }

    pub fn options_mut(&mut self) -> &mut TokenizeOptions {
        &mut self.opts
    }

    pub fn with_keywords<I, S>(mut self, kws: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.opts.keywords = kws.into_iter().map(Into::into).collect();
        self
    }

    /// Tokenize and also return the position (start) for each token.
    pub fn tokenize_with_positions(
        &self,
        input: &str,
    ) -> ParseResult<Vec<(CommonToken, Position)>> {
        let mut cursor = Cursor::new(input);
        let mut out: Vec<(CommonToken, Position)> = Vec::new();

        while !cursor.is_eof() {
            let start_pos = cursor.pos;

            // Whitespace
            if cursor.current().map_or(false, |c| is_whitespace(c)) {
                let ws = cursor.consume_while(is_whitespace, true);
                if self.opts.keep_whitespace {
                    out.push((CommonToken::Whitespace(ws), start_pos));
                }
                continue;
            }

            // Comments
            if let Some('#') = cursor.current() {
                let comment = cursor.consume_to_eol(true);
                if self.opts.keep_comments {
                    out.push((CommonToken::Comment(comment), start_pos));
                }
                continue;
            }
            if self.opts.c_style_comments {
                if cursor.starts_with("//") {
                    let comment = cursor.consume_to_eol(true);
                    if self.opts.keep_comments {
                        // drop leading //
                        let trimmed = comment.trim_start_matches('/').trim_start_matches('/');
                        out.push((CommonToken::Comment(trimmed.to_string()), start_pos));
                    }
                    continue;
                }
                if cursor.starts_with("/*") {
                    let comment = cursor.consume_c_block_comment()?;
                    if self.opts.keep_comments {
                        out.push((CommonToken::Comment(comment), start_pos));
                    }
                    continue;
                }
            }

            // Strings
            if cursor.current() == Some('"') {
                let s = cursor.consume_string()?;
                out.push((CommonToken::String(s), start_pos));
                continue;
            }

            // Numbers: try to parse first so that '.' can belong to a float (e.g., 0.5 or .5)
            if is_number_start(
                cursor.current(),
                cursor.peek(),
                self.opts.numbers_starting_with_dot,
            ) {
                let num_lex = cursor.consume_number();
                match parse_number_token(&num_lex) {
                    Ok(tok) => {
                        out.push((tok, start_pos));
                        continue;
                    }
                    Err(e) => return Err(e),
                }
            }

            // Single-character punctuation
            if let Some(tok) = match cursor.current() {
                Some('{') => Some(CommonToken::LeftBrace),
                Some('}') => Some(CommonToken::RightBrace),
                Some('[') => Some(CommonToken::LeftBracket),
                Some(']') => Some(CommonToken::RightBracket),
                Some('(') => Some(CommonToken::LeftParen),
                Some(')') => Some(CommonToken::RightParen),
                Some('=') => Some(CommonToken::Equals),
                Some(',') => Some(CommonToken::Comma),
                Some(';') => Some(CommonToken::Semicolon),
                Some(':') => Some(CommonToken::Colon),
                Some('.') => Some(CommonToken::Dot),
                _ => None,
            } {
                cursor.advance();
                out.push((tok, start_pos));
                continue;
            }

            // Fallback word/identifier:
            // Consume until whitespace or a punctuation token delimiter.
            let word = cursor.consume_word();
            if word.is_empty() {
                // Unknown/invalid single char, consume it
                let invalid = cursor.consume_char().to_string();
                out.push((CommonToken::Invalid(invalid), start_pos));
                continue;
            }

            // Map to boolean
            if self.opts.recognize_booleans {
                match word.as_str() {
                    "true" => {
                        out.push((CommonToken::Boolean(true), start_pos));
                        continue;
                    }
                    "false" => {
                        out.push((CommonToken::Boolean(false), start_pos));
                        continue;
                    }
                    _ => {}
                }
            }

            // Map to keyword
            if !self.opts.keywords.is_empty() {
                let is_kw = if self.opts.keywords_case_sensitive {
                    self.opts.keywords.contains(&word)
                } else {
                    self.opts
                        .keywords
                        .iter()
                        .any(|k| k.eq_ignore_ascii_case(&word))
                };
                if is_kw {
                    out.push((CommonToken::Keyword(word), start_pos));
                    continue;
                }
            }

            // If it's purely numeric but didn't get caught (e.g. because of slashes),
            // keep it as Identifier to let higher-level parsers (like OBJ) split further.
            out.push((CommonToken::Identifier(word), start_pos));
        }

        out.push((CommonToken::Eof, cursor.pos));
        Ok(out)
    }
}

impl Tokenizer<CommonToken> for CommonTokenizer {
    type Error = ParseError;

    fn tokenize(&self, input: &str) -> Result<Vec<CommonToken>, Self::Error> {
        let with_pos = self.tokenize_with_positions(input)?;
        Ok(with_pos.into_iter().map(|(t, _)| t).collect())
    }

    fn peek<'a>(&self, tokens: &'a [CommonToken], position: usize) -> Option<&'a CommonToken> {
        tokens.get(position)
    }
}

// ----- Cursor utilities -----

#[derive(Clone)]
struct Cursor {
    chars: Vec<char>,
    i: usize, // index into chars
    pos: Position,
}

impl Cursor {
    fn new(src: &str) -> Self {
        Self {
            chars: src.chars().collect(),
            i: 0,
            pos: Position::start(),
        }
    }

    fn is_eof(&self) -> bool {
        self.i >= self.chars.len()
    }

    fn current(&self) -> Option<char> {
        self.chars.get(self.i).cloned()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.i + 1).cloned()
    }

    fn starts_with(&self, s: &str) -> bool {
        let end = self.i + s.chars().count();
        if end > self.chars.len() {
            return false;
        }
        self.chars[self.i..end].iter().collect::<String>() == s
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.current()?;
        self.i += 1;
        if c == '\n' {
            self.pos.advance_line();
        } else {
            self.pos.advance_char();
        }
        Some(c)
    }

    fn consume_char(&mut self) -> char {
        self.advance().unwrap()
    }

    fn consume_while<F>(&mut self, mut pred: F, include_first: bool) -> String
    where
        F: FnMut(char) -> bool,
    {
        let mut out = String::new();
        if include_first {
            if let Some(cc) = self.current() {
                if pred(cc) {
                    out.push(self.consume_char());
                }
            }
        }
        while let Some(c) = self.current() {
            if !pred(c) {
                break;
            }
            out.push(self.consume_char());
        }
        out
    }

    fn consume_to_eol(&mut self, include_first: bool) -> String {
        let mut out = String::new();
        if include_first {
            if self.current().is_some() {
                out.push(self.consume_char());
            }
        }
        while let Some(c) = self.current() {
            if c == '\n' {
                break;
            }
            out.push(self.consume_char());
        }
        // Don't consume the '\n' itself; let outer loop handle whitespace.
        out.trim_start_matches('#').trim().to_string()
    }

    fn consume_c_block_comment(&mut self) -> ParseResult<String> {
        // Assumes current starts with "/*"
        // Eat "/*"
        self.advance();
        self.advance();
        let mut out = String::new();
        while !self.is_eof() {
            if self.starts_with("*/") {
                // do not include the trailing */
                self.advance();
                self.advance();
                return Ok(out);
            }
            out.push(self.consume_char());
        }
        Err(ParseError::UnexpectedEof)
    }

    fn consume_string(&mut self) -> ParseResult<String> {
        // Consume the opening quote
        if self.current() != Some('"') {
            return Err(ParseError::Custom("internal: expected '\"'".into()));
        }
        self.advance();

        let mut out = String::new();
        while let Some(c) = self.current() {
            match c {
                '"' => {
                    self.advance(); // closing quote
                    return Ok(out);
                }
                '\\' => {
                    self.advance(); // '\'
                    match self.current() {
                        Some('n') => {
                            self.advance();
                            out.push('\n')
                        }
                        Some('r') => {
                            self.advance();
                            out.push('\r')
                        }
                        Some('t') => {
                            self.advance();
                            out.push('\t')
                        }
                        Some('"') => {
                            self.advance();
                            out.push('"')
                        }
                        Some('\\') => {
                            self.advance();
                            out.push('\\')
                        }
                        Some(other) => {
                            // Unknown escape, keep as-is
                            out.push('\\');
                            out.push(other);
                            self.advance();
                        }
                        None => return Err(ParseError::UnexpectedEof),
                    }
                }
                _ => {
                    out.push(c);
                    self.advance();
                }
            }
        }
        Err(ParseError::UnexpectedEof)
    }

    fn consume_number(&mut self) -> String {
        let mut s = String::new();

        // Optional sign
        if matches!(self.current(), Some('+') | Some('-')) {
            s.push(self.consume_char());
        }

        // Digits before dot
        s.push_str(&self.consume_while(|c| c.is_ascii_digit(), true));

        // Fractional part
        if self.current() == Some('.') && self.peek().map_or(false, |c| c.is_ascii_digit()) {
            s.push(self.consume_char()); // '.'
            s.push_str(&self.consume_while(|c| c.is_ascii_digit(), true));
        }

        // Exponent
        if matches!(self.current(), Some('e') | Some('E')) {
            // Lookahead to require at least one digit in exponent
            let has_digits = match (self.peek(), self.peek2()) {
                (Some('+' | '-'), Some(d)) => d.is_ascii_digit(),
                (Some(d), _) => d.is_ascii_digit(),
                _ => false,
            };
            if has_digits {
                s.push(self.consume_char()); // e or E
                if matches!(self.current(), Some('+') | Some('-')) {
                    s.push(self.consume_char());
                }
                s.push_str(&self.consume_while(|c| c.is_ascii_digit(), true));
            }
        }

        s
    }

    fn peek2(&self) -> Option<char> {
        self.chars.get(self.i + 2).cloned()
    }

    fn consume_word(&mut self) -> String {
        // Word terminates at whitespace or any of these punctuations:
        // {}[]()=,;:.
        // Notably we do NOT terminate on '/' so OBJ "1/2/3" stays intact.
        let mut out = String::new();
        while let Some(c) = self.current() {
            if is_whitespace(c) {
                break;
            }
            if matches!(
                c,
                '{' | '}' | '[' | ']' | '(' | ')' | '=' | ',' | ';' | ':' | '.'
            ) {
                break;
            }
            // Stop if start of comment
            if c == '#' || (c == '/' && (self.peek() == Some('/') || self.peek() == Some('*'))) {
                break;
            }
            out.push(c);
            self.advance();
        }
        out
    }
}

fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\r' | '\n')
}

fn is_number_start(c0: Option<char>, c1: Option<char>, allow_dot_start: bool) -> bool {
    match (c0, c1) {
        (Some(d), _) if d.is_ascii_digit() => true,
        (Some('.'), Some(d1)) if allow_dot_start && d1.is_ascii_digit() => true,
        (Some('+' | '-'), Some(d1)) if d1.is_ascii_digit() => true,
        (Some('+' | '-'), Some('.')) if allow_dot_start => true,
        _ => false,
    }
}

fn parse_number_token(lex: &str) -> ParseResult<CommonToken> {
    // Prefer integer if there's no dot or exponent
    let is_float = lex.contains('.') || lex.contains('e') || lex.contains('E');
    if is_float {
        lex.parse::<f64>()
            .map(CommonToken::Number)
            .map_err(|_| ParseError::InvalidValue {
                property: "float".into(),
                value: lex.into(),
                reason: "invalid float literal".into(),
            })
    } else {
        lex.parse::<i64>()
            .map(CommonToken::Integer)
            .map_err(|_| ParseError::InvalidValue {
                property: "integer".into(),
                value: lex.into(),
                reason: "invalid integer literal".into(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{CommonTokenizer, TokenizeOptions};
    use crate::parser::Tokenizer;
    use crate::parser::{CommonToken, ParseError}; // <-- bring trait into scope

    fn toks(input: &str) -> Result<Vec<CommonToken>, ParseError> {
        CommonTokenizer::new().tokenize(input)
    }

    #[allow(dead_code)]
    fn toks_with_opts(input: &str, opts: TokenizeOptions) -> Result<Vec<CommonToken>, ParseError> {
        CommonTokenizer::with_options(opts).tokenize(input)
    }

    #[test]
    fn tokenizes_integers_and_floats() {
        let ts = toks("-2 0 3.14 .5 1e-3 +4.2E2").unwrap();
        assert_eq!(
            ts,
            vec![
                CommonToken::Integer(-2),
                CommonToken::Integer(0),
                CommonToken::Number(3.14),
                CommonToken::Number(0.5),
                CommonToken::Number(0.001),
                CommonToken::Number(420.0),
                CommonToken::Eof,
            ]
        );
    }

    #[test]
    fn tokenizes_identifiers_and_keywords() {
        let mut opts = TokenizeOptions::default();
        opts.keywords.extend(["v", "f"].map(|s| s.to_string()));
        let t = CommonTokenizer::with_options(opts);

        let ts = t.tokenize("v 1 2 3 f 1 2 3").unwrap();
        assert_eq!(
            ts,
            vec![
                CommonToken::Keyword("v".into()),
                CommonToken::Integer(1),
                CommonToken::Integer(2),
                CommonToken::Integer(3),
                CommonToken::Keyword("f".into()),
                CommonToken::Integer(1),
                CommonToken::Integer(2),
                CommonToken::Integer(3),
                CommonToken::Eof,
            ]
        );
    }

    #[test]
    fn tokenizes_booleans_and_strings_with_escapes() {
        let ts = toks(r#"true false "a\n\t\"b\"""#).unwrap();
        assert_eq!(
            ts,
            vec![
                CommonToken::Boolean(true),
                CommonToken::Boolean(false),
                CommonToken::String("a\n\t\"b\"".into()),
                CommonToken::Eof,
            ]
        );
    }

    #[test]
    fn tokenizes_hash_and_c_style_comments() {
        // Keep comments to assert on them
        let mut opts = TokenizeOptions::default();
        opts.keep_comments = true;

        let t = CommonTokenizer::with_options(opts);
        let ts = t
            .tokenize("# hello\n// world\n/* block\ncomment */ id")
            .unwrap();

        // Expect: Comment("hello"), Comment(" world"), Comment(" block\ncomment "), Identifier("id"), Eof
        assert_eq!(ts.get(0), Some(&CommonToken::Comment("hello".into())));
        assert_eq!(ts.get(1), Some(&CommonToken::Comment(" world".into()))); // note leading space preserved for //
        assert_eq!(
            ts.get(2),
            Some(&CommonToken::Comment(" block\ncomment ".into()))
        );
        assert_eq!(ts.get(3), Some(&CommonToken::Identifier("id".into())));
        assert_eq!(ts.last(), Some(&CommonToken::Eof));
    }

    #[test]
    fn can_preserve_whitespace() {
        let mut opts = TokenizeOptions::default();
        opts.keep_whitespace = true;

        let ts = CommonTokenizer::with_options(opts)
            .tokenize("a  \tb")
            .unwrap();
        assert_eq!(
            ts,
            vec![
                CommonToken::Identifier("a".into()),
                CommonToken::Whitespace("  \t".into()),
                CommonToken::Identifier("b".into()),
                CommonToken::Eof,
            ]
        );
    }

    #[test]
    fn tokenizes_punctuation() {
        let ts = toks("{ } [ ] ( ) = , ; : .").unwrap();
        assert_eq!(
            ts,
            vec![
                CommonToken::LeftBrace,
                CommonToken::RightBrace,
                CommonToken::LeftBracket,
                CommonToken::RightBracket,
                CommonToken::LeftParen,
                CommonToken::RightParen,
                CommonToken::Equals,
                CommonToken::Comma,
                CommonToken::Semicolon,
                CommonToken::Colon,
                CommonToken::Dot,
                CommonToken::Eof,
            ]
        );
    }

    #[test]
    fn emits_eof_at_end() {
        let ts = toks("id").unwrap();
        assert_eq!(
            ts,
            vec![CommonToken::Identifier("id".into()), CommonToken::Eof]
        );
    }

    #[test]
    fn obj_face_vertex_reference_splitting_behavior() {
        // Current behavior: "1/2/3" becomes Integer(1) + Identifier("/2/3")
        let ts = toks("f 1/2/3").unwrap();
        assert_eq!(ts[0], CommonToken::Identifier("f".into()));
        assert_eq!(ts[1], CommonToken::Integer(1));
        assert_eq!(ts[2], CommonToken::Identifier("/2/3".into()));
        assert_eq!(ts.last(), Some(&CommonToken::Eof));
    }

    #[test]
    fn tracks_positions_across_lines() {
        let tokenizer = CommonTokenizer::new();
        let with_pos = tokenizer.tokenize_with_positions("a\n  b").unwrap();

        // Filter out EOF for this check
        let tokens: Vec<_> = with_pos
            .into_iter()
            .filter(|(t, _)| !matches!(t, CommonToken::Eof))
            .collect();

        assert_eq!(tokens.len(), 2);
        let (t0, p0) = &tokens[0];
        let (t1, p1) = &tokens[1];

        assert_eq!(t0, &CommonToken::Identifier("a".into()));
        assert_eq!(p0.line, 1);
        assert_eq!(p0.column, 1);

        // "b" starts at line 2, column 3 (after two spaces)
        assert_eq!(t1, &CommonToken::Identifier("b".into()));
        assert_eq!(p1.line, 2);
        assert_eq!(p1.column, 3);
    }

    #[test]
    fn unterminated_block_comment_errors() {
        let mut opts = TokenizeOptions::default();
        opts.keep_comments = true;

        let res = CommonTokenizer::with_options(opts).tokenize("/* no end");
        assert!(matches!(res, Err(ParseError::UnexpectedEof)));
    }
}
