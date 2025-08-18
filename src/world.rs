use crate::acceleration::bvh;
use crate::color::Color;
use crate::light::PointLight;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::objects::sphere::Sphere;
use crate::objects::{Computations, Intersection, Object};
use crate::ray::Ray;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct World {
    pub objects: Vec<Box<dyn Object>>,
    pub lights: Vec<PointLight>,
}

impl World {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Object>) {
        self.objects.push(object);
    }

    /// Reorganize the world's objects using BVH for improved performance
    ///
    /// # Arguments
    /// * `min_group_size` - Minimum number of objects before stopping subdivision
    pub fn build_bvh(&mut self, min_group_size: usize) {
        if self.objects.len() <= 1 {
            return; // No need for BVH with 0 or 1 objects
        }

        // Take all objects out of the world
        let objects = std::mem::take(&mut self.objects);

        // Create BVH organization
        let bvh_root = bvh::create_bvh(objects, min_group_size);

        // Put the BVH root back as the only object in the world
        self.objects.push(bvh_root);
    }

    pub fn default() -> Self {
        let mut world = Self::new();
        let mut s1 = Sphere::new();
        let mut m = Material::new();
        let point_light = PointLight::new(
            Tuple::new_point(-10.0, 10.0, -10.0),
            Color::new(1.0, 1.0, 1.0),
        );

        let base = Color::new(0.8, 1.0, 0.6);
        m.ambient = base * 0.1;
        m.diffuse = base * 0.7;
        m.specular = Color::new(0.2, 0.2, 0.2);
        s1.set_material(m);
        world.add_object(Box::new(s1));
        let mut s2 = Sphere::new();
        s2.set_transform(&Matrix::scaling(0.5, 0.5, 0.5));
        world.add_object(Box::new(s2));
        world.lights.push(point_light);
        world
    }

    pub fn intersect(&self, ray: &Ray) -> Vec<Intersection> {
        let mut intersections = Vec::new();
        for object in &self.objects {
            intersections.extend(object.intersect(ray));
        }
        intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        intersections
    }

    pub fn shade_hit(&self, comps: &Computations, remaining: usize) -> Color {
        let mut color = Color::new(0.0, 0.0, 0.0);
        for light in &self.lights {
            let material = comps.object.get_material();
            let shadowed = self.is_shadowed(light, &comps.over_point);
            let surface = material.lighting(
                &light,
                &*comps.object,
                &comps.over_point,
                &comps.eye_vector,
                &comps.normal_vector,
                shadowed,
            );
            let reflected = self.reflected_color(comps, remaining);
            let refracted = self.refracted_color(comps, remaining);
            if material.reflective > 0.0 && material.transparency > 0.0 {
                let reflectance = comps.schlick();
                color = color + surface + reflected * reflectance + refracted * (1.0 - reflectance);
            } else {
                color = color + surface + reflected + refracted;
            }
        }
        color
    }

    pub fn color_at(&self, ray: &Ray, remaining: usize) -> Color {
        let mut color = Color::new(0.0, 0.0, 0.0);
        let intersections = self.intersect(ray);
        let h = crate::objects::hit(&intersections);
        if h.is_some() {
            let comps = h.unwrap().prepare_computations(ray, &intersections);
            color = self.shade_hit(&comps, remaining);
        }
        color
    }

    pub fn is_shadowed(&self, light: &PointLight, point: &Tuple) -> bool {
        let v = light.position.clone() - point.clone();
        let distance = v.magnitude();
        let direction = v.normalize();
        let ray = Ray::new(point.clone(), direction);
        let intersections = self
            .intersect(&ray)
            .into_iter()
            .filter(|i| i.object.casts_shadow())
            .collect::<Vec<_>>();

        let h = crate::objects::hit(&intersections);
        if h.is_none() || h.unwrap().t >= distance {
            false
        } else {
            true
        }
    }

    pub fn reflected_color(&self, comps: &Computations, remaining: usize) -> Color {
        let material = comps.object.get_material();
        if material.reflective == 0.0 || remaining == 0 {
            Color::BLACK
        } else {
            let reflect_ray = Ray::new(comps.over_point.clone(), comps.reflectv.clone());
            let color = self.color_at(&reflect_ray, remaining - 1);
            color * material.reflective
        }
    }

    pub fn refracted_color(&self, comps: &Computations, remaining: usize) -> Color {
        let material = comps.object.get_material();
        if material.transparency == 0.0 || remaining == 0 {
            Color::BLACK
        } else {
            let n_ratio = comps.n1 / comps.n2;
            let cos_i = comps.eye_vector.dot(&comps.normal_vector);
            let sin2_t = n_ratio * n_ratio * (1.0 - cos_i * cos_i);
            if sin2_t > 1.0 {
                Color::BLACK
            } else {
                let cos_t = (1.0 - sin2_t).sqrt();
                let direction = comps.normal_vector.clone() * (n_ratio * cos_i - cos_t)
                    - comps.eye_vector.clone() * n_ratio;
                let refracted_ray = Ray::new(comps.under_point.clone(), direction);
                self.color_at(&refracted_ray, remaining - 1) * material.transparency
            }
        }
    }
}
