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
}

////////////////////
/// Intersection ///			
////////////////////

#[derive(Debug)]
pub struct Intersection<'a> {
	pub t: f64,
	pub object: &'a dyn Object,
}

impl<'a> Intersection<'a> {
	pub fn new(t: f64, object: &'a dyn Object) -> Self {
		Self { t, object }
	}

	pub fn prepare_computations(&self, ray: &Ray, intersections: &[Intersection<'a>]) -> Computations {
		let point = ray.position(self.t);
		let normal = self.object.normal_at(&point);
		let eye = -ray.direction.clone();
		let inside = normal.dot(&eye) < 0.0;
		let normal = if inside { -normal } else { normal };
		let over_point = point.clone() + normal.clone() * EPSILON;
		let under_point = point.clone() - normal.clone() * EPSILON;
		let reflectv = ray.direction.reflect(&normal);
		let mut containers: Vec<&'a dyn Object> = Vec::new();
		let mut n1 = 1.0;
		let mut n2 = 1.0;


		for i in 0..intersections.len() {
			if &intersections[i] == self {
				n1 = if containers.is_empty() {
					1.0
				} else {
					containers.last().unwrap().get_material().refractive_index
				};
			}

			if let Some(index) = containers.iter().position(|&obj| std::ptr::addr_eq(obj, intersections[i].object)) {
				containers.remove(index);
			} else {
				containers.push(intersections[i].object);
			}

			if &intersections[i] == self {
				n2 = if containers.is_empty() {
					1.0
				} else {
					containers.last().unwrap().get_material().refractive_index
				};
				break;
			}
		}
		Computations::new(self.t, self.object, point, eye, normal, inside, over_point, under_point, reflectv, n1, n2)
	}
}

impl<'a> PartialEq for Intersection<'a> {
	fn eq(&self, other: &Self) -> bool {
		self.t == other.t && std::ptr::addr_eq(self.object, other.object)
	}
}

/**
 *  Returns the first hit of the intersection array (if there is one), else -> None
 */
pub fn hit<'a>(intersections: &'a [Intersection]) -> Option<&'a Intersection<'a>> {
	intersections.iter().filter(|i| i.t >= 0.0).min_by(|a, b| a.t.partial_cmp(&b.t).unwrap())
}


////////////////////
/// Computations ///			
////////////////////

#[derive(Debug)]
pub struct Computations<'a> {
	pub t: f64,
	pub object: &'a dyn Object,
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

impl<'a> Computations<'a> {
	pub fn new(t: f64, object: &'a dyn Object, point: Tuple, eye_vector: Tuple, normal_vector: Tuple, inside: bool, over_point: Tuple, under_point: Tuple, reflectv: Tuple, n1: f64, n2: f64) -> Self {
		Self { t, object, point, eye_vector, normal_vector, inside, over_point, under_point, reflectv, n1, n2 }
	}

	pub fn schlick(&self) -> f64 {
		let mut cos = self.eye_vector.dot(&self.normal_vector);
		if self.n1 > self.n2 {
			let n = self.n1 / self.n2;
			let sin2_theta = n * n * (1.0 - cos * cos);
			if sin2_theta > 1.0 {
				1.0
			} else {
				let cos_theta = (1.0 - sin2_theta).sqrt();
				cos = cos_theta;
				let r0 = ((self.n1 - self.n2) / (self.n1 + self.n2)).powi(2);
				r0 + (1.0 - r0) * (1.0 - cos).powi(5)
			}
		} else {
			let r0 = ((self.n2 - self.n1) / (self.n1 + self.n2)).powi(2);
			r0 + (1.0 - r0) * (1.0 - cos).powi(5)
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::sphere::Sphere;
	use crate::objects::plane::Plane;

	#[test]
	fn test_hit() {
		let sphere = Sphere::new();
		let intersections = vec![
			Intersection::new(4.0, &sphere),
			Intersection::new(6.0, &sphere),
		];
		assert_eq!(hit(&intersections), Some(&Intersection::new(4.0, &sphere)));
	}

	#[test]
	fn test_hit_with_negative_t() {
		let sphere = Sphere::new();
		let intersections = vec![
			Intersection::new(-1.0, &sphere),
			Intersection::new(1.0, &sphere),
		];
		assert_eq!(hit(&intersections), Some(&Intersection::new(1.0, &sphere)));
	}
	
	#[test]
	fn test_hit_with_all_negative_t() {
		let sphere = Sphere::new();
		let intersections = vec![
			Intersection::new(-2.0, &sphere),
			Intersection::new(-1.0, &sphere),
		];
		assert_eq!(hit(&intersections), None);
	}

	#[test]
	fn test_prepare_computations_outside_intersection() {
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let shape = Sphere::new();
		let i = Intersection::new(4.0, &shape);
		let comps = i.prepare_computations(&ray, &[]);
		assert_eq!(comps.t, 4.0);
		assert!(std::ptr::addr_eq(comps.object, &shape));
		assert_eq!(comps.point, Tuple::new_point(0.0, 0.0, -1.0));
		assert_eq!(comps.eye_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.normal_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.inside, false);
	}

	#[test]
	fn test_prepare_computations_inside_intersection() {
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let shape = Sphere::new();
		let i = Intersection::new(1.0, &shape);
		let comps = i.prepare_computations(&ray, &[]);
		assert_eq!(comps.inside, true);
		assert_eq!(comps.eye_vector, Tuple::new_vector(0.0, 0.0, -1.0));
		assert_eq!(comps.point, Tuple::new_point(0.0, 0.0, 1.0));
		assert_eq!(comps.normal_vector, Tuple::new_vector(0.0, 0.0, -1.0));
	}

	#[test]
	fn test_prepare_computations_reflect_vector() {
		let shape = Plane::new();
		let r = Ray::new(Tuple::new_point(0.0, 1.0, -1.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let i = Intersection::new(2.0_f64.sqrt(), &shape);
		let comps = i.prepare_computations(&r, &[]);
		assert!(comps.reflectv.approx_eq(&Tuple::new_vector(0.0, 2.0_f64.sqrt() / 2.0, 2.0_f64.sqrt() / 2.0)));
	}

	#[test]
	fn test_find_n1_and_n2_at_intersections() {
		let mut a = Sphere::glass();
		let mut b = Sphere::glass();
		let mut c = Sphere::glass();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -4.0), Tuple::new_vector(0.0, 0.0, 1.0));
	
		a.set_transform(&Matrix::scaling(2.0, 2.0, 2.0));
		b.set_transform(&Matrix::translation(0.0, 0.0, -0.25));
		c.set_transform(&Matrix::translation(0.0, 0.0, 0.25));

		a.material.refractive_index = 1.5;
		b.material.refractive_index = 2.0;
		c.material.refractive_index = 2.5;

		let intersections = [
			Intersection::new(2.0, &a),
			Intersection::new(2.75, &b),
			Intersection::new(3.25, &c),
			Intersection::new(4.75, &b),
			Intersection::new(5.25, &c),
			Intersection::new(6.0, &a),
		];

		let n1_array = [1.0, 1.5, 2.0, 2.5, 2.5, 1.5];
		let n2_array = [1.5, 2.0, 2.5, 2.5, 1.5, 1.0];

		for i in 0..intersections.len() {
			let comps = intersections[i].prepare_computations(&r, &intersections);
			println!("comps: {:?}", comps);
			assert!((comps.n1 - n1_array[i]).abs() < EPSILON);
			assert!((comps.n2 - n2_array[i]).abs() < EPSILON);
		}
	}

	#[test]
	fn test_under_point() {
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut shape = Sphere::glass();
		shape.set_transform(&Matrix::translation(0.0, 0.0, 1.0));
		let intersections = [
			Intersection::new(5.0, &shape),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections);
		assert!(comps.under_point.z() > EPSILON / 2.0);
		assert!(comps.point.z() < comps.under_point.z());
	}

	#[test]
	fn test_schlick_total_internal_reflection() {
		let shape = Sphere::glass();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 2.0_f64.sqrt() / 2.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let intersections = [
			Intersection::new(-(2.0_f64.sqrt() / 2.0), &shape),
			Intersection::new(2.0_f64.sqrt() / 2.0, &shape),
		];
		let comps = intersections[1].prepare_computations(&r, &intersections);
		let reflectance = comps.schlick();
		assert_eq!(reflectance, 1.0);
	}

	#[test]
	fn test_schlick_perpendicular_angle() {
		let shape = Sphere::glass();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let intersections = [
			Intersection::new(-1.0, &shape),
			Intersection::new(1.0, &shape),
		];
		let comps = intersections[1].prepare_computations(&r, &intersections);
		let reflectance = comps.schlick();
		assert!((reflectance - 0.04).abs() < EPSILON);
	}

	#[test]
	fn test_schlick_small_angle() {
		let shape = Sphere::glass();
		let r = Ray::new(Tuple::new_point(0.0, 0.99, -2.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = [
			Intersection::new(1.8589, &shape),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections);
		let reflectance = comps.schlick();
		assert!((reflectance - 0.48873).abs() < EPSILON);
	}
}
