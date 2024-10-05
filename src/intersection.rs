use crate::ray::Ray;

#[derive(Clone)]
pub struct Intersection<'a, T: Intersectable + Clone> {
	t: f64,
	object: &'a T,
}

impl<'a, T: Intersectable + Clone> Intersection<'a, T> {
	pub fn new(t: f64, object: &'a T) -> Self {
		Self { t, object }
	}

	pub fn get_t(&self) -> f64 {
		self.t
	}

	pub fn get_object(&self) -> &T {
		self.object
	}
}


pub fn intersections<'a, T: Intersectable + Clone>(
	intersections: &[Intersection<'a, T>],
) -> Vec<Intersection<'a, T>> {
	intersections.to_vec()
}

pub trait Intersectable: Clone {
	fn intersect(&self, ray: &Ray) -> Vec<Intersection<'_, Self>>
	where
		Self: Sized;
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::sphere::Sphere;
	use crate::point::Point;

	#[test]
	fn test_intersection() {
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
		let intersection = Intersection::new(3.5, &sphere);
		assert_eq!(intersection.get_t(), 3.5);
		assert_eq!(intersection.get_object(), &sphere);
	}

	#[test]
	fn test_aggregate() {
		let sphere = Sphere::new(Point::new(0.0, 0.0, 0.0), 1.0);
		let intersection_1 = Intersection::new(1.0, &sphere);
		let intersection_2 = Intersection::new(2.0, &sphere);
		let intersections = intersections(&[intersection_1, intersection_2]);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), 1.0);
		assert_eq!(intersections[1].get_t(), 2.0);
	}
}
