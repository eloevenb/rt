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
use std::collections::HashMap;

////////////////////
/// Object Trait ///			
////////////////////

pub trait Object : Debug{
	fn get_transform(&self) -> &Matrix;
	fn set_transform(&mut self, transform: &Matrix);
	fn local_normal_at(&self, local_point: &Tuple) -> Tuple;
	fn get_material(&self) -> &Material;
	fn set_material(&mut self, material: Material);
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
	fn casts_shadow(&self) -> bool;
	fn get_index(&self) -> usize;
	fn set_index(&mut self, index: usize);
}

////////////////////
/// Intersection ///			
////////////////////

#[derive(Debug)]
pub struct Intersection {
	pub t: f64,
	pub object_index: usize,
}

impl Intersection {
	pub fn new(t: f64, object_index: usize) -> Self {
		Self { t, object_index }
	}

	pub fn prepare_computations(
		&self,
		ray: &Ray,
		intersections: &[Intersection],
		objects: &HashMap<usize, Box<dyn Object>>,
	) -> Computations {
		let point = ray.position(self.t);
		let normal = objects[&self.object_index].normal_at(&point);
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
					objects[containers.last().unwrap()].get_material().refractive_index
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
					objects[containers.last().unwrap()].get_material().refractive_index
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
			let n = self.n1 / self.n2; // 1.5 / 1.0
			let sin2_theta = n * n * (1.0 - cos * cos); // 2.25 * ()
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

#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::sphere::Sphere;
	use crate::objects::plane::Plane;

	#[test]
	fn test_hit() {
		let mut object_hashmap = HashMap::new();
		let sphere_index = 0;
		let mut sphere = Sphere::new();
		sphere.set_index(sphere_index);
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
		let mut sphere = Sphere::new();
		sphere.set_index(sphere_index);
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
		let mut sphere = Sphere::new();
		sphere.set_index(sphere_index);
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
		let mut sphere = Sphere::new();
		sphere.set_index(sphere_index);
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
		let mut sphere = Sphere::new();
		sphere.set_index(sphere_index);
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
		let mut plane = Plane::new();
		plane.set_index(plane_index);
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
		let mut a = Sphere::glass();
		a.material.refractive_index = 1.5;
		a.set_index(a_index);
		a.set_transform(&Matrix::scaling(2.0, 2.0, 2.0));
		object_hashmap.insert(a_index, Box::new(a));
		let b_index = 1;
		let mut b = Sphere::glass();
		b.material.refractive_index = 2.0;
		b.set_transform(&Matrix::translation(0.0, 0.0, -0.25));
		b.set_index(b_index);
		object_hashmap.insert(b_index, Box::new(b));
		let c_index = 2;
		let mut c = Sphere::glass();
		c.material.refractive_index = 2.5;
		c.set_transform(&Matrix::translation(0.0, 0.0, 0.25));
		c.set_index(c_index);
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
		let mut shape = Sphere::glass();
		shape.set_index(shape_index);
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
		let mut shape = Sphere::glass();
		shape.set_index(shape_index);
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
		let mut shape = Sphere::glass();
		shape.set_index(shape_index);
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
		let mut shape = Sphere::glass();
		shape.set_index(shape_index);
		object_hashmap.insert(shape_index, Box::new(shape));
		let r = Ray::new(Tuple::new_point(0.0, 0.99, -2.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = [
			Intersection::new(1.8589, shape_index),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections, &object_hashmap);
		let reflectance = comps.schlick();
		assert!((reflectance - 0.48873).abs() < EPSILON);
	}
}