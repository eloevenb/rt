pub mod acceleration;
pub mod camera;
pub mod canvas;
pub mod color;
pub mod config;
pub mod constants;
pub mod groups;
pub mod light;
pub mod material;
pub mod matrix;
pub mod objects;
pub mod parser;
pub mod patterns;
pub mod ray;
pub mod textures;
pub mod tuple;
pub mod world;

fn approx_eq(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-4
}
