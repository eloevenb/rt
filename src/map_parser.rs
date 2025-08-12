use std::collections::HashMap;
use std::fs;

use crate::camera::Camera;
use crate::color::Color;
use crate::light::PointLight;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::objects::Object;
use crate::objects::sphere::Sphere;
use crate::objects::plane::Plane;
use crate::objects::cube::Cube;
use crate::objects::cylinder::Cylinder;
use crate::objects::cone::Cone;
use crate::objects::group::Group;
use crate::acceleration::bvh;
use crate::parser::Parser;
use crate::tuple::Tuple;
use crate::world::World;
use crate::patterns::{Pattern, solid::SolidPattern, stripe::StripePattern, checker::CheckerPattern, 
                      gradient::GradientPattern, ring::RingPattern};

#[derive(Debug, Clone)]
pub enum Token {
    Identifier(String),
    LeftBrace,
    RightBrace,
    String(String),
    Number(f64),
    Equals,
}

#[derive(Debug, Clone)]
pub struct MapConfig {
    pub camera: Option<CameraConfig>,
    pub lights: Vec<LightConfig>,
    pub objects: Vec<ObjectConfig>,
    pub groups: Vec<GroupConfig>,
    pub bvhs: Vec<BvhConfig>,
    pub materials: HashMap<String, MaterialConfig>,
}

#[derive(Debug, Clone)]
pub struct GroupConfig {
    pub name: Option<String>,
    pub material: Option<String>, // Reference to material name for inheritance
    pub transform: Vec<TransformConfig>,
    pub objects: Vec<ObjectConfig>,
    pub groups: Vec<GroupConfig>, // Nested groups allowed
}

#[derive(Debug, Clone)]
pub struct BvhConfig {
    pub name: Option<String>,
    pub material: Option<String>, // Reference to material name for inheritance
    pub min_group_size: usize,
    pub transform: Vec<TransformConfig>,
    pub objects: Vec<ObjectConfig>,
    pub groups: Vec<GroupConfig>, // Groups can be inside BVHs
}

#[derive(Debug, Clone)]
pub struct CameraConfig {
    pub width: usize,
    pub height: usize,
    pub field_of_view: f64,
    pub from: Tuple,
    pub to: Tuple,
    pub up: Tuple,
}

#[derive(Debug, Clone)]
pub struct LightConfig {
    pub position: Tuple,
    pub intensity: Color,
}

#[derive(Debug, Clone)]
pub struct ObjectConfig {
    pub object_type: String,
    pub name: Option<String>,
    pub material: Option<String>, // Reference to material name
    pub transform: Vec<TransformConfig>,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct MaterialConfig {
    pub ambient: Option<f64>,
    pub diffuse: Option<f64>,
    pub specular: Option<f64>,
    pub shininess: Option<f64>,
    pub reflective: Option<f64>,
    pub transparency: Option<f64>,
    pub refractive_index: Option<f64>,
    pub color: Option<Color>,
    pub pattern: Option<PatternConfig>,
}

#[derive(Debug, Clone)]
pub struct PatternConfig {
    pub pattern_type: String,
    pub colors: Vec<Color>,
    pub transform: Vec<TransformConfig>,
}

#[derive(Debug, Clone)]
pub enum TransformConfig {
    Translation(f64, f64, f64),
    Rotation(String, f64), // axis (x, y, z), angle
    Scaling(f64, f64, f64),
}

pub struct MapParser;

impl MapParser {
    pub fn new() -> Self {
        MapParser
    }

    pub fn parse_file(&self, file_path: &str) -> Result<MapConfig, String> {
        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        self.parse_content(&content)
    }

    fn tokenize(&self, content: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        let mut chars = content.chars().peekable();
        
        while let Some(&ch) = chars.peek() {
            match ch {
                // Skip whitespace
                ' ' | '\t' | '\n' | '\r' => {
                    chars.next();
                }
                // Skip comments
                '#' => {
                    chars.next();
                    // Skip to end of line
                    while let Some(&ch) = chars.peek() {
                        chars.next();
                        if ch == '\n' {
                            break;
                        }
                    }
                }
                // Braces
                '{' => {
                    chars.next();
                    tokens.push(Token::LeftBrace);
                }
                '}' => {
                    chars.next();
                    tokens.push(Token::RightBrace);
                }
                // Equals
                '=' => {
                    chars.next();
                    tokens.push(Token::Equals);
                }
                // Quoted strings
                '"' => {
                    chars.next(); // Skip opening quote
                    let mut value = String::new();
                    while let Some(&ch) = chars.peek() {
                        chars.next();
                        if ch == '"' {
                            break; // Skip closing quote
                        }
                        value.push(ch);
                    }
                    tokens.push(Token::String(value));
                }
                // Strings in parentheses (for coordinates)
                '(' => {
                    chars.next();
                    let mut value = String::new();
                    value.push('(');
                    while let Some(&ch) = chars.peek() {
                        chars.next();
                        value.push(ch);
                        if ch == ')' {
                            break;
                        }
                    }
                    tokens.push(Token::String(value));
                }
                // Numbers
                '0'..='9' | '-' | '.' => {
                    let mut number = String::new();
                    while let Some(&ch) = chars.peek() {
                        if ch.is_ascii_digit() || ch == '.' || ch == '-' {
                            chars.next();
                            number.push(ch);
                        } else {
                            break;
                        }
                    }
                    if let Ok(num) = number.parse::<f64>() {
                        tokens.push(Token::Number(num));
                    } else {
                        tokens.push(Token::Identifier(number));
                    }
                }
                // Identifiers
                _ if ch.is_ascii_alphabetic() || ch == '_' => {
                    let mut identifier = String::new();
                    while let Some(&ch) = chars.peek() {
                        if ch.is_ascii_alphanumeric() || ch == '_' {
                            chars.next();
                            identifier.push(ch);
                        } else {
                            break;
                        }
                    }
                    tokens.push(Token::Identifier(identifier));
                }
                // Unknown character
                _ => {
                    chars.next(); // Skip unknown characters
                }
            }
        }
        
        Ok(tokens)
    }

    pub fn parse_content(&self, content: &str) -> Result<MapConfig, String> {
        let mut config = MapConfig {
            camera: None,
            lights: Vec::new(),
            objects: Vec::new(),
            groups: Vec::new(),
            bvhs: Vec::new(),
            materials: HashMap::new(),
        };

        let tokens = self.tokenize(content)?;
        let mut i = 0;
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::Identifier(name) => {
                    match name.to_lowercase().as_str() {
                        "camera" => {
                            let (camera, next_i) = self.parse_camera_block(&tokens, i)?;
                            config.camera = Some(camera);
                            i = next_i;
                        }
                        "lights" => {
                            let (lights, next_i) = self.parse_lights_block(&tokens, i)?;
                            config.lights = lights;
                            i = next_i;
                        }
                        "materials" => {
                            let (materials, next_i) = self.parse_materials_block(&tokens, i)?;
                            config.materials = materials;
                            i = next_i;
                        }
                        "objects" => {
                            let (objects, next_i) = self.parse_objects_block(&tokens, i)?;
                            config.objects = objects;
                            i = next_i;
                        }
                        "groups" => {
                            let (groups, next_i) = self.parse_groups_block(&tokens, i)?;
                            config.groups = groups;
                            i = next_i;
                        }
                        "bvhs" => {
                            let (bvhs, next_i) = self.parse_bvhs_block(&tokens, i)?;
                            config.bvhs = bvhs;
                            i = next_i;
                        }
                        _ => {
                            return Err(format!("Unknown section: {}", name));
                        }
                    }
                }
                _ => {
                    i += 1; // Skip unexpected tokens
                }
            }
        }

        Ok(config)
    }

    fn parse_camera_block(&self, tokens: &[Token], start_index: usize) -> Result<(CameraConfig, usize), String> {
        let mut i = start_index + 1; // Skip "camera" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after camera".to_string());
        }
        i += 1; // Skip opening brace
        
        let mut width = 800;
        let mut height = 600;
        let mut field_of_view = std::f64::consts::PI / 3.0;
        let mut from = Tuple::new_point(0.0, 1.5, -5.0);
        let mut to = Tuple::new_point(0.0, 1.0, 0.0);
        let mut up = Tuple::new_vector(0.0, 1.0, 0.0);
        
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
                    
                    // Get value
                    if i >= tokens.len() {
                        return Err(format!("Expected value after '{} ='", key));
                    }
                    
                    match key.as_str() {
                        "width" => {
                            if let Token::Number(val) = tokens[i] {
                                width = val as usize;
                            } else {
                                return Err("Width must be a number".to_string());
                            }
                        }
                        "height" => {
                            if let Token::Number(val) = tokens[i] {
                                height = val as usize;
                            } else {
                                return Err("Height must be a number".to_string());
                            }
                        }
                        "field_of_view" => {
                            if let Token::Number(val) = tokens[i] {
                                field_of_view = val;
                            } else {
                                return Err("Field of view must be a number".to_string());
                            }
                        }
                        "from" => {
                            if let Token::String(val) = &tokens[i] {
                                from = self.parse_tuple(val)?;
                            } else {
                                return Err("From must be a tuple".to_string());
                            }
                        }
                        "to" => {
                            if let Token::String(val) = &tokens[i] {
                                to = self.parse_tuple(val)?;
                            } else {
                                return Err("To must be a tuple".to_string());
                            }
                        }
                        "up" => {
                            if let Token::String(val) = &tokens[i] {
                                up = self.parse_tuple(val)?;
                            } else {
                                return Err("Up must be a tuple".to_string());
                            }
                        }
                        _ => return Err(format!("Unknown camera property: {}", key)),
                    }
                    i += 1;
                }
                _ => {
                    return Err("Unexpected token in camera block".to_string());
                }
            }
        }
        
        let config = CameraConfig {
            width,
            height,
            field_of_view,
            from,
            to,
            up,
        };
        
        Ok((config, i))
    }

    fn parse_lights_block(&self, tokens: &[Token], start_index: usize) -> Result<(Vec<LightConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "lights" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after lights".to_string());
        }
        i += 1;
        
        let mut lights = Vec::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1;
                    break;
                }
                Token::Identifier(light_type) => {
                    if light_type == "light" {
                        let (light, next_i) = self.parse_light_definition(tokens, i)?;
                        lights.push(light);
                        i = next_i;
                    } else {
                        return Err(format!("Unknown light type: {}", light_type));
                    }
                }
                _ => {
                    i += 1; // Skip unexpected tokens
                }
            }
        }
        
        // Add default light if none specified
        if lights.is_empty() {
            lights.push(LightConfig {
                position: Tuple::new_point(-10.0, 10.0, -10.0),
                intensity: Color::WHITE,
            });
        }
        
        Ok((lights, i))
    }

    fn parse_light_definition(&self, tokens: &[Token], start_index: usize) -> Result<(LightConfig, usize), String> {
        let mut i = start_index + 1; // Skip "light" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after light".to_string());
        }
        i += 1;
        
        let mut position = Tuple::new_point(0.0, 10.0, -10.0);
        let mut intensity = Color::WHITE;
        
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
                        "position" => {
                            if let Token::String(val) = &tokens[i] {
                                position = self.parse_tuple(val)?;
                            } else {
                                return Err("Position must be a tuple".to_string());
                            }
                        }
                        "intensity" => {
                            if let Token::String(val) = &tokens[i] {
                                intensity = self.parse_color(val)?;
                            } else {
                                return Err("Intensity must be a color tuple".to_string());
                            }
                        }
                        _ => return Err(format!("Unknown light property: {}", key)),
                    }
                    i += 1;
                }
                _ => {
                    return Err("Unexpected token in light definition".to_string());
                }
            }
        }
        
        Ok((LightConfig { position, intensity }, i))
    }

    fn parse_materials_block(&self, tokens: &[Token], start_index: usize) -> Result<(HashMap<String, MaterialConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "materials" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after materials".to_string());
        }
        i += 1;
        
        let mut materials = HashMap::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1;
                    break;
                }
                Token::Identifier(material_name) => {
                    let (material, next_i) = self.parse_material_definition(tokens, i)?;
                    materials.insert(material_name.clone(), material);
                    i = next_i;
                }
                _ => {
                    i += 1; // Skip unexpected tokens
                }
            }
        }
        
        Ok((materials, i))
    }

    fn parse_material_definition(&self, tokens: &[Token], start_index: usize) -> Result<(MaterialConfig, usize), String> {
        let mut i = start_index + 1; // Skip material name
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after material name".to_string());
        }
        i += 1;
        
        let mut material = MaterialConfig {
            ambient: None,
            diffuse: None,
            specular: None,
            shininess: None,
            reflective: None,
            transparency: None,
            refractive_index: None,
            color: None,
            pattern: None,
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
                        "ambient" => {
                            if let Token::Number(val) = tokens[i] {
                                material.ambient = Some(val);
                            }
                        }
                        "diffuse" => {
                            if let Token::Number(val) = tokens[i] {
                                material.diffuse = Some(val);
                            }
                        }
                        "specular" => {
                            if let Token::Number(val) = tokens[i] {
                                material.specular = Some(val);
                            }
                        }
                        "shininess" => {
                            if let Token::Number(val) = tokens[i] {
                                material.shininess = Some(val);
                            }
                        }
                        "reflective" => {
                            if let Token::Number(val) = tokens[i] {
                                material.reflective = Some(val);
                            }
                        }
                        "transparency" => {
                            if let Token::Number(val) = tokens[i] {
                                material.transparency = Some(val);
                            }
                        }
                        "refractive_index" => {
                            if let Token::Number(val) = tokens[i] {
                                material.refractive_index = Some(val);
                            }
                        }
                        "color" => {
                            if let Token::String(val) = &tokens[i] {
                                material.color = Some(self.parse_color(val)?);
                            }
                        }
                        "pattern" => {
                            // At this point i should point to the token after '='
                            // which should be a LeftBrace for the pattern block
                            if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
                                return Err("Expected '{' after 'pattern ='".to_string());
                            }
                            let (pattern, next_i) = self.parse_pattern_block(&tokens, i)?;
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

    fn parse_pattern_block(&self, tokens: &[Token], start_index: usize) -> Result<(PatternConfig, usize), String> {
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

    fn parse_objects_block(&self, tokens: &[Token], start_index: usize) -> Result<(Vec<ObjectConfig>, usize), String> {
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

    fn parse_object_definition(&self, tokens: &[Token], start_index: usize) -> Result<(ObjectConfig, usize), String> {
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

    fn parse_color(&self, value: &str) -> Result<Color, String> {
        let coords: Vec<f64> = value
            .trim_matches(|c| c == '(' || c == ')')
            .split(',')
            .map(|s| s.trim().parse())
            .collect::<Result<Vec<f64>, _>>()
            .map_err(|_| "Invalid color format")?;

        if coords.len() != 3 {
            return Err("Color must have 3 components (r, g, b)".to_string());
        }

        Ok(Color::new(coords[0], coords[1], coords[2]))
    }

    pub fn build_world(&self, config: &MapConfig) -> Result<World, String> {
        let mut world = World::new();

        // Add lights
        for light_config in &config.lights {
            let light = PointLight::new(light_config.position.clone(), light_config.intensity.clone());
            world.lights.push(light);
        }

        // Create materials map
        let mut materials = HashMap::new();
        for (name, material_config) in &config.materials {
            let mut material = Material::new();
            
            if let Some(ambient) = material_config.ambient {
                material.ambient = ambient;
            }
            if let Some(diffuse) = material_config.diffuse {
                material.diffuse = diffuse;
            }
            if let Some(specular) = material_config.specular {
                material.specular = specular;
            }
            if let Some(shininess) = material_config.shininess {
                material.shininess = shininess;
            }
            if let Some(reflective) = material_config.reflective {
                material.reflective = reflective;
            }
            if let Some(transparency) = material_config.transparency {
                material.transparency = transparency;
            }
            if let Some(refractive_index) = material_config.refractive_index {
                material.refractive_index = refractive_index;
            }
            if let Some(color) = &material_config.color {
                material.color = color.clone();
            }
            
            // Handle pattern
            if let Some(pattern_config) = &material_config.pattern {
                material.pattern = Some(self.create_pattern(pattern_config)?);
            }

            materials.insert(name.clone(), material);
        }

        // Add objects
        for object_config in &config.objects {
            let objects = self.create_object(object_config)?;
            
            // Apply material and transforms to each object
            for mut object in objects {
                // Apply material
                if let Some(material_name) = &object_config.material {
                    if let Some(material) = materials.get(material_name) {
                        object.set_material(material.clone());
                    }
                }

                // Apply transforms
                let mut transform = Matrix::identity(4, 4);
                for transform_config in &object_config.transform {
                    match transform_config {
                        TransformConfig::Translation(x, y, z) => {
                            transform = transform * Matrix::translation(*x, *y, *z);
                        }
                        TransformConfig::Scaling(x, y, z) => {
                            transform = transform * Matrix::scaling(*x, *y, *z);
                        }
                        TransformConfig::Rotation(axis, angle) => {
                            let rotation = match axis.as_str() {
                                "x" => Matrix::rotation_x(*angle),
                                "y" => Matrix::rotation_y(*angle),
                                "z" => Matrix::rotation_z(*angle),
                                _ => return Err(format!("Invalid rotation axis: {}", axis)),
                            };
                            transform = transform * rotation;
                        }
                    }
                }
                object.set_transform(&transform);

                world.objects.push(object);
            }
        }

        // Add groups
        for group_config in &config.groups {
            let group = self.create_group(group_config, &materials)?;
            world.objects.push(group);
        }

        // Add bvhs
        eprintln!("Processing {} BVH configurations...", config.bvhs.len());
        for bvh_config in &config.bvhs {
            eprintln!("Creating BVH with {} objects...", bvh_config.objects.len());
            let bvh = self.create_bvh_object(bvh_config, &materials)?;
            eprintln!("BVH created successfully");
            world.objects.push(bvh);
        }

        // Build BVH for performance if there are multiple objects
        eprintln!("World has {} objects total", world.objects.len());
        if world.objects.len() > 4 {
            eprintln!("Building world-level BVH...");
            world.build_bvh(4); // Min group size of 4
            eprintln!("World BVH built successfully");
        }

        Ok(world)
    }

    fn create_object(&self, config: &ObjectConfig) -> Result<Vec<Box<dyn Object>>, String> {
        match config.object_type.as_str() {
            "sphere" => Ok(vec![Box::new(Sphere::new())]),
            "plane" => Ok(vec![Box::new(Plane::new())]),
            "cube" => Ok(vec![Box::new(Cube::new())]),
            "cylinder" => {
                let mut cylinder = Cylinder::new();
                if let Some(min) = config.properties.get("minimum") {
                    cylinder.minimum = Some(min.parse().map_err(|_| "Invalid minimum")?);
                }
                if let Some(max) = config.properties.get("maximum") {
                    cylinder.maximum = Some(max.parse().map_err(|_| "Invalid maximum")?);
                }
                if let Some(closed) = config.properties.get("closed") {
                    cylinder.closed = closed.parse().map_err(|_| "Invalid closed")?;
                }
                Ok(vec![Box::new(cylinder)])
            }
            "cone" => {
                let mut cone = Cone::new();
                if let Some(min) = config.properties.get("minimum") {
                    cone.minimum = Some(min.parse().map_err(|_| "Invalid minimum")?);
                }
                if let Some(max) = config.properties.get("maximum") {
                    cone.maximum = Some(max.parse().map_err(|_| "Invalid maximum")?);
                }
                if let Some(closed) = config.properties.get("closed") {
                    cone.closed = closed.parse().map_err(|_| "Invalid closed")?;
                }
                Ok(vec![Box::new(cone)])
            }
            "obj" => {
                let file_path = config.properties.get("file")
                    .ok_or("OBJ object requires 'file' property")?;
                
                eprintln!("Parsing OBJ file: {}", file_path);
                // Parse the OBJ file and return all objects
                let parser = Parser::parse(file_path);
                
                eprintln!("OBJ parser finished. Found {} objects", parser.objects.len());
                
                if parser.objects.is_empty() {
                    return Err(format!("No objects found in OBJ file: {}", file_path));
                }
                
                // Clone all objects from the parser
                let mut objects = Vec::new();
                for obj in &parser.objects {
                    objects.push(obj.clone_box());
                }
                
                eprintln!("Created {} objects from OBJ file", objects.len());
                Ok(objects)
            }
            _ => Err(format!("Unknown object type: {}", config.object_type)),
        }
    }

    fn create_group(&self, config: &GroupConfig, materials: &HashMap<String, Material>) -> Result<Box<dyn Object>, String> {
        let mut group = Group::new();
        
        // Apply material if specified
        if let Some(material_name) = &config.material {
            if let Some(material) = materials.get(material_name) {
                group.set_material(material.clone());
            }
        }
        
        // Add objects to the group
        for object_config in &config.objects {
            let objects = self.create_object(object_config)?;
            
            for mut object in objects {
                // Apply material if object doesn't have one but group does
                if object_config.material.is_none() && config.material.is_some() {
                    if let Some(material_name) = &config.material {
                        if let Some(material) = materials.get(material_name) {
                            object.set_material(material.clone());
                        }
                    }
                } else if let Some(material_name) = &object_config.material {
                    if let Some(material) = materials.get(material_name) {
                        object.set_material(material.clone());
                    }
                }

                // Apply object transforms
                let mut transform = Matrix::identity(4, 4);
                for transform_config in &object_config.transform {
                    transform = self.apply_transform_config(transform, transform_config)?;
                }
                object.set_transform(&transform);

                group.add_object(object);
            }
        }
        
        // Add nested groups to the group
        for nested_group_config in &config.groups {
            let nested_group = self.create_group(nested_group_config, materials)?;
            group.add_object(nested_group);
        }
        
        // Apply group transforms - flatten hierarchy by combining with child transforms
        let mut group_transform = Matrix::identity(4, 4);
        for transform_config in &config.transform {
            group_transform = self.apply_transform_config(group_transform, transform_config)?;
        }
        
        // If group has transformations, apply them to all child objects
        if group_transform != Matrix::identity(4, 4) {
            for object in &mut group.objects {
                let current_transform = object.get_transform().clone();
                let combined_transform = group_transform.clone() * current_transform;
                object.set_transform(&combined_transform);
            }
            // Don't set transform on group itself since we've flattened it to children
        } else {
            group.set_transform(&group_transform);
        }
        
        Ok(Box::new(group))
    }

    fn create_bvh_object(&self, config: &BvhConfig, materials: &HashMap<String, Material>) -> Result<Box<dyn Object>, String> {
        eprintln!("Creating BVH object...");
        let mut objects = Vec::new();
        
        // Collect all objects
        eprintln!("Processing {} object configs in BVH...", config.objects.len());
        for (i, object_config) in config.objects.iter().enumerate() {
            eprintln!("Processing object {} of type '{}'...", i + 1, object_config.object_type);
            let obj_list = self.create_object(object_config)?;
            eprintln!("Created {} objects from config", obj_list.len());
            
            for mut object in obj_list {
                // Apply material if object doesn't have one but bvh does
                if object_config.material.is_none() && config.material.is_some() {
                    if let Some(material_name) = &config.material {
                        if let Some(material) = materials.get(material_name) {
                            object.set_material(material.clone());
                        }
                    }
                } else if let Some(material_name) = &object_config.material {
                    if let Some(material) = materials.get(material_name) {
                        object.set_material(material.clone());
                    }
                }

                // Apply object transforms
                let mut transform = Matrix::identity(4, 4);
                for transform_config in &object_config.transform {
                    transform = self.apply_transform_config(transform, transform_config)?;
                }
                object.set_transform(&transform);

                objects.push(object);
            }
        }
        
        // Add groups to the collection
        eprintln!("Processing {} group configs in BVH...", config.groups.len());
        for group_config in &config.groups {
            let group = self.create_group(group_config, materials)?;
            objects.push(group);
        }
        
        eprintln!("Total objects collected for BVH: {}", objects.len());
        
        // Create BVH from collected objects
        let bvh_root = if objects.is_empty() {
            eprintln!("No objects in BVH, creating empty group");
            // Return empty group if no objects
            Box::new(Group::new()) as Box<dyn Object>
        } else {
            eprintln!("Creating BVH with {} objects, min_group_size: {}", objects.len(), config.min_group_size);
            bvh::create_bvh(objects, config.min_group_size)
        };
        
        // Apply BVH transforms - we need to wrap in a group to apply transforms
        if !config.transform.is_empty() {
            let mut wrapper_group = Group::new();
            
            // Apply material to wrapper if specified
            if let Some(material_name) = &config.material {
                if let Some(material) = materials.get(material_name) {
                    wrapper_group.set_material(material.clone());
                }
            }
            
            wrapper_group.add_object(bvh_root);
            
            let mut transform = Matrix::identity(4, 4);
            for transform_config in &config.transform {
                transform = self.apply_transform_config(transform, transform_config)?;
            }
            wrapper_group.set_transform(&transform);
            
            Ok(Box::new(wrapper_group))
        } else {
            // Apply material directly to BVH root if it's a group and no transforms needed
            if let Some(material_name) = &config.material {
                if let Some(material) = materials.get(material_name) {
                    // BVH root might be a group, try to set material
                    let mut mutable_root = bvh_root;
                    mutable_root.set_material(material.clone());
                    Ok(mutable_root)
                } else {
                    Ok(bvh_root)
                }
            } else {
                Ok(bvh_root)
            }
        }
    }
    
    fn apply_transform_config(&self, current_transform: Matrix, transform_config: &TransformConfig) -> Result<Matrix, String> {
        match transform_config {
            TransformConfig::Translation(x, y, z) => {
                Ok(current_transform * Matrix::translation(*x, *y, *z))
            }
            TransformConfig::Scaling(x, y, z) => {
                Ok(current_transform * Matrix::scaling(*x, *y, *z))
            }
            TransformConfig::Rotation(axis, angle) => {
                let rotation = match axis.as_str() {
                    "x" => Matrix::rotation_x(*angle),
                    "y" => Matrix::rotation_y(*angle),
                    "z" => Matrix::rotation_z(*angle),
                    _ => return Err(format!("Invalid rotation axis: {}", axis)),
                };
                Ok(current_transform * rotation)
            }
        }
    }

    fn create_pattern(&self, pattern_config: &PatternConfig) -> Result<Box<dyn Pattern>, String> {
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
            _ => Err(format!("Unknown pattern type: {}", pattern_config.pattern_type))
        }
    }

    fn parse_groups_block(&self, tokens: &[Token], start_index: usize) -> Result<(Vec<GroupConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "groups" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after groups".to_string());
        }
        i += 1; // Skip opening brace

        let mut groups = Vec::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1; // Skip closing brace
                    break;
                }
                Token::Identifier(name) => {
                    if name == "group" {
                        let (group, next_i) = self.parse_group(&tokens, i)?;
                        groups.push(group);
                        i = next_i;
                    } else {
                        return Err(format!("Expected 'group' but found '{}'", name));
                    }
                }
                _ => i += 1, // Skip unexpected tokens
            }
        }
        
        Ok((groups, i))
    }

    fn parse_bvhs_block(&self, tokens: &[Token], start_index: usize) -> Result<(Vec<BvhConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "bvhs" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after bvhs".to_string());
        }
        i += 1; // Skip opening brace

        let mut bvhs = Vec::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1; // Skip closing brace
                    break;
                }
                Token::Identifier(name) => {
                    if name == "bvh" {
                        let (bvh, next_i) = self.parse_bvh(&tokens, i)?;
                        bvhs.push(bvh);
                        i = next_i;
                    } else {
                        return Err(format!("Expected 'bvh' but found '{}'", name));
                    }
                }
                _ => i += 1, // Skip unexpected tokens
            }
        }
        
        Ok((bvhs, i))
    }

    fn parse_group(&self, tokens: &[Token], start_index: usize) -> Result<(GroupConfig, usize), String> {
        let mut i = start_index + 1; // Skip "group" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after group".to_string());
        }
        i += 1; // Skip opening brace

        let mut group = GroupConfig {
            name: None,
            material: None,
            transform: Vec::new(),
            objects: Vec::new(),
            groups: Vec::new(),
        };
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1; // Skip closing brace
                    break;
                }
                Token::Identifier(name) => {
                    match name.as_str() {
                        "name" => {
                            if i + 2 < tokens.len() && matches!(tokens[i + 1], Token::Equals) {
                                if let Token::String(name_val) = &tokens[i + 2] {
                                    group.name = Some(name_val.clone());
                                    i += 3;
                                } else {
                                    return Err("Expected string after 'name ='".to_string());
                                }
                            } else {
                                return Err("Expected '=' after 'name'".to_string());
                            }
                        }
                        "material" => {
                            if i + 2 < tokens.len() && matches!(tokens[i + 1], Token::Equals) {
                                if let Token::String(material_name) = &tokens[i + 2] {
                                    group.material = Some(material_name.clone());
                                    i += 3;
                                } else {
                                    return Err("Expected string after 'material ='".to_string());
                                }
                            } else {
                                return Err("Expected '=' after 'material'".to_string());
                            }
                        }
                        "translate" | "rotate_x" | "rotate_y" | "rotate_z" | "scale" => {
                            let (transform, next_i) = self.parse_single_transform(&tokens, i)?;
                            group.transform.push(transform);
                            i = next_i;
                        }
                        "objects" => {
                            let (objects, next_i) = self.parse_objects_block(&tokens, i)?;
                            group.objects = objects;
                            i = next_i;
                        }
                        "groups" => {
                            let (groups, next_i) = self.parse_groups_block(&tokens, i)?;
                            group.groups = groups;
                            i = next_i;
                        }
                        _ => {
                            return Err(format!("Unknown group property: {}", name));
                        }
                    }
                }
                _ => i += 1, // Skip unexpected tokens
            }
        }
        
        Ok((group, i))
    }

    fn parse_bvh(&self, tokens: &[Token], start_index: usize) -> Result<(BvhConfig, usize), String> {
        let mut i = start_index + 1; // Skip "bvh" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after bvh".to_string());
        }
        i += 1; // Skip opening brace

        let mut bvh = BvhConfig {
            name: None,
            material: None,
            min_group_size: 4, // Default value
            transform: Vec::new(),
            objects: Vec::new(),
            groups: Vec::new(),
        };
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1; // Skip closing brace
                    break;
                }
                Token::Identifier(name) => {
                    match name.as_str() {
                        "name" => {
                            if i + 2 < tokens.len() && matches!(tokens[i + 1], Token::Equals) {
                                if let Token::String(name_val) = &tokens[i + 2] {
                                    bvh.name = Some(name_val.clone());
                                    i += 3;
                                } else {
                                    return Err("Expected string after 'name ='".to_string());
                                }
                            } else {
                                return Err("Expected '=' after 'name'".to_string());
                            }
                        }
                        "material" => {
                            if i + 2 < tokens.len() && matches!(tokens[i + 1], Token::Equals) {
                                if let Token::String(material_name) = &tokens[i + 2] {
                                    bvh.material = Some(material_name.clone());
                                    i += 3;
                                } else {
                                    return Err("Expected string after 'material ='".to_string());
                                }
                            } else {
                                return Err("Expected '=' after 'material'".to_string());
                            }
                        }
                        "min_group_size" => {
                            if i + 2 < tokens.len() && matches!(tokens[i + 1], Token::Equals) {
                                if let Token::Number(size) = &tokens[i + 2] {
                                    bvh.min_group_size = *size as usize;
                                    i += 3;
                                } else {
                                    return Err("Expected number after 'min_group_size ='".to_string());
                                }
                            } else {
                                return Err("Expected '=' after 'min_group_size'".to_string());
                            }
                        }
                        "translate" | "rotate_x" | "rotate_y" | "rotate_z" | "scale" => {
                            let (transform, next_i) = self.parse_single_transform(&tokens, i)?;
                            bvh.transform.push(transform);
                            i = next_i;
                        }
                        "objects" => {
                            let (objects, next_i) = self.parse_objects_block(&tokens, i)?;
                            bvh.objects = objects;
                            i = next_i;
                        }
                        "groups" => {
                            let (groups, next_i) = self.parse_groups_block(&tokens, i)?;
                            bvh.groups = groups;
                            i = next_i;
                        }
                        _ => {
                            return Err(format!("Unknown bvh property: {}", name));
                        }
                    }
                }
                _ => i += 1, // Skip unexpected tokens
            }
        }
        
        Ok((bvh, i))
    }

    fn parse_single_transform(&self, tokens: &[Token], start_index: usize) -> Result<(TransformConfig, usize), String> {
        let mut i = start_index;
        
        if i >= tokens.len() {
            return Err("Expected transform type".to_string());
        }
        
        let transform_type = match &tokens[i] {
            Token::Identifier(name) => name.clone(),
            _ => return Err("Expected transform type identifier".to_string()),
        };
        
        i += 1; // Skip transform type
        
        // Expect equals
        if i >= tokens.len() || !matches!(tokens[i], Token::Equals) {
            return Err("Expected '=' after transform type".to_string());
        }
        i += 1; // Skip equals
        
        // Parse the value
        if i >= tokens.len() {
            return Err("Expected transform value".to_string());
        }
        
        let transform = match transform_type.as_str() {
            "translate" => {
                if let Token::String(val) = &tokens[i] {
                    let coords = self.parse_tuple(val)?;
                    TransformConfig::Translation(coords.x(), coords.y(), coords.z())
                } else {
                    return Err("Expected string value for translate".to_string());
                }
            }
            "scale" => {
                if let Token::String(val) = &tokens[i] {
                    let coords = self.parse_tuple(val)?;
                    TransformConfig::Scaling(coords.x(), coords.y(), coords.z())
                } else {
                    return Err("Expected string value for scale".to_string());
                }
            }
            "rotate_x" => {
                if let Token::Number(val) = tokens[i] {
                    TransformConfig::Rotation("x".to_string(), val)
                } else {
                    return Err("Expected number value for rotate_x".to_string());
                }
            }
            "rotate_y" => {
                if let Token::Number(val) = tokens[i] {
                    TransformConfig::Rotation("y".to_string(), val)
                } else {
                    return Err("Expected number value for rotate_y".to_string());
                }
            }
            "rotate_z" => {
                if let Token::Number(val) = tokens[i] {
                    TransformConfig::Rotation("z".to_string(), val)
                } else {
                    return Err("Expected number value for rotate_z".to_string());
                }
            }
            _ => return Err(format!("Unknown transform type: {}", transform_type)),
        };
        
        i += 1; // Skip the value
        
        Ok((transform, i))
    }

    pub fn build_camera(&self, config: &MapConfig) -> Result<Camera, String> {
        if let Some(camera_config) = &config.camera {
            let mut camera = Camera::new(
                camera_config.width,
                camera_config.height,
                camera_config.field_of_view,
                3, // max_reflections
            );
            
            let view_transform = Matrix::view_transform(
                &camera_config.from,
                &camera_config.to,
                &camera_config.up,
            );
            
            camera.transform = view_transform;
            
            Ok(camera)
        } else {
            Err("No camera configuration found".to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_scene() {
        let content = r#"
camera {
  width = 800
  height = 600
  field_of_view = 1.047
  from = "(0, 1.5, -5)"
  to = "(0, 1, 0)"
  up = "(0, 1, 0)"
}

lights {
  light {
    position = "(-10, 10, -10)"
    intensity = "(1, 1, 1)"
  }
}

materials {
  red_material {
    color = "(1, 0, 0)"
    ambient = 0.1
    diffuse = 0.7
    specular = 0.3
    shininess = 200
  }
}

objects {
  sphere {
    name = "my_sphere"
    material = "red_material"
    translate = "(0, 1, 0)"
    scale = "(1, 1, 1)"
  }
}
"#;

        let parser = MapParser::new();
        let config = parser.parse_content(content).unwrap();
        
        assert!(config.camera.is_some());
        assert_eq!(config.lights.len(), 1);
        assert_eq!(config.materials.len(), 1);
        assert_eq!(config.objects.len(), 1);
        assert_eq!(config.groups.len(), 0);
        assert_eq!(config.bvhs.len(), 0);
    }

    #[test]
    fn test_parse_groups_and_bvhs() {
        let content = r#"
materials {
  red_material {
    color = "(1, 0, 0)"
    ambient = 0.1
    diffuse = 0.7
  }
  
  blue_material {
    color = "(0, 0, 1)"
    ambient = 0.1
    diffuse = 0.7
  }
}

groups {
  group {
    name = "test_group"
    material = "red_material"
    translate = "(1, 0, 0)"
    
    objects {
      sphere {
        scale = "(0.5, 0.5, 0.5)"
      }
    }
  }
}

bvhs {
  bvh {
    name = "test_bvh"
    material = "blue_material"
    min_group_size = 2
    
    objects {
      sphere {
        translate = "(0, 1, 0)"
      }
      cube {
        translate = "(1, 1, 0)"
      }
    }
  }
}
"#;

        let parser = MapParser::new();
        let config = parser.parse_content(content).unwrap();
        
        assert_eq!(config.groups.len(), 1);
        assert_eq!(config.bvhs.len(), 1);
        
        let group = &config.groups[0];
        assert_eq!(group.name, Some("test_group".to_string()));
        assert_eq!(group.material, Some("red_material".to_string()));
        assert_eq!(group.objects.len(), 1);
        
        let bvh = &config.bvhs[0];
        assert_eq!(bvh.name, Some("test_bvh".to_string()));
        assert_eq!(bvh.material, Some("blue_material".to_string()));
        assert_eq!(bvh.min_group_size, 2);
        assert_eq!(bvh.objects.len(), 2);
    }
}
