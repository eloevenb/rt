use crate::point::Point;
use std::ops::Add;
use std::ops::Sub;
use std::ops::Neg;
use std::ops::Mul;
use std::ops::Div;

#[derive(Debug, Clone, Copy)]
pub struct Vector {
	pub coordinates: [f64; 4]
}

impl Vector {
	pub fn new(x: f64, y: f64, z: f64) -> Self {
		Vector { coordinates: [x, y, z, 0.0] }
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


pub fn is_vector(tuple: [f64; 4]) -> bool {
	tuple[3] == 0.0
}