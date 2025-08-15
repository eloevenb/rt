use super::types::{Token, ObjectConfig, TransformConfig, BvhSettings};
use std::collections::HashMap;
use crate::tuple::Tuple;

pub struct ObjectParser;

impl ObjectParser {
    pub fn new() -> Self {
        Self
    }

    pub fn parse_objects_block(&self, tokens: &[Token], start_index: usize) -> Result<(Vec<ObjectConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "objects" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after objects".to_string());
        }
        i += 1;
        
        let mut objects = Vec::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1;
                    break;
                }
                Token::Identifier(_) => {
                    let (object, next_i) = self.parse_object_definition(tokens, i)?;
                    objects.push(object);
                    i = next_i;
                }
                _ => {
                    i += 1; // Skip unexpected tokens
                }
            }
        }
        
        Ok((objects, i))
    }

    pub fn parse_object_definition(&self, tokens: &[Token], start_index: usize) -> Result<(ObjectConfig, usize), String> {
        let object_type = if let Token::Identifier(name) = &tokens[start_index] {
            name.clone()
        } else {
            return Err("Expected object type".to_string());
        };
        
        let mut i = start_index + 1;
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err(format!("Expected '{{' after {}", object_type));
        }
        i += 1;
        
        let mut object = ObjectConfig {
            object_type,
            name: None,
            material: None,
            transform: Vec::new(),
            properties: HashMap::new(),
            obj_file: None,
            obj_bvh_settings: None,
        };
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1;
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
                        "material" => {
                            if let Token::String(val) = &tokens[i] {
                                object.material = Some(val.clone());
                            } else if let Token::Identifier(val) = &tokens[i] {
                                object.material = Some(val.clone());
                            }
                        }
                        "translate" => {
                            if let Token::String(val) = &tokens[i] {
                                let coords = self.parse_tuple(val)?;
                                object.transform.push(TransformConfig::Translation(coords.x(), coords.y(), coords.z()));
                            }
                        }
                        "scale" => {
                            if let Token::String(val) = &tokens[i] {
                                let coords = self.parse_tuple(val)?;
                                object.transform.push(TransformConfig::Scaling(coords.x(), coords.y(), coords.z()));
                            }
                        }
                        "rotate_x" => {
                            if let Token::Number(val) = tokens[i] {
                                object.transform.push(TransformConfig::Rotation("x".to_string(), val));
                            }
                        }
                        "rotate_y" => {
                            if let Token::Number(val) = tokens[i] {
                                object.transform.push(TransformConfig::Rotation("y".to_string(), val));
                            }
                        }
                        "rotate_z" => {
                            if let Token::Number(val) = tokens[i] {
                                object.transform.push(TransformConfig::Rotation("z".to_string(), val));
                            }
                        }
                        "obj_file" => {
                            if let Token::String(val) = &tokens[i] {
                                object.obj_file = Some(val.clone());
                            } else if let Token::Identifier(val) = &tokens[i] {
                                object.obj_file = Some(val.clone());
                            }
                        }
                        "file" => {
                            // Handle "file" property for obj objects
                            if let Token::String(val) = &tokens[i] {
                                object.obj_file = Some(val.clone());
                            } else if let Token::Identifier(val) = &tokens[i] {
                                object.obj_file = Some(val.clone());
                            }
                        }
                        "bvh" => {
                            // Handle BVH settings for obj objects
                            if let Token::Identifier(val) = &tokens[i] {
                                if val == "true" {
                                    object.obj_bvh_settings = Some(BvhSettings {
                                        enabled: true,
                                        min_group_size: None, // Use default
                                    });
                                }
                            }
                        }
                        _ => {
                            // Store as string property
                            let value = match &tokens[i] {
                                Token::Number(n) => n.to_string(),
                                Token::String(s) => s.clone(),
                                Token::Identifier(s) => s.clone(),
                                _ => "unknown".to_string(),
                            };
                            object.properties.insert(key.clone(), value);
                        }
                    }
                    i += 1;
                }
                _ => {
                    return Err("Unexpected token in object definition".to_string());
                }
            }
        }

        Ok((object, i))
    }

    fn parse_tuple(&self, value: &str) -> Result<Tuple, String> {
        let coords: Vec<f64> = value
            .trim_matches(|c| c == '(' || c == ')')
            .split(',')
            .map(|s| s.trim().parse())
            .collect::<Result<Vec<f64>, _>>()
            .map_err(|_| "Invalid tuple format")?;

        if coords.len() != 3 {
            return Err("Tuple must have 3 coordinates".to_string());
        }

        Ok(Tuple::new_point(coords[0], coords[1], coords[2]))
    }
}
