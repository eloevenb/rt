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
use crate::tuple::Tuple;
use crate::world::World;
use crate::acceleration::bvh::create_bvh;

use super::types::*;
use super::tokenizer::Tokenizer;
use super::pattern_parser::PatternParser;
use super::obj_parser::ObjParser;
use super::material_parser::MaterialParser;
use super::object_parser::ObjectParser;

pub struct MapParser {
    tokenizer: Tokenizer,
    pattern_parser: PatternParser,
    material_parser: MaterialParser,
    object_parser: ObjectParser,
}

impl MapParser {
    pub fn new() -> MapParser {
        MapParser {
            tokenizer: Tokenizer::new(),
            pattern_parser: PatternParser::new(),
            material_parser: MaterialParser::new(),
            object_parser: ObjectParser::new(),
        }
    }

    pub fn parse_file(&self, file_path: &str) -> Result<MapConfig, String> {
        let content = fs::read_to_string(file_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        
        self.parse_content(&content)
    }

    pub fn parse_content(&self, content: &str) -> Result<MapConfig, String> {
        let mut config = MapConfig {
            camera: None,
            lights: Vec::new(),
            objects: Vec::new(),
            materials: HashMap::new(),
        };

        let tokens = self.tokenizer.tokenize(content)?;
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
                            let (materials, next_i) = self.material_parser.parse_materials_block(&tokens, i)?;
                            config.materials = materials;
                            i = next_i;
                        }
                        "objects" => {
                            let (objects, next_i) = self.parse_world_objects_block(&tokens, i)?;
                            config.objects = objects;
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

    // Parse camera block using scene parser but adapting to the expected interface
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

    fn parse_world_objects_block(&self, tokens: &[Token], start_index: usize) -> Result<(Vec<WorldObjectConfig>, usize), String> {
        let mut i = start_index + 1; // Skip "objects" identifier
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after objects".to_string());
        }
        i += 1;
        
        let mut world_objects = Vec::new();
        
        while i < tokens.len() {
            match &tokens[i] {
                Token::RightBrace => {
                    i += 1;
                    break;
                }
                Token::Identifier(item_type) => {
                    match item_type.as_str() {
                        "group" => {
                            let (group, next_i) = self.parse_group_definition(tokens, i)?;
                            world_objects.push(WorldObjectConfig::Group(group));
                            i = next_i;
                        }
                        "object" => {
                            let (object, next_i) = self.parse_named_object_definition(tokens, i)?;
                            world_objects.push(WorldObjectConfig::Object(object));
                            i = next_i;
                        }
                        // Also support direct object types for backward compatibility
                        "sphere" | "plane" | "cube" | "cylinder" | "cone" | "obj" => {
                            let (object, next_i) = self.parse_direct_object_definition(tokens, i)?;
                            world_objects.push(WorldObjectConfig::Object(object));
                            i = next_i;
                        }
                        _ => {
                            return Err(format!("Unknown object type: {}", item_type));
                        }
                    }
                }
                _ => {
                    i += 1; // Skip unexpected tokens
                }
            }
        }
        
        Ok((world_objects, i))
    }

    fn parse_group_definition(&self, tokens: &[Token], start_index: usize) -> Result<(GroupConfig, usize), String> {
        let mut i = start_index + 1; // Skip "group" identifier
        
        // Expect group name
        let group_name = if i < tokens.len() {
            if let Token::Identifier(name) = &tokens[i] {
                i += 1;
                name.clone()
            } else {
                return Err("Expected group name after 'group'".to_string());
            }
        } else {
            return Err("Expected group name after 'group'".to_string());
        };
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after group name".to_string());
        }
        i += 1;
        
        let mut group = GroupConfig {
            name: group_name,
            material: None,
            transform: Vec::new(),
            objects: Vec::new(),
            bvh: None,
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
                                group.material = Some(val.clone());
                            } else {
                                return Err("Expected string value for material".to_string());
                            }
                            i += 1;
                        }
                        "bvh" => {
                            if let Token::String(val) = &tokens[i] {
                                let enabled = val.parse::<bool>().unwrap_or(false);
                                group.bvh = Some(BvhSettings { enabled, min_group_size: None });
                            } else {
                                return Err("Expected boolean value for bvh".to_string());
                            }
                            i += 1;
                        }
                        "min_group_size" => {
                            if let Token::Number(val) = &tokens[i] {
                                if let Some(ref mut bvh) = group.bvh {
                                    bvh.min_group_size = Some(*val as usize);
                                } else {
                                    group.bvh = Some(BvhSettings { enabled: true, min_group_size: Some(*val as usize) });
                                }
                            } else {
                                return Err("Expected number value for min_group_size".to_string());
                            }
                            i += 1;
                        }
                        _ => {
                            return Err(format!("Unknown group property: {}", key));
                        }
                    }
                }
                _ => {
                    return Err("Unexpected token in group definition".to_string());
                }
            }
        }
        
        Ok((group, i))
    }

    fn parse_named_object_definition(&self, tokens: &[Token], start_index: usize) -> Result<(ObjectConfig, usize), String> {
        // "object objectname { type = "sphere" ... }"
        let mut i = start_index + 1; // Skip "object" identifier
        
        // Expect object name
        let object_name = if i < tokens.len() {
            if let Token::Identifier(name) = &tokens[i] {
                i += 1;
                Some(name.clone())
            } else {
                return Err("Expected object name after 'object'".to_string());
            }
        } else {
            return Err("Expected object name after 'object'".to_string());
        };
        
        // Expect opening brace
        if i >= tokens.len() || !matches!(tokens[i], Token::LeftBrace) {
            return Err("Expected '{' after object name".to_string());
        }
        i += 1;
        
        let mut object = ObjectConfig {
            object_type: String::new(),
            name: object_name,
            material: None,
            transform: Vec::new(),
            properties: HashMap::new(),
            obj_file: None,
            obj_bvh_settings: None,
        };
        
        // Parse object properties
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
                        "type" => {
                            if let Token::String(val) = &tokens[i] {
                                object.object_type = val.clone();
                            } else {
                                return Err("Expected string value for type".to_string());
                            }
                            i += 1;
                        }
                        "file" => {
                            if let Token::String(val) = &tokens[i] {
                                object.obj_file = Some(val.clone());
                                object.object_type = "obj".to_string(); // Set type to obj
                            } else {
                                return Err("Expected string value for file".to_string());
                            }
                            i += 1;
                        }
                        _ => {
                            // Handle other properties through object parser
                            if let Token::String(val) = &tokens[i] {
                                object.properties.insert(key.clone(), val.clone());
                            } else if let Token::Number(val) = &tokens[i] {
                                object.properties.insert(key.clone(), val.to_string());
                            } else {
                                return Err(format!("Expected value for property '{}'", key));
                            }
                            i += 1;
                        }
                    }
                }
                _ => {
                    return Err("Unexpected token in object definition".to_string());
                }
            }
        }
        
        Ok((object, i))
    }

    fn parse_direct_object_definition(&self, tokens: &[Token], start_index: usize) -> Result<(ObjectConfig, usize), String> {
        // "sphere { ... }" - use existing object parser but adapt the result
        let (object_config, next_i) = self.object_parser.parse_object_definition(tokens, start_index)?;
        Ok((ObjectConfig {
            object_type: object_config.object_type,
            name: object_config.name,
            material: object_config.material,
            transform: object_config.transform,
            properties: object_config.properties,
            obj_file: object_config.obj_file,  // Preserve the obj_file value
            obj_bvh_settings: object_config.obj_bvh_settings,  // Preserve the obj_bvh_settings value
        }, next_i))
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
            return Err("Color must have 3 components".to_string());
        }

        Ok(Color::new(coords[0], coords[1], coords[2]))
    }

    pub fn build_world(&self, config: &MapConfig) -> Result<World, String> {
        let mut world = World::new();

        // Build materials first
        let mut materials = HashMap::new();
        for (name, material_config) in &config.materials {
            materials.insert(name.clone(), self.build_material(material_config)?);
        }

        // Build objects
        for world_object_config in &config.objects {
            match world_object_config {
                WorldObjectConfig::Object(object_config) => {
                    // Handle OBJ file loading if specified
                    if let Some(obj_file) = &object_config.obj_file {
                        let obj_root = self.build_obj_file_objects(obj_file, object_config)?;
                        world.objects.push(obj_root);
                    } else {
                        // Check if file property is in properties HashMap as fallback
                        if object_config.object_type == "obj" {
                            if let Some(file_path) = object_config.properties.get("file") {
                                let obj_root = self.build_obj_file_objects(file_path, object_config)?;
                                world.objects.push(obj_root);
                            } else {
                                world.objects.push(self.build_object(object_config, &materials)?);
                            }
                        } else {
                            world.objects.push(self.build_object(object_config, &materials)?);
                        }
                    }
                }
                WorldObjectConfig::Group(group_config) => {
                    // TODO: Implement regular group building with BVH support
                    // For now, just build the objects in the group
                    for group_object in &group_config.objects {
                        if let WorldObjectConfig::Object(object_config) = group_object {
                            // Handle OBJ files within groups too
                            if let Some(obj_file) = &object_config.obj_file {
                                let obj_root = self.build_obj_file_objects(obj_file, object_config)?;
                                world.objects.push(obj_root);
                            } else {
                                world.objects.push(self.build_object(object_config, &materials)?);
                            }
                        }
                    }
                }
            }
        }

        // Build lights
        for light_config in &config.lights {
            world.lights.push(PointLight::new(light_config.position.clone(), light_config.intensity.clone()));
        }

        Ok(world)
    }

    pub fn build_camera(&self, config: &MapConfig) -> Result<Camera, String> {
        if let Some(camera_config) = &config.camera {
            let mut camera = Camera::new(
                camera_config.width,
                camera_config.height,
                camera_config.field_of_view,
                5  // default max reflections
            );
            
            let transform = Matrix::view_transform(&camera_config.from, &camera_config.to, &camera_config.up);
            camera.transform = transform;
            
            Ok(camera)
        } else {
            // Default camera
            Ok(Camera::new(800, 600, std::f64::consts::PI / 3.0, 5))
        }
    }

    fn build_material(&self, config: &MaterialConfig) -> Result<Material, String> {
        let mut material = Material::new();
        
        if let Some(ambient) = config.ambient {
            material.ambient = ambient;
        }
        if let Some(diffuse) = config.diffuse {
            material.diffuse = diffuse;
        }
        if let Some(specular) = config.specular {
            material.specular = specular;
        }
        if let Some(shininess) = config.shininess {
            material.shininess = shininess;
        }
        if let Some(reflective) = config.reflective {
            material.reflective = reflective;
        }
        if let Some(transparency) = config.transparency {
            material.transparency = transparency;
        }
        if let Some(refractive_index) = config.refractive_index {
            material.refractive_index = refractive_index;
        }
        
        if let Some(pattern_config) = &config.pattern {
            material.pattern = Some(self.pattern_parser.create_pattern(pattern_config)?);
        }
        
        Ok(material)
    }

    fn build_obj_file_objects(&self, obj_file: &str, config: &ObjectConfig) -> Result<Box<dyn Object>, String> {
        // Parse the OBJ file
        let obj_parser = ObjParser::parse(obj_file);
        
        // Get the objects from the parser
        let mut objects = obj_parser.objects;
        
        // Apply any transforms from the config to all objects
        if !config.transform.is_empty() {
            let mut transform = Matrix::identity(4, 4);
            for transform_config in &config.transform {
                transform = self.apply_transform_config(transform, transform_config)?;
            }
            
            // Apply the transform to all objects
            for object in &mut objects {
                let current_transform = object.get_transform();
                object.set_transform(&(transform * *current_transform));
            }
        }
        
        // Check if BVH is requested
        if let Some(bvh_settings) = &config.obj_bvh_settings {
            if bvh_settings.enabled {
                let min_group_size = bvh_settings.min_group_size.unwrap_or(10);
                eprintln!("Creating BVH for OBJ file {} with {} objects, min_group_size: {}", 
                         obj_file, objects.len(), min_group_size);
                return Ok(create_bvh(objects, min_group_size));
            }
        }
        
        // If no BVH requested, create a simple group containing all objects
        use crate::objects::group::Group;
        let mut group = Group::new();
        for obj in objects {
            group.add_object(obj);
        }
        Ok(Box::new(group))
    }

    fn build_object(&self, config: &ObjectConfig, materials: &HashMap<String, Material>) -> Result<Box<dyn Object>, String> {
        let mut transform = Matrix::identity(4, 4);
        
        // Apply transforms
        for transform_config in &config.transform {
            transform = self.apply_transform_config(transform, transform_config)?;
        }
        
        // Get material
        let material = if let Some(material_name) = &config.material {
            materials.get(material_name)
                .ok_or_else(|| format!("Unknown material: {}", material_name))?
                .clone()
        } else {
            Material::new()
        };
        
        match config.object_type.as_str() {
            "sphere" => {
                let mut sphere = Sphere::new();
                sphere.set_transform(&transform);
                sphere.material = material;
                Ok(Box::new(sphere))
            }
            "plane" => {
                let mut plane = Plane::new();
                plane.set_transform(&transform);
                plane.material = material;
                Ok(Box::new(plane))
            }
            "cube" => {
                let mut cube = Cube::new();
                cube.set_transform(&transform);
                cube.material = material;
                Ok(Box::new(cube))
            }
            "cylinder" => {
                let mut cylinder = Cylinder::new();
                
                // Handle cylinder-specific properties
                if let Some(min_str) = config.properties.get("minimum") {
                    if let Ok(min_val) = min_str.parse::<f64>() {
                        cylinder.minimum = Some(min_val);
                    }
                }
                if let Some(max_str) = config.properties.get("maximum") {
                    if let Ok(max_val) = max_str.parse::<f64>() {
                        cylinder.maximum = Some(max_val);
                    }
                }
                if let Some(closed_str) = config.properties.get("closed") {
                    if let Ok(closed_val) = closed_str.parse::<bool>() {
                        cylinder.closed = closed_val;
                    }
                }
                
                cylinder.set_transform(&transform);
                cylinder.material = material;
                Ok(Box::new(cylinder))
            }
            "cone" => {
                let mut cone = Cone::new();
                
                // Handle cone-specific properties
                if let Some(min_str) = config.properties.get("minimum") {
                    if let Ok(min_val) = min_str.parse::<f64>() {
                        cone.minimum = Some(min_val);
                    }
                }
                if let Some(max_str) = config.properties.get("maximum") {
                    if let Ok(max_val) = max_str.parse::<f64>() {
                        cone.maximum = Some(max_val);
                    }
                }
                if let Some(closed_str) = config.properties.get("closed") {
                    if let Ok(closed_val) = closed_str.parse::<bool>() {
                        cone.closed = closed_val;
                    }
                }
                
                cone.set_transform(&transform);
                cone.material = material;
                Ok(Box::new(cone))
            }
            "obj" => {
                // Handle OBJ file loading
                if let Some(obj_file) = &config.obj_file {
                    // For now, return an error indicating OBJ support is not implemented
                    // TODO: Implement OBJ file loading with BVH support
                    return Err(format!("OBJ file loading not yet implemented for file: {}", obj_file));
                } else {
                    return Err("OBJ object type requires a file property".to_string());
                }
            }
            _ => Err(format!("Unknown object type: {}", config.object_type))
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
}
