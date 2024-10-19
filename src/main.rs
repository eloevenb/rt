use minifb::{Key, Window, WindowOptions};
use rt::tuple::Tuple;
use rt::color::Color;
use rt::matrix::Matrix;
use rt::objects::sphere::Sphere;
use rt::objects::plane::Plane;
use rt::material::Material;
use rt::light::PointLight;
use rt::world::World;
use rt::camera::Camera;
use std::f64::consts::PI;
use std::fs;
use std::sync::Arc;
use rt::patterns::stripe::StripePattern;
use rt::patterns::gradient::GradientPattern;
use rt::patterns::ring::RingPattern;
use rt::patterns::checker::CheckerPattern;
use rt::patterns::Pattern;
const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn main() {
    let mut world = World::new();
    
    let mut floor = Plane::new();
    floor.material = Material::new();
    floor.material.color = Color::new(1.0, 0.4, 0.4);
    floor.material.specular = 0.0;
    let mut floor_pattern = CheckerPattern::new(Color::GREEN, Color::WHITE);
    floor_pattern.set_transform(Matrix::rotation_y(PI / 4.0));
    floor.material.pattern = Some(Arc::new(floor_pattern));

    let mut left_wall = Plane::new();
    left_wall.transform = Matrix::translation(0.0, 0.0, 5.0) * Matrix::rotation_y(-PI / 4.0) * Matrix::rotation_x(PI / 2.0);
    left_wall.material = Material::new();
    left_wall.material.color = Color::WHITE;
    left_wall.material.specular = 0.0;

    let mut right_wall = Plane::new();
    right_wall.transform = Matrix::translation(0.0, 0.0, 5.0) * Matrix::rotation_y(PI / 4.0) * Matrix::rotation_x(PI / 2.0);
    right_wall.material = Material::new();
    right_wall.material.color = Color::WHITE;
    right_wall.material.specular = 0.0;

    let mut ceiling = Plane::new();
    ceiling.transform = Matrix::translation(0.0, 3.0, 0.0);
    ceiling.material = Material::new();
    ceiling.material.color = Color::WHITE;
    ceiling.material.specular = 0.0;

    let mut middle_sphere = Sphere::new();
    middle_sphere.transform = Matrix::translation(-0.5, 1.0, 0.5);
    middle_sphere.material = Material::new();
    middle_sphere.material.color = Color::new(0.1, 1.0, 0.5);
    middle_sphere.material.specular = 0.3;
    middle_sphere.material.diffuse = 0.7;
    let mut ring_pattern = RingPattern::new(Color::RED, Color::WHITE);
    ring_pattern.set_transform(Matrix::rotation_y(PI / 2.0) * Matrix::rotation_z(PI / 2.0) * Matrix::rotation_y(PI / 6.0)* Matrix::scaling(0.2, 0.2, 0.2));
    middle_sphere.material.pattern = Some(Arc::new(ring_pattern));

    let mut right_sphere = Sphere::new();
    right_sphere.transform = Matrix::translation(1.5, 0.5, -0.5) * Matrix::scaling(0.5, 0.5, 0.5);
    right_sphere.material = Material::new();
    right_sphere.material.color = Color::new(0.5, 1.0, 0.1);
    right_sphere.material.specular = 0.3;
    right_sphere.material.diffuse = 0.7;
    let mut gradient_pattern = GradientPattern::new(Color::new(1.0, 0.0, 0.0), Color::new(0.0, 1.0, 0.0));
    gradient_pattern.set_transform(Matrix::rotation_y(PI / 2.0) * Matrix::scaling(0.8, 0.8, 0.8));
    right_sphere.material.pattern = Some(Arc::new(gradient_pattern));

    let mut left_sphere = Sphere::new();
    left_sphere.transform = Matrix::translation(-1.0, 0.33, -1.75) * Matrix::scaling(0.33, 0.33, 0.33);
    left_sphere.material = Material::new();
    left_sphere.material.color = Color::new(1.0, 0.8, 0.1);
    left_sphere.material.specular = 0.3;
    left_sphere.material.diffuse = 0.7;
    let mut stripe_pattern = StripePattern::new(Color::new(1.0, 1.0, 1.0), Color::new(0.0, 0.0, 0.0));
    stripe_pattern.set_transform(Matrix::scaling(0.1, 0.1, 0.1));
    left_sphere.material.pattern = Some(Arc::new(stripe_pattern));

    let light = PointLight::new(Tuple::new_point(-7.0, 2.9, -7.0), Color::new(0.5, 0.5, 0.5));

    let second_light = PointLight::new(Tuple::new_point(10.0, 2.0, -10.0), Color::new(0.1, 0.1, 0.6));

    let camera: Camera = Camera::with_transform(
        WIDTH,
        HEIGHT,
        PI / 3.0,
        Matrix::view_transform(&Tuple::new_point(0.0, 1.5, -5.0), &Tuple::new_point(0.0, 1.0, 0.0), &Tuple::new_vector(0.0, 1.0, 0.0))
    );

    world.objects.push(Box::new(floor));
    world.objects.push(Box::new(left_wall));
    world.objects.push(Box::new(right_wall));
    world.objects.push(Box::new(middle_sphere));
    world.objects.push(Box::new(right_sphere));
    world.objects.push(Box::new(left_sphere));
    world.objects.push(Box::new(ceiling));
    world.lights.push(light);
    world.lights.push(second_light);
    let canvas = camera.render(&world);

    let mut window = Window::new(
        "Ray Tracer",
        WIDTH,
        HEIGHT,
        WindowOptions::default()
    ).unwrap_or_else(|e| {
        panic!("{}", e);
    });

    while window.is_open() && !window.is_key_down(Key::Escape) {
        window.update_with_buffer(canvas.get_pixels(), WIDTH, HEIGHT).unwrap();
    }
    let ppm = canvas.to_ppm();
    fs::write("output.ppm", ppm).unwrap();
}
