use std::fmt;

/// Common parsing errors that can occur across different parsers
#[derive(Debug, Clone)]
pub enum ParseError {
    /// IO errors (file not found, permission denied, etc.)
    IoError(String),

    /// Syntax errors in the input
    SyntaxError {
        message: String,
        line: usize,
        column: usize,
    },

    /// Semantic errors (valid syntax but invalid meaning)
    SemanticError(String),

    /// Unexpected token
    UnexpectedToken {
        expected: String,
        found: String,
        position: usize,
    },

    /// Unexpected end of input
    UnexpectedEof,

    /// Invalid value for a specific property
    InvalidValue {
        property: String,
        value: String,
        reason: String,
    },

    /// Missing required property
    MissingProperty(String),

    /// Custom error with context
    Custom(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::IoError(msg) => write!(f, "IO Error: {}", msg),
            ParseError::SyntaxError {
                message,
                line,
                column,
            } => {
                write!(
                    f,
                    "Syntax Error at line {}, column {}: {}",
                    line, column, message
                )
            }
            ParseError::SemanticError(msg) => write!(f, "Semantic Error: {}", msg),
            ParseError::UnexpectedToken {
                expected,
                found,
                position,
            } => {
                write!(
                    f,
                    "Unexpected token at position {}: expected '{}', found '{}'",
                    position, expected, found
                )
            }
            ParseError::UnexpectedEof => write!(f, "Unexpected end of file"),
            ParseError::InvalidValue {
                property,
                value,
                reason,
            } => {
                write!(
                    f,
                    "Invalid value '{}' for property '{}': {}",
                    value, property, reason
                )
            }
            ParseError::MissingProperty(prop) => write!(f, "Missing required property: {}", prop),
            ParseError::Custom(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for ParseError {}

/// Position information for better error reporting
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

impl Position {
    pub fn new(line: usize, column: usize, offset: usize) -> Self {
        Self {
            line,
            column,
            offset,
        }
    }

    pub fn start() -> Self {
        Self::new(1, 1, 0)
    }

    pub fn advance_char(&mut self) {
        self.column += 1;
        self.offset += 1;
    }

    pub fn advance_line(&mut self) {
        self.line += 1;
        self.column = 1;
        self.offset += 1;
    }
}

/// Context for tracking parsing state
#[derive(Debug, Clone)]
pub struct ParseContext {
    pub position: Position,
    pub current_block: Option<String>,
    pub depth: usize,
}

impl ParseContext {
    pub fn new() -> Self {
        Self {
            position: Position::start(),
            current_block: None,
            depth: 0,
        }
    }

    pub fn enter_block(&mut self, block_name: String) {
        self.current_block = Some(block_name);
        self.depth += 1;
    }

    pub fn exit_block(&mut self) {
        if self.depth > 0 {
            self.depth -= 1;
        }
        if self.depth == 0 {
            self.current_block = None;
        }
    }
}

/// Result type alias for parser operations
pub type ParseResult<T> = Result<T, ParseError>;

/// Common token types that can be shared across different parsers
#[derive(Debug, Clone, PartialEq)]
pub enum CommonToken {
    // Literals
    Identifier(String),
    String(String),
    Number(f64),
    Integer(i64),
    Boolean(bool),

    // Delimiters
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    LeftParen,
    RightParen,

    // Operators
    Equals,
    Comma,
    Semicolon,
    Colon,
    Dot,

    // Keywords (can be extended by specific parsers)
    Keyword(String),

    // Comments
    Comment(String),

    // Whitespace (usually ignored but can be preserved)
    Whitespace(String),

    // End of file
    Eof,

    // Unknown/invalid token
    Invalid(String),
}

impl fmt::Display for CommonToken {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CommonToken::Identifier(s) => write!(f, "identifier '{}'", s),
            CommonToken::String(s) => write!(f, "string \"{}\"", s),
            CommonToken::Number(n) => write!(f, "number {}", n),
            CommonToken::Integer(i) => write!(f, "integer {}", i),
            CommonToken::Boolean(b) => write!(f, "boolean {}", b),
            CommonToken::LeftBrace => write!(f, "'{{'"),
            CommonToken::RightBrace => write!(f, "'}}'"),
            CommonToken::LeftBracket => write!(f, "'['"),
            CommonToken::RightBracket => write!(f, "']'"),
            CommonToken::LeftParen => write!(f, "'('"),
            CommonToken::RightParen => write!(f, "')'"),
            CommonToken::Equals => write!(f, "'='"),
            CommonToken::Comma => write!(f, "','"),
            CommonToken::Semicolon => write!(f, "';'"),
            CommonToken::Colon => write!(f, "':'"),
            CommonToken::Dot => write!(f, "'.'"),
            CommonToken::Keyword(k) => write!(f, "keyword '{}'", k),
            CommonToken::Comment(c) => write!(f, "comment '{}'", c),
            CommonToken::Whitespace(_) => write!(f, "whitespace"),
            CommonToken::Eof => write!(f, "end of file"),
            CommonToken::Invalid(s) => write!(f, "invalid token '{}'", s),
        }
    }
}
