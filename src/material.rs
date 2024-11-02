use crate::color::Color;
use crate::matrix::Matrix;
use crate::patterns::outline::OutlinePattern;
use crate::patterns::perlin_noise::PerlinNoisePattern;
use crate::patterns::ring::RingPattern;
use crate::patterns::solid::SolidPattern;
use crate::tuple::Tuple;
use crate::light::PointLight;
use crate::patterns::Pattern;
use crate::objects::Object;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Material {
	pub color: Color,
	pub ambient: f64,
	pub diffuse: f64,
	pub specular: f64,
	pub shininess: f64,
	pub pattern: Option<Box<dyn Pattern>>,
	pub reflective: f64,
	pub transparency: f64,
	pub refractive_index: f64,
	pub emission: Color,
}

impl Clone for Material {
	fn clone(&self) -> Self {
		Material { color: self.color.clone(), ambient: self.ambient, diffuse: self.diffuse, specular: self.specular, shininess: self.shininess, pattern: self.pattern.as_ref().map(|p| p.clone_box()), reflective: self.reflective, transparency: self.transparency, refractive_index: self.refractive_index, emission: self.emission }
	}
}

impl Material {
	pub fn new() -> Material {
		Material {
			color: Color::new(1.0, 1.0, 1.0),
			ambient: 0.1,
			diffuse: 0.9,
			specular: 0.9,
			shininess: 200.0,
			reflective: 0.0,
			transparency: 0.0,
			refractive_index: 1.0,
			emission: Color::new(0.0, 0.0, 0.0),
			pattern: None,
		}
	}

	pub fn lighting(&self, light: &PointLight, object_index: usize, position: &Tuple, eye_vector: &Tuple, normal_vector: &Tuple, in_shadow: bool, objects: &HashMap<usize, Box<dyn Object>>) -> Color {
		let effective_color: Color;
		if let Some(pattern) = &self.pattern {
			effective_color = pattern.pattern_at_object(object_index, position, objects) * light.intensity;
		} else {
			effective_color = self.color * light.intensity;
		}
		let light_vector = (light.position.clone() - position.clone()).normalize();
		let ambient = effective_color * self.ambient;
		let light_dot_normal = light_vector.dot(&normal_vector);
		let diffuse;
		let specular;
		if light_dot_normal < 0.0 || in_shadow {
			diffuse = Color::new(0.0, 0.0, 0.0);
			specular = Color::new(0.0, 0.0, 0.0);
		} else {
			diffuse = effective_color * self.diffuse * light_dot_normal;
			let reflect_vector = (-light_vector).reflect(&normal_vector);
			let reflect_dot_eye = reflect_vector.dot(&eye_vector);
			if reflect_dot_eye <= 0.0 {
				specular = Color::new(0.0, 0.0, 0.0);
			} else {
				let factor = reflect_dot_eye.powf(self.shininess);
				specular = light.intensity * self.specular * factor;
			}
		}
		ambient + diffuse + specular + self.emission
	}

	pub fn plank(width: f64, grain_frequency: f64, wood_color: Color, grain_color: Color, outline_color: Color, outline_width: f64, seed: u32) -> Material {
		let mut plank_material = Material::new();
		plank_material.pattern = Some(Box::new(OutlinePattern::new(
			Box::new(PerlinNoisePattern::new_with_transform(
				Box::new(RingPattern::new_with_transform(
					Box::new(SolidPattern::new(wood_color)),
					Box::new(SolidPattern::new(grain_color)),
					Matrix::scaling(width, 1.0, 1.0))),
				grain_frequency,
				seed,
				Matrix::scaling(width, 1.0, 1.0)
			)),
			outline_color,
			outline_width * width
		)));
		plank_material.ambient = 0.3;
		plank_material.diffuse = 0.5;
		plank_material.specular = 0.1;
		plank_material.reflective = 0.02;
		plank_material.shininess = 200.0;
		plank_material
	}

	pub fn metal(roughness: f64, reflectivity: f64, base_color: Color, grain_color: Color, grain_frequency: f64, seed: u32) -> Material {
		let mut metal_material = Material::new();
		metal_material.pattern = Some(Box::new(PerlinNoisePattern::new_with_transform(
			Box::new(RingPattern::new_with_transform(
				Box::new(SolidPattern::new(base_color)),
				Box::new(SolidPattern::new(grain_color)),
				Matrix::scaling(roughness, 1.0, 1.0))),
			grain_frequency,
			seed,
			Matrix::scaling(roughness, 1.0, 1.0)
		)));
		metal_material.ambient = 0.1;
		metal_material.diffuse = 0.9;
		metal_material.specular = 0.9;
		metal_material.reflective = reflectivity;
		metal_material
	}

	pub fn glass() -> Material {
		let mut glass_material = Material::new();
		glass_material.ambient = 0.0;
		glass_material.diffuse = 0.0;
		glass_material.specular = 0.9;
		glass_material.shininess = 300.0;
		glass_material.reflective = 0.9;
		glass_material.transparency = 0.9;
		glass_material.refractive_index = 1.5;
		glass_material
	}
}

impl PartialEq for Material {
	fn eq(&self, other: &Self) -> bool {
		self.color == other.color &&
		self.ambient == other.ambient &&
		self.diffuse == other.diffuse &&
		self.specular == other.specular &&
		self.shininess == other.shininess && 
		self.reflective == other.reflective
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::objects::sphere::Sphere;
	#[test]
	fn test_material_creation() {
		let material = Material::new();
		assert_eq!(material.color, Color::new(1.0, 1.0, 1.0));
		assert_eq!(material.ambient, 0.1);
		assert_eq!(material.diffuse, 0.9);
		assert_eq!(material.specular, 0.9);
		assert_eq!(material.shininess, 200.0);
		assert_eq!(material.reflective, 0.0);
		assert_eq!(material.transparency, 0.0);
		assert_eq!(material.refractive_index, 1.0);
	}

	#[test]
	fn test_material_lighting_with_eye_between_light_and_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let object_index = 0;
		let object = Sphere::new(object_index);
		object_hashmap.insert(object_index, Box::new(object));
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(&light, object_index, &position, &eye_vector, &normal_vector, false, &object_hashmap);
		assert_eq!(result, Color::new(1.9, 1.9, 1.9));
	}

	#[test]
	fn test_lighting_with_eye_between_light_and_surface_eye_offset_45_degrees() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 2.0_f64.sqrt() / 2.0, -(2.0_f64.sqrt() / 2.0));
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let object_index = 0;
		let object = Sphere::new(object_index);
		object_hashmap.insert(object_index, Box::new(object));
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(&light, object_index, &position, &eye_vector, &normal_vector, false, &object_hashmap);
		assert_eq!(result, Color::new(1.0, 1.0, 1.0));
	}
	
	#[test]
	fn test_lighting_with_eye_opposite_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, 1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, 1.0);
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let object_index = 0;
		let object = Sphere::new(object_index);
		object_hashmap.insert(object_index, Box::new(object));
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(&light, object_index, &position, &eye_vector, &normal_vector, false, &object_hashmap);
		assert_eq!(result, Color::new(0.1, 0.1, 0.1));
	}

	#[test]
	fn test_lighting_with_eye_in_path_of_reflection_vector() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), -(2.0_f64.sqrt() / 2.0));
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let object_index = 0;
		let object = Sphere::new(object_index);
		object_hashmap.insert(object_index, Box::new(object));
		let result = material.lighting(&light, object_index, &position, &eye_vector, &normal_vector, false, &object_hashmap);
		assert_eq!(result, Color::new(1.6364, 1.6364, 1.6364));
	}
	
	#[test]
	fn test_lighting_with_light_behind_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, 10.0), Color::new(1.0, 1.0, 1.0));
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let object_index = 0;
		let object = Sphere::new(object_index);
		object_hashmap.insert(object_index, Box::new(object));
		let result = material.lighting(&light, object_index, &position, &eye_vector, &normal_vector, false, &object_hashmap);
		assert_eq!(result, Color::new(0.1, 0.1, 0.1));
	}

	#[test]
	fn test_lighting_with_shadow_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let in_shadow = true;
		let mut object_hashmap: HashMap<usize, Box<dyn Object>> = HashMap::new();
		let object_index = 0;
		let object = Sphere::new(object_index);
		object_hashmap.insert(object_index, Box::new(object));
		let result = material.lighting(&light, object_index, &position, &eye_vector, &normal_vector, in_shadow, &object_hashmap);
		assert_eq!(result, Color::new(0.1, 0.1, 0.1));
	}
}


