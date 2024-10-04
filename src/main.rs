use minifb::{Key, Window, WindowOptions};
use rt::point::Point;
use rt::color::Color;
use rt::canvas::Canvas;
use rt::vector::Vector;
use std::collections::VecDeque;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    let mut trail: VecDeque<Point> = VecDeque::new();
    let mut tick_count = 0;
    let mut canvas = Canvas::new(WIDTH, HEIGHT);
    let background_color = Color::new(0.0, 0.0, 0.0);
    let trail_color = Color::new(0.7, 0.1, 0.2);
    let speed = 1.0;
    let mut delta = Vector::new(0.2, 0.3, 0.0) * speed;
    let mut position = Point::new(0.0, 0.0, 0.0);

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
        tick_count += 1;
        if tick_count >= 300 {
            tick_count = 0;
        } else if tick_count >= 200 {
            delta = delta.rotate(0.01);
        } else if tick_count >= 100 {
            delta = delta.rotate(-0.01);
        }
        if trail.len() > 100 {
            trail.pop_front();
        }
        trail.push_back(position);
        position = position + delta;
        canvas.fill(background_color.to_u32());
        for point in trail.iter() {
            canvas.write_pixel(point.x().floor() as usize, point.y().floor() as usize, trail_color.to_u32());
        }
        window.update_with_buffer(canvas.get_pixels(), WIDTH, HEIGHT).unwrap();
        if position.x() > WIDTH as f64 || position.x() < 0.0 || position.y() > HEIGHT as f64 || position.y() < 0.0 {
            delta = delta.rotate(0.1);
        }
    }


}