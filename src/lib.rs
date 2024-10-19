pub mod tuple;
pub mod color;
pub mod canvas;
pub mod matrix;
pub mod constants;
pub mod ray;
pub mod objects;
pub mod light;
pub mod material;
pub mod world;
pub mod patterns;
pub mod camera;

fn approx_eq(a: f64, b: f64) -> bool {
	(a - b).abs() < 1e-4
}