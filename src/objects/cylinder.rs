use super::{Object, Intersection, Bounds};
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Cylinder {
	pub material: Material,
	pub transform: Matrix,
	pub casts_shadow: bool,
	pub minimum: Option<f64>,
	pub maximum: Option<f64>,
	pub closed: bool,
	pub inherit_material: bool,
	pub bounds: Option<Bounds>,
}

impl Cylinder {
	pub fn new() -> Cylinder {
		Cylinder { material: Material::new(), transform: Matrix::identity(4, 4), casts_shadow: true, inherit_material: false, minimum: None, maximum: None, closed: false, bounds: None }
	}
}

impl Clone for Cylinder {
	fn clone(&self) -> Self {
		Cylinder { material: self.material.clone(), transform: self.transform.clone(), casts_shadow: self.casts_shadow, inherit_material: self.inherit_material, bounds: self.bounds.clone(), minimum: self.minimum, maximum: self.maximum, closed: self.closed }
	}
}

impl Object for Cylinder {
	fn clone_box(&self) -> Box<dyn Object> {
		Box::new(self.clone())
	}
	fn get_children(&self) -> &[Box<dyn Object>] {
		&[]
	}
	fn get_local_bounds(&self) -> Bounds {
		Bounds::new(Tuple::new_point(-1.0, self.minimum.unwrap_or(-std::f64::INFINITY), -1.0), Tuple::new_point(1.0, self.maximum.unwrap_or(std::f64::INFINITY), 1.0))
	}
	fn is_group(&self) -> bool {
		false
	}
	fn get_precomputed_bounds(&self) -> Option<Bounds> {
		self.bounds.clone()
	}
	fn set_bounds(&mut self, bounds: Bounds) {
		self.bounds = Some(bounds);
	}
	fn get_inherit_material(&self) -> bool {
		self.inherit_material
	}
	fn set_inherit_material(&mut self, inherit_material: bool) {
		self.inherit_material = inherit_material;
	}
	fn get_bounds(&self) -> Bounds {
		Bounds::new(Tuple::new_point(-1.0, self.minimum.unwrap_or(-std::f64::INFINITY), -1.0), Tuple::new_point(1.0, self.maximum.unwrap_or(std::f64::INFINITY), 1.0))
	}
	fn get_transform(&self) -> &Matrix {
		&self.transform
	}
	fn set_transform(&mut self, transform: &Matrix) {
		self.transform = transform.clone();
	}
	fn local_normal_at(&self, _local_point: &Tuple, _intersection: &Intersection) -> Tuple {
		Tuple::new_vector(0.0, 1.0, 0.0)
	}
	fn get_material(&self) -> &Material {
		&self.material
	}
	fn set_material(&mut self, material: Material) {
		self.material = material;
	}
	fn local_intersect(&self, _local_ray: &Ray) -> Vec<Intersection> {
		Vec::new()
	}
	fn casts_shadow(&self) -> bool {
		self.casts_shadow
	}
}
