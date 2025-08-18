use crate::constants::EPSILON;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
use std::fmt::Debug;
pub mod cone;
pub mod cube;
pub mod cylinder;
pub mod group;
pub mod plane;
pub mod smooth_triangle;
pub mod sphere;
pub mod triangle;

////////////////////
/// Object Trait ///
////////////////////

pub trait Object: Debug + Send + Sync {
    fn is_group(&self) -> bool;
    fn set_bounds(&mut self, bounds: Bounds);
    fn get_bounds(&self) -> Bounds;
    fn get_transform(&self) -> &Matrix;
    fn set_transform(&mut self, transform: &Matrix);
    fn local_normal_at(&self, local_point: &Tuple, intersection: &Intersection) -> Tuple;
    fn get_material(&self) -> &Material;
    fn set_material(&mut self, material: Material);
    fn get_inherit_material(&self) -> bool;
    fn set_inherit_material(&mut self, inherit_material: bool);
    fn local_intersect(&self, local_ray: &Ray) -> Vec<Intersection>;
    fn intersect(&self, ray: &Ray) -> Vec<Intersection> {
        let local_ray = ray.transform(self.get_transform().inverse());
        self.local_intersect(&local_ray)
    }
    fn normal_at(&self, world_point: &Tuple, intersection: &Intersection) -> Tuple {
        let local_point = self.world_to_object(world_point);
        let local_normal = self.local_normal_at(&local_point, intersection);
        self.normal_to_world(&local_normal)
    }
    fn world_to_object(&self, world_point: &Tuple) -> Tuple {
        self.get_transform().inverse() * world_point.clone()
    }
    fn normal_to_world(&self, local_normal: &Tuple) -> Tuple {
        let inverse_transform = self.get_transform().inverse();
        let mut normal = inverse_transform.transpose() * local_normal.clone();
        normal.coordinates[3] = 0.0;
        normal.normalize()
    }
    fn casts_shadow(&self) -> bool;
    fn get_precomputed_bounds(&self) -> Option<Bounds>;
    fn get_local_bounds(&self) -> Bounds;
    fn clone_box(&self) -> Box<dyn Object>;
    fn get_children(&self) -> &[Box<dyn Object>];
}

////////////////////
/// Intersection ///
////////////////////

#[derive(Debug)]
pub struct Intersection {
    pub t: f64,
    pub object: Box<dyn Object>,
    pub u: Option<f64>,
    pub v: Option<f64>,
}

impl Intersection {
    pub fn new(t: f64, object: Box<dyn Object>) -> Self {
        Self {
            t,
            object,
            u: None,
            v: None,
        }
    }

    pub fn with_uv(t: f64, object: Box<dyn Object>, u: f64, v: f64) -> Self {
        Self {
            t,
            object,
            u: Some(u),
            v: Some(v),
        }
    }

    pub fn prepare_computations(&self, ray: &Ray, intersections: &[Intersection]) -> Computations {
        let point = ray.position(self.t);
        let normal = self.object.normal_at(&point, self);
        let eye = -ray.direction.clone();
        let inside = normal.dot(&eye) < 0.0;
        let normal = if inside { -normal } else { normal };
        let over_point = point.clone() + normal.clone() * EPSILON;
        let under_point = point.clone() - normal.clone() * EPSILON;
        let reflectv = ray.direction.reflect(&normal);
        let mut containers: Vec<Box<dyn Object>> = Vec::new();
        let mut n1 = 1.0;
        let mut n2 = 1.0;

        for intersection in intersections {
            if intersection == self {
                n1 = if containers.is_empty() {
                    1.0
                } else {
                    containers.last().unwrap().get_material().refractive_index
                };
            }

            if let Some(index) = containers.iter().position(|obj| {
                // Simple object identity check - comparing memory addresses of material/transform
                obj.get_material() as *const Material
                    == intersection.object.get_material() as *const Material
                    && obj.get_transform() as *const Matrix
                        == intersection.object.get_transform() as *const Matrix
            }) {
                containers.remove(index);
            } else {
                containers.push(intersection.object.clone_box());
            }

            if intersection == self {
                n2 = if containers.is_empty() {
                    1.0
                } else {
                    containers.last().unwrap().get_material().refractive_index
                };
                break;
            }
        }

        Computations::new(
            self.t,
            self.object.clone_box(),
            point,
            eye,
            normal,
            inside,
            over_point,
            under_point,
            reflectv,
            n1,
            n2,
        )
    }
}

impl PartialEq for Intersection {
    fn eq(&self, other: &Self) -> bool {
        // Since we can't easily compare object pointers, compare by t value and material/transform addresses
        self.t == other.t
            && self.object.get_material() as *const Material
                == other.object.get_material() as *const Material
            && self.object.get_transform() as *const Matrix
                == other.object.get_transform() as *const Matrix
    }
}

impl Clone for Intersection {
    fn clone(&self) -> Self {
        Self {
            t: self.t,
            object: self.object.clone_box(),
            u: self.u,
            v: self.v,
        }
    }
}

/**
 *  Returns the first hit of the intersection array (if there is one), else -> None
 */
pub fn hit(intersections: &[Intersection]) -> Option<&Intersection> {
    intersections
        .iter()
        .filter(|i| i.t >= 0.0)
        .min_by(|a, b| a.t.partial_cmp(&b.t).unwrap())
}

////////////////////
/// Computations ///
////////////////////

#[derive(Debug)]
pub struct Computations {
    pub t: f64,
    pub object: Box<dyn Object>,
    pub point: Tuple,
    pub eye_vector: Tuple,
    pub normal_vector: Tuple,
    pub inside: bool,
    pub over_point: Tuple,
    pub under_point: Tuple,
    pub reflectv: Tuple,
    pub n1: f64,
    pub n2: f64,
}

impl Computations {
    pub fn new(
        t: f64,
        object: Box<dyn Object>,
        point: Tuple,
        eye_vector: Tuple,
        normal_vector: Tuple,
        inside: bool,
        over_point: Tuple,
        under_point: Tuple,
        reflectv: Tuple,
        n1: f64,
        n2: f64,
    ) -> Self {
        Self {
            t,
            object,
            point,
            eye_vector,
            normal_vector,
            inside,
            over_point,
            under_point,
            reflectv,
            n1,
            n2,
        }
    }

    pub fn schlick(&self) -> f64 {
        let mut cos = self.eye_vector.dot(&self.normal_vector);

        // Total internal reflection can only occur if n1 > n2
        if self.n1 > self.n2 {
            let n = self.n1 / self.n2;
            let sin2_theta = n * n * (1.0 - cos * cos);
            if sin2_theta > 1.0 {
                return 1.0;
            }
            let cos_theta = (1.0 - sin2_theta).sqrt();
            cos = cos_theta;
        }

        let r0 = ((self.n1 - self.n2) / (self.n1 + self.n2)).powi(2);
        r0 + (1.0 - r0) * (1.0 - cos).powi(5)
    }
}

////////////////////
/// Bounding Box ///
////////////////////

#[derive(Debug)]
pub struct Bounds {
    pub min: Tuple,
    pub max: Tuple,
}

impl Clone for Bounds {
    fn clone(&self) -> Self {
        Self {
            min: self.min.clone(),
            max: self.max.clone(),
        }
    }
}

impl Bounds {
    pub fn new(min: Tuple, max: Tuple) -> Self {
        Self { min, max }
    }

    pub fn set_min(&mut self, min: Tuple) {
        self.min = min;
    }

    pub fn set_max(&mut self, max: Tuple) {
        self.max = max;
    }

    pub fn get_corners(&self) -> [Tuple; 8] {
        [
            self.min.clone(),
            Tuple::new_point(self.min.x(), self.min.y(), self.max.z()),
            Tuple::new_point(self.min.x(), self.max.y(), self.min.z()),
            Tuple::new_point(self.min.x(), self.max.y(), self.max.z()),
            Tuple::new_point(self.max.x(), self.min.y(), self.min.z()),
            Tuple::new_point(self.max.x(), self.min.y(), self.max.z()),
            Tuple::new_point(self.max.x(), self.max.y(), self.min.z()),
            self.max.clone(),
        ]
    }

    pub fn check_axis(&self, origin: f64, direction: f64, min: f64, max: f64) -> (f64, f64) {
        let tmin_numerator = min - origin;
        let tmax_numerator = max - origin;
        let tmin: f64;
        let tmax: f64;

        if direction.abs() >= EPSILON {
            tmin = tmin_numerator / direction;
            tmax = tmax_numerator / direction;
        } else {
            tmin = tmin_numerator * std::f64::INFINITY;
            tmax = tmax_numerator * std::f64::INFINITY;
        }
        if tmin > tmax {
            (tmax, tmin)
        } else {
            (tmin, tmax)
        }
    }

    pub fn intersects(&self, local_ray: &Ray) -> bool {
        let (xtmin, xtmax) = self.check_axis(
            local_ray.origin.x(),
            local_ray.direction.x(),
            self.min.x(),
            self.max.x(),
        );
        let (ytmin, ytmax) = self.check_axis(
            local_ray.origin.y(),
            local_ray.direction.y(),
            self.min.y(),
            self.max.y(),
        );

        let tmin = xtmin.max(ytmin);
        let tmax = xtmax.min(ytmax);
        if tmin > tmax {
            return false;
        }

        let (ztmin, ztmax) = self.check_axis(
            local_ray.origin.z(),
            local_ray.direction.z(),
            self.min.z(),
            self.max.z(),
        );

        let tmin = tmin.max(ztmin);
        let tmax = tmax.min(ztmax);
        if tmin > tmax {
            return false;
        }
        true
    }

    pub fn transform(&self, transform: &Matrix) -> Self {
        let corners = self.get_corners();
        let transformed_corners = corners.map(|corner| *transform * corner);
        let mut min: [f64; 3] = [std::f64::INFINITY; 3];
        let mut max: [f64; 3] = [-std::f64::INFINITY; 3];

        for corner in transformed_corners {
            for i in 0..3 {
                min[i] = min[i].min(corner.coordinates[i]);
                max[i] = max[i].max(corner.coordinates[i]);
            }
        }
        Self {
            min: Tuple::new_point(min[0], min[1], min[2]),
            max: Tuple::new_point(max[0], max[1], max[2]),
        }
    }

    pub fn merge(&self, other: &Self) -> Self {
        Self {
            min: Tuple::new_point(
                self.min.x().min(other.min.x()),
                self.min.y().min(other.min.y()),
                self.min.z().min(other.min.z()),
            ),
            max: Tuple::new_point(
                self.max.x().max(other.max.x()),
                self.max.y().max(other.max.y()),
                self.max.z().max(other.max.z()),
            ),
        }
    }

    pub fn center(&self) -> Tuple {
        Tuple::new_point(
            (self.min.x() + self.max.x()) / 2.0,
            (self.min.y() + self.max.y()) / 2.0,
            (self.min.z() + self.max.z()) / 2.0,
        )
    }
}
