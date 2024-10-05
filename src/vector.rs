use crate::point::Point;
use std::ops::Add;
use std::ops::Sub;
use std::ops::Neg;
use std::ops::Mul;
use std::ops::Div;
use crate::constants::{VECTOR_W, EPSILON};
use std::cmp::PartialEq;

#[derive(Debug, Clone, Copy)]
pub struct Vector {
	pub coordinates: [f64; 4]
}

impl Vector {
	pub fn new(x: f64, y: f64, z: f64) -> Self {
		Vector { coordinates: [x, y, z, VECTOR_W] }
	}

	pub fn from_points(start: Point, end: Point) -> Self {
		Vector::new(
			end.x() - start.x(),
			end.y() - start.y(),
			end.z() - start.z()
		)
	}

	pub fn magnitude(&self) -> f64 {
		(self.x().powi(2) + self.y().powi(2) + self.z().powi(2)).sqrt()
	}

	pub fn normalize(&self) -> Self {
		let magnitude = self.magnitude();
		Vector::new(
			self.x() / magnitude,
			self.y() / magnitude,
			self.z() / magnitude
		)
	}

	pub fn dot(&self, other: &Vector) -> f64 {
		self.x() * other.x() + self.y() * other.y() + self.z() * other.z()
	}

	pub fn cross(&self, other: &Vector) -> Vector {
		Vector::new(
			self.y() * other.z() - self.z() * other.y(),
			self.z() * other.x() - self.x() * other.z(),
			self.x() * other.y() - self.y() * other.x()
		)
	}

	pub fn rotate(&self, angle: f64) -> Vector {
		Vector::new(
			self.x() * angle.cos() - self.y() * angle.sin(),
			self.x() * angle.sin() + self.y() * angle.cos(),
			self.z()
		)
	}

	pub fn reflect(&self, normal: &Vector) -> Vector {
		*self - *normal * 2.0 * self.dot(normal)
	}

	pub fn x(&self) -> f64 {
		self.coordinates[0]
	}

	pub fn y(&self) -> f64 {
		self.coordinates[1]
	}

	pub fn z(&self) -> f64 {
		self.coordinates[2]
	}

	pub fn w(&self) -> f64 {
		self.coordinates[3]
	}
}

impl Add<Point> for Vector {
	type Output = Point;

	fn add(self, other: Point) -> Self::Output {
		Point::new(
			self.x() + other.x(),
			self.y() + other.y(),
			self.z() + other.z()
		)
	}
}

impl Sub<Point> for Vector {
	type Output = Point;

	fn sub(self, other: Point) -> Self::Output {
		Point::new(
			self.x() - other.x(),
			self.y() - other.y(),
			self.z() - other.z()
		)
	}
}

impl Sub<Vector> for Vector {
	type Output = Vector;

	fn sub(self, other: Vector) -> Self::Output {
		Vector::new(
			self.x() - other.x(),
			self.y() - other.y(),
			self.z() - other.z()
		)
	}
}

impl Add<Vector> for Vector {
	type Output = Vector;

	fn add(self, other: Vector) -> Self::Output {
		Vector::new(
			self.x() + other.x(),
			self.y() + other.y(),
			self.z() + other.z()
		)
	}
}

impl Neg for Vector {
	type Output = Vector;

	fn neg(self) -> Self::Output {
		Vector::new(
			-self.x(),
			-self.y(),
			-self.z()
		)
	}
}

impl Mul<f64> for Vector {
	type Output = Vector;

	fn mul(self, scalar: f64) -> Self::Output {
		Vector::new(
			self.x() * scalar,
			self.y() * scalar,
			self.z() * scalar
		)
	}
}

impl Div<f64> for Vector {
	type Output = Vector;

	fn div(self, scalar: f64) -> Self::Output {
		Vector::new(
			self.x() / scalar,
			self.y() / scalar,
			self.z() / scalar
		)
	}
}

impl PartialEq for Vector {
	fn eq(&self, other: &Self) -> bool {
		(self.x() - other.x()).abs() < EPSILON &&
		(self.y() - other.y()).abs() < EPSILON &&
		(self.z() - other.z()).abs() < EPSILON
	}
}

pub fn is_vector(tuple: [f64; 4]) -> bool {
	tuple[3] == 0.0
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::point::{Point, is_point};

	#[test]
	fn test_vector_is_a_vector() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		assert!(is_vector(vector.coordinates));
	}

	#[test]
	fn test_vector_is_not_a_point() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		assert!(!is_point(vector.coordinates));
	}

	#[test]
	fn test_vector_coordinates() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		assert_eq!(vector.x(), 1.0);
		assert_eq!(vector.y(), 2.0);
		assert_eq!(vector.z(), 3.0);
	}

	#[test]
	fn test_add_vector_and_point() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		let point = Point::new(4.0, 5.0, 6.0);
		let result = vector + point;
		assert_eq!(result.x(), 5.0);
		assert_eq!(result.y(), 7.0);
		assert_eq!(result.z(), 9.0);
	}

	#[test]
	fn test_sub_vector_and_point() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		let point = Point::new(4.0, 5.0, 6.0);
		let result = vector - point;
		assert_eq!(result.x(), -3.0);
		assert_eq!(result.y(), -3.0);
		assert_eq!(result.z(), -3.0);
	}

	#[test]
	fn test_sub_vector_and_vector() {
		let vector1 = Vector::new(1.0, 2.0, 3.0);
		let vector2 = Vector::new(4.0, 5.0, 6.0);
		let result = vector1 - vector2;
		assert_eq!(result.x(), -3.0);
		assert_eq!(result.y(), -3.0);
		assert_eq!(result.z(), -3.0);
	}

	#[test]
	fn test_negate_vector() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		let result = -vector;
		assert_eq!(result.x(), -1.0);
		assert_eq!(result.y(), -2.0);
		assert_eq!(result.z(), -3.0);
	}

	#[test]
	fn test_mul_vector_by_scalar() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		let scalar = 2.0;
		let result = vector * scalar;
		assert_eq!(result.x(), 2.0);
		assert_eq!(result.y(), 4.0);
		assert_eq!(result.z(), 6.0);
	}

	#[test]
	fn test_div_vector_by_scalar() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		let scalar = 2.0;
		let result = vector / scalar;
		assert_eq!(result.x(), 0.5);
		assert_eq!(result.y(), 1.0);
		assert_eq!(result.z(), 1.5);
	}

	#[test]
	fn test_vector_magnitude() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		assert_eq!(vector.magnitude(), (1.0_f64 * 1.0 + 2.0 * 2.0 + 3.0 * 3.0).sqrt());
	}

	#[test]
	fn test_vector_normalization() {
		let vector = Vector::new(1.0, 2.0, 3.0);
		let normalized = vector.normalize();
		assert_eq!(normalized.magnitude(), 1.0);
	}

	#[test]
	fn test_vector_dot_product() {
		let vector1 = Vector::new(1.0, 2.0, 3.0);
		let vector2 = Vector::new(4.0, 5.0, 6.0);
		assert_eq!(vector1.dot(&vector2), 32.0);
	}

	#[test]
	fn test_vector_cross_product() {
		let vector1 = Vector::new(1.0, 2.0, 3.0);
		let vector2 = Vector::new(4.0, 5.0, 6.0);
		let result = vector1.cross(&vector2);
		assert_eq!(result.x(), -3.0);
		assert_eq!(result.y(), 6.0);
		assert_eq!(result.z(), -3.0);
	}

	#[test]
	fn test_vector_reflect() {
		let vector = Vector::new(1.0, -1.0, 0.0);
		let normal = Vector::new(0.0, 1.0, 0.0);
		let result = vector.reflect(&normal);
		assert_eq!(result.x(), 1.0);
		assert_eq!(result.y(), 1.0);
		assert_eq!(result.z(), 0.0);
	}

	#[test]
	fn test_vector_reflect_slanted_surface() {
		let vector = Vector::new(0.0, -1.0, 0.0);
		let normal = Vector::new((2.0_f64).sqrt() / 2.0, (2.0_f64).sqrt() / 2.0, 0.0);
		let result = vector.reflect(&normal);
		assert_eq!(result, Vector::new(1.0, 0.0, 0.0));
	}
}
