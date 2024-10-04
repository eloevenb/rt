use minifb::{Key, Window, WindowOptions};
use rt::point::Point;
use rt::color::Color;
use rt::canvas::Canvas;
use rt::vector::Vector;
use rt::matrix::Matrix;
use std::f64::consts::PI;
use std::fs;
use std::time::Instant;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let background_color = Color::new(0.0, 0.0, 0.0);
    let clock_color = Color::new(1.0, 1.0, 1.0);
    let origin = Point::new(WIDTH as f64 / 2.0, HEIGHT as f64 / 2.0, 0.0);
    let mut hour_positions = vec![];
    let time_vector = Vector::new(0.0, -100.0, 0.0);
    let start_time = Instant::now();

    for i in 0..12 {
        let hour_position = Matrix::rotation_z(i as f64 * PI / 6.0) * time_vector;
        hour_positions.push(origin + hour_position);
    }

    canvas.fill(background_color.to_u32());
    let mut window = Window::new(
        "Ray Tracer",
        WIDTH,
        HEIGHT,
        WindowOptions::default()
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let elapsed_time = start_time.elapsed().as_secs_f64();
        let second_rotation = 2.0 * PI * elapsed_time / 60.0;
        let minute_rotation = 2.0 * PI * elapsed_time / 3600.0;
        let hour_rotation = 2.0 * PI * elapsed_time / 43200.0;
        
        let second_rotation_matrix = Matrix::rotation_z(second_rotation);
        let minute_rotation_matrix = Matrix::rotation_z(minute_rotation);
        let hour_rotation_matrix = Matrix::rotation_z(hour_rotation);

        canvas.fill(background_color.to_u32());

        for point in hour_positions.iter() {
            canvas.write_pixel(point.x().floor() as usize, point.y().floor() as usize, clock_color.to_u32());
        }

        let second_vector = second_rotation_matrix * time_vector * 1.1;
        let magnitude = second_vector.magnitude();
        for i in 0..magnitude as usize {
            let point = origin + second_vector * i as f64 / magnitude;
            canvas.write_pixel(point.x().floor() as usize, point.y().floor() as usize, clock_color.to_u32());
        }

        let minute_vector = minute_rotation_matrix * time_vector * 0.9;
        let magnitude = minute_vector.magnitude();
        for i in 0..magnitude as usize {
            let point = origin + minute_vector * i as f64 / magnitude;
            canvas.write_pixel(point.x().floor() as usize, point.y().floor() as usize, clock_color.to_u32());
        }

        let hour_vector = hour_rotation_matrix * time_vector * 0.7;
        let magnitude = hour_vector.magnitude();
        for i in 0..magnitude as usize {
            let point = origin + hour_vector * i as f64 / magnitude;
            canvas.write_pixel(point.x().floor() as usize, point.y().floor() as usize, clock_color.to_u32());
        }
        window.update_with_buffer(canvas.get_pixels(), WIDTH, HEIGHT).unwrap();
    }
    let ppm = canvas.to_ppm();
    fs::write("output.ppm", ppm).unwrap();
}
