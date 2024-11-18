use crate::constants::EPSILON;
use crate::tuple::Tuple;
use crate::ray::Ray;
use super::{Object, Intersection, Bounds};
use crate::matrix::Matrix;
use crate::material::Material;
use std::collections::HashMap;
use crate::acceleration::bvh::BVH;
#[derive(Debug)]
pub struct Plane {
	pub transform: Matrix,
	pub material: Material,
	pub casts_shadow: bool,
	pub inherit_material: bool,
	pub bounds: Option<Bounds>,
	index: usize,
	parent: Option<usize>
}

unsafe impl Send for Plane {}
unsafe impl Sync for Plane {}

impl Plane {
	pub fn new(index: usize) -> Self {
		Self { transform: Matrix::identity(4, 4), material: Material::new(), casts_shadow: true, inherit_material: false, bounds: None, index, parent: None }
	}
}

impl Clone for Plane {
	fn clone(&self) -> Self {
		Plane { transform: self.transform.clone(), material: self.material.clone(), casts_shadow: self.casts_shadow, inherit_material: self.inherit_material, bounds: self.bounds.clone(), index: self.index, parent: self.parent }
	}
}

impl Object for Plane {
	fn get_children(&self) -> Vec<usize> {
		vec![]
	}
	fn clone_box(&self) -> Box<dyn Object> {
		Box::new(self.clone())
	}

	fn set_bvh(&mut self, _bvh: BVH) {
		unimplemented!()
	}

	fn get_local_bounds(&self) -> Bounds {
		Bounds::new(Tuple::new_point(-std::f64::INFINITY, -EPSILON, -std::f64::INFINITY), Tuple::new_point(std::f64::INFINITY, EPSILON, std::f64::INFINITY))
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
		Bounds::new(Tuple::new_point(-std::f64::INFINITY, -EPSILON, -std::f64::INFINITY), Tuple::new_point(std::f64::INFINITY, EPSILON, std::f64::INFINITY))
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

	fn local_normal_at(&self, _local_point: &Tuple, _intersection: &Intersection) -> Tuple {
		Tuple::new_vector(0.0, 1.0, 0.0)
	}

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn set_material(&mut self, material: Material) {
		self.material = material;
	}

	fn local_intersect(&self, local_ray: &Ray, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		if local_ray.direction.y().abs() < EPSILON {
			Vec::new()
		} else {
			let mut intersections = Vec::new();
			intersections.push(Intersection::new(-(local_ray.origin.y() / local_ray.direction.y()), self.index));
			intersections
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
	fn test_normal_of_plane_is_constant_everywhere() {
		let p = Plane::new(0);
		let n1 = p.local_normal_at(&Tuple::new_point(0.0, 0.0, 0.0), &Intersection::new(1.0, 0));
		let n2 = p.local_normal_at(&Tuple::new_point(10.0, 0.0, -10.0), &Intersection::new(1.0, 0));
		let n3 = p.local_normal_at(&Tuple::new_point(-5.0, 0.0, 150.0), &Intersection::new(1.0, 0));
		assert!(n1.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
		assert!(n2.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
		assert!(n3.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
	}

	#[test]
	fn test_plane_local_intersect_parallel() {
		let p = Plane::new(0);
		let r = Ray::new(Tuple::new_point(0.0, 10.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let xs = p.local_intersect(&r, &HashMap::new());
		assert!(xs.is_empty());
	}

	#[test]
	fn test_plane_local_intersect_coplanar() {
		let p = Plane::new(0);
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let xs = p.local_intersect(&r, &HashMap::new());
		assert!(xs.is_empty());
	}

	#[test]
	fn test_plane_local_intersect_above() {
		let p = Plane::new(1);
		let r = Ray::new(Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_vector(0.0, -1.0, 0.0));
		let xs = p.local_intersect(&r, &HashMap::new());
		assert_eq!(xs.len(), 1);
		assert_eq!(xs[0].t, 1.0);
		assert_eq!(xs[0].object_index, p.index);
	}

	#[test]
	fn test_plane_local_intersect_below() {
		let p = Plane::new(1);
		let r = Ray::new(Tuple::new_point(0.0, -1.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let xs = p.local_intersect(&r, &HashMap::new());
		assert_eq!(xs.len(), 1);
		assert_eq!(xs[0].t, 1.0);
		assert_eq!(xs[0].object_index, p.index);
	}
}
