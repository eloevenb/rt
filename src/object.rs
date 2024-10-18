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

#[derive(Debug)]
pub struct Computations<'a> {
	pub t: f64,
	pub object: &'a dyn Object,
	pub point: Tuple,
	pub eye_vector: Tuple,
	pub normal_vector: Tuple,
	pub inside: bool
}

impl<'a> Computations<'a> {
	pub fn new(t: f64, object: &'a dyn Object, point: Tuple, eye_vector: Tuple, normal_vector: Tuple, inside: bool) -> Self {
		Self { t, object, point, eye_vector, normal_vector, inside }
	}
}

impl<'a> Intersection<'a> {
	pub fn new(t: f64, object: &'a dyn Object) -> Self {
		Self { t, object }
	}

	pub fn prepare_computations(&self, ray: &Ray) -> Computations {
		let point = ray.position(self.t);
		let normal = self.object.get_normal(&point);
		let eye = -ray.direction.clone();
		let inside = normal.dot(&eye) < 0.0;
		let normal = if inside { -normal } else { normal };
		Computations::new(self.t, self.object, point, eye, normal, inside)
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

	#[test]
	fn test_prepare_computations_outside_intersection() {
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let shape = Sphere::new();
		let i = Intersection::new(4.0, &shape);
		let comps = i.prepare_computations(&ray);
		assert_eq!(comps.t, 4.0);
		assert!(std::ptr::addr_eq(comps.object, &shape));
		assert_eq!(comps.point, Tuple::new_point(0.0, 0.0, -1.0));
		assert_eq!(comps.eye_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.normal_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.inside, false);
	}

	#[test]
	fn test_prepare_computations_inside_intersection() {
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let shape = Sphere::new();
		let i = Intersection::new(1.0, &shape);
		let comps = i.prepare_computations(&ray);
		assert_eq!(comps.inside, true);
		assert_eq!(comps.eye_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.point, Tuple::new_point(0.0, 0.0, 1.0));
		assert_eq!(comps.normal_vector, Tuple::new_vector(0.0, 0.0, -1.0));
	}
}