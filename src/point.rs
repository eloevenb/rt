use crate::vector::Vector;
use std::ops::Add;
use std::ops::Sub;
use std::ops::Neg;

#[derive(Debug, Clone, Copy)]
pub struct Point {
	pub coordinates: [f64; 4]
}

impl Point {
	pub fn new(x: f64, y: f64, z: f64) -> Self {
		Point { coordinates: [x, y, z, 1.0] }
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