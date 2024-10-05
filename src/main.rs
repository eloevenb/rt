use minifb::{Key, Window, WindowOptions};
use rt::point::Point;
use rt::color::Color;
use rt::canvas::Canvas;
use rt::matrix::Matrix;
use rt::sphere::Sphere;
use rt::object::Object;
use rt::ray::Ray;
use rt::intersection::hit;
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
    let sphere_transform = Matrix::translation(0.0, 0.0, 5.0) * Matrix::scaling(0.5, 0.5, 0.5);
    let sphere_color = Color::new(1.0, 0.0, 0.0);
    let ray_origin = Point::new(0.0, 0.0, 0.0);
    let mut sphere = Sphere::new();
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
        for y in 0..HEIGHT {
            let world_y = half - pixel_size * y as f64;
            for x in 0..WIDTH {
                let world_x = -half + pixel_size * x as f64;
                let position = Point::new(world_x, world_y, wall_position.z());
                let ray = Ray::new(ray_origin, (position - ray_origin).normalize());
                let intersections = sphere.intersect(&ray);
                let hit = hit(&intersections);
                if hit.is_some() {
                    canvas.write_pixel(x, y, sphere_color.to_u32());
                }
            }
        }
        
        window.update_with_buffer(canvas.get_pixels(), WIDTH, HEIGHT).unwrap();
    }
    let ppm = canvas.to_ppm();
    fs::write("output.ppm", ppm).unwrap();
}
