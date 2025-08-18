use super::{Bounds, Intersection, Object};
use crate::constants::{EPSILON, INFINITY};
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Cube {
    pub material: Material,
    pub transform: Matrix,
    pub casts_shadow: bool,
    pub inherit_material: bool,
    pub bounds: Option<Bounds>,
}

impl Cube {
    pub fn new() -> Cube {
        Cube {
            material: Material::new(),
            transform: Matrix::identity(4, 4),
            casts_shadow: true,
            inherit_material: false,
            bounds: None,
        }
    }

    fn check_axis(origin: f64, direction: f64) -> (f64, f64) {
        let tmin_numerator = -1.0 - origin;
        let tmax_numerator = 1.0 - origin;

        let mut tmin: f64;
        let mut tmax: f64;

        if direction.abs() >= EPSILON {
            tmin = tmin_numerator / direction;
            tmax = tmax_numerator / direction;
        } else {
            tmin = tmin_numerator * INFINITY;
            tmax = tmax_numerator * INFINITY;
        }

        if tmin > tmax {
            std::mem::swap(&mut tmin, &mut tmax);
        }

        (tmin, tmax)
    }
}

impl Clone for Cube {
    fn clone(&self) -> Self {
        Cube {
            material: self.material.clone(),
            transform: self.transform.clone(),
            casts_shadow: self.casts_shadow,
            inherit_material: self.inherit_material,
            bounds: self.bounds.clone(),
        }
    }
}

impl Object for Cube {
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

    fn get_material(&self) -> &Material {
        &self.material
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: &Matrix) {
        self.transform = transform.clone();
    }

    fn set_material(&mut self, material: Material) {
        self.material = material;
    }

    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection> {
        let (xtmin, xtmax) = Cube::check_axis(local_ray.origin.x(), local_ray.direction.x());
        let (ytmin, ytmax) = Cube::check_axis(local_ray.origin.y(), local_ray.direction.y());

        let tmin = vec![xtmin, ytmin]
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max);
        let tmax = vec![xtmax, ytmax].into_iter().fold(f64::INFINITY, f64::min);

        if tmin > tmax {
            return Vec::new();
        }

        let (ztmin, ztmax) = Cube::check_axis(local_ray.origin.z(), local_ray.direction.z());

        let tmin = vec![tmin, ztmin]
            .into_iter()
            .fold(f64::NEG_INFINITY, f64::max);
        let tmax = vec![tmax, ztmax].into_iter().fold(f64::INFINITY, f64::min);

        if tmin > tmax {
            return Vec::new();
        }

        vec![
            Intersection::new(tmin, Box::new(self.clone())),
            Intersection::new(tmax, Box::new(self.clone())),
        ]
    }

    fn local_normal_at(&self, local_point: &Tuple, _intersection: &Intersection) -> Tuple {
        let maxc = local_point
            .x()
            .abs()
            .max(local_point.y().abs())
            .max(local_point.z().abs());
        if maxc == local_point.x().abs() {
            Tuple::new_vector(local_point.x().signum(), 0.0, 0.0)
        } else if maxc == local_point.y().abs() {
            Tuple::new_vector(0.0, local_point.y().signum(), 0.0)
        } else {
            Tuple::new_vector(0.0, 0.0, local_point.z().signum())
        }
    }

    fn casts_shadow(&self) -> bool {
        self.casts_shadow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intersect_ray_with_cube() {
        let cube = Cube::new();
        let origins = [
            Tuple::new_point(5.0, 0.5, 0.0),
            Tuple::new_point(-5.0, 0.5, 0.0),
            Tuple::new_point(0.5, 5.0, 0.0),
            Tuple::new_point(0.5, -5.0, 0.0),
            Tuple::new_point(0.5, 0.0, 5.0),
            Tuple::new_point(0.5, 0.0, -5.0),
            Tuple::new_point(0.0, 0.5, 0.0),
        ];
        let directions = [
            Tuple::new_vector(-1.0, 0.0, 0.0),
            Tuple::new_vector(1.0, 0.0, 0.0),
            Tuple::new_vector(0.0, -1.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(0.0, 0.0, -1.0),
            Tuple::new_vector(0.0, 0.0, 1.0),
            Tuple::new_vector(0.0, 0.0, 1.0),
        ];
        let names = ["+x", "-x", "+y", "-y", "+z", "-z", "inside"];
        let results = [
            [4.0, 6.0],
            [4.0, 6.0],
            [4.0, 6.0],
            [4.0, 6.0],
            [4.0, 6.0],
            [4.0, 6.0],
            [-1.0, 1.0],
        ];
        for i in 0..7 {
            let ray = Ray::new(origins[i].clone(), directions[i].clone());
            let intersections = cube.local_intersect(&ray);
            assert_eq!(intersections.len(), 2, "{}", names[i]);
            for j in 0..2 {
                assert_eq!(
                    intersections[j].t,
                    results[i][j],
                    "{} : t{}",
                    names[i],
                    j + 1
                );
            }
        }
    }

    #[test]
    fn test_ray_misses_cube() {
        let cube = Cube::new();
        let origins = [
            Tuple::new_point(-2.0, 0.0, 0.0),
            Tuple::new_point(0.0, -2.0, 0.0),
            Tuple::new_point(0.0, 0.0, -2.0),
            Tuple::new_point(2.0, 0.0, 2.0),
            Tuple::new_point(0.0, 2.0, 2.0),
            Tuple::new_point(2.0, 2.0, 0.0),
        ];
        let directions = [
            Tuple::new_vector(0.2673, 0.5345, 0.8018),
            Tuple::new_vector(0.8018, 0.2673, 0.5345),
            Tuple::new_vector(0.5345, 0.8018, 0.2673),
            Tuple::new_vector(0.0, 0.0, -1.0),
            Tuple::new_vector(0.0, -1.0, 0.0),
            Tuple::new_vector(-1.0, 0.0, 0.0),
        ];
        for i in 0..6 {
            let ray = Ray::new(origins[i].clone(), directions[i].clone());
            let intersections = cube.local_intersect(&ray);
            assert_eq!(intersections.len(), 0);
        }
    }

    #[test]
    fn test_normal_on_cube() {
        let cube = Cube::new();
        let points = [
            Tuple::new_point(1.0, 0.5, -0.8),
            Tuple::new_point(-1.0, -0.2, 0.9),
            Tuple::new_point(-0.4, 1.0, -0.1),
            Tuple::new_point(0.3, -1.0, -0.7),
            Tuple::new_point(-0.6, 0.3, 1.0),
            Tuple::new_point(0.4, 0.4, -1.0),
            Tuple::new_point(1.0, 1.0, 1.0),
            Tuple::new_point(-1.0, -1.0, -1.0),
        ];
        let normals = [
            Tuple::new_vector(1.0, 0.0, 0.0),
            Tuple::new_vector(-1.0, 0.0, 0.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
            Tuple::new_vector(0.0, -1.0, 0.0),
            Tuple::new_vector(0.0, 0.0, 1.0),
            Tuple::new_vector(0.0, 0.0, -1.0),
            Tuple::new_vector(1.0, 0.0, 0.0),
            Tuple::new_vector(-1.0, 0.0, 0.0),
        ];
        for i in 0..8 {
            let cube_box = Box::new(cube.clone());
            let normal = cube.local_normal_at(&points[i], &Intersection::new(1.0, cube_box));
            assert_eq!(normal, normals[i]);
        }
    }
}
