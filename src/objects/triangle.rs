use super::{Object, Intersection, Bounds};
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::material::Material;
use crate::tuple::Tuple;
use std::fmt::Debug;
use std::collections::HashMap;
use crate::constants::EPSILON;
use crate::acceleration::bvh::BVH;
#[derive(Debug)]
pub struct Triangle {
	pub p1: Tuple,
	pub p2: Tuple,
	pub p3: Tuple,
	pub material: Material,
	pub inherit_material: bool,
	pub parent: Option<usize>,
	pub index: usize,
	pub transform: Matrix,
	normal: Tuple,
	e1: Tuple,
	e2: Tuple,
	bounds: Option<Bounds>
}

impl Triangle {
	pub fn new(index: usize, p1: Tuple, p2: Tuple, p3: Tuple) -> Triangle {
		let normal = (p2.clone() - p1.clone()).cross(&(p3.clone() - p1.clone())).normalize();
		let e1 = p2.clone() - p1.clone();
		let e2 = p3.clone() - p1.clone();
		Triangle { index, e1, e2, p1, p2, p3, material: Material::new(), inherit_material: false, parent: None, transform: Matrix::identity(4, 4), normal, bounds: None }
	}
}

impl Clone for Triangle {
	fn clone(&self) -> Self {
		Triangle { index: self.index, e1: self.e1.clone(), e2: self.e2.clone(), p1: self.p1.clone(), p2: self.p2.clone(), p3: self.p3.clone(), material: self.material.clone(), inherit_material: self.inherit_material, parent: self.parent, transform: self.transform.clone(), normal: self.normal.clone(), bounds: self.bounds.clone() }
	}
}

unsafe impl Send for Triangle {}
unsafe impl Sync for Triangle {}

impl Object for Triangle {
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
		let min_x = self.p1.x().min(self.p2.x()).min(self.p3.x());
		let max_x = self.p1.x().max(self.p2.x()).max(self.p3.x());
		let min_y = self.p1.y().min(self.p2.y()).min(self.p3.y());
		let max_y = self.p1.y().max(self.p2.y()).max(self.p3.y());
		Bounds::new(Tuple::new_point(min_x, min_y, -std::f64::INFINITY), Tuple::new_point(max_x, max_y, std::f64::INFINITY))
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

	fn get_bounds(&self, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Bounds {
		let min_x = self.p1.x().min(self.p2.x()).min(self.p3.x());
		let min_y = self.p1.y().min(self.p2.y()).min(self.p3.y());
		let min_z = self.p1.z().min(self.p2.z()).min(self.p3.z());
		let max_x = self.p1.x().max(self.p2.x()).max(self.p3.x());
		let max_y = self.p1.y().max(self.p2.y()).max(self.p3.y());
		let max_z = self.p1.z().max(self.p2.z()).max(self.p3.z());
		Bounds::new(Tuple::new_point(min_x, min_y, min_z), Tuple::new_point(max_x, max_y, max_z))
	}

	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}

	fn local_normal_at(&self, _local_point: &Tuple, _intersection: &Intersection) -> Tuple {
		self.normal.clone()
	}

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn set_material(&mut self, material: Material) {
		self.material = material;
	}

	fn get_inherit_material(&self) -> bool {
		self.inherit_material
	}

	fn set_inherit_material(&mut self, inherit_material: bool) {
		self.inherit_material = inherit_material;
	}

	fn local_intersect(&self, local_ray: &Ray, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		let dir_cross_e2 = local_ray.direction.cross(&self.e2);
		let det = self.e1.dot(&dir_cross_e2);
		if det.abs() < EPSILON {
			return vec![];
		}
		let f = 1.0 / det;
		let p1_to_origin = local_ray.origin.clone() - self.p1.clone();
		let u = f * p1_to_origin.dot(&dir_cross_e2);
		if u < 0.0 || u > 1.0 {
			return vec![];
		}
		let origin_cross_e1 = p1_to_origin.cross(&self.e1);
		let v = f * local_ray.direction.dot(&origin_cross_e1);
		if v < 0.0 || u + v > 1.0 {
			return vec![];
		}
		let t = f * self.e2.dot(&origin_cross_e1);
		vec![Intersection::new(t, self.index)]
	}

	fn casts_shadow(&self) -> bool {
		true
	}

	fn get_index(&self) -> usize {
		self.index
	}

	fn set_index(&mut self, index: usize) {
		self.index = index;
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
	fn test_triangle_new() {
		let triangle = Triangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0));
		assert_eq!(triangle.p1, Tuple::new_point(0.0, 1.0, 0.0));
		assert_eq!(triangle.p2, Tuple::new_point(-1.0, 0.0, 0.0));
		assert_eq!(triangle.p3, Tuple::new_point(1.0, 0.0, 0.0));
	}

	#[test]
	fn test_triangle_normal_at() {
		let triangle = Triangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0));
		let n1 = triangle.local_normal_at(&Tuple::new_point(0.0, 0.5, 0.0), &Intersection::new(1.0, 0));
		assert_eq!(n1, triangle.normal);
	}

	#[test]
	fn test_triangle_intersect() {
		let triangle = Triangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0));
		let mut objects: HashMap<usize, Box<dyn Object>> = HashMap::new();
		objects.insert(triangle.get_index(), Box::new(triangle));
		let rays = [
			Ray::new(Tuple::new_point(0.0, -1.0, -2.0), Tuple::new_vector(0.0, 1.0, 0.0)),
			Ray::new(Tuple::new_point(1.0, 1.0, -2.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(-1.0, 1.0, -2.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, -1.0, -2.0), Tuple::new_vector(0.0, 0.0, 1.0)),
			Ray::new(Tuple::new_point(0.0, 0.5, -2.0), Tuple::new_vector(0.0, 0.0, 1.0)),
		];
		let results: [Vec<Intersection>; 5] = [
			vec![],
			vec![],
			vec![],
			vec![],
			vec![Intersection::new(2.0, 0)],
		];
		let messages = [
			"Intersecting a ray parallel to the triangle",
			"A ray misses the p1-p3 edge",
			"A ray misses the p1-p2 edge",
			"A ray misses the p2-p3 edge",
			"A ray intersects the interior of the triangle",
		];
		for i in 0..rays.len() {
			let ray = &rays[i];
			let result = &results[i];
			let message = &messages[i];
			let intersections = objects.get(&0).unwrap().local_intersect(&ray, &objects);
			assert_eq!(intersections.len(), result.len(), "{}", message);
			for j in 0..intersections.len() {
				assert_eq!(intersections[j].t, result[j].t, "{}", message);
			}
		}
	}
}
