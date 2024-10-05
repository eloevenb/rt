use crate::point::Point;
use crate::color::Color;

#[derive(Debug, Clone, Copy)]
pub struct PointLight {
	pub position: Point,
	pub intensity: Color,
}

impl PointLight {
	pub fn new(position: Point, intensity: Color) -> PointLight {
		PointLight { position, intensity }
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_light_creation() {
		let light = PointLight::new(Point::new(1.0, 2.0, 3.0), Color::new(1.0, 1.0, 1.0));
		assert_eq!(light.position, Point::new(1.0, 2.0, 3.0));
		assert_eq!(light.intensity, Color::new(1.0, 1.0, 1.0));
	}
}
