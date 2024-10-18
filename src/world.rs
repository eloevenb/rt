use crate::color::Color;
use crate::light::PointLight;
use crate::object::{Computations, Intersection, Object};
use crate::sphere::Sphere;
use crate::tuple::Tuple;
use crate::ray::Ray;
use crate::material::Material;
use crate::matrix::Matrix;

#[derive(Debug)]
pub struct World {
    pub objects: Vec<Box<dyn Object>>,
    pub lights: Vec<PointLight>,
}

impl World {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn default() -> Self {
        let mut world = Self::new();
		let mut s1 = Sphere::new();
		let mut m = Material::new();
		let mut s2 = Sphere::new();
		let point_light = PointLight::new(
			Tuple::new_point(-10.0, 10.0, -10.0),
			Color::new(1.0, 1.0, 1.0)
		);
	
		m.color = Color::new(0.8, 1.0, 0.6);
		m.diffuse = 0.7;
		m.specular = 0.2;
		s1.set_material(&m);
		s2.set_transform(&Matrix::scaling(0.5, 0.5, 0.5));
		world.objects.push(Box::new(s1));
		world.objects.push(Box::new(s2));
		world.lights.push(point_light);
        world
    }

	pub fn intersect(&self, ray: &Ray) -> Vec<Intersection> {
		let mut intersections = Vec::new();
		for object in &self.objects {
			intersections.extend(object.intersect(ray));
		}
		intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap());
		intersections
	}

	pub fn shade_hit(&self, comps: &Computations) -> Color {
		let mut color = Color::new(0.0, 0.0, 0.0);
		for light in &self.lights {
			color = color + comps.object.get_material().lighting(&light, &comps.point, &comps.eye_vector, &comps.normal_vector);
		}
		color
	}

	pub fn color_at(&self, ray: &Ray) -> Color {
		let mut color = Color::new(0.0, 0.0, 0.0);
		let intersections = self.intersect(ray);
		if !intersections.is_empty() {
			let comps = intersections[0].prepare_computations(ray);
			color = self.shade_hit(&comps);
		}
		color
	}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_world() {
        let world = World::new();
        assert_eq!(world.objects.len(), 0);
        assert_eq!(world.lights.len(), 0);
    }

    #[test]
    fn test_default_world() {
        let world = World::default();
        assert_eq!(world.objects.len(), 2);
        assert_eq!(world.lights.len(), 1);
		assert_eq!(world.objects[0].get_material().color, Color::new(0.8, 1.0, 0.6));
		assert_eq!(world.objects[0].get_material().diffuse, 0.7);
		assert_eq!(world.objects[0].get_material().specular, 0.2);
    }

	#[test]
	fn test_intersect_world_with_ray() {
		let world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = world.intersect(&ray);
		assert_eq!(intersections.len(), 4);
		assert_eq!(intersections[0].t, 4.0);
		assert_eq!(intersections[1].t, 4.5);
		assert_eq!(intersections[2].t, 5.5);
		assert_eq!(intersections[3].t, 6.0);
	}

	#[test]
	fn test_shade_intersection_outside() {
		let world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let shape = world.objects[0].as_ref();
		let i = Intersection::new(4.0, shape);
		let comps = i.prepare_computations(&ray);
		let c = world.shade_hit(&comps);
		assert_eq!(c, Color::new(0.38066, 0.47583, 0.2855));
	}

	#[test]
	fn test_color_at_ray_miss() {
		let world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 5.0), Tuple::new_vector(0.0, 1.0, 0.0));
		assert_eq!(world.color_at(&ray), Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_color_at_ray_hit() {
		let world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		assert_eq!(world.color_at(&ray), Color::new(0.38066, 0.47583, 0.2855));
	}

	#[test]
	fn test_color_at_intersection_behind_ray() {
		let mut world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 0.75), Tuple::new_vector(0.0, 0.0, -1.0));
		let mut outer_material = Material::new();
		let mut inner_material = Material::new();
		outer_material.ambient = 1.0;
		inner_material.ambient = 1.0;
		world.objects[0].set_material(&outer_material);
		world.objects[1].set_material(&inner_material);
		assert_eq!(world.color_at(&ray), inner_material.color);
	}
}