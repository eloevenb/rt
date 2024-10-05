use crate::point::Point;
use crate::vector::Vector;
use crate::matrix::Matrix;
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

	pub fn transform(&self, transform: Matrix) -> Self {
		Self {
			origin: transform * self.origin,
			direction: transform * self.direction,
		}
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

	#[test]
	fn test_translate_ray() {
		let ray = Ray::new(Point::new(1.0, 2.0, 3.0), Vector::new(0.0, 1.0, 0.0));
		let transform = Matrix::translation(3.0, 4.0, 5.0);
		let ray2 = ray.transform(transform);
		assert_eq!(ray2.get_origin(), Point::new(4.0, 6.0, 8.0));
		assert_eq!(ray2.get_direction(), Vector::new(0.0, 1.0, 0.0));
	}

	#[test]
	fn test_scale_ray() {
		let ray = Ray::new(Point::new(1.0, 2.0, 3.0), Vector::new(0.0, 1.0, 0.0));
		let transform = Matrix::scaling(2.0, 3.0, 4.0);
		let ray2 = ray.transform(transform);
		assert_eq!(ray2.get_origin(), Point::new(2.0, 6.0, 12.0));
		assert_eq!(ray2.get_direction(), Vector::new(0.0, 3.0, 0.0));
	}
}
