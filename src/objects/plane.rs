use super::{Bounds, Intersection, Object};
use crate::constants::EPSILON;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Plane {
    pub transform: Matrix,
    pub material: Material,
    pub casts_shadow: bool,
    pub inherit_material: bool,
    pub bounds: Option<Bounds>,
}

impl Plane {
    pub fn new() -> Self {
        Self {
            transform: Matrix::identity(4, 4),
            material: Material::new(),
            casts_shadow: true,
            inherit_material: false,
            bounds: None,
        }
    }
}

impl Clone for Plane {
    fn clone(&self) -> Self {
        Plane {
            transform: self.transform.clone(),
            material: self.material.clone(),
            casts_shadow: self.casts_shadow,
            inherit_material: self.inherit_material,
            bounds: self.bounds.clone(),
        }
    }
}

impl Object for Plane {
    fn clone_box(&self) -> Box<dyn Object> {
        Box::new(self.clone())
    }

    fn get_local_bounds(&self) -> Bounds {
        Bounds::new(
            Tuple::new_point(-std::f64::INFINITY, 0.0, -std::f64::INFINITY),
            Tuple::new_point(std::f64::INFINITY, 0.0, std::f64::INFINITY),
        )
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
        Bounds::new(
            Tuple::new_point(-std::f64::INFINITY, 0.0, -std::f64::INFINITY),
            Tuple::new_point(std::f64::INFINITY, 0.0, std::f64::INFINITY),
        )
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

    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
        let mut intersections = Vec::new();
        if local_ray.direction.y().abs() > EPSILON {
            intersections.push(Intersection::new(
                -(local_ray.origin.y() / local_ray.direction.y()),
                Box::new(self.clone()),
            ));
        }
        intersections
    }

    fn casts_shadow(&self) -> bool {
        self.casts_shadow
    }

    fn get_children(&self) -> &[Box<dyn Object>] {
        &[]
    }
}
