use super::{Bounds, Intersection, Object};
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
#[derive(Debug)]
pub struct Sphere {
    pub transform: Matrix,
    pub material: Material,
    pub casts_shadow: bool,
    pub inherit_material: bool,
    pub bounds: Option<Bounds>,
}

impl Sphere {
    pub fn new() -> Self {
        Self {
            transform: Matrix::identity(4, 4),
            material: Material::new(),
            casts_shadow: true,
            inherit_material: false,
            bounds: None,
        }
    }

    pub fn glass() -> Self {
        let mut sphere = Self::new();
        sphere.material.transparency = 1.0;
        sphere.material.refractive_index = 1.5;
        sphere
    }
}

impl Clone for Sphere {
    fn clone(&self) -> Self {
        Sphere {
            transform: self.transform.clone(),
            material: self.material.clone(),
            casts_shadow: self.casts_shadow,
            inherit_material: self.inherit_material,
            bounds: self.bounds.clone(),
        }
    }
}

impl Object for Sphere {
    fn get_children(&self) -> &[Box<dyn Object>] {
        &[]
    }

    fn clone_box(&self) -> Box<dyn Object> {
        Box::new(self.clone())
    }

    fn get_local_bounds(&self) -> Bounds {
        Bounds::new(
            Tuple::new_point(-1.0, -1.0, -1.0),
            Tuple::new_point(1.0, 1.0, 1.0),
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
            Tuple::new_point(-1.0, -1.0, -1.0),
            Tuple::new_point(1.0, 1.0, 1.0),
        )
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: &Matrix) {
        self.transform = transform.clone();
    }

    fn local_normal_at(&self, local_point: &Tuple, _intersection: &Intersection) -> Tuple {
        let object_normal = local_point.clone() - Tuple::new_point(0.0, 0.0, 0.0);
        object_normal
    }

    fn get_material(&self) -> &Material {
        &self.material
    }

    fn set_material(&mut self, material: Material) {
        self.material = material;
    }

    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
        let sphere_to_ray = local_ray.origin.clone() - Tuple::new_point(0.0, 0.0, 0.0);
        let a = local_ray.direction.dot(&local_ray.direction);
        let b = 2.0 * local_ray.direction.dot(&sphere_to_ray);
        let c = sphere_to_ray.dot(&sphere_to_ray) - 1.0;
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            Vec::new()
        } else {
            let t1 = (-b - discriminant.sqrt()) / (2.0 * a);
            let t2 = (-b + discriminant.sqrt()) / (2.0 * a);

            let i1 = Intersection::new(t1, Box::new(self.clone()));
            let i2 = Intersection::new(t2, Box::new(self.clone()));
            vec![i1, i2]
        }
    }

    fn casts_shadow(&self) -> bool {
        self.casts_shadow
    }
}
