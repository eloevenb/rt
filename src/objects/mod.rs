use crate::constants::EPSILON;
use crate::matrix::Matrix;
use crate::material::Material;
use crate::ray::Ray;
use crate::tuple::Tuple;
use std::fmt::Debug;
pub mod sphere;
pub mod plane;
pub mod cube;
pub mod cylinder;
pub mod cone;
pub mod triangle;
pub mod group;
pub mod smooth_triangle;
use crate::acceleration::bvh::BVH;
use std::collections::HashMap;

////////////////////
/// Object Trait ///			
////////////////////

pub trait Object : Debug + Send + Sync {
	fn is_group(&self) -> bool;
	fn set_bounds(&mut self, bounds: Bounds);
	fn get_bounds(&self, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Bounds;
	fn get_transform(&self) -> &Matrix;
	fn set_transform(&mut self, transform: &Matrix);
	fn local_normal_at(&self, local_point: &Tuple, intersection: &Intersection) -> Tuple;
	fn get_material(&self) -> &Material;
	fn set_material(&mut self, material: Material);
	fn get_inherit_material(&self) -> bool;
	fn set_inherit_material(&mut self, inherit_material: bool);
	fn local_intersect(&self, local_ray: &Ray, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection>;
	fn intersect(&self, ray: &Ray, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
		let local_ray = ray.transform(self.get_transform().inverse());
		self.local_intersect(&local_ray, object_hashmap)
	}
	fn normal_at(&self, world_point: &Tuple, intersection: &Intersection, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Tuple {
		let local_point = self.world_to_object(world_point, object_hashmap);
		let local_normal = self.local_normal_at(&local_point, intersection);
		self.normal_to_world(&local_normal, object_hashmap)
	}
	fn world_to_object(&self, world_point: &Tuple, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Tuple {
		let object = object_hashmap[&self.get_index()].as_ref();
		let mut point = world_point.clone();
		if let Some(parent_index) = object.get_parent() {
			let parent = object_hashmap[&parent_index].as_ref();
			point = parent.world_to_object(&point, object_hashmap);
		}
		object.get_transform().inverse() * point
	}
	fn normal_to_world(&self, local_normal: &Tuple, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> Tuple {
		let inverse_transform = self.get_transform().inverse();
		let mut normal = inverse_transform.transpose() * local_normal.clone();
		normal.coordinates[3] = 0.0;
		normal = normal.normalize();
		if let Some(parent_index) = self.get_parent() {
			let parent = object_hashmap[&parent_index].as_ref();
			parent.normal_to_world(&normal, object_hashmap)
		} else {
			normal
		}
	}
	fn casts_shadow(&self) -> bool;
	fn get_index(&self) -> usize;
	fn set_index(&mut self, index: usize);
	fn get_parent(&self) -> Option<usize>;
	fn set_parent(&mut self, parent: Option<usize>);
	fn get_precomputed_bounds(&self) -> Option<Bounds>;
	fn get_local_bounds(&self) -> Bounds;
	fn set_bvh(&mut self, bvh: BVH);
	fn clone_box(&self) -> Box<dyn Object>;
	fn get_children(&self) -> Vec<usize>;
}

pub fn get_material(object_index: usize, object_hashmap: &HashMap<usize, Box<dyn Object>>) -> &Material {
	let object = object_hashmap[&object_index].as_ref();
	if object.get_inherit_material() && object.get_parent().is_some() {
		get_material(object.get_parent().unwrap(), object_hashmap)
	} else {	
		&object.get_material()
	}
}

////////////////////
/// Intersection ///			
////////////////////

#[derive(Debug)]
pub struct Intersection {
	pub t: f64,
	pub object_index: usize,
	pub u: Option<f64>,
	pub v: Option<f64>,
}

impl Intersection {
	pub fn new(t: f64, object_index: usize) -> Self {
		Self { t, object_index, u: None, v: None }
	}

	pub fn with_uv(t: f64, object_index: usize, u: f64, v: f64) -> Self {
		Self { t, object_index, u: Some(u), v: Some(v) }
	}

	pub fn prepare_computations(
		&self,
		ray: &Ray,
		intersections: &[Intersection],
		objects: &HashMap<usize, Box<dyn Object>>,
	) -> Computations {
		let point = ray.position(self.t);
		let normal = objects[&self.object_index].normal_at(&point, self, objects);
		let eye = -ray.direction.clone();
		let inside = normal.dot(&eye) < 0.0;
		let normal = if inside { -normal } else { normal };
		let over_point = point.clone() + normal.clone() * EPSILON;
		let under_point = point.clone() - normal.clone() * EPSILON;
		let reflectv = ray.direction.reflect(&normal);
		let mut containers: Vec<usize> = Vec::new();
		let mut n1 = 1.0;
		let mut n2 = 1.0;

		for intersection in intersections {
			if intersection == self {
				n1 = if containers.is_empty() {
					1.0
				} else {
					crate::objects::get_material(*containers.last().unwrap(), objects).refractive_index
				};
			}

			if let Some(index) = containers.iter().position(|&idx| idx == intersection.object_index) {
				containers.remove(index);
			} else {
				containers.push(intersection.object_index);
			}

			if intersection == self {
				n2 = if containers.is_empty() {
					1.0
				} else {
					crate::objects::get_material(*containers.last().unwrap(), objects).refractive_index
				};
				break;
			}
		}

		Computations::new(
			self.t,
			self.object_index,
			point,
			eye,
			normal,
			inside,
			over_point,
			under_point,
			reflectv,
			n1,
			n2,
		)
	}
}

impl PartialEq for Intersection {
	fn eq(&self, other: &Self) -> bool {
		self.t == other.t && self.object_index == other.object_index
	}
}

impl Clone for Intersection {
	fn clone(&self) -> Self {
		Self { t: self.t, object_index: self.object_index, u: self.u, v: self.v }
	}
}

/**
 *  Returns the first hit of the intersection array (if there is one), else -> None
 */
pub fn hit(intersections: &[Intersection]) -> Option<&Intersection> {
	intersections.iter().filter(|i| i.t >= 0.0).min_by(|a, b| a.t.partial_cmp(&b.t).unwrap())
}


////////////////////
/// Computations ///			
////////////////////

#[derive(Debug)]
pub struct Computations {
	pub t: f64,
	pub object_index: usize,
	pub point: Tuple,
	pub eye_vector: Tuple,
	pub normal_vector: Tuple,
	pub inside: bool,
	pub over_point: Tuple,
	pub under_point: Tuple,
	pub reflectv: Tuple,
	pub n1: f64,
	pub n2: f64,
}

impl Computations {
	pub fn new(t: f64, object_index: usize, point: Tuple, eye_vector: Tuple, normal_vector: Tuple, inside: bool, over_point: Tuple, under_point: Tuple, reflectv: Tuple, n1: f64, n2: f64) -> Self {
		Self { t, object_index, point, eye_vector, normal_vector, inside, over_point, under_point, reflectv, n1, n2 }
	}

	pub fn schlick(&self) -> f64 {
		let mut cos = self.eye_vector.dot(&self.normal_vector);

		// Total internal reflection can only occur if n1 > n2
		if self.n1 > self.n2 {
			let n = self.n1 / self.n2;
			let sin2_theta = n * n * (1.0 - cos * cos);
			if sin2_theta > 1.0 {
				return 1.0; 
			}
			let cos_theta = (1.0 - sin2_theta).sqrt();
			cos = cos_theta;
		}

		let r0 = ((self.n1 - self.n2) / (self.n1 + self.n2)).powi(2);
		r0 + (1.0 - r0) * (1.0 - cos).powi(5)
	}
}

////////////////////
/// Bounding Box ///
////////////////////

#[derive(Debug)]
pub struct Bounds {
	pub min: Tuple,
	pub max: Tuple,
}

impl Clone for Bounds {
	fn clone(&self) -> Self {
		Self { min: self.min.clone(), max: self.max.clone() }
	}
}

impl Bounds {
	pub fn new(min: Tuple, max: Tuple) -> Self {
		Self { min, max }
	}

	pub fn set_min(&mut self, min: Tuple) {
		self.min = min;
	}

	pub fn set_max(&mut self, max: Tuple) {
		self.max = max;
	}

	pub fn get_corners(&self) -> [Tuple; 8] {
		[
			self.min.clone(), 
			Tuple::new_point(self.min.x(), self.min.y(), self.max.z()), 
			Tuple::new_point(self.min.x(), self.max.y(), self.min.z()), 
			Tuple::new_point(self.min.x(), self.max.y(), self.max.z()), 
			Tuple::new_point(self.max.x(), self.min.y(), self.min.z()), 
			Tuple::new_point(self.max.x(), self.min.y(), self.max.z()), 
			Tuple::new_point(self.max.x(), self.max.y(), self.min.z()), 
			self.max.clone()
		]
	}

	pub fn check_axis(&self, origin: f64, direction: f64, min: f64, max: f64) -> (f64, f64) {
		let tmin_numerator = min - origin;
		let tmax_numerator = max - origin;
		let tmin: f64;
		let tmax: f64;

		if direction.abs() >= EPSILON {
			tmin = tmin_numerator / direction;
			tmax = tmax_numerator / direction;
		} else {
			tmin = tmin_numerator * std::f64::INFINITY;
			tmax = tmax_numerator * std::f64::INFINITY;
		}
		if tmin > tmax {
			(tmax, tmin)
		} else {
			(tmin, tmax)
		}
	}

	pub fn intersects(&self, local_ray: &Ray) -> bool {
		let (xtmin, xtmax) = self.check_axis(local_ray.origin.x(), local_ray.direction.x(), self.min.x(), self.max.x());
		let (ytmin, ytmax) = self.check_axis(local_ray.origin.y(), local_ray.direction.y(), self.min.y(), self.max.y());

		let tmin = xtmin.max(ytmin);
		let tmax = xtmax.min(ytmax);
		if tmin > tmax {
			return false;
		}

		let (ztmin, ztmax) = self.check_axis(local_ray.origin.z(), local_ray.direction.z(), self.min.z(), self.max.z());

		let tmin = tmin.max(ztmin);
		let tmax = tmax.min(ztmax);
		if tmin > tmax {
			return false;
		}
		true
	}

	pub fn transform(&self, transform: &Matrix) -> Self {
		let corners = self.get_corners();
		let transformed_corners = corners.map(|corner| *transform * corner);
		let mut min: [f64; 3] = [std::f64::INFINITY; 3];
		let mut max: [f64; 3] = [-std::f64::INFINITY; 3];

		for corner in transformed_corners {
			for i in 0..3 {
				min[i] = min[i].min(corner.coordinates[i]);
				max[i] = max[i].max(corner.coordinates[i]);
			}
		}
		Self { min: Tuple::new_point(min[0], min[1], min[2]), max: Tuple::new_point(max[0], max[1], max[2]) }
	}

	pub fn merge(&self, other: &Self) -> Self {
		Self { min: Tuple::new_point(self.min.x().min(other.min.x()), self.min.y().min(other.min.y()), self.min.z().min(other.min.z())), max: Tuple::new_point(self.max.x().max(other.max.x()), self.max.y().max(other.max.y()), self.max.z().max(other.max.z())) }
	}

	pub fn center(&self) -> Tuple {
		Tuple::new_point((self.min.x() + self.max.x()) / 2.0, (self.min.y() + self.max.y()) / 2.0, (self.min.z() + self.max.z()) / 2.0)
	}
}



#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::sphere::Sphere;
	use crate::objects::plane::Plane;
	use crate::objects::group::Group;
	use std::f64::consts::PI;

	#[test]
	fn test_hit() {
		let mut object_hashmap = HashMap::new();
		let sphere_index = 0;
		let sphere = Sphere::new(0);
		object_hashmap.insert(sphere_index, Box::new(sphere));
		let intersections = vec![
			Intersection::new(4.0, sphere_index),
			Intersection::new(6.0, sphere_index),
		];
		assert_eq!(hit(&intersections), Some(&Intersection::new(4.0, sphere_index)));
	}

	#[test]
	fn test_hit_with_negative_t() {
		let mut object_hashmap = HashMap::new();
		let sphere_index = 0;
		let sphere = Sphere::new(0);
		object_hashmap.insert(sphere_index, Box::new(sphere));
		let intersections = vec![
			Intersection::new(-1.0, sphere_index),
			Intersection::new(1.0, sphere_index),
		];
		assert_eq!(hit(&intersections), Some(&Intersection::new(1.0, sphere_index)));
	}
	
	#[test]
	fn test_hit_with_all_negative_t() {
		let mut object_hashmap = HashMap::new();
		let sphere_index = 0;
		let sphere = Sphere::new(0);
		object_hashmap.insert(sphere_index, Box::new(sphere));
		let intersections = vec![
			Intersection::new(-2.0, sphere_index),
			Intersection::new(-1.0, sphere_index),
		];
		assert_eq!(hit(&intersections), None);
	}

	#[test]
	fn test_prepare_computations_outside_intersection() {
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let sphere_index = 0;
		let sphere = Sphere::new(0);
		object_hashmap.insert(sphere_index, Box::new(sphere));
		let i = Intersection::new(4.0, sphere_index);
		let comps = i.prepare_computations(&ray, &[], &object_hashmap);
		assert_eq!(comps.t, 4.0);
		assert_eq!(comps.object_index, sphere_index);
		assert_eq!(comps.point, Tuple::new_point(0.0, 0.0, -1.0));
		assert_eq!(comps.eye_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.normal_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.inside, false);
	}

	#[test]
	fn test_prepare_computations_inside_intersection() {
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let sphere_index = 0;
		let sphere = Sphere::new(0);
		object_hashmap.insert(sphere_index, Box::new(sphere));
		let i = Intersection::new(1.0, sphere_index);
		let comps = i.prepare_computations(&ray, &[], &object_hashmap);
		assert_eq!(comps.inside, true);
		assert_eq!(comps.eye_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.point, Tuple::new_point(0.0, 0.0, 1.0));
		assert_eq!(comps.normal_vector, Tuple::new_vector(0.0, 0.0, -1.0));
	}

	#[test]
	fn test_prepare_computations_reflect_vector() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let plane_index = 0;
		let plane = Plane::new(0);
		object_hashmap.insert(plane_index, Box::new(plane));
		let r = Ray::new(Tuple::new_point(0.0, 1.0, -1.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let i = Intersection::new(2.0_f64.sqrt(), plane_index);
		let comps = i.prepare_computations(&r, &[], &object_hashmap);
		assert!(comps.reflectv.approx_eq(&Tuple::new_vector(0.0, 2.0_f64.sqrt() / 2.0, 2.0_f64.sqrt() / 2.0)));
	}

	#[test]
	fn test_find_n1_and_n2_at_intersections() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let a_index = 0;
		let mut a = Sphere::glass(a_index);
		a.material.refractive_index = 1.5;
		a.set_transform(&Matrix::scaling(2.0, 2.0, 2.0));
		object_hashmap.insert(a_index, Box::new(a));
		let b_index = 1;
		let mut b = Sphere::glass(b_index);
		b.material.refractive_index = 2.0;
		b.set_transform(&Matrix::translation(0.0, 0.0, -0.25));
		b.set_index(b_index);
		object_hashmap.insert(b_index, Box::new(b));
		let c_index = 2;
		let mut c = Sphere::glass(c_index);
		c.material.refractive_index = 2.5;
		c.set_transform(&Matrix::translation(0.0, 0.0, 0.25));
		object_hashmap.insert(c_index, Box::new(c));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -4.0), Tuple::new_vector(0.0, 0.0, 1.0));
	

		let intersections = [
			Intersection::new(2.0, a_index),
			Intersection::new(2.75, b_index),
			Intersection::new(3.25, c_index),
			Intersection::new(4.75, b_index),
			Intersection::new(5.25, c_index),
			Intersection::new(6.0, a_index),
		];

		let n1_array = [1.0, 1.5, 2.0, 2.5, 2.5, 1.5];
		let n2_array = [1.5, 2.0, 2.5, 2.5, 1.5, 1.0];

		for i in 0..intersections.len() {
			let comps = intersections[i].prepare_computations(&r, &intersections, &object_hashmap);
			assert!((comps.n1 - n1_array[i]).abs() < EPSILON);
			assert!((comps.n2 - n2_array[i]).abs() < EPSILON);
		}
	}

	#[test]
	fn test_under_point() {
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let shape_index = 0;
		let mut shape = Sphere::glass(shape_index);
		shape.set_transform(&Matrix::translation(0.0, 0.0, 1.0));
		object_hashmap.insert(shape_index, Box::new(shape));
		let intersections = [
			Intersection::new(5.0, shape_index),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections, &object_hashmap);
		assert!(comps.under_point.z() > EPSILON / 2.0);
		assert!(comps.point.z() < comps.under_point.z());
	}

	#[test]
	fn test_schlick_total_internal_reflection() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let shape_index = 0;
		let shape = Sphere::glass(shape_index);
		object_hashmap.insert(shape_index, Box::new(shape));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 2.0_f64.sqrt() / 2.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let intersections = [
			Intersection::new(-(2.0_f64.sqrt() / 2.0), shape_index),
			Intersection::new(2.0_f64.sqrt() / 2.0, shape_index),
		];
		let comps = intersections[1].prepare_computations(&r, &intersections, &object_hashmap);
		let reflectance = comps.schlick();
		assert_eq!(reflectance, 1.0);
	}

	#[test]
	fn test_schlick_perpendicular_angle() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let shape_index = 0;
		let shape = Sphere::glass(shape_index);
		object_hashmap.insert(shape_index, Box::new(shape));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let intersections = [
			Intersection::new(-1.0, shape_index),
			Intersection::new(1.0, shape_index),
		];
		let comps = intersections[1].prepare_computations(&r, &intersections, &object_hashmap);
		let reflectance = comps.schlick();
		assert!((reflectance - 0.04).abs() < EPSILON);
	}

	#[test]
	fn test_schlick_small_angle() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let shape_index = 0;
		let shape = Sphere::glass(shape_index);
		object_hashmap.insert(shape_index, Box::new(shape));
		let r = Ray::new(Tuple::new_point(0.0, 0.99, -2.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = [
			Intersection::new(1.8589, shape_index),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections, &object_hashmap);
		let reflectance = comps.schlick();
		assert!((reflectance - 0.48873).abs() < EPSILON);
	}

	#[test]
	fn test_world_to_object() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let mut group = Group::new(0);
		let mut group_2 = Group::new(1);
		let mut sphere = Sphere::new(2);
		sphere.set_transform(&Matrix::translation(5.0, 0.0, 0.0));
		object_hashmap.insert(2, Box::new(sphere));
		group.set_transform(&Matrix::rotation_y(PI / 2.0));
		group_2.set_transform(&Matrix::scaling(2.0, 2.0, 2.0));
		group_2.add_object(2);
		if let Some(object) = object_hashmap.get_mut(&2) {
			object.set_parent(Some(1));
		}
		object_hashmap.insert(1, Box::new(group_2));
		group.add_object(1);
		if let Some(object) = object_hashmap.get_mut(&1) {
			object.set_parent(Some(0));
		}
		object_hashmap.insert(0, Box::new(group));
		let point = object_hashmap[&2].as_ref().world_to_object(&Tuple::new_point(-2.0, 0.0, -10.0), &object_hashmap);
		assert!(point.approx_eq(&Tuple::new_point(0.0, 0.0, -1.0)));
	}

	#[test]
	fn test_object_normal_to_world() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let mut group = Group::new(0);
		let mut group_2 = Group::new(1);
		let mut sphere = Sphere::new(2);
		sphere.set_transform(&Matrix::translation(5.0, 0.0, 0.0));
		object_hashmap.insert(2, Box::new(sphere));
		group.set_transform(&Matrix::rotation_y(PI / 2.0));
		group_2.set_transform(&Matrix::scaling(1.0, 2.0, 3.0));
		group_2.add_object(2);
		if let Some(object) = object_hashmap.get_mut(&2) {
			object.set_parent(Some(1));
		}
		object_hashmap.insert(1, Box::new(group_2));
		group.add_object(1);
		if let Some(object) = object_hashmap.get_mut(&1) {
			object.set_parent(Some(0));
		}
		object_hashmap.insert(0, Box::new(group));
		let normal = object_hashmap[&2].as_ref().normal_to_world(&Tuple::new_vector(3.0_f64.sqrt() / 3.0, 3.0_f64.sqrt() / 3.0, 3.0_f64.sqrt() / 3.0), &object_hashmap);
		assert!(normal.approx_eq(&Tuple::new_vector(0.2857, 0.4286, -0.8571)));
	}

	#[test]
	fn test_normal_on_child_object() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let mut group = Group::new(0);
		let mut group_2 = Group::new(1);
		let mut sphere = Sphere::new(2);
		sphere.set_transform(&Matrix::translation(5.0, 0.0, 0.0));
		object_hashmap.insert(2, Box::new(sphere));
		group.set_transform(&Matrix::rotation_y(PI / 2.0));
		group_2.set_transform(&Matrix::scaling(1.0, 2.0, 3.0));
		group_2.add_object(2);
		if let Some(object) = object_hashmap.get_mut(&2) {
			object.set_parent(Some(1));
		}
		object_hashmap.insert(1, Box::new(group_2));
		group.add_object(1);
		if let Some(object) = object_hashmap.get_mut(&1) {
			object.set_parent(Some(0));
		}
		object_hashmap.insert(0, Box::new(group));
		let normal = object_hashmap[&2].as_ref().normal_at(&Tuple::new_point(1.7321, 1.1547, -5.5774), &Intersection::new(1.0, 2), &object_hashmap);
		assert!(normal.approx_eq(&Tuple::new_vector(0.2857, 0.4286, -0.8571)), "Normal: {:?}", normal);
	}
}