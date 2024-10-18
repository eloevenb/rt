use minifb::{Key, Window, WindowOptions};
use rt::tuple::Tuple;
use rt::color::Color;
use rt::canvas::Canvas;
use rt::matrix::Matrix;
use rt::sphere::Sphere;
use rt::object::{Object, hit};
use rt::ray::Ray;
use rt::material::Material;
use rt::light::PointLight;
use std::fs;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let wall_color = Color::new(0.0, 0.0, 0.0);
    let wall_position = Tuple::new_point(0.0, 0.0, 10.0);
    let wall_size = 7.0;
    let pixel_size = wall_size / WIDTH as f64;
    let half = wall_size / 2.0;
    let sphere_transform = Matrix::translation(0.0, 0.35, 5.0) * Matrix::scaling(1.0, 1.0, 1.0);
    let ray_origin = Tuple::new_point(0.0, 0.0, 0.0);
    let mut sphere = Sphere::new();
    let mut sphere_material = Material::new();
    let mut angle = 0.0;
    sphere_material.set_color(Color::new(1.0, 0.2, 0.3));
    sphere_material.set_diffuse(0.5);
    sphere_material.set_specular(0.6);
    sphere_material.set_shininess(200.0);
    sphere_material.set_ambient(0.4);
    sphere.set_material(&sphere_material);
    sphere.set_transform(&sphere_transform);

    canvas.fill(wall_color.to_u32());
    let mut window = Window::new(
        "Ray Tracer",
        WIDTH,
        HEIGHT,
        WindowOptions::default()
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    while window.is_open() && !window.is_key_down(Key::Escape) {
        canvas.fill(wall_color.to_u32());
        angle += 0.1; // Increment the angle for rotation
        let light_position = Tuple::new_point(
            10.0 * (angle as f64).cos(),
            10.0,
            10.0 * (angle as f64).sin()
        );
        let light = PointLight::new(light_position, Color::new(1.0, 1.0, 1.0));

        for y in 0..HEIGHT {
            let world_y = half - pixel_size * y as f64;
            for x in 0..WIDTH {
                let world_x = -half + pixel_size * x as f64;
                let position = Tuple::new_point(world_x, world_y, wall_position.z());
                let ray = Ray::new(ray_origin.clone(), (position - ray_origin.clone()).normalize());
                let intersections = sphere.intersect(&ray);
                if let Some(hit) = hit(&intersections) {
                    let point = ray.position(hit.t);
                    let normal = hit.object.get_normal(&point);
                    let eye = -ray.direction;
                    let color = hit.object.get_material().lighting(light.clone(), point, eye, normal);
                    canvas.write_pixel(x, y, color.to_u32());
                }
            }
        }
        
        window.update_with_buffer(canvas.get_pixels(), WIDTH, HEIGHT).unwrap();
    }
    let ppm = canvas.to_ppm();
    fs::write("output.ppm", ppm).unwrap();
}
