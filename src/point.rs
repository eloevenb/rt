use crate::vector::Vector;
use std::ops::Add;
use std::ops::Sub;
use std::ops::Neg;
use crate::constants::{POINT_W, EPSILON};
use std::cmp::PartialEq;

#[derive(Debug, Clone, Copy)]
pub struct Point {
	pub coordinates: [f64; 4]
}

impl Point {
	pub fn new(x: f64, y: f64, z: f64) -> Self {
		Point { coordinates: [x, y, z, POINT_W] }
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

impl PartialEq for Point {
	fn eq(&self, other: &Self) -> bool {
		(self.x() - other.x()).abs() < EPSILON &&
		(self.y() - other.y()).abs() < EPSILON &&
		(self.z() - other.z()).abs() < EPSILON
	}
}

impl Add<Vector> for Point {
	type Output = Point;

	fn add(self, other: Vector) -> Point {
		Point::new(
			self.x() + other.x(),
			self.y() + other.y(),
			self.z() + other.z()
		)
	}
}

impl Sub<Vector> for Point {
	type Output = Point;

	fn sub(self, other: Vector) -> Self::Output {
		Point::new(
			self.x() - other.x(),
			self.y() - other.y(),
			self.z() - other.z()
		)
	}
}

impl Sub<Point> for Point {
	type Output = Vector;

	fn sub(self, other: Point) -> Self::Output {
		Vector::new(
			self.x() - other.x(),
			self.y() - other.y(),
			self.z() - other.z()
		)
	}
}

impl Neg for Point {
	type Output = Point;

	fn neg(self) -> Self::Output {
		Point::new(
			-self.x(),
			-self.y(),
			-self.z()
		)
	}
}

pub fn is_point(tuple: [f64; 4]) -> bool {
	tuple[3] == 1.0
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::vector::{Vector, is_vector};

	#[test]
	fn test_point_new() {
		let point = Point::new(1.0, 2.0, 3.0);
		assert_eq!(point.x(), 1.0);
		assert_eq!(point.y(), 2.0);
		assert_eq!(point.z(), 3.0);
		assert_eq!(point.w(), 1.0);
	}

	#[test]
	fn test_point_is_a_point() {
		let point = Point::new(1.0, 2.0, 3.0);
		assert!(is_point(point.coordinates));
	}

	#[test]
	fn test_point_is_not_a_vector() {
		let point = Point::new(1.0, 2.0, 3.0);
		assert!(!is_vector(point.coordinates));
	}

	#[test]
	fn test_point_coordinates() {
		let point = Point::new(1.0, 2.0, 3.0);
		assert_eq!(point.x(), 1.0);
		assert_eq!(point.y(), 2.0);
		assert_eq!(point.z(), 3.0);
	}

	#[test]
	fn test_add_point_and_vector() {
		let point = Point::new(1.0, 2.0, 3.0);
		let vector = Vector::new(4.0, 5.0, 6.0);
		let result = point + vector;
		assert_eq!(result.x(), 5.0);
		assert_eq!(result.y(), 7.0);
		assert_eq!(result.z(), 9.0);
	}

	#[test]
	fn test_sub_point_and_vector() {
		let point = Point::new(1.0, 2.0, 3.0);
		let vector = Vector::new(4.0, 5.0, 6.0);
		let result = point - vector;
		assert_eq!(result.x(), -3.0);
		assert_eq!(result.y(), -3.0);
		assert_eq!(result.z(), -3.0);
	}

	#[test]
	fn test_sub_point_and_point() {
		let point1 = Point::new(1.0, 2.0, 3.0);
		let point2 = Point::new(4.0, 5.0, 6.0);
		let result = point1 - point2;
		assert_eq!(result.x(), -3.0);
		assert_eq!(result.y(), -3.0);
		assert_eq!(result.z(), -3.0);
		assert!(is_vector(result.coordinates));
	}

	#[test]
	fn test_negate_point() {
		let point = Point::new(1.0, 2.0, 3.0);
		let result = -point;
		assert_eq!(result.x(), -1.0);
		assert_eq!(result.y(), -2.0);
		assert_eq!(result.z(), -3.0);
	}
}