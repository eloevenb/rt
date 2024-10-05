use crate::object::Object;

#[derive(Clone, PartialEq, Copy)]
pub struct Intersection<'a, T: Object + Clone> {
	t: f64,
	object: &'a T,
}

impl<'a, T: Object + Clone> Intersection<'a, T> {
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


// Need to sort them by t so that lowest t is first
pub fn intersections<'a, T: Object + Clone>(
	intersections: &[Intersection<'a, T>],
) -> Vec<Intersection<'a, T>> {
	let mut intersections = intersections.to_vec();
	intersections.sort_by(|a, b| a.get_t().partial_cmp(&b.get_t()).unwrap());
	intersections
}

pub fn hit<'a, T: Object + Clone + Copy>(intersections: &[Intersection<'a, T>]) -> Option<Intersection<'a, T>> {
	let mut hit: Option<Intersection<'a, T>> = None;
	for intersection in intersections {
		if intersection.get_t() < 0.0 {
			continue;
		}
		hit = Some(*intersection);
		break;
	}
	hit
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::sphere::Sphere;

	#[test]
	fn test_intersection() {
		let sphere = Sphere::new();
		let intersection = Intersection::new(3.5, &sphere);
		assert_eq!(intersection.get_t(), 3.5);
		assert_eq!(intersection.get_object(), &sphere);
	}

	#[test]
	fn test_aggregate() {
		let sphere = Sphere::new();
		let intersection_1 = Intersection::new(1.0, &sphere);
		let intersection_2 = Intersection::new(2.0, &sphere);
		let intersections = intersections(&[intersection_1, intersection_2]);
		assert_eq!(intersections.len(), 2);
		assert_eq!(intersections[0].get_t(), 1.0);
		assert_eq!(intersections[1].get_t(), 2.0);
	}

	#[test]
	fn test_hit() {
		let sphere = Sphere::new();
		let intersection_1 = Intersection::new(1.0, &sphere);
		let intersection_2 = Intersection::new(2.0, &sphere);
		let hit = hit(&[intersection_1, intersection_2]);
		match hit {
			Some(hit) => assert_eq!(hit.get_t(), 1.0),
			None => panic!("No hit found"),
		}
	}

	#[test]
	fn test_hit_with_negative_t() {
		let sphere = Sphere::new();
		let intersection_1 = Intersection::new(-1.0, &sphere);
		let intersection_2 = Intersection::new(1.0, &sphere);
		let hit = hit(&[intersection_1, intersection_2]);
		match hit {
			Some(hit) => assert_eq!(hit.get_t(), 1.0),
			None => panic!("No hit found"),
		}
	}

	#[test]
	fn test_hit_with_all_negative_t() {
		let sphere = Sphere::new();
		let intersection_1 = Intersection::new(-2.0, &sphere);
		let intersection_2 = Intersection::new(-1.0, &sphere);
		let hit = hit(&[intersection_1, intersection_2]);
		match hit {
			None => (),
			_ => panic!("Hit found"),
		}
	}
}
