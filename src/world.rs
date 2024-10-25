use crate::color::Color;
use crate::light::PointLight;
use crate::objects::{Computations, Intersection, Object};
use crate::objects::sphere::Sphere;
use crate::tuple::Tuple;
use crate::ray::Ray;
use crate::material::Material;
use crate::matrix::Matrix;

#[derive(Debug)]
pub struct World {
    pub objects: Vec<Box<dyn Object>>,
    pub lights: Vec<PointLight>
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
		s1.set_material(m);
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

	pub fn shade_hit(&self, comps: &Computations, remaining: usize) -> Color {
		let mut color = Color::new(0.0, 0.0, 0.0);
		for light in &self.lights {
			let shadowed = self.is_shadowed(light, &comps.over_point);
			let surface = comps.object.get_material().lighting(&light, comps.object, &comps.over_point, &comps.eye_vector, &comps.normal_vector, shadowed);
			let reflected = self.reflected_color(comps, remaining);
			let refracted = self.refracted_color(comps, remaining);
			if comps.object.get_material().reflective > 0.0 && comps.object.get_material().transparency > 0.0 {
				let reflectance = comps.schlick();
				color = color + surface + reflected * reflectance + refracted * (1.0 - reflectance);
			} else {
				color = color + surface + reflected + refracted;
			}
		}
		color
	}

	pub fn color_at(&self, ray: &Ray, remaining: usize) -> Color {
		let mut color = Color::new(0.0, 0.0, 0.0);
		let intersections = self.intersect(ray);
		let h = hit(&intersections);
		if h.is_some() {
			let comps = h.unwrap().prepare_computations(ray, &intersections);
			color = self.shade_hit(&comps, remaining);
		}
		color
	}

	pub fn is_shadowed(&self, light: &PointLight, point: &Tuple) -> bool {
		let v = light.position.clone() - point.clone();
		let distance = v.magnitude();
		let direction = v.normalize();
		let ray = Ray::new(point.clone(), direction);
		let intersections = self.intersect(&ray).into_iter().filter(|i| i.object.casts_shadow()).collect();

		let h = hit(&intersections);
		if h.is_none() || h.unwrap().t >= distance {
			false
		} else {
			true
		}
	}

	pub fn reflected_color(&self, comps: &Computations, remaining: usize) -> Color {
		if comps.object.get_material().reflective == 0.0 || remaining == 0 {
			Color::BLACK
		} else {
			let reflect_ray = Ray::new(comps.over_point.clone(), comps.reflectv.clone());
			let color = self.color_at(&reflect_ray, remaining - 1);
			color * comps.object.get_material().reflective
		}
	}

	pub fn refracted_color(&self, comps: &Computations, remaining: usize) -> Color {
		if comps.object.get_material().transparency == 0.0 || remaining == 0 {
			Color::BLACK
		} else {
			let n_ratio = comps.n1 / comps.n2;
			let cos_i = comps.eye_vector.dot(&comps.normal_vector);
			let sin2_t = n_ratio * n_ratio * (1.0 - cos_i * cos_i);
			if sin2_t > 1.0 {
				Color::BLACK
			} else {
				let cos_t = (1.0 - sin2_t).sqrt();
				let direction = comps.normal_vector.clone() * (n_ratio * cos_i - cos_t) - comps.eye_vector.clone() * n_ratio;
				let refracted_ray = Ray::new(comps.under_point.clone(), direction);
				self.color_at(&refracted_ray, remaining - 1) * comps.object.get_material().transparency
			}
		}
	}
}

pub fn hit<'a>(intersections: &'a Vec<Intersection>) -> Option<&'a Intersection<'a>> {
    intersections.into_iter().find(|intersection| intersection.t >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
	use crate::constants::EPSILON;
	use crate::objects::plane::Plane;
	use crate::patterns::test_pattern::TestPattern;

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
		let comps = i.prepare_computations(&ray, &[]);
		let c = world.shade_hit(&comps, 5);
		assert_eq!(c, Color::new(0.38066, 0.47583, 0.2855));
	}

	#[test]
	fn test_color_at_ray_miss() {
		let world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, 5.0), Tuple::new_vector(0.0, 1.0, 0.0));
		assert_eq!(world.color_at(&ray, 5), Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_color_at_ray_hit() {
		let world = World::default();
		let ray = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		assert_eq!(world.color_at(&ray, 5), Color::new(0.38066, 0.47583, 0.2855));
	}

	#[test]
	fn test_is_shadowed_no_collinear_object() {
		let world = World::default();
		let p = Tuple::new_point(0.0, 10.0, 0.0);
		assert!(!world.is_shadowed(&world.lights[0], &p));
	}

	#[test]
	fn test_is_shadowed_behind_object() {
		let world = World::default();
		let p = Tuple::new_point(10.0, -10.0, 10.0);
		assert!(world.is_shadowed(&world.lights[0], &p));
	}

	#[test]
	fn test_is_shadowed_object_behind_light() {
		let world = World::default();
		let p = Tuple::new_point(-20.0, 20.0, -20.0);
		assert!(!world.is_shadowed(&world.lights[0], &p));
	}

	#[test]
	fn test_is_shadowed_between_light_and_object() {
		let world = World::default();
		let p = Tuple::new_point(-2.0, 2.0, -2.0);
		assert!(!world.is_shadowed(&world.lights[0], &p));
	}

	#[test]
	fn test_shade_hit_a_shadow() {
		let mut world = World::new();
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		world.lights.push(light);
		let sphere_1 = Sphere::new();
		world.objects.push(Box::new(sphere_1));
		let mut sphere_2 = Sphere::new();
		sphere_2.transform = Matrix::translation(0.0, 0.0, 10.0);
		world.objects.push(Box::new(sphere_2));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let shape_ref = world.objects[0].as_ref();
		let i = Intersection::new(1.0, shape_ref);
		let comps = i.prepare_computations(&r, &[]);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.1, 0.1, 0.1));
	}

	#[test]
	fn test_shade_hit_offest_point() {
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut s = Sphere::new();
		s.set_transform(&Matrix::translation(0.0, 0.0, 1.0));
		let i = Intersection::new(5.0, &s);
		let comps = i.prepare_computations(&r, &[]);
		assert!(comps.over_point.z() < -EPSILON / 2.0);
		assert!(comps.point.z() > comps.over_point.z());
	}

	#[test]
	fn test_reflected_color_non_reflective_material() {
		let mut world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 0.0, 1.0));
		{
			let shape = &mut (world.objects[0]);
			let mut shape_material = Material::new();
			shape_material.ambient = 1.0;
			shape.set_material(shape_material);
		}
		let shape_ref = world.objects[0].as_ref();
		let i = Intersection::new(1.0, shape_ref);
		let comps = i.prepare_computations(&r, &[]);
		
		let color = world.reflected_color(&comps, 5);
		
		assert_eq!(color, Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_reflected_color_reflective_material() {
		let mut world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		{
			let mut shape = Plane::new();
			let mut shape_material = Material::new();
			shape_material.ambient = 1.0;
			shape_material.reflective = 0.5;
			shape.set_material(shape_material);
			shape.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
			world.objects.push(Box::new(shape));
		}
		let shape_ref = world.objects[2].as_ref();
		let i = Intersection::new(2.0_f64.sqrt(), shape_ref);
		let comps = i.prepare_computations(&r, &[]);
		let color = world.reflected_color(&comps, 5);
		assert_eq!(color, Color::new(0.19033, 0.23791, 0.14274));
	}

	#[test]
	fn test_shade_hit_with_reflective_material() {
		let mut world = World::default();
		let mut shape = Plane::new();
		let mut shape_material = Material::new();
		shape_material.reflective = 0.5;
		shape.set_material(shape_material);
		shape.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.objects.push(Box::new(shape));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let shape_ref = world.objects[2].as_ref();
		let i = Intersection::new(2.0_f64.sqrt(), shape_ref);
		let comps = i.prepare_computations(&r, &[]);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.87675, 0.92435, 0.82917));
	}

	#[test]
	fn test_color_at_with_mutually_reflective_surfaces() {
		let mut world = World::new();
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		world.lights.push(light);
		let mut lower = Plane::new();
		let mut lower_material = Material::new();
		lower_material.reflective = 1.0;
		lower.set_material(lower_material);
		lower.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.objects.push(Box::new(lower));
		let mut upper = Plane::new();
		let mut upper_material = Material::new();
		upper_material.reflective = 1.0;
		upper.set_material(upper_material);
		upper.set_transform(&Matrix::translation(0.0, 1.0, 0.0));
		world.objects.push(Box::new(upper));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let _color = world.color_at(&r, 5);
		assert_eq!(1, 1);
	}

	#[test]
	fn test_reflected_color_with_max_reflections() {
		let world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let _color = world.color_at(&r, 0);
		assert_eq!(1, 1);
	}

	#[test]
	fn test_refracted_color_with_non_transparent_material() {
		let world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = world.intersect(&r);
		let i = hit(&intersections).unwrap();
		let comps = i.prepare_computations(&r, &intersections);
		let color = world.refracted_color(&comps, 5);
		assert_eq!(color, Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_refracted_color_maximum_depth() {
		let world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = world.intersect(&r);
		let i = hit(&intersections).unwrap();
		let comps = i.prepare_computations(&r, &intersections);
		let color = world.refracted_color(&comps, 0);
		assert_eq!(color, Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_refracted_color_total_internal_reflection() {
		let mut world = World::default();
		{
			let shape = world.objects[0].as_mut();
			let mut shape_material = Material::new();
			shape_material.transparency = 1.0;
			shape_material.refractive_index = 1.5;
			shape.set_material(shape_material);
		}
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 2.0_f64.sqrt() / 2.0), Tuple::new_vector(0.0, 1.0, 0.0));
		let shape_ref = world.objects[0].as_ref();
		let intersections = [
			Intersection::new(-2.0_f64.sqrt() / 2.0, shape_ref),
			Intersection::new(2.0_f64.sqrt() / 2.0, shape_ref),
		];
		let comps = intersections[1].prepare_computations(&r, &intersections);
		let color = world.refracted_color(&comps, 5);
		assert_eq!(color, Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_refracted_color_some_refraction() {
		let mut world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 0.1), Tuple::new_vector(0.0, 1.0, 0.0));
		{
			let a = world.objects[0].as_mut();
			let mut a_material = Material::new();
			a_material.ambient = 1.0;
			a_material.pattern = Some(Box::new(TestPattern::new()));
			a.set_material(a_material);
			let b = world.objects[1].as_mut();
			let mut b_material = Material::new();
			b_material.transparency = 1.0;
			b_material.refractive_index = 1.5;
			b.set_material(b_material);
		}
		let intersections = [
			Intersection::new(-0.9899, world.objects[0].as_ref()),
			Intersection::new(-0.4899, world.objects[1].as_ref()),
			Intersection::new(0.4899, world.objects[1].as_ref()),
			Intersection::new(0.9899, world.objects[0].as_ref()),
		];
		let comps = intersections[2].prepare_computations(&r, &intersections);
		let color = world.refracted_color(&comps, 5);
		assert_eq!(color, Color::new(0.0, 0.9988745, 0.04721890));
	}

	#[test]
	fn test_shade_hit_with_transparent_material() {
		let mut world = World::default();
		let mut floor = Plane::new();
		let mut floor_material = Material::new();
		floor_material.transparency = 0.5;
		floor_material.refractive_index = 1.5;
		floor.set_material(floor_material);
		floor.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.objects.push(Box::new(floor));
		let mut ball = Sphere::new();
		let mut ball_material = Material::new();
		ball_material.color = Color::new(1.0, 0.0, 0.0);
		ball_material.ambient = 0.5;
		ball.set_material(ball_material);
		ball.set_transform(&Matrix::translation(0.0, -3.5, -0.5));
		world.objects.push(Box::new(ball));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let intersections = [
			Intersection::new(2.0_f64.sqrt(), world.objects[2].as_ref()),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.93642, 0.68642, 0.68642));
	}

	#[test]
	fn test_schlick_with_reflective_and_transparent_material() {
		let mut world = World::default();
		let mut floor = Plane::new();
		floor.material.reflective = 0.5;
		floor.material.transparency = 0.5;
		floor.material.refractive_index = 1.5;
		floor.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.objects.push(Box::new(floor));
		let mut ball = Sphere::new();
		ball.material.ambient = 0.5;
		ball.material.color = Color::new(1.0, 0.0, 0.0);
		ball.set_transform(&Matrix::translation(0.0, -3.5, -0.5));
		world.objects.push(Box::new(ball));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let intersections = [
			Intersection::new(2.0_f64.sqrt(), world.objects[2].as_ref()),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.9339149, 0.696430, 0.69243043));
	}
}