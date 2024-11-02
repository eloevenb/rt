use crate::tuple::Tuple;
use crate::ray::Ray;
use super::{Object, Intersection, Bounds};
use crate::matrix::Matrix;
use crate::material::Material;
use std::collections::HashMap;
use crate::acceleration::bvh::BVH;
#[derive(Debug)]
pub struct Sphere {
	pub transform: Matrix,
	pub material: Material,
	pub casts_shadow: bool,
	pub inherit_material: bool,
	pub bounds: Option<Bounds>,
	index: usize,
	parent: Option<usize>
}

impl Sphere {
	pub fn new(index: usize) -> Self {
		Self { transform: Matrix::identity(4, 4), material: Material::new(), casts_shadow: true, inherit_material: false, bounds: None, index, parent: None }
	}

	pub fn glass(index: usize) -> Self {
		let mut sphere = Self::new(index);
		sphere.material.transparency = 1.0;
		sphere.material.refractive_index = 1.5;
		sphere
	}
}

unsafe impl Send for Sphere {}
unsafe impl Sync for Sphere {}

impl Clone for Sphere {
	fn clone(&self) -> Self {
		Sphere { transform: self.transform.clone(), material: self.material.clone(), casts_shadow: self.casts_shadow, inherit_material: self.inherit_material, bounds: self.bounds.clone(), index: self.index, parent: self.parent }
	}
}

impl Object for Sphere {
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
		Bounds::new(Tuple::new_point(-1.0, -1.0, -1.0), Tuple::new_point(1.0, 1.0, 1.0))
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
		Bounds::new(Tuple::new_point(-1.0, -1.0, -1.0), Tuple::new_point(1.0, 1.0, 1.0))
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
		let object_normal = local_point.clone() - Tuple::new_point(0.0, 0.0, 0.0);
		object_normal
	}

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn set_material(&mut self, material: Material) {
		self.material = material;
	}

	fn local_intersect(&self, local_ray: &Ray, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		let sphere_to_ray = local_ray.origin.clone() - Tuple::new_point(0.0, 0.0, 0.0);
		let a = local_ray.direction.dot(&local_ray.direction);
		let b = 2.0 * local_ray.direction.dot(&sphere_to_ray);
		let c = sphere_to_ray.dot(&sphere_to_ray) - 1.0;
		let discriminant = b * b - 4.0 * a * c;
		if discriminant < 0.0 {
			vec![]
		} else {
			let t1 = (-b - discriminant.sqrt()) / (2.0 * a);
			let t2 = (-b + discriminant.sqrt()) / (2.0 * a);
			let i1 = Intersection::new(t1, self.index);
			let i2 = Intersection::new(t2, self.index);
			vec![i1, i2]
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
	use std::f64::consts::PI;

	#[test]
	fn test_sphere() {
		let sphere = Sphere::new(0);
		assert_eq!(sphere.get_transform(), &Matrix::identity(4, 4));
	}

	#[test]
	fn test_intersect() {
		let sphere = Sphere::new(0);
		let direction = Tuple::new_vector(0.0, 0.0, 1.0);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), direction.clone());
		assert_eq!(
			sphere.intersect(&ray, &HashMap::new()),
			vec![
				Intersection::new(4.0, sphere.index),
				Intersection::new(6.0, sphere.index)
			]
		);
	}

	#[test]
	fn test_intersect_tangent() {
		let sphere = Sphere::new(0);
		let intersections = sphere.intersect(&Ray::new(Tuple::new_point(0.0, 1.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0)), &HashMap::new());
		assert_eq!(
			intersections,
			vec![
				Intersection::new(5.0, sphere.index),
				Intersection::new(5.0, sphere.index)
			]
		)
	}

	#[test]
	fn test_intersect_miss() {
		let sphere = Sphere::new(0);
		let ray = Ray::new(Tuple::new_point(0.0, 2.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray, &HashMap::new());
		assert_eq!(intersections.len(), 0);
	}

	#[test]
	fn test_intersect_inside() {
		let sphere = Sphere::new(0);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray, &HashMap::new());
		assert_eq!(intersections, vec![
			Intersection::new(-1.0, sphere.index),
			Intersection::new(1.0, sphere.index)
		])
	}

	#[test]
	fn test_intersect_behind() {
		let sphere = Sphere::new(0);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray, &HashMap::new());
		assert_eq!(intersections, vec![
			Intersection::new(-6.0, sphere.index),
			Intersection::new(-4.0, sphere.index)
		])
	}

	#[test]
	fn test_transform() {
		let mut sphere = Sphere::new(0);
		let transform = Matrix::translation(2.0, 3.0, 4.0);
		sphere.set_transform(&transform);
		assert_eq!(sphere.get_transform(), &transform);
	}

	#[test]
	fn test_intersect_scaled() {
		let mut sphere = Sphere::new(0);
		let transform = Matrix::scaling(2.0, 2.0, 2.0);
		sphere.set_transform(&transform);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray, &HashMap::new());
		assert_eq!(intersections, vec![
			Intersection::new(3.0, sphere.index),
			Intersection::new(7.0, sphere.index)
		])
	}

	#[test]
	fn test_intersect_translated() {
		let mut sphere = Sphere::new(0);
		let transform = Matrix::translation(5.0, 0.0, 0.0);
		sphere.set_transform(&transform);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray, &HashMap::new());
		assert_eq!(intersections, vec![])
	}

	#[test]
	fn test_normal_x() {
		let sphere = Sphere::new(0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(1.0, 0.0, 0.0), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&Tuple::new_vector(1.0, 0.0, 0.0)));
	}

	#[test]
	fn test_normal_y() {
		let sphere = Sphere::new(0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 1.0, 0.0), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
	}

	#[test]
	fn test_normal_z() {
		let sphere = Sphere::new(0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 0.0, 1.0), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.0, 1.0)));
	}

	#[test]
	fn test_normal_non_axial() {
		let sphere = Sphere::new(0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 0.7071, 0.7071), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.7071, 0.7071)));
	}

	#[test]
	fn test_normal_is_normalized() {
		let sphere = Sphere::new(0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 0.7071, 0.7071), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&normal.normalize()));
	}

	#[test]
	fn test_normal_on_translated_sphere() {
		let mut sphere = Sphere::new(0);
		let transform = Matrix::translation(0.0, 1.0, 0.0);
		sphere.set_transform(&transform);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 1.7071, -0.7071), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.7071, -0.7071)));
	}

	#[test]
	fn test_normal_on_transformed_sphere() {
		let mut sphere = Sphere::new(0);
		let transform = Matrix::scaling(1.0, 0.5, 1.0) * Matrix::rotation_z(PI / 5.0);
		sphere.set_transform(&transform);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(sphere.get_index(), Box::new(sphere));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 2.0_f64.sqrt() / 2.0, 2.0_f64.sqrt() / 2.0), &Intersection::new(1.0, 0), &object_hashmap);
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.97014, 0.24254)));
	}

	#[test]
	fn test_glass_sphere() {
		let sphere = Sphere::glass(0);
		assert_eq!(sphere.get_material().transparency, 1.0);
		assert_eq!(sphere.get_material().refractive_index, 1.5);
	}
}
