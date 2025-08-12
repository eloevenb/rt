use std::collections::HashMap;
use crate::color::Color;
use crate::tuple::Tuple;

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
    pub name: String,
    pub objects: Vec<String>,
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
    pub pattern: Option<PatternConfig>,
}

#[derive(Debug, Clone)]
pub struct PatternConfig {
    pub pattern_type: String,
    pub colors: Vec<Color>,
    pub transform: Vec<TransformConfig>,
    pub patterns: Vec<PatternConfig>,
    pub frequency: Option<f64>,
    pub seed: Option<u32>,
}

#[derive(Debug, Clone)]
pub enum TransformConfig {
    Translation(f64, f64, f64),
    Rotation(String, f64), // axis (x, y, z), angle
    Scaling(f64, f64, f64),
}
