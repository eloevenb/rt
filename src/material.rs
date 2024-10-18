use crate::color::Color;
use crate::tuple::Tuple;
use crate::light::PointLight;

#[derive(Clone, Copy, Debug)]
pub struct Material {
	color: Color,
	ambient: f64,
	diffuse: f64,
	specular: f64,
	shininess: f64,
}

impl Material {
	pub fn new() -> Material {
		Material {
			color: Color::new(1.0, 1.0, 1.0),
			ambient: 0.1,
			diffuse: 0.9,
			specular: 0.9,
			shininess: 200.0,
		}
	}
	
	pub fn set_color(&mut self, color: Color) {
		self.color = color;
	}
	
	pub fn set_ambient(&mut self, ambient: f64) {
		assert!(ambient >= 0.0 && ambient <= 1.0);
		self.ambient = ambient;
	}
	
	pub fn set_diffuse(&mut self, diffuse: f64) {
		assert!(diffuse >= 0.0 && diffuse <= 1.0);
		self.diffuse = diffuse;
	}
	
	pub fn set_specular(&mut self, specular: f64) {
		assert!(specular >= 0.0 && specular <= 1.0);
		self.specular = specular;
	}
	
	pub fn set_shininess(&mut self, shininess: f64) {
		assert!(shininess >= 0.0);
		self.shininess = shininess;
	}

	pub fn get_color(&self) -> Color {
		self.color
	}
	
	pub fn get_ambient(&self) -> f64 {
		self.ambient
	}
	
	pub fn get_diffuse(&self) -> f64 {
		self.diffuse
	}
	
	pub fn get_specular(&self) -> f64 {
		self.specular
	}
	
	pub fn get_shininess(&self) -> f64 {
		self.shininess
	}

	pub fn lighting(&self, light: PointLight, position: Tuple, eye_vector: Tuple, normal_vector: Tuple) -> Color {
		let effective_color = self.color * light.intensity;
		let light_vector = (light.position - position).normalize();
		let ambient = effective_color * self.ambient;
		let light_dot_normal = light_vector.dot(&normal_vector);
		let diffuse;
		let specular;
		if light_dot_normal < 0.0 {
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
		ambient + diffuse + specular
	}
}

impl PartialEq for Material {
	fn eq(&self, other: &Self) -> bool {
		self.color == other.color &&
		self.ambient == other.ambient &&
		self.diffuse == other.diffuse &&
		self.specular == other.specular &&
		self.shininess == other.shininess
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_material_creation() {
		let material = Material::new();
		assert_eq!(material.get_color(), Color::new(1.0, 1.0, 1.0));
		assert_eq!(material.get_ambient(), 0.1);
		assert_eq!(material.get_diffuse(), 0.9);
		assert_eq!(material.get_specular(), 0.9);
		assert_eq!(material.get_shininess(), 200.0);
	}

	#[test]
	fn test_material_lighting_with_eye_between_light_and_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(light, position, eye_vector, normal_vector);
		assert_eq!(result, Color::new(1.9, 1.9, 1.9));
	}

	#[test]
	fn test_lighting_with_eye_between_light_and_surface_eye_offset_45_degrees() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 2.0_f64.sqrt() / 2.0, -(2.0_f64.sqrt() / 2.0));
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(light, position, eye_vector, normal_vector);
		assert_eq!(result, Color::new(1.0, 1.0, 1.0));
	}
	
	#[test]
	fn test_lighting_with_eye_opposite_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, 1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, 1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(light, position, eye_vector, normal_vector);
		assert_eq!(result, Color::new(0.1, 0.1, 0.1));
	}

	#[test]
	fn test_lighting_with_eye_in_path_of_reflection_vector() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, -(2.0_f64.sqrt() / 2.0), -(2.0_f64.sqrt() / 2.0));
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(light, position, eye_vector, normal_vector);
		assert_eq!(result, Color::new(1.6364, 1.6364, 1.6364));
	}
	
	#[test]
	fn test_lighting_with_light_behind_surface() {
		let material = Material::new();
		let position = Tuple::new_point(0.0, 0.0, 0.0);
		let eye_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let normal_vector = Tuple::new_vector(0.0, 0.0, -1.0);
		let light = PointLight::new(Tuple::new_point(0.0, 0.0, 10.0), Color::new(1.0, 1.0, 1.0));
		let result = material.lighting(light, position, eye_vector, normal_vector);
		assert_eq!(result, Color::new(0.1, 0.1, 0.1));
	}
}

