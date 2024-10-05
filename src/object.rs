use crate::ray::Ray;
use crate::intersection::Intersection;
use crate::matrix::Matrix;
use crate::point::Point;
use crate::vector::Vector;
use crate::material::Material;
pub trait Object: Clone {
	fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_, Self>>
	where
		Self: Sized;
	fn get_transform(&self) -> &Matrix;
	fn set_transform(&mut self, transform: &Matrix);
	fn get_normal(&self, point: &Point) -> Vector;
	fn get_material(&self) -> &Material;
	fn set_material(&mut self, material: &Material);
}
