use crate::point::Point;
use crate::vector::Vector;

pub struct Ray {
	origin: Point,
	direction: Vector,
}

impl Ray {
	pub fn new(origin: Point, direction: Vector) -> Self {
		Self { origin, direction }
	}

	pub fn position(&self, t: f64) -> Point {
		self.origin + self.direction * t
	}

	pub fn get_origin(&self) -> Point {
		self.origin
	}

	pub fn get_direction(&self) -> Vector {
		self.direction
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_ray() {
		let ray = Ray::new(Point::new(1.0, 2.0, 3.0), Vector::new(4.0, 5.0, 6.0));
		assert_eq!(ray.get_origin(), Point::new(1.0, 2.0, 3.0));
		assert_eq!(ray.get_direction(), Vector::new(4.0, 5.0, 6.0));
	}

	#[test]
	fn test_position() {
		let ray = Ray::new(Point::new(2.0, 3.0, 4.0), Vector::new(1.0, 0.0, 0.0));
		assert_eq!(ray.position(0.0), Point::new(2.0, 3.0, 4.0));
		assert_eq!(ray.position(1.0), Point::new(3.0, 3.0, 4.0));
		assert_eq!(ray.position(-1.0), Point::new(1.0, 3.0, 4.0));
		assert_eq!(ray.position(2.5), Point::new(4.5, 3.0, 4.0));
	}
}