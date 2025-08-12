use super::types::Token;

pub struct Tokenizer;

impl Tokenizer {
    pub fn new() -> Self {
        Self
    }

    pub fn tokenize(&self, content: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        let mut chars = content.chars().peekable();
        
        while let Some(ch) = chars.next() {
            match ch {
                // Skip whitespace and comments
                ' ' | '\t' | '\r' | '\n' => continue,
                '#' => {
                    // Skip comment line
                    while let Some(ch) = chars.next() {
                        if ch == '\n' {
                            break;
                        }
                    }
                    continue;
                }
                
                // Braces
                '{' => tokens.push(Token::LeftBrace),
                '}' => tokens.push(Token::RightBrace),
                '=' => tokens.push(Token::Equals),
                
                // Quoted strings
                '"' => {
                    let mut string_value = String::new();
                    let mut escaped = false;
                    
                    while let Some(ch) = chars.next() {
                        if escaped {
                            match ch {
                                'n' => string_value.push('\n'),
                                't' => string_value.push('\t'),
                                'r' => string_value.push('\r'),
                                '\\' => string_value.push('\\'),
                                '"' => string_value.push('"'),
                                _ => {
                                    string_value.push('\\');
                                    string_value.push(ch);
                                }
                            }
                            escaped = false;
                        } else if ch == '\\' {
                            escaped = true;
                        } else if ch == '"' {
                            break;
                        } else {
                            string_value.push(ch);
                        }
                    }
                    
                    tokens.push(Token::String(string_value));
                }
                
                // Parenthesized strings (tuples)
                '(' => {
                    let mut string_value = String::new();
                    string_value.push(ch);
                    
                    while let Some(ch) = chars.next() {
                        string_value.push(ch);
                        if ch == ')' {
                            break;
                        }
                    }
                    
                    tokens.push(Token::String(string_value));
                }
                
                // Numbers (including negative)
                '-' if chars.peek().map_or(false, |c| c.is_ascii_digit()) => {
                    let mut number_str = String::new();
                    number_str.push(ch);
                    
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch.is_ascii_digit() || next_ch == '.' {
                            number_str.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    
                    match number_str.parse::<f64>() {
                        Ok(num) => tokens.push(Token::Number(num)),
                        Err(_) => return Err(format!("Invalid number: {}", number_str)),
                    }
                }
                
                // Positive numbers
                ch if ch.is_ascii_digit() => {
                    let mut number_str = String::new();
                    number_str.push(ch);
                    
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch.is_ascii_digit() || next_ch == '.' {
                            number_str.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    
                    match number_str.parse::<f64>() {
                        Ok(num) => tokens.push(Token::Number(num)),
                        Err(_) => return Err(format!("Invalid number: {}", number_str)),
                    }
                }
                
                // Identifiers
                ch if ch.is_alphabetic() || ch == '_' => {
                    let mut identifier = String::new();
                    identifier.push(ch);
                    
                    while let Some(&next_ch) = chars.peek() {
                        if next_ch.is_alphanumeric() || next_ch == '_' {
                            identifier.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    
                    tokens.push(Token::Identifier(identifier));
                }
                
                _ => return Err(format!("Unexpected character: {}", ch)),
            }
        }
        
        Ok(tokens)
    }
}
