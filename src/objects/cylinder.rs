use super::{Bounds, Intersection, Object};
use crate::constants::EPSILON;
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
        Cylinder {
            material: Material::new(),
            transform: Matrix::identity(4, 4),
            casts_shadow: true,
            inherit_material: false,
            minimum: None,
            maximum: None,
            closed: false,
            bounds: None,
        }
    }

    fn check_cap(&self, ray: &Ray, t: f64) -> bool {
        let x = ray.origin.x() + t * ray.direction.x();
        let z = ray.origin.z() + t * ray.direction.z();
        let inside = (x * x + z * z) <= 1.0;
        inside
    }

    fn intersect_caps(&self, ray: &Ray, mut intersections: Vec<Intersection>) -> Vec<Intersection> {
        if !self.closed || ray.direction.y().abs() < EPSILON {
            return intersections;
        }
        if let Some(minimum) = self.minimum {
            let t = (minimum - ray.origin.y()) / ray.direction.y();
            if self.check_cap(ray, t) {
                intersections.push(Intersection::new(t, Box::new(self.clone())));
            }
        }

        if let Some(maximum) = self.maximum {
            let t = (maximum - ray.origin.y()) / ray.direction.y();
            if self.check_cap(ray, t) {
                intersections.push(Intersection::new(t, Box::new(self.clone())));
            }
        }
        intersections
    }
}

impl Clone for Cylinder {
    fn clone(&self) -> Self {
        Cylinder {
            material: self.material.clone(),
            transform: self.transform.clone(),
            casts_shadow: self.casts_shadow,
            inherit_material: self.inherit_material,
            bounds: self.bounds.clone(),
            minimum: self.minimum,
            maximum: self.maximum,
            closed: self.closed,
        }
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
        Bounds::new(
            Tuple::new_point(-1.0, self.minimum.unwrap_or(-std::f64::INFINITY), -1.0),
            Tuple::new_point(1.0, self.maximum.unwrap_or(std::f64::INFINITY), 1.0),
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
            Tuple::new_point(-1.0, self.minimum.unwrap_or(-std::f64::INFINITY), -1.0),
            Tuple::new_point(1.0, self.maximum.unwrap_or(std::f64::INFINITY), 1.0),
        )
    }
    fn get_transform(&self) -> &Matrix {
        &self.transform
    }
    fn set_transform(&mut self, transform: &Matrix) {
        self.transform = transform.clone();
    }
    fn local_normal_at(&self, local_point: &Tuple, _intersection: &Intersection) -> Tuple {
        let dist = local_point.x() * local_point.x() + local_point.z() * local_point.z();
        if dist < 1.0
            && self.maximum.is_some()
            && local_point.y() >= self.maximum.unwrap() - EPSILON
        {
            Tuple::new_vector(0.0, 1.0, 0.0)
        } else if dist < 1.0
            && self.minimum.is_some()
            && local_point.y() <= self.minimum.unwrap() + EPSILON
        {
            Tuple::new_vector(0.0, -1.0, 0.0)
        } else {
            Tuple::new_vector(local_point.x(), 0.0, local_point.z())
        }
    }
    fn get_material(&self) -> &Material {
        &self.material
    }
    fn set_material(&mut self, material: Material) {
        self.material = material;
    }
    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
        let a = local_ray.direction.x() * local_ray.direction.x()
            + local_ray.direction.z() * local_ray.direction.z();
        if a < EPSILON {
            return self.intersect_caps(local_ray, vec![]);
        }

        let b = 2.0
            * (local_ray.origin.x() * local_ray.direction.x()
                + local_ray.origin.z() * local_ray.direction.z());
        let c = local_ray.origin.x() * local_ray.origin.x()
            + local_ray.origin.z() * local_ray.origin.z()
            - 1.0;
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return vec![];
        }

        let mut t0 = (-b - discriminant.sqrt()) / (2.0 * a);
        let mut t1 = (-b + discriminant.sqrt()) / (2.0 * a);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }

        let mut intersections: Vec<Intersection> = Vec::new();
        let y0 = local_ray.origin.y() + local_ray.direction.y() * t0;
        if ((self.minimum.is_some() && self.minimum.unwrap() < y0) || self.minimum.is_none())
            && ((self.maximum.is_some() && self.maximum.unwrap() > y0) || self.maximum.is_none())
        {
            intersections.push(Intersection::new(t0, Box::new(self.clone())));
        }

        let y1 = local_ray.origin.y() + local_ray.direction.y() * t1;
        if ((self.minimum.is_some() && self.minimum.unwrap() < y1) || self.minimum.is_none())
            && ((self.maximum.is_some() && self.maximum.unwrap() > y1) || self.maximum.is_none())
        {
            intersections.push(Intersection::new(t1, Box::new(self.clone())));
        }

        self.intersect_caps(local_ray, intersections)
    }
    fn casts_shadow(&self) -> bool {
        self.casts_shadow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn test_ray_misses_cylinder() {
        let cylinder = Cylinder::new();
        let origins = [
            Tuple::new_point(1.0, 0.0, 0.0),
            Tuple::new_point(0.0, 0.0, 0.0),
            Tuple::new_point(0.0, 0.0, -5.0),
        ];
        let directions = [
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(1.0, 1.0, 1.0),
        ];
        for i in 0..3 {
            let ray = Ray::new(origins[i].clone(), directions[i].clone());
            let xs = cylinder.local_intersect(&ray);
            assert_eq!(xs.len(), 0, "case {}", i);
        }
    }

    #[test]
    fn test_ray_hits_cylinder() {
        let cylinder = Cylinder::new();
        let origins = [
            Tuple::new_point(1.0, 0.0, -5.0),
            Tuple::new_point(0.0, 0.0, -5.0),
            Tuple::new_point(0.5, 0.0, -5.0),
        ];
        let directions = [
            Tuple::new_vector(0.0, 0.0, 1.0),
            Tuple::new_vector(0.0, 0.0, 1.0),
            Tuple::new_vector(0.1, 1.0, 1.0),
        ];
        let results = [
            [5.0, 5.0],
            [4.0, 6.0],
            [6.80798191702732, 7.088723439378861],
        ];
        for i in 0..3 {
            let ray = Ray::new(origins[i].clone(), directions[i].clone().normalize());
            let xs = cylinder.local_intersect(&ray);
            assert_eq!(xs.len(), 2, "len case {}", i);
            assert!(approx(xs[0].t, results[i][0]), "t0 {} got {}", i, xs[0].t);
            assert!(approx(xs[1].t, results[i][1]), "t1 {} got {}", i, xs[1].t);
        }
    }

    #[test]
    fn test_normal_on_cylinder_side() {
        let cylinder = Cylinder::new();
        let pts = [
            Tuple::new_point(1.0, 0.0, 0.0),
            Tuple::new_point(0.0, 5.0, -1.0),
            Tuple::new_point(0.0, -2.0, 1.0),
            Tuple::new_point(-1.0, 1.0, 0.0),
        ];
        let normals = [
            Tuple::new_vector(1.0, 0.0, 0.0),
            Tuple::new_vector(0.0, 0.0, -1.0),
            Tuple::new_vector(0.0, 0.0, 1.0),
            Tuple::new_vector(-1.0, 0.0, 0.0),
        ];
        for i in 0..pts.len() {
            let n = cylinder
                .local_normal_at(&pts[i], &Intersection::new(1.0, Box::new(cylinder.clone())));
            assert!(
                normals[i].approx_eq(&n),
                "normal case {} got {:?}",
                i,
                n.coordinates
            );
        }
    }

    #[test]
    fn test_cylinder_default() {
        let cylinder = Cylinder::new();
        assert!(cylinder.minimum.is_none());
        assert!(cylinder.maximum.is_none());
        assert!(!cylinder.closed);
    }

    #[test]
    fn test_intersect_truncated_cylinder() {
        let mut cylinder = Cylinder::new();
        cylinder.minimum = Some(1.0);
        cylinder.maximum = Some(2.0);
        let rays = [
            Ray::new(
                Tuple::new_point(0.0, 1.5, 0.0),
                Tuple::new_vector(0.1, 1.0, 0.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 3.0, -5.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 0.0, -5.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 2.0, -5.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 1.0, -5.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 1.5, -2.0),
                Tuple::new_vector(0.0, 0.0, 1.0),
            ),
        ];
        let counts = [0, 0, 0, 0, 0, 2];
        for i in 0..rays.len() {
            let xs = cylinder.local_intersect(&rays[i]);
            assert_eq!(xs.len(), counts[i], "case {}", i);
        }
    }

    #[test]
    fn test_intersect_closed_cylinder_caps() {
        let mut cylinder = Cylinder::new();
        cylinder.minimum = Some(1.0);
        cylinder.maximum = Some(2.0);
        cylinder.closed = true;
        let rays = [
            Ray::new(
                Tuple::new_point(0.0, 3.0, 0.0),
                Tuple::new_vector(0.0, -1.0, 0.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 3.0, -2.0),
                Tuple::new_vector(0.0, -1.0, 2.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 4.0, -2.0),
                Tuple::new_vector(0.0, -1.0, 1.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, 0.0, -2.0),
                Tuple::new_vector(0.0, 1.0, 2.0),
            ),
            Ray::new(
                Tuple::new_point(0.0, -1.0, -2.0),
                Tuple::new_vector(0.0, 1.0, 1.0),
            ),
        ];
        let counts = [2, 2, 2, 2, 2];
        for i in 0..rays.len() {
            let dir = rays[i].direction.clone().normalize();
            let ray = Ray::new(rays[i].origin.clone(), dir);
            let xs = cylinder.local_intersect(&ray);
            assert_eq!(xs.len(), counts[i], "case {}", i);
        }
    }

    #[test]
    fn test_normal_on_closed_cylinder_caps() {
        let mut cylinder = Cylinder::new();
        cylinder.minimum = Some(1.0);
        cylinder.maximum = Some(2.0);
        cylinder.closed = true;
        let pts = [
            Tuple::new_point(0.0, 1.0, 0.0),
            Tuple::new_point(0.5, 1.0, 0.0),
            Tuple::new_point(0.0, 1.0, 0.5),
            Tuple::new_point(0.0, 2.0, 0.0),
            Tuple::new_point(0.5, 2.0, 0.0),
            Tuple::new_point(0.0, 2.0, 0.5),
        ];
        let normals = [
            Tuple::new_vector(0.0, -1.0, 0.0),
            Tuple::new_vector(0.0, -1.0, 0.0),
            Tuple::new_vector(0.0, -1.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
        ];
        for i in 0..pts.len() {
            let n = cylinder
                .local_normal_at(&pts[i], &Intersection::new(1.0, Box::new(cylinder.clone())));
            assert!(
                normals[i].approx_eq(&n),
                "case {} got {:?}",
                i,
                n.coordinates
            );
        }
    }
}
