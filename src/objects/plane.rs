use crate::constants::EPSILON;
use crate::tuple::Tuple;
use crate::ray::Ray;
use super::{Object, Intersection};
use crate::matrix::Matrix;
use crate::material::Material;

#[derive(Debug)]
pub struct Plane {
	pub transform: Matrix,
	pub material: Material,
	pub casts_shadow: bool,
}

impl Plane {
	pub fn new() -> Self {
		Self { transform: Matrix::identity(4, 4), material: Material::new(), casts_shadow: true }
	}
}

impl Object for Plane {
	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}

	fn local_normal_at(&self, _local_point: &Tuple) -> Tuple {
		Tuple::new_vector(0.0, 1.0, 0.0)
	}

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn set_material(&mut self, material: Material) {
		self.material = material;
	}

	fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
		if local_ray.direction.y().abs() < EPSILON {
			Vec::new()
		} else {
			let mut intersections = Vec::new();
			intersections.push(Intersection::new(-(local_ray.origin.y() / local_ray.direction.y()), self));
			intersections
		}
	}

	fn casts_shadow(&self) -> bool {
		self.casts_shadow
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_normal_of_plane_is_constant_everywhere() {
		let p = Plane::new();
		let n1 = p.local_normal_at(&Tuple::new_point(0.0, 0.0, 0.0));
		let n2 = p.local_normal_at(&Tuple::new_point(10.0, 0.0, -10.0));
		let n3 = p.local_normal_at(&Tuple::new_point(-5.0, 0.0, 150.0));
		assert!(n1.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
		assert!(n2.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
		assert!(n3.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
	}

	#[test]
	fn test_plane_local_intersect_parallel() {
		let p = Plane::new();
		let r = Ray::new(Tuple::new_point(0.0, 10.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let xs = p.local_intersect(&r);
		assert!(xs.is_empty());
	}

	#[test]
	fn test_plane_local_intersect_coplanar() {
		let p = Plane::new();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let xs = p.local_intersect(&r);
		assert!(xs.is_empty());
	}

	#[test]
	fn test_plane_local_intersect_above() {
		let p = Plane::new();
		let r = Ray::new(Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_vector(0.0, -1.0, 0.0));
		let xs = p.local_intersect(&r);
		assert_eq!(xs.len(), 1);
		assert_eq!(xs[0].t, 1.0);
		assert!(std::ptr::addr_eq(xs[0].object, &p));
	}

	#[test]
	fn test_plane_local_intersect_below() {
		let p = Plane::new();
		let r = Ray::new(Tuple::new_point(0.0, -1.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let xs = p.local_intersect(&r);
		assert_eq!(xs.len(), 1);
		assert_eq!(xs[0].t, 1.0);
		assert!(std::ptr::addr_eq(xs[0].object, &p));
	}
}
