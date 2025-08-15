use super::types::{Token, MaterialConfig, PatternConfig};
use super::pattern_parser::PatternParser;
use crate::color::Color;
use std::collections::HashMap;

pub struct MaterialParser {
    pattern_parser: PatternParser,
}

impl MaterialParser {
    pub fn new() -> Self {
        Self {
            pattern_parser: PatternParser::new(),
        }
    }

    pub fn parse_materials_block(&self, tokens: &[Token], start_index: usize) -> Result<(HashMap<String, MaterialConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "materials" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after materials".to_string());
        }
        i += 1; // Skip opening brace

        let mut materials = HashMap::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1; // Skip closing brace
                    break;
                }
                Token::Identifier(material_name) => {
                    let name = material_name.clone();
                    i += 1; // Skip material name
                    let (material, next_i) = self.parse_material_definition(&tokens, i)?;
                    materials.insert(name, material);
                    i = next_i;
                }
                _ => return Err("Expected material name".to_string()),
            }
        }
        
        Ok((materials, i))
    }

    fn parse_material_definition(&self, tokens: &[Token], start_index: usize) -> Result<(MaterialConfig, usize), String> {
        let mut i = start_index; // Should point to opening brace
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' for material definition".to_string());
        }
        i += 1; // Skip opening brace
        
        let mut material = MaterialConfig {
            ambient: None,
            diffuse: None,
            specular: None,
            shininess: None,
            reflective: None,
            transparency: None,
            refractive_index: None,
            pattern: None,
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
                        "ambient" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.ambient = Some(*val);
                            } else {
                                return Err("Expected number value for ambient".to_string());
                            }
                        }
                        "diffuse" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.diffuse = Some(*val);
                            } else {
                                return Err("Expected number value for diffuse".to_string());
                            }
                        }
                        "specular" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.specular = Some(*val);
                            } else {
                                return Err("Expected number value for specular".to_string());
                            }
                        }
                        "shininess" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.shininess = Some(*val);
                            } else {
                                return Err("Expected number value for shininess".to_string());
                            }
                        }
                        "reflective" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.reflective = Some(*val);
                            } else {
                                return Err("Expected number value for reflective".to_string());
                            }
                        }
                        "transparency" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.transparency = Some(*val);
                            } else {
                                return Err("Expected number value for transparency".to_string());
                            }
                        }
                        "refractive_index" => {
                            if let Token::Number(val) = &tokens[i] {
                                material.refractive_index = Some(*val);
                            } else {
                                return Err("Expected number value for refractive_index".to_string());
                            }
                        }
                        "color" => {
                            if let Token::String(val) = &tokens[i] {
                                // Parse color and create a solid pattern
                                let color = self.parse_color(val)?;
                                let solid_pattern = PatternConfig {
                                    pattern_type: "solid".to_string(),
                                    colors: vec![color],
                                    transform: Vec::new(),
                                    patterns: Vec::new(),
                                    frequency: None,
                                    seed: None,
                                };
                                material.pattern = Some(solid_pattern);
                            } else {
                                return Err("Expected color tuple for color".to_string());
                            }
                        }
                        "pattern" => {
                            if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
                                return Err("Expected '{' after 'pattern ='".to_string());
                            }
                            let (pattern, next_i) = self.pattern_parser.parse_pattern_block(&tokens, i)?;
                            material.pattern = Some(pattern);
                            i = next_i - 1; // Adjust because outer loop will increment
                        }
                        _ => return Err(format!("Unknown material property: {}", key)),
                    }
                    i += 1;
                }
                _ => {
                    return Err("Unexpected token in material definition".to_string());
                }
            }
        }
        
        Ok((material, i))
    }

    fn parse_color(&self, value: &str) -> Result<Color, String> {
        let coords: Vec<f64> = value
            .trim_matches(|c| c == '(' || c == ')')
            .split(',')
            .map(|s| s.trim().parse())
            .collect::<Result<Vec<f64>, _>>()
            .map_err(|_| "Invalid color format")?;

        if coords.len() != 3 {
            return Err("Color must have 3 components".to_string());
        }

        Ok(Color::new(coords[0], coords[1], coords[2]))
    }
}
