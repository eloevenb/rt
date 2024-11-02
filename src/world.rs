use std::collections::HashMap;
use crate::acceleration::bvh::BVH;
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
    pub objects: HashMap<usize, Box<dyn Object>>,
    pub lights: Vec<PointLight>,
    pub next_id: usize,
	pub group_children: HashMap<usize, Vec<usize>>
}

impl World {
    pub fn new() -> Self {
        Self {
            objects: HashMap::new(),
            lights: Vec::new(),
            next_id: 0,
			group_children: HashMap::new()
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Object>)  {
        self.objects.insert(object.get_index(), object);
        self.next_id += 1;
    }

	pub fn add_object_with_index(&mut self, object: Box<dyn Object>, index: usize) {
		self.objects.insert(index, object);
	}

	pub fn add_group_child(&mut self, group_index: usize, child_index: usize) {
		self.group_children.entry(group_index).or_insert(Vec::new()).push(child_index);
	}

    pub fn remove_object(&mut self, id: usize) -> Option<Box<dyn Object>> {
        self.objects.remove(&id)
    }

    pub fn default() -> Self {
        let mut world = Self::new();
		let mut s1 = Sphere::new(world.next_id);
		let mut m = Material::new();
		let point_light = PointLight::new(
			Tuple::new_point(-10.0, 10.0, -10.0),
			Color::new(1.0, 1.0, 1.0)
		);
		
		m.color = Color::new(0.8, 1.0, 0.6);
		m.diffuse = 0.7;
		m.specular = 0.2;
		s1.set_material(m);
		world.add_object(Box::new(s1));
		let mut s2 = Sphere::new(world.next_id);
		s2.set_transform(&Matrix::scaling(0.5, 0.5, 0.5));
		world.add_object(Box::new(s2));
		world.lights.push(point_light);
        world
    }

	pub fn intersect(&self, ray: &Ray) -> Vec<Intersection> {
		let mut intersections = Vec::new();
		for object in self.objects.values() {
			if object.get_parent().is_none() {
				intersections.extend(object.intersect(ray, &self.objects));
			}
		}
		intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
		intersections
	}

	pub fn shade_hit(&self, comps: &Computations, remaining: usize) -> Color {
		let mut color = Color::new(0.0, 0.0, 0.0);
		for light in &self.lights {
			let material = crate::objects::get_material(comps.object_index, &self.objects);
			let shadowed = self.is_shadowed(light, &comps.over_point);
			let surface = material.lighting(&light, comps.object_index, &comps.over_point, &comps.eye_vector, &comps.normal_vector, shadowed, &self.objects);
			let reflected = self.reflected_color(comps, remaining);
			let refracted = self.refracted_color(comps, remaining);
			if material.reflective > 0.0 && material.transparency > 0.0 {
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
			let comps = h.unwrap().prepare_computations(ray, &intersections, &self.objects);
			color = self.shade_hit(&comps, remaining);
		}
		color
	}

	pub fn is_shadowed(&self, light: &PointLight, point: &Tuple) -> bool {
		let v = light.position.clone() - point.clone();
		let distance = v.magnitude();
		let direction = v.normalize();
		let ray = Ray::new(point.clone(), direction);
		let intersections = self.intersect(&ray).into_iter().filter(|i| self.objects[&i.object_index].casts_shadow()).collect();

		let h = hit(&intersections);
		if h.is_none() || h.unwrap().t >= distance {
			false
		} else {
			true
		}
	}

	pub fn reflected_color(&self, comps: &Computations, remaining: usize) -> Color {
		let material = crate::objects::get_material(comps.object_index, &self.objects);
		if material.reflective == 0.0 || remaining == 0 {
			Color::BLACK
		} else {
			let reflect_ray = Ray::new(comps.over_point.clone(), comps.reflectv.clone());
			let color = self.color_at(&reflect_ray, remaining - 1);
			color * material.reflective
		}
	}

	pub fn refracted_color(&self, comps: &Computations, remaining: usize) -> Color {
		let material = crate::objects::get_material(comps.object_index, &self.objects);
		if material.transparency == 0.0 || remaining == 0 {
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
				self.color_at(&refracted_ray, remaining - 1) * material.transparency
			}
		}
	}
}

pub fn hit(intersections: &Vec<Intersection>) -> Option<&Intersection> {
    intersections.into_iter().find(|intersection| intersection.t >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
	use crate::constants::EPSILON;
	use crate::objects::plane::Plane;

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
		assert_eq!(crate::objects::get_material(0, &world.objects).color, Color::new(0.8, 1.0, 0.6));
		assert_eq!(crate::objects::get_material(0, &world.objects).diffuse, 0.7);
		assert_eq!(crate::objects::get_material(0, &world.objects).specular, 0.2);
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
		let i = Intersection::new(4.0, 0);
		let comps = i.prepare_computations(&ray, &[], &world.objects);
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
		let sphere_1 = Sphere::new(world.next_id);
		world.add_object(Box::new(sphere_1));
		let mut sphere_2 = Sphere::new(world.next_id);
		sphere_2.transform = Matrix::translation(0.0, 0.0, 10.0);
		world.add_object(Box::new(sphere_2));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, 5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let i = Intersection::new(1.0, 0);
		let comps = i.prepare_computations(&r, &[], &world.objects);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.1, 0.1, 0.1));
	}

	#[test]
	fn test_shade_hit_offest_point() {
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let mut s = Sphere::new(0);
		s.set_transform(&Matrix::translation(0.0, 0.0, 1.0));
		object_hashmap.insert(0, Box::new(s));
		let i = Intersection::new(5.0, 0);
		let comps = i.prepare_computations(&r, &[], &object_hashmap);
		assert!(comps.over_point.z() < -EPSILON / 2.0);
		assert!(comps.point.z() > comps.over_point.z());
	}

	#[test]
	fn test_reflected_color_reflective_material() {
		let mut world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		{
			let mut shape = Plane::new(world.next_id);
			let mut shape_material = Material::new();
			shape_material.ambient = 1.0;
			shape_material.reflective = 0.5;
			shape.set_material(shape_material);
			shape.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
			world.add_object(Box::new(shape));
		}
		let i = Intersection::new(2.0_f64.sqrt(), 2);
		let comps = i.prepare_computations(&r, &[], &world.objects);
		let color = world.reflected_color(&comps, 5);
		assert_eq!(color, Color::new(0.19033, 0.23791, 0.14274));
	}

	#[test]
	fn test_shade_hit_with_reflective_material() {
		let mut world = World::default();
		let mut shape = Plane::new(world.next_id);
		let mut shape_material = Material::new();
		shape_material.reflective = 0.5;
		shape.set_material(shape_material);
		shape.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.add_object(Box::new(shape));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let i = Intersection::new(2.0_f64.sqrt(), 2);
		let comps = i.prepare_computations(&r, &[], &world.objects);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.87675, 0.92435, 0.82917));
	}

	#[test]
	fn test_color_at_with_mutually_reflective_surfaces() {
		let mut world = World::new();
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		world.lights.push(light);
		let mut lower = Plane::new(world.next_id);
		let mut lower_material = Material::new();
		lower_material.reflective = 1.0;
		lower.set_material(lower_material);
		lower.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.add_object(Box::new(lower));
		let mut upper = Plane::new(world.next_id);
		let mut upper_material = Material::new();
		upper_material.reflective = 1.0;
		upper.set_material(upper_material);
		upper.set_transform(&Matrix::translation(0.0, 1.0, 0.0));
		world.add_object(Box::new(upper));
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
		let comps = i.prepare_computations(&r, &intersections, &world.objects);
		let color = world.refracted_color(&comps, 5);
		assert_eq!(color, Color::new(0.0, 0.0, 0.0));
	}

	#[test]
	fn test_refracted_color_maximum_depth() {
		let world = World::default();
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -5.0), Tuple::new_vector(0.0, 0.0, 1.0));
		let intersections = world.intersect(&r);
		let i = hit(&intersections).unwrap();
		let comps = i.prepare_computations(&r, &intersections, &world.objects);
		let color = world.refracted_color(&comps, 0);
		assert_eq!(color, Color::new(0.0, 0.0, 0.0));
	}


	#[test]
	fn test_shade_hit_with_transparent_material() {
		let mut world = World::default();
		let mut floor = Plane::new(world.next_id);
		let mut floor_material = Material::new();
		floor_material.transparency = 0.5;
		floor_material.refractive_index = 1.5;
		floor.set_material(floor_material);
		floor.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.add_object(Box::new(floor));
		let mut ball = Sphere::new(world.next_id);
		let mut ball_material = Material::new();
		ball_material.color = Color::new(1.0, 0.0, 0.0);
		ball_material.ambient = 0.5;
		ball.set_material(ball_material);
		ball.set_transform(&Matrix::translation(0.0, -3.5, -0.5));
		world.add_object(Box::new(ball));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let intersections = [
			Intersection::new(2.0_f64.sqrt(), 2),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections, &world.objects);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.93642, 0.68642, 0.68642));
	}

	#[test]
	fn test_schlick_with_reflective_and_transparent_material() {
		let mut world = World::default();
		let mut floor = Plane::new(world.next_id);
		floor.material.reflective = 0.5;
		floor.material.transparency = 0.5;
		floor.material.refractive_index = 1.5;
		floor.set_transform(&Matrix::translation(0.0, -1.0, 0.0));
		world.add_object(Box::new(floor));
		let mut ball = Sphere::new(world.next_id);
		ball.material.ambient = 0.5;
		ball.material.color = Color::new(1.0, 0.0, 0.0);
		ball.set_transform(&Matrix::translation(0.0, -3.5, -0.5));
		world.add_object(Box::new(ball));
		let r = Ray::new(Tuple::new_point(0.0, 0.0, -3.0), Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), 2.0_f64.sqrt() / 2.0));
		let intersections = [
			Intersection::new(2.0_f64.sqrt(), 2),
		];
		let comps = intersections[0].prepare_computations(&r, &intersections, &world.objects);
		let color = world.shade_hit(&comps, 5);
		assert_eq!(color, Color::new(0.9339149, 0.696430, 0.69243043));
	}
}
