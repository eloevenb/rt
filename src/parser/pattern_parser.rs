use super::types::{Token, PatternConfig, TransformConfig};
use crate::color::Color;
use crate::matrix::Matrix;
use crate::patterns::{Pattern, solid::SolidPattern, stripe::StripePattern, checker::CheckerPattern, 
                      gradient::GradientPattern, ring::RingPattern, blended::BlendedPattern, perlin_noise::PerlinNoisePattern};
use crate::tuple::Tuple;

pub struct PatternParser;

impl PatternParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse_pattern_block(&self, tokens: &[Token], start_index: usize) -> Result<(PatternConfig, usize), String> {
        let mut i = start_index; // Should point to opening brace
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' for pattern block".to_string());
        }
        i += 1; // Skip opening brace
        
        let mut pattern = PatternConfig {
            pattern_type: String::new(),
            colors: Vec::new(),
            transform: Vec::new(),
            patterns: Vec::new(),
            frequency: None,
            seed: None,
        };
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1; // Skip closing brace
                    break;
                }
                Token::Identifier(key) => {
                    i += 1;
                    // Expect equals
                    if i >= tokens.len() || !matches!(tokens[i], Token::Equals) {
                        return Err(format!("Expected '=' after '{}'", key));
                    }
                    i += 1;
                    
                    match key.as_str() {
                        "type" => {
                            if let Token::String(val) = &tokens[i] {
                                pattern.pattern_type = val.clone();
                            } else {
                                return Err("Expected string value for pattern type".to_string());
                            }
                        }
                        "a" => {
                            if let Token::String(val) = &tokens[i] {
                                pattern.colors.push(self.parse_color(val)?);
                            } else {
                                return Err("Expected string value for pattern color 'a'".to_string());
                            }
                        }
                        "b" => {
                            if let Token::String(val) = &tokens[i] {
                                pattern.colors.push(self.parse_color(val)?);
                            } else {
                                return Err("Expected string value for pattern color 'b'".to_string());
                            }
                        }
                        "scale" => {
                            if let Token::String(val) = &tokens[i] {
                                let coords = self.parse_tuple(val)?;
                                pattern.transform.push(TransformConfig::Scaling(coords.x(), coords.y(), coords.z()));
                            } else {
                                return Err("Expected string value for pattern scale".to_string());
                            }
                        }
                        "translate" => {
                            if let Token::String(val) = &tokens[i] {
                                let coords = self.parse_tuple(val)?;
                                pattern.transform.push(TransformConfig::Translation(coords.x(), coords.y(), coords.z()));
                            } else {
                                return Err("Expected string value for pattern translate".to_string());
                            }
                        }
                        "rotate_x" => {
                            if let Token::Number(val) = &tokens[i] {
                                pattern.transform.push(TransformConfig::Rotation("x".to_string(), *val));
                            } else {
                                return Err("Expected number value for pattern rotate_x".to_string());
                            }
                        }
                        "rotate_y" => {
                            if let Token::Number(val) = &tokens[i] {
                                pattern.transform.push(TransformConfig::Rotation("y".to_string(), *val));
                            } else {
                                return Err("Expected number value for pattern rotate_y".to_string());
                            }
                        }
                        "rotate_z" => {
                            if let Token::Number(val) = &tokens[i] {
                                pattern.transform.push(TransformConfig::Rotation("z".to_string(), *val));
                            } else {
                                return Err("Expected number value for pattern rotate_z".to_string());
                            }
                        }
                        "frequency" => {
                            if let Token::Number(val) = &tokens[i] {
                                pattern.frequency = Some(*val);
                            } else {
                                return Err("Expected number value for pattern frequency".to_string());
                            }
                        }
                        "seed" => {
                            if let Token::Number(val) = &tokens[i] {
                                pattern.seed = Some(*val as u32);
                            } else {
                                return Err("Expected number value for pattern seed".to_string());
                            }
                        }
                        "subpatterns" => {
                            if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
                                return Err("Expected '{' after 'subpatterns ='".to_string());
                            }
                            i += 1; // Skip opening brace
                            
                            // Parse subpatterns until closing brace
                            while i < tokens.len() {
                                match &tokens[i] {
                                    Token::RightBrace => {
                                        break; // Exit subpatterns block
                                    }
                                    Token::Identifier(subpattern_name) => {
                                        i += 1; // Skip subpattern identifier
                                        
                                        // Expect equals
                                        if i >= tokens.len() || !matches!(tokens[i], Token::Equals) {
                                            return Err(format!("Expected '=' after '{}'", subpattern_name));
                                        }
                                        i += 1; // Skip equals
                                        
                                        // Expect opening brace for subpattern
                                        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
                                            return Err(format!("Expected '{{' after '{} ='", subpattern_name));
                                        }
                                        
                                        let (sub_pattern, next_i) = self.parse_pattern_block(&tokens, i)?;
                                        pattern.patterns.push(sub_pattern);
                                        i = next_i;
                                    }
                                    _ => {
                                        return Err("Expected subpattern identifier in subpatterns block".to_string());
                                    }
                                }
                            }
                            // i will be incremented by outer loop, but we're already at the closing brace
                            // so we don't need to adjust
                        }
                        _ => return Err(format!("Unknown pattern property: {}", key)),
                    }
                    i += 1;
                }
                _ => {
                    return Err("Unexpected token in pattern definition".to_string());
                }
            }
        }
        
        if pattern.pattern_type.is_empty() {
            return Err("Pattern must have a 'type' property".to_string());
        }
        
        Ok((pattern, i))
    }

    pub fn create_pattern(&self, pattern_config: &PatternConfig) -> Result<Box<dyn Pattern>, String> {
        let mut transform = Matrix::identity(4, 4);
        
        // Apply transforms
        for transform_config in &pattern_config.transform {
            transform = self.apply_transform_config(transform, transform_config)?;
        }
        
        match pattern_config.pattern_type.as_str() {
            "solid" => {
                let color = if pattern_config.colors.is_empty() {
                    Color::WHITE
                } else {
                    pattern_config.colors[0].clone()
                };
                Ok(Box::new(SolidPattern::new_with_transform(color, transform)))
            }
            "stripe" => {
                let color_a = if pattern_config.colors.len() >= 1 {
                    pattern_config.colors[0].clone()
                } else {
                    Color::WHITE
                };
                let color_b = if pattern_config.colors.len() >= 2 {
                    pattern_config.colors[1].clone()
                } else {
                    Color::BLACK
                };
                Ok(Box::new(StripePattern::new_with_transform(
                    Box::new(SolidPattern::new(color_a)),
                    Box::new(SolidPattern::new(color_b)),
                    transform
                )))
            }
            "checker" => {
                let color_a = if pattern_config.colors.len() >= 1 {
                    pattern_config.colors[0].clone()
                } else {
                    Color::WHITE
                };
                let color_b = if pattern_config.colors.len() >= 2 {
                    pattern_config.colors[1].clone()
                } else {
                    Color::BLACK
                };
                Ok(Box::new(CheckerPattern::new_with_transform(
                    Box::new(SolidPattern::new(color_a)),
                    Box::new(SolidPattern::new(color_b)),
                    transform
                )))
            }
            "gradient" => {
                let color_a = if pattern_config.colors.len() >= 1 {
                    pattern_config.colors[0].clone()
                } else {
                    Color::WHITE
                };
                let color_b = if pattern_config.colors.len() >= 2 {
                    pattern_config.colors[1].clone()
                } else {
                    Color::BLACK
                };
                Ok(Box::new(GradientPattern::new_with_transform(
                    Box::new(SolidPattern::new(color_a)),
                    Box::new(SolidPattern::new(color_b)),
                    transform
                )))
            }
            "ring" => {
                let color_a = if pattern_config.colors.len() >= 1 {
                    pattern_config.colors[0].clone()
                } else {
                    Color::WHITE
                };
                let color_b = if pattern_config.colors.len() >= 2 {
                    pattern_config.colors[1].clone()
                } else {
                    Color::BLACK
                };
                Ok(Box::new(RingPattern::new_with_transform(
                    Box::new(SolidPattern::new(color_a)),
                    Box::new(SolidPattern::new(color_b)),
                    transform
                )))
            }
            "blended" => {
                if pattern_config.patterns.len() < 2 {
                    return Err("Blended pattern requires two subpatterns".to_string());
                }
                let pattern_a = self.create_pattern(&pattern_config.patterns[0])?;
                let pattern_b = self.create_pattern(&pattern_config.patterns[1])?;
                Ok(Box::new(BlendedPattern::new_with_transform(
                    pattern_a,
                    pattern_b,
                    transform
                )))
            }
            "perlin_noise" => {
                if pattern_config.patterns.is_empty() {
                    return Err("Perlin noise pattern requires a base pattern".to_string());
                }
                let base_pattern = self.create_pattern(&pattern_config.patterns[0])?;
                let frequency = pattern_config.frequency.unwrap_or(1.0);
                let seed = pattern_config.seed.unwrap_or(0);
                Ok(Box::new(PerlinNoisePattern::new_with_transform(
                    base_pattern,
                    frequency,
                    seed,
                    transform
                )))
            }
            _ => Err(format!("Unknown pattern type: {}", pattern_config.pattern_type))
        }
    }

    fn apply_transform_config(&self, current_transform: Matrix, transform_config: &TransformConfig) -> Result<Matrix, String> {
        match transform_config {
            TransformConfig::Translation(x, y, z) => {
                let translation = Matrix::translation(*x, *y, *z);
                Ok(current_transform * translation)
            }
            TransformConfig::Scaling(x, y, z) => {
                let scaling = Matrix::scaling(*x, *y, *z);
                Ok(current_transform * scaling)
            }
            TransformConfig::Rotation(axis, angle) => {
                let rotation = match axis.as_str() {
                    "x" => Matrix::rotation_x(*angle),
                    "y" => Matrix::rotation_y(*angle),
                    "z" => Matrix::rotation_z(*angle),
                    _ => return Err(format!("Unknown rotation axis: {}", axis)),
                };
                Ok(current_transform * rotation)
            }
        }
    }

    fn parse_color(&self, color_str: &str) -> Result<Color, String> {
        if !color_str.starts_with('(') || !color_str.ends_with(')') {
            return Err("Color must be in format (r, g, b)".to_string());
        }
        
        let inner = &color_str[1..color_str.len()-1];
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        
        if parts.len() != 3 {
            return Err("Color must have exactly 3 components".to_string());
        }
        
        let r = parts[0].parse::<f64>().map_err(|_| "Invalid red component")?;
        let g = parts[1].parse::<f64>().map_err(|_| "Invalid green component")?;
        let b = parts[2].parse::<f64>().map_err(|_| "Invalid blue component")?;
        
        Ok(Color::new(r, g, b))
    }

    fn parse_tuple(&self, tuple_str: &str) -> Result<Tuple, String> {
        if !tuple_str.starts_with('(') || !tuple_str.ends_with(')') {
            return Err("Tuple must be in format (x, y, z)".to_string());
        }
        
        let inner = &tuple_str[1..tuple_str.len()-1];
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        
        if parts.len() != 3 {
            return Err("Tuple must have exactly 3 components".to_string());
        }
        
        let x = parts[0].parse::<f64>().map_err(|_| "Invalid x component")?;
        let y = parts[1].parse::<f64>().map_err(|_| "Invalid y component")?;
        let z = parts[2].parse::<f64>().map_err(|_| "Invalid z component")?;
        
        Ok(Tuple::new_point(x, y, z))
    }
}
