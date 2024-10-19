use crate::constants::EPSILON;
use crate::matrix::Matrix;
use crate::material::Material;
use crate::ray::Ray;
use crate::tuple::Tuple;
use std::fmt::Debug;
pub mod sphere;
pub mod plane;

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
	pub inside: bool,
	pub over_point: Tuple,
	pub under_point: Tuple,
	pub reflectv: Tuple
}

impl<'a> Computations<'a> {
	pub fn new(t: f64, object: &'a dyn Object, point: Tuple, eye_vector: Tuple, normal_vector: Tuple, inside: bool, over_point: Tuple, under_point: Tuple, reflectv: Tuple) -> Self {
		Self { t, object, point, eye_vector, normal_vector, inside, over_point, under_point, reflectv }
	}
}

impl<'a> Intersection<'a> {
	pub fn new(t: f64, object: &'a dyn Object) -> Self {
		Self { t, object }
	}

	pub fn prepare_computations(&self, ray: &Ray) -> Computations {
		let point = ray.position(self.t);
		let normal = self.object.normal_at(&point);
		let eye = -ray.direction.clone();
		let inside = normal.dot(&eye) < 0.0;
		let normal = if inside { -normal } else { normal };
		let over_point = point.clone() + normal.clone() * EPSILON;
		let under_point = point.clone() - normal.clone() * EPSILON;
		let reflectv = ray.direction.reflect(&normal);
		Computations::new(self.t, self.object, point, eye, normal, inside, over_point, under_point, reflectv)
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
	fn local_normal_at(&self, local_point: &Tuple) -> Tuple;
	fn get_material(&self) -> &Material;
	fn set_material(&mut self, material: &Material);
	fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection>;
	fn intersect(&self, ray: &Ray) -> Vec<Intersection> {
		let local_ray = ray.transform(self.get_transform().inverse());
		self.local_intersect(&local_ray)
	}
	fn normal_at(&self, world_point: &Tuple) -> Tuple {
		let inverse_transform = self.get_transform().inverse();
		let local_point = inverse_transform * world_point.clone();
		let local_normal = self.local_normal_at(&local_point);
		let mut world_normal = inverse_transform.transpose() * local_normal;
		world_normal.coordinates[3] = 0.0;
		world_normal.normalize()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::sphere::Sphere;
	use crate::objects::plane::Plane;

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

	#[test]
	fn test_prepare_computations_reflect_vector() {
		let shape = Plane::new();
		let r = Ray::new(Tuple::new_point(0.0, 1.0, -1.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let i = Intersection::new(2.0_f64.sqrt(), &shape);
		let comps = i.prepare_computations(&r);
		assert!(comps.reflectv.approx_eq(&Tuple::new_vector(0.0, 2.0_f64.sqrt() / 2.0, 2.0_f64.sqrt() / 2.0)));
	}
}