use super::{Bounds, Intersection, Object};
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
use std::fmt::Debug;

#[derive(Debug)]
pub struct Group {
    pub objects: Vec<Box<dyn Object>>,
    pub transform: Matrix,
    pub inherit_material: bool,
    pub material: Material,
    pub name: String,
    parent: Option<usize>,
    bounds: Option<Bounds>,
}

impl Group {
    pub fn new() -> Group {
        Group {
            objects: Vec::new(),
            transform: Matrix::identity(4, 4),
            inherit_material: false,
            material: Material::new(),
            parent: None,
            name: "Default Group".to_string(),
            bounds: None,
        }
    }

    pub fn new_with_name(name: &str) -> Group {
        Group {
            objects: Vec::new(),
            transform: Matrix::identity(4, 4),
            inherit_material: false,
            material: Material::new(),
            parent: None,
            name: name.to_string(),
            bounds: None,
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }
}

impl Clone for Group {
    fn clone(&self) -> Self {
        let mut cloned_objects = Vec::new();
        for obj in &self.objects {
            cloned_objects.push(obj.clone_box());
        }
        Group {
            objects: cloned_objects,
            transform: self.transform.clone(),
            inherit_material: self.inherit_material,
            material: self.material.clone(),
            name: self.name.clone(),
            parent: self.parent,
            bounds: self.bounds.clone(),
        }
    }
}

impl Object for Group {
    fn clone_box(&self) -> Box<dyn Object> {
        Box::new(self.clone())
    }

    fn casts_shadow(&self) -> bool {
        false
    }

    fn is_group(&self) -> bool {
        true
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: &Matrix) {
        self.transform = transform.clone();
    }

    fn get_material(&self) -> &Material {
        &self.material
    }

    fn set_material(&mut self, material: Material) {
        self.material = material;
    }

    fn get_bounds(&self) -> Bounds {
        if self.objects.is_empty() {
            return Bounds::new(
                Tuple::new_point(0.0, 0.0, 0.0),
                Tuple::new_point(0.0, 0.0, 0.0),
            );
        }

        // Calculate bounds that encompass all child objects
        let first_bounds = self.objects[0]
            .get_bounds()
            .transform(&self.objects[0].get_transform());
        let mut min_point = first_bounds.min.clone();
        let mut max_point = first_bounds.max.clone();

        for obj in self.objects.iter().skip(1) {
            let obj_bounds = obj.get_bounds().transform(&obj.get_transform());

            // Update minimum point
            if obj_bounds.min.x() < min_point.x() {
                min_point = Tuple::new_point(obj_bounds.min.x(), min_point.y(), min_point.z());
            }
            if obj_bounds.min.y() < min_point.y() {
                min_point = Tuple::new_point(min_point.x(), obj_bounds.min.y(), min_point.z());
            }
            if obj_bounds.min.z() < min_point.z() {
                min_point = Tuple::new_point(min_point.x(), min_point.y(), obj_bounds.min.z());
            }

            // Update maximum point
            if obj_bounds.max.x() > max_point.x() {
                max_point = Tuple::new_point(obj_bounds.max.x(), max_point.y(), max_point.z());
            }
            if obj_bounds.max.y() > max_point.y() {
                max_point = Tuple::new_point(max_point.x(), obj_bounds.max.y(), max_point.z());
            }
            if obj_bounds.max.z() > max_point.z() {
                max_point = Tuple::new_point(max_point.x(), max_point.y(), obj_bounds.max.z());
            }
        }
        Bounds::new(min_point, max_point)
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

    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
        let mut intersections = Vec::new();

        // Check if the ray intersects the group's bounds
        if let Some(bounds) = self.get_precomputed_bounds() {
            if !bounds.intersects(local_ray) {
                return intersections; // No intersection with bounds, return empty
            }
        } else {
            let bounds = self.get_bounds();
            if !bounds.intersects(local_ray) {
                return intersections; // No intersection with bounds, return empty
            }
        }
        // Intersect with all child objects
        for object in &self.objects {
            intersections.extend(object.intersect(local_ray));
        }

        // Sort intersections by distance
        if intersections.len() > 1 {
            intersections
                .sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        }

        intersections
    }

    fn local_normal_at(&self, _local_point: &Tuple, _intersection: &Intersection) -> Tuple {
        // Groups don't have normals
        Tuple::new_vector(0.0, 1.0, 0.0)
    }

    fn get_children(&self) -> &[Box<dyn Object>] {
        &self.objects
    }

    fn get_local_bounds(&self) -> Bounds {
        // Groups calculate bounds from their children
        Bounds::new(
            Tuple::new_point(0.0, 0.0, 0.0),
            Tuple::new_point(0.0, 0.0, 0.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_default() {
        let group = Group::new();
        assert_eq!(group.objects.len(), 0);
        assert_eq!(group.get_transform(), &Matrix::identity(4, 4));
    }
}
