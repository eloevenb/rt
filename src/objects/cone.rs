use super::{Bounds, Intersection, Object};
use crate::constants::EPSILON;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Cone {
    pub material: Material,
    pub transform: Matrix,
    pub casts_shadow: bool,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub closed: bool,
    pub inherit_material: bool,
    pub bounds: Option<Bounds>,
}

impl Cone {
    pub fn new() -> Cone {
        Cone {
            material: Material::new(),
            transform: Matrix::identity(4, 4),
            casts_shadow: true,
            minimum: None,
            maximum: None,
            closed: false,
            inherit_material: false,
            bounds: None,
        }
    }

    pub fn check_cap(&self, ray: &Ray, t: f64) -> bool {
        let x = ray.origin.x() + t * ray.direction.x();
        let z = ray.origin.z() + t * ray.direction.z();
        let y = ray.origin.y() + t * ray.direction.y();
        (x * x + z * z) <= y.abs()
    }

    pub fn intersect_caps(
        &self,
        ray: &Ray,
        mut intersections: Vec<Intersection>,
    ) -> Vec<Intersection> {
        if !self.closed || ray.direction.y().abs() < EPSILON {
            return intersections;
        }

        if let Some(minimum) = self.minimum {
            let t = (minimum - ray.origin.y()) / ray.direction.y();
            if self.check_cap(ray, t) {
                intersections.push(Intersection::new(t, Box::new(self.clone())));
            }
        }

        if self.maximum.is_some() {
            let t = (self.maximum.unwrap() - ray.origin.y()) / ray.direction.y();
            if self.check_cap(ray, t) {
                intersections.push(Intersection::new(t, Box::new(self.clone())));
            }
        }
        intersections
    }
}

impl Clone for Cone {
    fn clone(&self) -> Self {
        Cone {
            material: self.material.clone(),
            transform: self.transform.clone(),
            casts_shadow: self.casts_shadow,
            minimum: self.minimum,
            maximum: self.maximum,
            closed: self.closed,
            inherit_material: self.inherit_material,
            bounds: self.bounds.clone(),
        }
    }
}

impl Object for Cone {
    fn clone_box(&self) -> Box<dyn Object> {
        Box::new(self.clone())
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
        let mut y = (local_point.x() * local_point.x() + local_point.z() * local_point.z()).sqrt();
        if local_point.y() > 0.0 {
            y = -y;
        }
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
            Tuple::new_vector(local_point.coordinates[0], y, local_point.coordinates[2])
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
            - local_ray.direction.y() * local_ray.direction.y()
            + local_ray.direction.z() * local_ray.direction.z();
        let b = 2.0
            * (local_ray.origin.x() * local_ray.direction.x()
                - local_ray.origin.y() * local_ray.direction.y()
                + local_ray.origin.z() * local_ray.direction.z());
        let c = local_ray.origin.x() * local_ray.origin.x()
            - local_ray.origin.y() * local_ray.origin.y()
            + local_ray.origin.z() * local_ray.origin.z();

        let mut intersections = Vec::new();

        if a.abs() < EPSILON {
            if b.abs() > EPSILON {
                let t = -c / (2.0 * b);
                intersections.push(Intersection::new(t, Box::new(self.clone())));
            }
        } else {
            let discriminant = b * b - 4.0 * a * c;
            if discriminant >= 0.0 {
                let mut t0 = (-b - discriminant.sqrt()) / (2.0 * a);
                let mut t1 = (-b + discriminant.sqrt()) / (2.0 * a);
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }

                let y0 = local_ray.origin.y() + local_ray.direction.y() * t0;
                if ((self.minimum.is_some() && self.minimum.unwrap() < y0)
                    || self.minimum.is_none())
                    && ((self.maximum.is_some() && self.maximum.unwrap() > y0)
                        || self.maximum.is_none())
                {
                    intersections.push(Intersection::new(t0, Box::new(self.clone())));
                }

                let y1 = local_ray.origin.y() + local_ray.direction.y() * t1;
                if ((self.minimum.is_some() && self.minimum.unwrap() < y1)
                    || self.minimum.is_none())
                    && ((self.maximum.is_some() && self.maximum.unwrap() > y1)
                        || self.maximum.is_none())
                {
                    intersections.push(Intersection::new(t1, Box::new(self.clone())));
                }
            }
        }

        intersections = self.intersect_caps(local_ray, intersections);
        intersections
    }

    fn casts_shadow(&self) -> bool {
        self.casts_shadow
    }

    fn get_children(&self) -> &[Box<dyn Object>] {
        &[]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_hits_cylinder() {
        let cone = Cone::new();
        let origins = [
            Tuple::new_point(0.0, 0.0, -5.0),
            Tuple::new_point(0.0, 0.0, -5.0),
            Tuple::new_point(1.0, 1.0, -5.0),
        ];
        let directions = [
            Tuple::new_vector(0.0, 0.0, 1.0),
            Tuple::new_vector(1.0, 1.0, 1.0),
            Tuple::new_vector(-0.5, -1.0, 1.0),
        ];
        let results = [
            [5.0, 5.0],
            [8.660254037844386, 8.660254037844386],
            [4.550055679356349, 4.550055679356349],
        ];
        for i in 0..3 {
            let ray = Ray::new(origins[i].clone(), directions[i].clone().normalize());
            let intersections = cone.local_intersect(&ray);
            assert_eq!(intersections.len(), 2);
            assert_eq!(intersections[0].t, results[i][0]);
            assert_eq!(intersections[0].t, results[i][0]);
        }
    }

    #[test]
    fn test_intersect_cone_parallel_half() {
        let cone = Cone::new();
        let direction = Tuple::new_vector(0.0, 1.0, 1.0).normalize();
        let ray = Ray::new(Tuple::new_point(0.0, 0.0, -1.0), direction);
        let intersections = cone.local_intersect(&ray);
        assert_eq!(intersections.len(), 1);
        assert_eq!(intersections[0].t, 0.3535533905932738);
    }

    #[test]
    fn test_intersect_cone_caps() {
        let mut cone = Cone::new();
        cone.minimum = Some(-0.5);
        cone.maximum = Some(0.5);
        cone.closed = true;
        let origins = [
            Tuple::new_point(0.0, 0.0, -5.0),
            Tuple::new_point(0.0, 0.0, -0.25),
            Tuple::new_point(0.0, 0.0, -0.25),
        ];
        let directions = [
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 1.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
        ];
        let intersections_count = [0, 2, 4];
        for i in 0..3 {
            let direction = directions[i].normalize();
            let ray = Ray::new(origins[i].clone(), direction);
            let intersections = cone.local_intersect(&ray);
            assert_eq!(intersections.len(), intersections_count[i]);
        }
    }

    #[test]
    fn test_normal_on_cone() {
        let cone = Cone::new();
        let origins = [
            Tuple::new_point(0.0, 0.0, 0.0),
            Tuple::new_point(1.0, 1.0, 1.0),
            Tuple::new_point(-1.0, -1.0, 0.0),
        ];
        let normals = [
            Tuple::new_vector(0.0, 0.0, 0.0),
            Tuple::new_vector(1.0, -(2.0_f64.sqrt()), 1.0),
            Tuple::new_vector(-1.0, 1.0, 0.0),
        ];
        for i in 0..3 {
            let cone_box = Box::new(cone.clone());
            let intersection = Intersection::new(1.0, cone_box);
            let n = cone.local_normal_at(&origins[i], &intersection);
            assert!(
                normals[i].approx_eq(&n),
                "Cone normal test : Normal {:?} is supposed to be {:?}",
                n.coordinates,
                normals[i].coordinates
            );
        }
    }
}
