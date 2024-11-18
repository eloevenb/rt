use super::{Object, Intersection, Bounds};
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
use crate::constants::EPSILON;
use crate::material::Material;
use std::fmt::Debug;
use std::collections::HashMap;
use crate::acceleration::bvh::BVH;
#[derive(Debug)]
pub struct SmoothTriangle {
    pub index: usize,
    pub material: Material,
    pub transform: Matrix,
    pub parent: Option<usize>,
	pub inherit_material: bool,
	pub casts_shadow: bool,
    pub p1: Tuple,
    pub p2: Tuple,
    pub p3: Tuple,
	pub n1: Tuple,
	pub n2: Tuple,
	pub n3: Tuple,
	e1: Tuple,
	e2: Tuple,
	bounds: Option<Bounds>
}

impl SmoothTriangle {
    pub fn new(index: usize, p1: Tuple, p2: Tuple, p3: Tuple, n1: Tuple, n2: Tuple, n3: Tuple) -> Self {
		let e1 = p2.clone() - p1.clone();
		let e2 = p3.clone() - p1.clone();
        Self { index, p1, p2, p3, n1, n2, n3, e1, e2, material: Material::new(), transform: Matrix::identity(4, 4), parent: None, inherit_material: false, casts_shadow: true, bounds: None }
    }
}

unsafe impl Send for SmoothTriangle {}
unsafe impl Sync for SmoothTriangle {}

impl Clone for SmoothTriangle {
	fn clone(&self) -> Self {
		Self { index: self.index, p1: self.p1.clone(), p2: self.p2.clone(), p3: self.p3.clone(), n1: self.n1.clone(), n2: self.n2.clone(), n3: self.n3.clone(), e1: self.e1.clone(), e2: self.e2.clone(), material: self.material.clone(), transform: self.transform.clone(), parent: self.parent, inherit_material: self.inherit_material, casts_shadow: self.casts_shadow, bounds: self.bounds.clone() }
	}
}

impl Object for SmoothTriangle {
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
		let min_z = self.p1.z().min(self.p2.z()).min(self.p3.z());
		let max_z = self.p1.z().max(self.p2.z()).max(self.p3.z());
		Bounds::new(Tuple::new_point(min_x, min_y, min_z), Tuple::new_point(max_x, max_y, max_z))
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
		let max_x = self.p1.x().max(self.p2.x()).max(self.p3.x());
		let min_y = self.p1.y().min(self.p2.y()).min(self.p3.y());
		let max_y = self.p1.y().max(self.p2.y()).max(self.p3.y());
		let min_z = self.p1.z().min(self.p2.z()).min(self.p3.z());
		let max_z = self.p1.z().max(self.p2.z()).max(self.p3.z());
		Bounds::new(Tuple::new_point(min_x, min_y, min_z), Tuple::new_point(max_x, max_y, max_z))
	}

	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}

	fn local_normal_at(&self, _local_point: &Tuple, intersection: &Intersection) -> Tuple {
		if let Some(u) = intersection.u {
			if let Some(v) = intersection.v {
				self.n2.clone() * u + self.n3.clone() * v + self.n1.clone() * (1.0 - u - v)
			} else {
				Tuple::new_vector(0.0, 0.0, 0.0)
			}
		} else {
			Tuple::new_vector(0.0, 0.0, 0.0)
		}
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
		vec![Intersection::with_uv(t, self.index, u, v)]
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

	fn casts_shadow(&self) -> bool {
		self.casts_shadow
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
	fn test_smooth_triangle() {
		let smooth_triangle = SmoothTriangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0), Tuple::new_vector(-1.0, 0.0, 0.0), Tuple::new_vector(1.0, 0.0, 0.0));
		assert_eq!(smooth_triangle.get_index(), 0);
		assert_eq!(smooth_triangle.get_transform(), &Matrix::identity(4, 4));
		assert_eq!(smooth_triangle.get_parent(), None);
		assert_eq!(smooth_triangle.get_inherit_material(), false);
		assert_eq!(smooth_triangle.casts_shadow(), true);
		assert!(smooth_triangle.n1.approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
		assert!(smooth_triangle.n2.approx_eq(&Tuple::new_vector(-1.0, 0.0, 0.0)));
		assert!(smooth_triangle.n3.approx_eq(&Tuple::new_vector(1.0, 0.0, 0.0)));
		assert!(smooth_triangle.p1.approx_eq(&Tuple::new_point(0.0, 1.0, 0.0)));
		assert!(smooth_triangle.p2.approx_eq(&Tuple::new_point(-1.0, 0.0, 0.0)));
		assert!(smooth_triangle.p3.approx_eq(&Tuple::new_point(1.0, 0.0, 0.0)));
	}

	#[test]
	fn test_smooth_triangle_local_intersect() {
		let smooth_triangle = SmoothTriangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0), Tuple::new_vector(-1.0, 0.0, 0.0), Tuple::new_vector(1.0, 0.0, 0.0));
		let ray = Ray::new(Tuple::new_point(-0.2, 0.3, -2.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = smooth_triangle.local_intersect(&ray, &HashMap::new());
		assert_eq!(intersections.len(), 1);
		assert_eq!(intersections[0].object_index, 0);
		if let Some(intersection) = intersections.first() {
			assert!((intersection.u.unwrap() - 0.45).abs() < EPSILON);
			assert!((intersection.v.unwrap() - 0.25).abs() < EPSILON);
		}
	}

	#[test]
	fn test_smooth_triangle_normal() {
		let smooth_triangle = SmoothTriangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0), Tuple::new_vector(-1.0, 0.0, 0.0), Tuple::new_vector(1.0, 0.0, 0.0));
		let intersection = Intersection::with_uv(1.0, 0, 0.45, 0.25);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(0, Box::new(smooth_triangle));
		let normal = object_hashmap[&0].as_ref().normal_at(&Tuple::new_point(0.0, 0.0, 0.0), &intersection, &object_hashmap);
		assert!(normal.approx_eq(&Tuple::new_vector(-0.5547, 0.83205, 0.0)));
	}

	#[test]
	fn test_smooth_triangle_prepare_computations() {
		let smooth_triangle = SmoothTriangle::new(0, Tuple::new_point(0.0, 1.0, 0.0), Tuple::new_point(-1.0, 0.0, 0.0), Tuple::new_point(1.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0), Tuple::new_vector(-1.0, 0.0, 0.0), Tuple::new_vector(1.0, 0.0, 0.0));
		let i = Intersection::with_uv(1.0, 0, 0.45, 0.25);
		let intersections = vec![i];
		let ray = Ray::new(Tuple::new_point(-0.2, 0.3, -2.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		object_hashmap.insert(0, Box::new(smooth_triangle));
		let computations = intersections[0].prepare_computations(&ray, &intersections, &object_hashmap);
		assert!(computations.normal_vector.approx_eq(&Tuple::new_vector(-0.5547, 0.83205, 0.0)));
	}

}
