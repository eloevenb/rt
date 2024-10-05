use crate::point::Point;
use crate::ray::Ray;
use crate::intersection::{Intersection, Intersectable, intersections};
use std::cmp::PartialEq;

#[derive(Clone, Copy, Debug)]
pub struct Sphere {
	center: Point,
	radius: f64,
}

impl Sphere {
	pub fn new(center: Point, radius: f64) -> Self {
		Self { center, radius }
	}

	pub fn get_center(&self) -> Point {
		self.center
	}

	pub fn get_radius(&self) -> f64 {
		self.radius
	}

	pub fn intersects(&self, ray: &Ray) -> Vec<Intersection<'_, Sphere>> {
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

impl Intersectable for Sphere {
	fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_, Sphere>> {
		self.intersects(ray)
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

	#[test]
	fn test_sphere() {
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
		assert_eq!(sphere.get_center(), Point::new(0.0, 0.0, 0.0));
		assert_eq!(sphere.get_radius(), 1.0);
	}

	#[test]
	fn test_intersect() {
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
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
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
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
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
		let ray = Ray::new(Point::new(0.0, 2.0, -5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 0);
	}

	#[test]
	fn test_intersect_inside() {
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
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
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
		let ray = Ray::new(Point::new(0.0, 0.0, 5.0), Vector::new(0.0, 0.0, 1.0));
		let intersections = sphere.intersects(&ray);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), -6.0);
		assert_eq!(intersections[1].get_t(), -4.0);
		assert_eq!(intersections[0].get_object(), &sphere);
		assert_eq!(intersections[1].get_object(), &sphere);
	}
}
