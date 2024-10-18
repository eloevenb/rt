use crate::tuple::Tuple;
use crate::ray::Ray;
use crate::object::{Object, Intersection};
use crate::matrix::Matrix;
use crate::material::Material;
#[derive(Clone, Copy, Debug)]
pub struct Sphere {
	pub transform: Matrix,
	pub material: Material,
}

impl Sphere {
	pub fn new() -> Self {
		Self { transform: Matrix::identity(4, 4), material: Material::new() }
	}
}

impl Object for Sphere {
	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn get_transform_mut(&mut self) -> &mut Matrix {
		&mut self.transform
	}

	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}

	fn get_normal(&self, point: &Tuple) -> Tuple {
		let inverse_transform = self.get_transform().inverse();
		let object_point = inverse_transform.clone() * point.clone();
		let object_normal = object_point - Tuple::new_point(0.0, 0.0, 0.0);
		let world_normal = inverse_transform.clone().transpose() * object_normal;
		world_normal.normalize()
	}

	fn get_material(&self) -> &Material {
		&self.material
	}

	fn get_material_mut(&mut self) -> &mut Material {
		&mut self.material
	}

	fn set_material(&mut self, material: &Material) {
		self.material = material.clone();
	}

	fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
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
			let i1 = Intersection::new(t1, self);
			let i2 = Intersection::new(t2, self);
			vec![i1, i2]
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::f64::consts::PI;

	#[test]
	fn test_sphere() {
		let sphere = Sphere::new();
		assert_eq!(sphere.get_transform(), &Matrix::identity(4, 4));
	}

	#[test]
	fn test_intersect() {
		let sphere = Sphere::new();
		let direction = Tuple::new_vector(0.0, 0.0, 1.0);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), direction.clone());
		assert_eq!(
			sphere.intersect(&ray),
			vec![
				Intersection::new(4.0, &sphere),
				Intersection::new(6.0, &sphere)
			]
		);
	}

	#[test]
	fn test_intersect_tangent() {
		let sphere = Sphere::new();
		let intersections = sphere.intersect(&Ray::new(Tuple::new_point(0.0, 1.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0)));
		assert_eq!(
			intersections,
			vec![
				Intersection::new(5.0, &sphere),
				Intersection::new(5.0, &sphere)
			]
		)
	}

	#[test]
	fn test_intersect_miss() {
		let sphere = Sphere::new();
		let ray = Ray::new(Tuple::new_point(0.0, 2.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray);
		assert_eq!(intersections.len(), 0);
	}

	#[test]
	fn test_intersect_inside() {
		let sphere = Sphere::new();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray);
		assert_eq!(intersections, vec![
			Intersection::new(-1.0, &sphere),
			Intersection::new(1.0, &sphere)
		])
	}

	#[test]
	fn test_intersect_behind() {
		let sphere = Sphere::new();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray);
		assert_eq!(intersections, vec![
			Intersection::new(-6.0, &sphere),
			Intersection::new(-4.0, &sphere)
		])
	}

	#[test]
	fn test_transform() {
		let mut sphere = Sphere::new();
		let transform = Matrix::translation(2.0, 3.0, 4.0);
		sphere.set_transform(&transform);
		assert_eq!(sphere.get_transform(), &transform);
	}

	#[test]
	fn test_intersect_scaled() {
		let mut sphere = Sphere::new();
		let transform = Matrix::scaling(2.0, 2.0, 2.0);
		sphere.set_transform(&transform);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray);
		assert_eq!(intersections, vec![
			Intersection::new(3.0, &sphere),
			Intersection::new(7.0, &sphere)
		])
	}

	#[test]
	fn test_intersect_translated() {
		let mut sphere = Sphere::new();
		let transform = Matrix::translation(5.0, 0.0, 0.0);
		sphere.set_transform(&transform);
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = sphere.intersect(&ray);
		assert_eq!(intersections, vec![])
	}

	#[test]
	fn test_normal_x() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Tuple::new_point(1.0, 0.0, 0.0));
		assert!((normal).approx_eq(&Tuple::new_vector(1.0, 0.0, 0.0)));
	}

	#[test]
	fn test_normal_y() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Tuple::new_point(0.0, 1.0, 0.0));
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 1.0, 0.0)));
	}

	#[test]
	fn test_normal_z() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Tuple::new_point(0.0, 0.0, 1.0));
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.0, 1.0)));
	}

	#[test]
	fn test_normal_non_axial() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Tuple::new_point(0.0, 0.7071, 0.7071));
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.7071, 0.7071)));
	}

	#[test]
	fn test_normal_is_normalized() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Tuple::new_point(0.0, 0.7071, 0.7071));
		assert!((normal).approx_eq(&normal.normalize()));
	}

	#[test]
	fn test_normal_on_translated_sphere() {
		let mut sphere = Sphere::new();
		let transform = Matrix::translation(0.0, 1.0, 0.0);
		sphere.set_transform(&transform);
		let normal = sphere.get_normal(&Tuple::new_point(0.0, 1.7071, -0.7071));
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.7071, -0.7071)));
	}

	#[test]
	fn test_normal_on_transformed_sphere() {
		let mut sphere = Sphere::new();
		let transform = Matrix::scaling(1.0, 0.5, 1.0) * Matrix::rotation_z(PI / 5.0);
		sphere.set_transform(&transform);
		let normal = sphere.get_normal(&Tuple::new_point(0.0, 2.0_f64.sqrt() / 2.0, 2.0_f64.sqrt() / 2.0));
		assert!((normal).approx_eq(&Tuple::new_vector(0.0, 0.97014, 0.24254)));
	}

	#[test]
	fn test_material() {
		let mut sphere = Sphere::new();
		let material = Material::new();
		sphere.set_material(&material);
		assert_eq!(sphere.get_material(), &material);
	}
}
