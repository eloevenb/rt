use crate::point::Point;
use crate::ray::Ray;
use crate::intersection::{Intersection, intersections};
use crate::object::Object;
use std::cmp::PartialEq;
use crate::matrix::Matrix;
use crate::vector::Vector;
use crate::material::Material;

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
	center: Point,
	radius: f64,
	transform: Matrix,
	material: Material,
}

impl Sphere {
	pub fn new() -> Self {
		Self { center: Point::new(0.0, 0.0, 0.0), radius: 1.0, transform: Matrix::identity(4, 4), material: Material::new() }
	}

	pub fn get_center(&self) -> Point {
		self.center
	}

	pub fn get_radius(&self) -> f64 {
		self.radius
	}

	pub fn intersects(&self, ray: &Ray) -> Vec<Intersection<'_, Sphere>> {
		let ray = ray.transform(self.get_transform().inverse());
		let sphere_to_ray = ray.get_origin() - self.get_center();
		let a = ray.get_direction().dot(&ray.get_direction());
		let b = 2.0 * ray.get_direction().dot(&sphere_to_ray);
		let c = sphere_to_ray.dot(&sphere_to_ray) - self.get_radius() * self.get_radius();
		let discriminant = b * b - 4.0 * a * c;
		if discriminant < 0.0 {
			vec![]
		} else {
			let t1 = (-b - discriminant.sqrt()) / (2.0 * a);
			let t2 = (-b + discriminant.sqrt()) / (2.0 * a);
			intersections(&[Intersection::new(t1, self), Intersection::new(t2, self)])
		}
	}
}

impl Object for Sphere {
	fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_, Sphere>> {
		self.intersects(ray)
	}
	fn get_transform(&self) -> &Matrix {
		&self.transform
	}
	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}
	fn get_normal(&self, point: &Point) -> Vector {
		let inverse_transform = self.get_transform().inverse();
		let object_point = inverse_transform * *point;
		let object_normal = object_point - Point::new(0.0, 0.0, 0.0);
		let world_normal = inverse_transform.transpose() * object_normal;
		world_normal.normalize()
	}
	fn get_material(&self) -> &Material {
		&self.material
	}
	fn set_material(&mut self, material: &Material) {
		self.material = material.clone();
	}
}

impl PartialEq for Sphere {
	fn eq(&self, other: &Self) -> bool {
		self.center == other.center && self.radius == other.radius
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::vector::Vector;
	use std::f64::consts::PI;

	#[test]
	fn test_sphere() {
		let sphere = Sphere::new();
		assert_eq!(sphere.get_center(), Point::new(0.0, 0.0, 0.0));
		assert_eq!(sphere.get_radius(), 1.0);
	}

	#[test]
	fn test_intersect() {
		let sphere = Sphere::new();
		let ray = Ray::new(Point::new(0.0, 0.0, -5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), 4.0);
		assert_eq!(intersections[1].get_t(), 6.0);
		assert_eq!(intersections[0].get_object(), &sphere);
		assert_eq!(intersections[1].get_object(), &sphere);
	}

	#[test]
	fn test_intersect_tangent() {
		let sphere = Sphere::new();
		let ray = Ray::new(Point::new(0.0, 1.0, -5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), 5.0);
		assert_eq!(intersections[1].get_t(), 5.0);
		assert_eq!(intersections[0].get_object(), &sphere);
		assert_eq!(intersections[1].get_object(), &sphere);
	}

	#[test]
	fn test_intersect_miss() {
		let sphere = Sphere::new();
		let ray = Ray::new(Point::new(0.0, 2.0, -5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 0);
	}

	#[test]
	fn test_intersect_inside() {
		let sphere = Sphere::new();
		let ray = Ray::new(Point::new(0.0, 0.0, 0.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), -1.0);
		assert_eq!(intersections[1].get_t(), 1.0);
		assert_eq!(intersections[0].get_object(), &sphere);
		assert_eq!(intersections[1].get_object(), &sphere);
	}

	#[test]
	fn test_intersect_behind() {
		let sphere = Sphere::new();
		let ray = Ray::new(Point::new(0.0, 0.0, 5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), -6.0);
		assert_eq!(intersections[1].get_t(), -4.0);
		assert_eq!(intersections[0].get_object(), &sphere);
		assert_eq!(intersections[1].get_object(), &sphere);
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
		let ray = Ray::new(Point::new(0.0, 0.0, -5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), 3.0);
		assert_eq!(intersections[1].get_t(), 7.0);
	}

	#[test]
	fn test_intersect_translated() {
		let mut sphere = Sphere::new();
		let transform = Matrix::translation(5.0, 0.0, 0.0);
		sphere.set_transform(&transform);
		let ray = Ray::new(Point::new(0.0, 0.0, -5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 0);
	}

	#[test]
	fn test_normal_x() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Point::new(1.0, 0.0, 0.0));
		assert_eq!(normal, Vector::new(1.0, 0.0, 0.0));
	}

	#[test]
	fn test_normal_y() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Point::new(0.0, 1.0, 0.0));
		assert_eq!(normal, Vector::new(0.0, 1.0, 0.0));
	}

	#[test]
	fn test_normal_z() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Point::new(0.0, 0.0, 1.0));
		assert_eq!(normal, Vector::new(0.0, 0.0, 1.0));
	}

	#[test]
	fn test_normal_non_axial() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Point::new(0.0, 0.7071, 0.7071));
		assert_eq!(normal, Vector::new(0.0, 0.7071, 0.7071));
	}

	#[test]
	fn test_normal_is_normalized() {
		let sphere = Sphere::new();
		let normal = sphere.get_normal(&Point::new(0.0, 0.7071, 0.7071));
		assert_eq!(normal, normal.normalize());
	}

	#[test]
	fn test_normal_on_translated_sphere() {
		let mut sphere = Sphere::new();
		let transform = Matrix::translation(0.0, 1.0, 0.0);
		sphere.set_transform(&transform);
		let normal = sphere.get_normal(&Point::new(0.0, 1.7071, 0.7071));
		assert_eq!(normal, Vector::new(0.0, 0.7071, 0.7071));
	}

	#[test]
	fn test_normal_on_transformed_sphere() {
		let mut sphere = Sphere::new();
		let transform = Matrix::scaling(1.0, 0.5, 1.0) * Matrix::rotation_z(PI / 5.0);
		sphere.set_transform(&transform);
		let normal = sphere.get_normal(&Point::new(0.0, 2.0_f64.sqrt() / 2.0, 2.0_f64.sqrt() / 2.0));
		assert_eq!(normal, Vector::new(0.0, 0.97014, 0.24254));
	}

	#[test]
	fn test_material() {
		let mut sphere = Sphere::new();
		let material = Material::new();
		sphere.set_material(&material);
		assert_eq!(sphere.get_material(), &material);
	}
}
