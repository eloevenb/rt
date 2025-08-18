use crate::canvas::Canvas;
use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;
use crate::world::World;

#[derive(Debug)]
pub struct Camera {
    pub hsize: usize,
    pub vsize: usize,
    pub fov: f64,
    pub transform: Matrix,
    pub pixel_size: f64,
    pub half_width: f64,
    pub half_height: f64,
    pub max_reflections: usize,
}

impl Camera {
    pub fn new(hsize: usize, vsize: usize, fov: f64, max_reflections: usize) -> Self {
        Camera::with_transform(hsize, vsize, fov, Matrix::identity(4, 4), max_reflections)
    }

    pub fn with_transform(
        hsize: usize,
        vsize: usize,
        fov: f64,
        transform: Matrix,
        max_reflections: usize,
    ) -> Self {
        let half_view = (fov / 2.0).tan();
        let aspect = hsize as f64 / vsize as f64;
        let half_width;
        let half_height;
        if hsize >= vsize {
            half_width = half_view;
            half_height = half_view / aspect;
        } else {
            half_width = half_view * aspect;
            half_height = half_view;
        }
        Self {
            hsize,
            vsize,
            fov,
            transform,
            pixel_size: half_width * 2.0 / hsize as f64,
            half_width,
            half_height,
            max_reflections,
        }
    }

    pub fn ray_for_pixel(&self, px: usize, py: usize) -> Ray {
        let x_offset = (px as f64 + 0.5) * self.pixel_size;
        let y_offset = (py as f64 + 0.5) * self.pixel_size;

        let world_x = self.half_width - x_offset;
        let world_y = self.half_height - y_offset;

        let transform_inverse = self.transform.inverse();
        let pixel = transform_inverse * Tuple::new_point(world_x, world_y, -1.0);
        let origin = transform_inverse * Tuple::new_point(0.0, 0.0, 0.0);
        let direction = (pixel - origin.clone()).normalize();
        Ray::new(origin, direction)
    }

    pub fn render(&self, world: &World) -> Canvas {
        let mut image = Canvas::new(self.hsize, self.vsize);
        for y in 0..self.vsize {
            for x in 0..self.hsize {
                let ray = self.ray_for_pixel(x, y);
                let color = world.color_at(&ray, self.max_reflections);
                image.write_pixel(x, y, color.to_u32());
            }
        }
        image
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::approx_eq;
    use crate::color::Color;
    use std::f64::consts::PI;

    #[test]
    fn test_camera() {
        let hsize = 160_usize;
        let vsize = 120_usize;
        let fov = PI / 2.0;
        let camera = Camera::new(hsize, vsize, fov, 5);
        assert_eq!(camera.hsize, hsize);
        assert_eq!(camera.vsize, vsize);
        assert_eq!(camera.fov, fov);
        assert_eq!(camera.transform, Matrix::identity(4, 4));
    }

    #[test]
    fn test_camera_horizontal_canvas() {
        let camera = Camera::new(200_usize, 125_usize, PI / 2.0, 5);
        assert!(approx_eq(camera.pixel_size, 0.01));
    }

    #[test]
    fn test_camera_vertical_canvas() {
        let camera = Camera::new(125_usize, 200_usize, PI / 2.0, 5);
        assert!(approx_eq(camera.pixel_size, 0.01));
    }

    #[test]
    fn test_camera_center_ray() {
        let camera = Camera::new(201_usize, 101_usize, PI / 2.0, 5);
        let ray = camera.ray_for_pixel(100, 50);
        assert!(ray.origin.approx_eq(&Tuple::new_point(0.0, 0.0, 0.0)));
        assert!(ray.direction.approx_eq(&Tuple::new_vector(0.0, 0.0, -1.0)));
    }

    #[test]
    fn test_camera_corner_ray() {
        let camera = Camera::new(201_usize, 101_usize, PI / 2.0, 5);
        let ray = camera.ray_for_pixel(0, 0);
        assert!(ray.origin.approx_eq(&Tuple::new_point(0.0, 0.0, 0.0)));
        assert!(ray
            .direction
            .approx_eq(&Tuple::new_vector(0.66519, 0.33259, -0.66851)));
    }

    #[test]
    fn test_camera_transformed_ray() {
        let mut camera = Camera::new(201_usize, 101_usize, PI / 2.0, 5);
        camera.transform = Matrix::rotation_y(PI / 4.0) * Matrix::translation(0.0, -2.0, 5.0);
        let ray = camera.ray_for_pixel(100, 50);
        assert!(ray.origin.approx_eq(&Tuple::new_point(0.0, 2.0, -5.0)));
        assert!(ray.direction.approx_eq(&Tuple::new_vector(
            2.0_f64.sqrt() / 2.0,
            0.0,
            -(2.0_f64.sqrt() / 2.0)
        )));
    }

    #[test]
    fn test_camera_render() {
        let mut world = World::default();
        let transform = Matrix::view_transform(
            &Tuple::new_point(0.0, 0.0, -5.0),
            &Tuple::new_point(0.0, 0.0, 0.0),
            &Tuple::new_vector(0.0, 1.0, 0.0),
        );
        let camera = Camera::with_transform(11, 11, PI / 2.0, transform, 5);
        let image = camera.render(&mut world);
        assert_eq!(
            image.get_pixel(5, 5),
            Some(Color::new(0.38066, 0.47583, 0.2855).to_u32())
        );
    }
}
