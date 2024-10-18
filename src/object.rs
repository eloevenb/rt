use crate::matrix::Matrix;
use crate::material::Material;
use crate::ray::Ray;
use crate::tuple::Tuple;
use std::fmt::Debug;

#[derive(Debug)]
pub struct Intersection<'a> {
	pub t: f64,
	pub object: &'a dyn Object,
}

impl<'a> Intersection<'a> {
	pub fn new(t: f64, object: &'a dyn Object) -> Self {
		Self { t, object }
	}
}

impl<'a> PartialEq for Intersection<'a> {
	fn eq(&self, other: &Self) -> bool {
		self.t == other.t && std::ptr::addr_eq(self.object, other.object)
	}
}

pub fn hit<'a>(intersections: &'a [Intersection]) -> Option<&'a Intersection<'a>> {
	intersections.iter().filter(|i| i.t >= 0.0).min_by(|a, b| a.t.partial_cmp(&b.t).unwrap())
}


pub trait Object : Debug{
	fn get_transform(&self) -> &Matrix;
	fn set_transform(&mut self, transform: &Matrix);
	fn get_normal(&self, point: &Tuple) -> Tuple;
	fn get_material(&self) -> &Material;
	fn set_material(&mut self, material: &Material);
	fn intersect(&self, ray: &Ray) -> Vec<Intersection>;
}


#[cfg(test)]
mod tests {
	use super::*;
	use crate::sphere::Sphere;

	#[test]
	fn test_hit() {
		let sphere = Sphere::new();
		let intersections = vec![
			Intersection::new(4.0, &sphere),
			Intersection::new(6.0, &sphere),
		];
		assert_eq!(hit(&intersections), Some(&Intersection::new(4.0, &sphere)));
	}

	#[test]
	fn test_hit_with_negative_t() {
		let sphere = Sphere::new();
		let intersections = vec![
			Intersection::new(-1.0, &sphere),
			Intersection::new(1.0, &sphere),
		];
		assert_eq!(hit(&intersections), Some(&Intersection::new(1.0, &sphere)));
	}
	
	#[test]
	fn test_hit_with_all_negative_t() {
		let sphere = Sphere::new();
		let intersections = vec![
			Intersection::new(-2.0, &sphere),
			Intersection::new(-1.0, &sphere),
		];
		assert_eq!(hit(&intersections), None);
	}
}