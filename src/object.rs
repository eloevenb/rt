use crate::ray::Ray;
use crate::intersection::Intersection;
use crate::matrix::Matrix;


pub trait Object: Clone {
	fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_, Self>>
	where
		Self: Sized;
	fn get_transform(&self) -> &Matrix;
	fn set_transform(&mut self, transform: &Matrix);
}
