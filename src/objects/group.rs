use super::{Object, Intersection, Bounds};
use crate::matrix::Matrix;
use crate::ray::Ray;
use std::fmt::Debug;
use crate::material::Material;
use crate::tuple::Tuple;
use std::collections::HashMap;
use crate::acceleration::bvh::BVH;
#[derive(Debug)]
pub struct Group {
	pub object_indices: Vec<usize>,
	pub transform: Matrix,
	pub inherit_material: bool,
	pub material: Material,
	pub name: String,
	index: usize,
	parent: Option<usize>,
	bounds: Option<Bounds>,
	bvh: Option<BVH>,
}

impl Group {
	pub fn new(index: usize) -> Group {
		Group { object_indices: Vec::new(), transform: Matrix::identity(4, 4), inherit_material: false, material: Material::new(), index, parent: None, name: "Default Group".to_string(), bounds: None, bvh: None }
	}

	pub fn new_with_name(index: usize, name: &str) -> Group {
		Group { object_indices: Vec::new(), transform: Matrix::identity(4, 4), inherit_material: false, material: Material::new(), index, parent: None, name: name.to_string(), bounds: None, bvh: None }
	}

	pub fn add_object(&mut self, object_index: usize) {
		self.object_indices.push(object_index);
	}

}

unsafe impl Send for Group {}
unsafe impl Sync for Group {}

impl Clone for Group {
	fn clone(&self) -> Self {
		Group { object_indices: self.object_indices.clone(), transform: self.transform.clone(), inherit_material: self.inherit_material, material: self.material.clone(), name: self.name.clone(), index: self.index, parent: self.parent, bounds: self.bounds.clone(), bvh: None}
	}
}

impl Object for Group {
	fn get_index(&self) -> usize {
		self.index
	}

	fn set_index(&mut self, index: usize) {
		self.index = index;
	}

	fn casts_shadow(&self) -> bool {
		false
	}

	fn is_group(&self) -> bool {
		true
	}

	fn get_parent(&self) -> Option<usize> {
		self.parent
	}

	fn set_parent(&mut self, parent: Option<usize>) {
		self.parent = parent;
	}

	fn clone_box(&self) -> Box<dyn Object> {
		Box::new(self.clone())
	}

	fn set_bvh(&mut self, bvh: BVH) {
		self.bvh = Some(bvh);
	}

	fn get_local_bounds(&self) -> Bounds {
		unimplemented!()
	}

	fn get_precomputed_bounds(&self) -> Option<Bounds> {
		None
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

	fn get_bounds(&self, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Bounds {
		let mut min = Tuple::new_point(std::f64::INFINITY, std::f64::INFINITY, std::f64::INFINITY);
		let mut max = Tuple::new_point(-std::f64::INFINITY, -std::f64::INFINITY, -std::f64::INFINITY);

		for &object_index in &self.object_indices {
			if let Some(object) = object_hashmap.get(&object_index) {
				let object_bounds: Bounds;
				let precomputed_bounds = object.get_precomputed_bounds();
				if !object.is_group() && precomputed_bounds.is_some() {
					object_bounds = precomputed_bounds.unwrap();
				} else {
					object_bounds = object.get_bounds(object_hashmap).transform(&object.get_transform());
				}
				for i in 0..3 {
					min.coordinates[i] = min.coordinates[i].min(object_bounds.min.coordinates[i]);
					max.coordinates[i] = max.coordinates[i].max(object_bounds.max.coordinates[i]);
				}
			}
		}

		if min.x() == std::f64::INFINITY {
			min = Tuple::new_point(-1.0, -1.0, -1.0);
			max = Tuple::new_point(1.0, 1.0, 1.0);
		}
		Bounds::new(min, max)
	}

	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}

	fn local_normal_at(&self, _local_point: &Tuple, _intersection: &Intersection) -> Tuple {
		Tuple::new_vector(0.0, 0.0, 0.0)
	}

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn set_material(&mut self, material: Material) {
		self.material = material;
	}

	fn local_intersect(&self, local_ray: &Ray, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		let mut intersections = Vec::new();
		if let Some(bvh) = &self.bvh {
			intersections = bvh.intersect(local_ray, object_hashmap);
		} else {
			let bounds = self.get_bounds(object_hashmap);
			if bounds.intersects(local_ray) {
				for &object_index in &self.object_indices {
					if let Some(object) = object_hashmap.get(&object_index) {
						intersections.extend(object.intersect(local_ray, object_hashmap));
					}
				}
			}
		}
		intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
		intersections
	}

	fn get_children(&self) -> Vec<usize> {
		self.object_indices.clone()
	}
}


#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::sphere::Sphere;

	#[test]
	fn test_group_default() {
		let group = Group::new(0);
		assert_eq!(group.get_parent(), None);
		assert_eq!(group.object_indices.len(), 0);
		assert_eq!(group.get_transform(), &Matrix::identity(4, 4));
	}

	#[test]
	fn test_group_intersect() {
		let mut group = Group::new(0);
		let sphere = Sphere::new(1);
		let mut hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		group.object_indices.push(sphere.get_index());
		hashmap.insert(sphere.get_index(), Box::new(sphere));
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = group.local_intersect(&ray, &hashmap);
		assert_eq!(intersections.len(), 2);
	}

	#[test]
	fn test_group_add_object() {
		let mut group = Group::new(0);
		let sphere = Sphere::new(1);
		let mut hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let sphere_index = sphere.get_index();
		hashmap.insert(sphere_index, Box::new(sphere));
		group.add_object(sphere_index);
		if let Some(object) = hashmap.get_mut(&sphere_index) {
			object.set_parent(Some(group.get_index()));
		}
		assert_eq!(group.object_indices.len(), 1);
		assert_eq!(group.object_indices[0], sphere_index);
	}

	#[test]
	fn test_intersect_group_with_no_objects() {
		let mut hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let sphere = Sphere::new(0);
		hashmap.insert(0, Box::new(sphere));
		let group = Group::new(0);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = group.local_intersect(&ray, &hashmap);
		assert_eq!(intersections.len(), 0);
	}

	#[test]
	fn test_intersect_group() {
		let mut group = Group::new(0);
		let sphere = Sphere::new(1);
		let mut sphere2 = Sphere::new(2);
		let mut sphere3 = Sphere::new(3);
		let mut hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		sphere2.set_transform(&Matrix::translation(0.0, 0.0, -3.0));
		sphere3.set_transform(&Matrix::translation(5.0, 0.0, 0.0));
		hashmap.insert(1, Box::new(sphere));
		hashmap.insert(2, Box::new(sphere2));
		hashmap.insert(3, Box::new(sphere3));
		group.add_object(1);
		group.add_object(2);
		if let Some(object) = hashmap.get_mut(&1) {
			object.set_parent(Some(group.get_index()));
		}
		if let Some(object) = hashmap.get_mut(&2) {
			object.set_parent(Some(group.get_index()));
		}
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = group.local_intersect(&ray, &hashmap);
		assert_eq!(intersections.len(), 4);
		assert_eq!(intersections[0].object_index, 2);
		assert_eq!(intersections[1].object_index, 2);
		assert_eq!(intersections[2].object_index, 1);
		assert_eq!(intersections[3].object_index, 1);
	}

	#[test]
	fn test_intersect_transformed_group() {
		let mut group = Group::new(0);
		let mut sphere = Sphere::new(1);
		let mut hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		sphere.set_transform(&Matrix::translation(5.0, 0.0, 0.0));
		hashmap.insert(1, Box::new(sphere));
		group.add_object(1);
		group.set_transform(&Matrix::scaling(2.0, 2.0, 2.0));
		hashmap.insert(0, Box::new(group));
		let ray = Ray::new(Tuple::new_point(10.0, 0.0, -10.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = hashmap[&0].intersect(&ray, &hashmap);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].object_index, 1);
		assert_eq!(intersections[1].object_index, 1);
	}
}
