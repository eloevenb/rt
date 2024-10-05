use minifb::{Key, Window, WindowOptions};
use rt::point::Point;
use rt::color::Color;
use rt::canvas::Canvas;
use rt::matrix::Matrix;
use rt::sphere::Sphere;
use rt::object::Object;
use rt::ray::Ray;
use rt::intersection::hit;
use rt::material::Material;
use rt::light::PointLight;
use std::fs;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let wall_color = Color::new(0.0, 0.0, 0.0);
    let wall_position = Point::new(0.0, 0.0, 10.0);
    let wall_size = 7.0;
    let pixel_size = wall_size / WIDTH as f64;
    let half = wall_size / 2.0;
    let sphere_transform = Matrix::translation(0.0, 0.35, 5.0) * Matrix::scaling(1.0, 1.0, 1.0);
    let ray_origin = Point::new(0.0, 0.0, 0.0);
    let mut sphere = Sphere::new();
    let mut sphere_material = Material::new();
    let light_position = PointLight::new(Point::new(-10.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));
    sphere_material.set_color(Color::new(1.0, 0.2, 0.3));
    sphere_material.set_diffuse(0.7);
    sphere_material.set_specular(0.2);
    sphere_material.set_shininess(200.0);
    sphere_material.set_ambient(0.1);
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
        for y in 0..HEIGHT {
            let world_y = half - pixel_size * y as f64;
            for x in 0..WIDTH {
                let world_x = -half + pixel_size * x as f64;
                let position = Point::new(world_x, world_y, wall_position.z());
                let ray = Ray::new(ray_origin, (position - ray_origin).normalize());
                let intersections = sphere.intersect(&ray);
                let hit = hit(&intersections);
                if hit.is_some() {
                    let hit = hit.unwrap();
                    let point = ray.position(hit.get_t());
                    let normal = hit.get_object().get_normal(&point);
                    let eye = -ray.get_direction();
                    let color = hit.get_object().get_material().lighting(light_position, point, eye, normal);
                    canvas.write_pixel(x, y, color.to_u32());
                }
            }
        }
        
        window.update_with_buffer(canvas.get_pixels(), WIDTH, HEIGHT).unwrap();
    }
    let ppm = canvas.to_ppm();
    fs::write("output.ppm", ppm).unwrap();
}
