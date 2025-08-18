use super::{Bounds, Intersection, Object};
use crate::constants::EPSILON;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
use std::fmt::Debug;

#[derive(Debug)]
pub struct Triangle {
    pub p1: Tuple,
    pub p2: Tuple,
    pub p3: Tuple,
    pub material: Material,
    pub inherit_material: bool,
    pub transform: Matrix,
    normal: Tuple,
    e1: Tuple,
    e2: Tuple,
    bounds: Option<Bounds>,
}

impl Triangle {
    pub fn new(p1: Tuple, p2: Tuple, p3: Tuple) -> Triangle {
        let e1 = p2.clone() - p1.clone();
        let e2 = p3.clone() - p1.clone();
        let normal = e2.cross(&e1).normalize();
        Triangle {
            e1,
            e2,
            p1,
            p2,
            p3,
            material: Material::new(),
            inherit_material: false,
            transform: Matrix::identity(4, 4),
            normal,
            bounds: None,
        }
    }
}

impl Clone for Triangle {
    fn clone(&self) -> Self {
        Triangle {
            e1: self.e1.clone(),
            e2: self.e2.clone(),
            p1: self.p1.clone(),
            p2: self.p2.clone(),
            p3: self.p3.clone(),
            material: self.material.clone(),
            inherit_material: self.inherit_material,
            transform: self.transform.clone(),
            normal: self.normal.clone(),
            bounds: self.bounds.clone(),
        }
    }
}

impl Object for Triangle {
    fn get_children(&self) -> &[Box<dyn Object>] {
        &[]
    }
    fn clone_box(&self) -> Box<dyn Object> {
        Box::new(self.clone())
    }

    fn get_local_bounds(&self) -> Bounds {
        let min_x = self.p1.x().min(self.p2.x()).min(self.p3.x());
        let max_x = self.p1.x().max(self.p2.x()).max(self.p3.x());
        let min_y = self.p1.y().min(self.p2.y()).min(self.p3.y());
        let max_y = self.p1.y().max(self.p2.y()).max(self.p3.y());
        Bounds::new(
            Tuple::new_point(min_x, min_y, -std::f64::INFINITY),
            Tuple::new_point(max_x, max_y, std::f64::INFINITY),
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

    fn get_bounds(&self) -> Bounds {
        let min_x = self.p1.x().min(self.p2.x()).min(self.p3.x());
        let min_y = self.p1.y().min(self.p2.y()).min(self.p3.y());
        let min_z = self.p1.z().min(self.p2.z()).min(self.p3.z());
        let max_x = self.p1.x().max(self.p2.x()).max(self.p3.x());
        let max_y = self.p1.y().max(self.p2.y()).max(self.p3.y());
        let max_z = self.p1.z().max(self.p2.z()).max(self.p3.z());
        Bounds::new(
            Tuple::new_point(min_x, min_y, min_z),
            Tuple::new_point(max_x, max_y, max_z),
        )
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: &Matrix) {
        self.transform = transform.clone();
    }

    fn local_normal_at(&self, _local_point: &Tuple, _intersection: &Intersection) -> Tuple {
        self.normal.clone()
    }

    fn get_material(&self) -> &Material {
        &self.material
    }

    fn set_material(&mut self, material: Material) {
        self.material = material;
    }

    fn get_inherit_material(&self) -> bool {
        self.inherit_material
    }

    fn set_inherit_material(&mut self, inherit_material: bool) {
        self.inherit_material = inherit_material;
    }

    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
        let dir_cross_e2 = local_ray.direction.cross(&self.e2);
        let det = self.e1.dot(&dir_cross_e2);
        if det.abs() < EPSILON {
            return vec![];
        }
        let f = 1.0 / det;
        let p1_to_origin = local_ray.origin.clone() - self.p1.clone();
        let u = f * p1_to_origin.dot(&dir_cross_e2);
        if u < 0.0 || u > 1.0 {
            return vec![];
        }
        let origin_cross_e1 = p1_to_origin.cross(&self.e1);
        let v = f * local_ray.direction.dot(&origin_cross_e1);
        if v < 0.0 || u + v > 1.0 {
            return vec![];
        }
        let t = f * self.e2.dot(&origin_cross_e1);
        vec![Intersection::new(t, Box::new(self.clone()))]
    }

    fn casts_shadow(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle_new() {
        let triangle = Triangle::new(
            Tuple::new_point(0.0, 1.0, 0.0),
            Tuple::new_point(-1.0, 0.0, 0.0),
            Tuple::new_point(1.0, 0.0, 0.0),
        );
        assert_eq!(triangle.p1, Tuple::new_point(0.0, 1.0, 0.0));
        assert_eq!(triangle.p2, Tuple::new_point(-1.0, 0.0, 0.0));
        assert_eq!(triangle.p3, Tuple::new_point(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_triangle_normal_at() {
        let triangle = Triangle::new(
            Tuple::new_point(0.0, 1.0, 0.0),
            Tuple::new_point(-1.0, 0.0, 0.0),
            Tuple::new_point(1.0, 0.0, 0.0),
        );
        let triangle_box = Box::new(triangle.clone());
        let n1 = triangle.local_normal_at(
            &Tuple::new_point(0.0, 0.5, 0.0),
            &Intersection::new(1.0, triangle_box),
        );
        assert_eq!(n1, triangle.normal);
    }

    #[test]
    fn test_triangle_intersect() {
        let triangle = Triangle::new(
            Tuple::new_point(0.0, 1.0, 0.0),
            Tuple::new_point(-1.0, 0.0, 0.0),
            Tuple::new_point(1.0, 0.0, 0.0),
        );
        let rays = [
            Ray::new(
                Tuple::new_point(0.0, -1.0, -2.0),
                Tuple::new_vector(0.0, 1.0, 0.0),
            ),
            Ray::new(
                Tuple::new_point(1.0, 1.0, -2.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(-1.0, 1.0, -2.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, -1.0, -2.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 0.5, -2.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
        ];
        let expected_counts = [0, 0, 0, 0, 1];
        let expected_t_values = [vec![], vec![], vec![], vec![], vec![2.0]];
        let messages = [
            "Intersecting a ray parallel to the triangle",
            "A ray misses the p1-p3 edge",
            "A ray misses the p1-p2 edge",
            "A ray misses the p2-p3 edge",
            "A ray intersects the interior of the triangle",
        ];
        for i in 0..rays.len() {
            let ray = &rays[i];
            let expected_count = expected_counts[i];
            let expected_t = &expected_t_values[i];
            let message = &messages[i];
            let intersections = triangle.local_intersect(&ray);
            assert_eq!(intersections.len(), expected_count, "{}", message);
            for j in 0..intersections.len() {
                assert_eq!(intersections[j].t, expected_t[j], "{}", message);
            }
        }
    }
}
