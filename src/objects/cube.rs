use super::{Object, Bounds, Intersection};
use crate::constants::{EPSILON, INFINITY};
use crate::tuple::Tuple;
use crate::matrix::Matrix;
use crate::material::Material;
use crate::ray::Ray;
use std::collections::HashMap;
use crate::acceleration::bvh::BVH;
#[derive(Debug)]
pub struct Cube {
	pub material: Material,
	pub transform: Matrix,
	pub casts_shadow: bool,
	pub inherit_material: bool,
	pub bounds: Option<Bounds>,
	index: usize,
	parent: Option<usize>,
}

unsafe impl Send for Cube {}
unsafe impl Sync for Cube {}

impl Cube {
	pub fn new(index: usize) -> Cube {
		Cube { material: Material::new(), transform: Matrix::identity(4, 4), casts_shadow: true, inherit_material: false, bounds: None, index, parent: None }
	}

	fn check_axis(&self, origin: f64, direction: f64) -> (f64, f64) {
		let tmin_numerator = -1.0 - origin;
		let tmax_numerator = 1.0 - origin;
		let tmin: f64;
		let tmax: f64;

		if direction.abs() >= EPSILON {
			tmin = tmin_numerator / direction;
			tmax = tmax_numerator / direction;
		} else {
			tmin = tmin_numerator * INFINITY;
			tmax = tmax_numerator * INFINITY;
		}
		if tmin > tmax {
			(tmax, tmin)
		} else {
			(tmin, tmax)
		}
	}
}

impl Clone for Cube {
	fn clone(&self) -> Self {
		Cube { material: self.material.clone(), transform: self.transform.clone(), casts_shadow: self.casts_shadow, inherit_material: self.inherit_material, bounds: self.bounds.clone(), index: self.index, parent: self.parent }
	}
}

impl Object for Cube {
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

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}

	fn set_material(&mut self, material: Material) {
		self.material = material;
	}

	fn local_intersect(&self, local_ray: &Ray, _object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		let (xtmin, xtmax) = self.check_axis(local_ray.origin.x(), local_ray.direction.x());
		let (ytmin, ytmax) = self.check_axis(local_ray.origin.y(), local_ray.direction.y());

		// Early exit if the ray misses the cube on the x or y axis
		let tmin = xtmin.max(ytmin);
		let tmax = xtmax.min(ytmax);
		if tmin > tmax {
			return vec![];
		}

		let (ztmin, ztmax) = self.check_axis(local_ray.origin.z(), local_ray.direction.z());

		// Final check with the z axis
		let tmin = tmin.max(ztmin);
		let tmax = tmax.min(ztmax);
		if tmin > tmax {
			return vec![];
		}

		vec![Intersection::new(tmin, self.index), Intersection::new(tmax, self.index)]
	}

	fn local_normal_at(&self, local_point: &Tuple, _intersection: &Intersection) -> Tuple {
		let maxc = local_point.x().abs().max(local_point.y().abs()).max(local_point.z().abs());
		if maxc == local_point.x().abs() {
			Tuple::new_vector(local_point.x(), 0.0, 0.0)
		} else if maxc == local_point.y().abs() {
			Tuple::new_vector(0.0, local_point.y(), 0.0)
		} else {
			Tuple::new_vector(0.0, 0.0, local_point.z())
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
	fn test_intersect_ray_with_cube() {
		let cube = Cube::new(0);
		let origins = [
			Tuple::new_point(5.0, 0.5, 0.0),
			Tuple::new_point(-5.0, 0.5, 0.0),
			Tuple::new_point(0.5, 5.0, 0.0),
			Tuple::new_point(0.5, -5.0, 0.0),
			Tuple::new_point(0.5, 0.0, 5.0),
			Tuple::new_point(0.5, 0.0, -5.0),
			Tuple::new_point(0.0, 0.5, 0.0),

		];
		let directions = [
			Tuple::new_vector(-1.0, 0.0, 0.0),	
			Tuple::new_vector(1.0, 0.0, 0.0),
			Tuple::new_vector(0.0, -1.0, 0.0),
			Tuple::new_vector(0.0, 1.0, 0.0),
			Tuple::new_vector(0.0, 0.0, -1.0),
			Tuple::new_vector(0.0, 0.0, 1.0),
			Tuple::new_vector(0.0, 0.0, 1.0)
		];
		let names = [
			"+x",
			"-x",
			"+y",
			"-y",
			"+z",
			"-z",
			"inside"
		];
		let results = [
			[4.0, 6.0],
			[4.0, 6.0],
			[4.0, 6.0],
			[4.0, 6.0],
			[4.0, 6.0],
			[4.0, 6.0],
			[-1.0, 1.0],
		];
		for i in 0..7 {
			let ray = Ray::new(origins[i].clone(), directions[i].clone());
			let intersections = cube.local_intersect(&ray, &HashMap::new());
			assert_eq!(intersections.len(), 2, "{}", names[i]);
			for j in 0..2 {
				assert_eq!(intersections[j].t, results[i][j], "{} : t{}", names[i], j + 1);
			}
		}
	}

	#[test]
	fn test_ray_misses_cube() {
		let cube = Cube::new(0);
		let origins = [
			Tuple::new_point(-2.0, 0.0, 0.0),
			Tuple::new_point(0.0, -2.0, 0.0),
			Tuple::new_point(0.0, 0.0, -2.0),
			Tuple::new_point(2.0, 0.0, 2.0),
			Tuple::new_point(0.0, 2.0, 2.0),
			Tuple::new_point(2.0, 2.0, 0.0),
		];
		let directions = [
			Tuple::new_vector(0.2673, 0.5345, 0.8018),
			Tuple::new_vector(0.8018, 0.2673, 0.5345),
			Tuple::new_vector(0.5345, 0.8018, 0.2673),
			Tuple::new_vector(0.0, 0.0, -1.0),
			Tuple::new_vector(0.0, -1.0, 0.0),
			Tuple::new_vector(-1.0, 0.0, 0.0),
		];
		for i in 0..6 {
			let ray = Ray::new(origins[i].clone(), directions[i].clone());
			let intersections = cube.local_intersect(&ray, &HashMap::new());
			assert_eq!(intersections.len(), 0);
		}
	}

	#[test]
	fn test_normal_on_cube() {
		let cube = Cube::new(0);
		let points = [
			Tuple::new_point(1.0, 0.5, -0.8),
			Tuple::new_point(-1.0, -0.2, 0.9),
			Tuple::new_point(-0.4, 1.0, -0.1),
			Tuple::new_point(0.3, -1.0, -0.7),
			Tuple::new_point(-0.6, 0.3, 1.0),
			Tuple::new_point(0.4, 0.4, -1.0),
			Tuple::new_point(1.0, 1.0, 1.0),
			Tuple::new_point(-1.0, -1.0, -1.0),
		];
		let normals = [
			Tuple::new_vector(1.0, 0.0, 0.0),
			Tuple::new_vector(-1.0, 0.0, 0.0),
			Tuple::new_vector(0.0, 1.0, 0.0),
			Tuple::new_vector(0.0, -1.0, 0.0),
			Tuple::new_vector(0.0, 0.0, 1.0),
			Tuple::new_vector(0.0, 0.0, -1.0),
			Tuple::new_vector(1.0, 0.0, 0.0),
			Tuple::new_vector(-1.0, 0.0, 0.0),
		];
		for i in 0..8 {
			let normal = cube.local_normal_at(&points[i], &Intersection::new(1.0, 0));
			assert_eq!(normal, normals[i]);
		}
	}
}
