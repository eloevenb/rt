use super::{Object, Intersection, Bounds};
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
use crate::constants::EPSILON;
use crate::acceleration::bvh::BVH;
use std::collections::HashMap;
#[derive(Debug)]
pub struct Cylinder {
	pub material: Material,
	pub transform: Matrix,
	pub casts_shadow: bool,
	pub minimum: Option<f64>,
	pub maximum: Option<f64>,
	pub closed: bool,
	pub inherit_material: bool,
	pub bounds: Option<Bounds>,
	index: usize,
	parent: Option<usize>,
}

unsafe impl Send for Cylinder {}
unsafe impl Sync for Cylinder {}

impl Cylinder {
	pub fn new(index: usize) -> Cylinder {
		Cylinder { material: Material::new(), transform: Matrix::identity(4, 4), casts_shadow: true, inherit_material: false, minimum: None, maximum: None, closed: false, bounds: None, index, parent: None }
	}

	pub fn check_cap(&self, ray: &Ray, t: f64) -> bool {
		let x = ray.origin.x() + t * ray.direction.x();
		let z = ray.origin.z() + t * ray.direction.z();
		(x * x + z * z) <= 1.0
	}

	pub fn intersect_caps(&self, ray: &Ray, mut intersections: Vec<Intersection>) -> Vec<Intersection> {
		if !self.closed || ray.direction.y().abs() < EPSILON {
			return intersections;
		}

		if let Some(minimum) = self.minimum {
			let t = (minimum - ray.origin.y()) / ray.direction.y();
			if self.check_cap(ray, t) {
				intersections.push(Intersection::new(t, self.index));
			}
		}

		if self.maximum.is_some() {
			let t = (self.maximum.unwrap() - ray.origin.y()) / ray.direction.y();
			if self.check_cap(ray, t) {
				intersections.push(Intersection::new(t, self.index));
			}
		}
		intersections
	} 
}


impl Clone for Cylinder {
	fn clone(&self) -> Self {
		Cylinder { material: self.material.clone(), transform: self.transform.clone(), casts_shadow: self.casts_shadow, inherit_material: self.inherit_material, bounds: self.bounds.clone(), minimum: self.minimum, maximum: self.maximum, closed: self.closed, index: self.index, parent: self.parent }
	}
}

impl Object for Cylinder {
	fn clone_box(&self) -> Box<dyn Object> {
		Box::new(self.clone())
	}
	fn get_children(&self) -> Vec<usize> {
		vec![]
	}

	fn set_bvh(&mut self, _bvh: BVH) {
		unimplemented!()
	}

	fn get_local_bounds(&self) -> Bounds {
		Bounds::new(Tuple::new_point(-1.0, self.minimum.unwrap_or(-std::f64::INFINITY), -1.0), Tuple::new_point(1.0, self.maximum.unwrap_or(std::f64::INFINITY), 1.0))
	}

	fn is_group(&self) -> bool {
		false
	}

	fn get_precomputed_bounds(&self) -> Option<Bounds> {
		self.bounds.clone()
	}

	fn set_bounds(&mut self, bounds: Bounds) {
		self.bounds = Some(bounds);
	}

	fn get_inherit_material(&self) -> bool {
		self.inherit_material
	}

	fn set_inherit_material(&mut self, inherit_material: bool) {
		self.inherit_material = inherit_material;
	}

	fn get_bounds(&self, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Bounds {
		Bounds::new(Tuple::new_point(-1.0, self.minimum.unwrap_or(-std::f64::INFINITY), -1.0), Tuple::new_point(1.0, self.maximum.unwrap_or(std::f64::INFINITY), 1.0))
	}

	fn get_index(&self) -> usize {
		self.index
	}

	fn set_index(&mut self, index: usize) {
		self.index = index;
	}

	fn get_transform(&self) -> &Matrix {
		&self.transform
	}
	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}
	fn local_normal_at(&self, local_point: &Tuple, _intersection: &Intersection) -> Tuple {
		let dist = local_point.x() * local_point.x() + local_point.z() * local_point.z();
		if dist < 1.0 && self.maximum.is_some() && local_point.y() >= self.maximum.unwrap() - EPSILON {
			Tuple::new_vector(0.0, 1.0, 0.0)
		} else if dist < 1.0 && self.minimum.is_some() && local_point.y() <= self.minimum.unwrap() + EPSILON{
			Tuple::new_vector(0.0, -1.0, 0.0)
		} else {
			Tuple::new_vector(local_point.coordinates[0], 0.0, local_point.coordinates[2])
		}
	}

	fn get_material(&self) -> &Material {
		&self.material
	}
	fn set_material(&mut self, material: Material) {
		self.material = material;
	}
	fn local_intersect(&self, local_ray: &Ray, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		let a = local_ray.direction.coordinates[0] * local_ray.direction.coordinates[0] + local_ray.direction.coordinates[2] * local_ray.direction.coordinates[2];
		if a < EPSILON {
			return self.intersect_caps(local_ray, vec![]);
		} else {
			let b = 2.0 * (local_ray.origin.coordinates[0] * local_ray.direction.coordinates[0] + local_ray.origin.coordinates[2] * local_ray.direction.coordinates[2]);
			let c = local_ray.origin.coordinates[0] * local_ray.origin.coordinates[0] + local_ray.origin.coordinates[2] * local_ray.origin.coordinates[2] - 1.0;
			let discriminant = b * b - 4.0 * a * c;
			if discriminant < 0.0 {
				return vec![];
			} 
			let mut t0 = (-b - discriminant.sqrt()) / (2.0 * a);
			let mut t1 = (-b + discriminant.sqrt()) / (2.0 * a);
			if t0 > t1 {
				let tmp = t1;
				t1 = t0;
				t0 = tmp;
			}
			let mut intersections: Vec<Intersection> = vec![];
			
			let y0 = local_ray.origin.y() + local_ray.direction.y() * t0;
			if ((self.minimum.is_some() && self.minimum.unwrap() < y0) || self.minimum.is_none()) &&
				((self.maximum.is_some() && self.maximum.unwrap() > y0) || self.maximum.is_none()) {
				intersections.push(Intersection::new(t0, self.index));
			}

			let y1 = local_ray.origin.y() + local_ray.direction.y() * t1;
			if ((self.minimum.is_some() && self.minimum.unwrap() < y1) || self.minimum.is_none()) &&
				((self.maximum.is_some() && self.maximum.unwrap() > y1) || self.maximum.is_none()) {
				intersections.push(Intersection::new(t1, self.index));
			}
			self.intersect_caps(local_ray, intersections)
		}
	}
	fn casts_shadow(&self) -> bool {
		self.casts_shadow
	}

	fn get_parent(&self) -> Option<usize> {
		self.parent
	}

	fn set_parent(&mut self, parent: Option<usize>) {
		self.parent = parent;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_ray_misses_cylinder() {
		let cylinder = Cylinder::new(0);
		let origins: [Tuple; 3] = [
			Tuple::new_point(1.0, 0.0, 0.0),
			Tuple::new_point(0.0, 0.0, 0.0),
			Tuple::new_point(0.0, 0.0, -5.0),
		];
		let directions: [Tuple; 3] = [
			Tuple::new_vector(0.0, 1.0, 0.0),
			Tuple::new_vector(0.0, 1.0, 0.0),
			Tuple::new_vector(1.0, 1.0, 1.0),
		];
		for i in 0..3 {
			let ray = Ray::new(origins[i].clone(), directions[i].clone());
			let intersections = cylinder.local_intersect(&ray, &HashMap::new());
			assert_eq!(intersections.len(), 0);
		}
	}

	#[test]
	fn test_ray_hits_cylinder() {
		let cylinder = Cylinder::new(0);
		let origins = [
			Tuple::new_point(1.0, 0.0, -5.0),
			Tuple::new_point(0.0, 0.0, -5.0),
			Tuple::new_point(0.5, 0.0, -5.0)
		];
		let directions = [
			Tuple::new_vector(0.0, 0.0, 1.0),
			Tuple::new_vector(0.0, 0.0, 1.0),
			Tuple::new_vector(0.1, 1.0, 1.0)
		];
		let results = [
			[5.0, 5.0],
			[4.0, 6.0],
			[6.80798191702732, 7.08872]
		];
		for i in 0..3 {
			let ray = Ray::new(origins[i].clone(), directions[i].clone().normalize());
			let intersections = cylinder.local_intersect(&ray, &HashMap::new());
			assert_eq!(intersections.len(), 2);
			assert_eq!(intersections[0].t, results[i][0]);
			assert_eq!(intersections[0].t, results[i][0]);
		}
	}

	#[test]
	fn test_normal_on_cylinder() {
		let cylinder = Cylinder::new(0);
		let origins = [
			Tuple::new_point(1.0, 0.0, 0.0),
			Tuple::new_point(0.0, 5.0, -1.0),
			Tuple::new_point(0.0, -2.0, 1.0),
			Tuple::new_point(-1.0, 1.0, 0.0)
		];
		let normals = [
			Tuple::new_vector(1.0, 0.0, 0.0),
			Tuple::new_vector(0.0, 0.0, -1.0),
			Tuple::new_vector(0.0, 0.0, 1.0),
			Tuple::new_vector(-1.0, 0.0, 0.0)
		];
		for i in 0..3 {
			let n = cylinder.local_normal_at(&origins[i], &Intersection::new(1.0, 0));
			assert!(normals[i].approx_eq(&n), "Cylinder normal test : Normal {:?} is supposed to be {:?}", n.coordinates, normals[i].coordinates);
		}
	}

	#[test]
	fn test_cylinder_default() {
		let cylinder = Cylinder::new(0);
		assert!(cylinder.minimum.is_none());
		assert!(cylinder.maximum.is_none());
		assert_eq!(cylinder.closed, false);
	}

	#[test]
	fn test_intersect_truncated_cylinder() {
		let mut cylinder = Cylinder::new(0);
		cylinder.minimum = Some(1.0);
		cylinder.maximum = Some(2.0);
		let rays = [
			Ray::new(Tuple::new_point(0.0, 1.5, 0.0), Tuple::new_vector(0.1, 1.0, 0.0)),
			Ray::new(Tuple::new_point(0.0, 3.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, 2.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, 1.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, 1.5, -2.0), Tuple::new_vector(0.0, 0.0, 1.0))
		];
		let intersection_counts = [
			0,
			0,
			0,
			0,
			0,
			2
		];
		for i in 0..6 {
			let intersections = cylinder.local_intersect(&rays[i], &HashMap::new());
			assert_eq!(intersection_counts[i], intersections.len());
		}
	}

	#[test]
	fn test_intersect_closed_cylinder() {
		let mut cylinder = Cylinder::new(0);
		cylinder.minimum = Some(1.0);
		cylinder.maximum = Some(2.0);
		cylinder.closed = true;
		let rays = [
			Ray::new(Tuple::new_point(0.0, 3.0, 0.0), Tuple::new_vector(0.0, -1.0, 0.0)),
			Ray::new(Tuple::new_point(0.0, 3.0, -2.0), Tuple::new_vector(0.0, -1.0, 2.0)),
			Ray::new(Tuple::new_point(0.0, 4.0, -2.0), Tuple::new_vector(0.0, -1.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, 0.0, -2.0), Tuple::new_vector(0.0, 1.0, 2.0)),
			Ray::new(Tuple::new_point(0.0, -1.0, -2.0), Tuple::new_vector(0.0, 1.0, 1.0)),
		];
		let intersection_counts = [
			2,
			2,
			2,
			2,
			2
		];
		for i in 0..5 {
			let intersections = cylinder.local_intersect(&rays[i], &HashMap::new());
			assert_eq!(intersection_counts[i], intersections.len());
		}
	}

	#[test]
	fn test_normal_on_closed_cylinder() {
		let mut cylinder = Cylinder::new(0);
		cylinder.minimum = Some(1.0);
		cylinder.maximum = Some(2.0);
		cylinder.closed = true;
		let origins = [
			Tuple::new_point(0.0, 1.0, 0.0),
			Tuple::new_point(0.5, 1.0, 0.0),
			Tuple::new_point(0.0, 1.0, 0.5),
			Tuple::new_point(0.0, 2.0, 0.0),
			Tuple::new_point(0.5, 2.0, 0.0),
			Tuple::new_point(0.0, 2.0, 0.5)
		];
		let normals = [
			Tuple::new_vector(0.0, -1.0, 0.0),
			Tuple::new_vector(0.0, -1.0, 0.0),
			Tuple::new_vector(0.0, -1.0, 0.0),
			Tuple::new_vector(0.0, 1.0, 0.0),
			Tuple::new_vector(0.0, 1.0, 0.0),
			Tuple::new_vector(0.0, 1.0, 0.0)
		];
		for i in 0..3 {
			let n = cylinder.local_normal_at(&origins[i], &Intersection::new(1.0, 0));
			assert!(normals[i].approx_eq(&n), "Cylinder normal test : Normal {:?} is supposed to be {:?}", n.coordinates, normals[i].coordinates);
		}
	}
}

