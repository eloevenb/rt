use minifb::{Key, Window, WindowOptions};
use rt::objects::Object;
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
use rt::patterns::checker::CheckerPattern;
use rt::patterns::solid::SolidPattern;
use rt::objects::cube::Cube;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;
const WALL_HEIGHT: f64 = 3.0;
const WALL_WIDTH: f64 = 8.0;
const WALL_THICKNESS: f64 = 0.2;
const WALL_CENTER: f64 = WALL_WIDTH / 2.0;

fn initialize_world() -> World {
    let mut world = World::new();
    

    let mut front_wall: Cube = Cube::new();
    front_wall.set_transform(&(Matrix::translation(0.0, WALL_HEIGHT, WALL_CENTER) * Matrix::scaling(WALL_WIDTH, WALL_HEIGHT, WALL_THICKNESS)));
    front_wall.set_material(Material::plank(0.1, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 11234));
    front_wall.material.ambient = 0.3;
    front_wall.material.diffuse = 0.7;
    front_wall.material.specular = 0.0;
    front_wall.casts_shadow = false;
    front_wall.set_index(world.next_id);
    world.add_object(Box::new(front_wall));

    let mut left_wall: Cube = Cube::new();
    left_wall.set_transform(&(Matrix::translation(-WALL_CENTER, WALL_HEIGHT, 0.0) * Matrix::rotation_y(PI / 2.0) * Matrix::scaling(WALL_WIDTH, WALL_HEIGHT, WALL_THICKNESS)));
    left_wall.set_material(Material::plank(0.1, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 23423));
    left_wall.material.ambient = 0.3;
    left_wall.material.diffuse = 0.7;
    left_wall.material.specular = 0.0;
    left_wall.casts_shadow = false;
    left_wall.set_index(world.next_id);
    world.add_object(Box::new(left_wall));

    let mut back_wall = Cube::new();
    back_wall.set_transform(&(Matrix::translation(0.0, WALL_HEIGHT, -WALL_CENTER) * Matrix::scaling(WALL_WIDTH, WALL_HEIGHT, WALL_THICKNESS)));
    back_wall.set_material(Material::plank(0.1, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 89734));
    back_wall.material.ambient = 0.3;
    back_wall.material.diffuse = 0.7;
    back_wall.material.specular = 0.0;
    back_wall.casts_shadow = false;
    back_wall.set_index(world.next_id);
    world.add_object(Box::new(back_wall));

    let mut right_wall = Cube::new();
    right_wall.set_transform(&(Matrix::translation(WALL_CENTER, WALL_HEIGHT, 0.0) * Matrix::rotation_y(PI / 2.0) * Matrix::scaling(WALL_WIDTH, WALL_HEIGHT, WALL_THICKNESS)));
    right_wall.set_material(Material::plank(0.1, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 120834));
    right_wall.material.ambient = 0.3;
    right_wall.material.diffuse = 0.7;
    right_wall.material.specular = 0.0;
    right_wall.casts_shadow = false;
    right_wall.set_index(world.next_id);
    world.add_object(Box::new(right_wall));

    let mut floor = Plane::new();
    floor.set_transform(&(Matrix::translation(0.0, 0.0, 0.0)));
    floor.material.pattern = Some(Box::new(CheckerPattern::new_with_transform(
        Box::new(SolidPattern::new(Color::DARK_GRAY)),
        Box::new(SolidPattern::new(Color::LIGHT_GRAY)),
        Matrix::scaling(0.8, 0.8, 0.8)
    )));
    floor.material.ambient = 0.5;
    floor.material.diffuse = 0.4;
    floor.material.specular = 0.5;
    floor.material.shininess = 200.0;
    floor.material.reflective = 0.3;
    floor.casts_shadow = false;
    floor.set_index(world.next_id);
    world.add_object(Box::new(floor));

    let mut ceiling = Plane::new();
    ceiling.set_transform(&(Matrix::translation(0.0, WALL_HEIGHT, 0.0)));
    ceiling.material.pattern = Some(Box::new(SolidPattern::new(Color::WHITE)));
    ceiling.material.ambient = 0.3;
    ceiling.material.diffuse = 0.7;
    ceiling.material.specular = 0.0;
    ceiling.casts_shadow = false;
    ceiling.set_index(world.next_id);
    world.add_object(Box::new(ceiling));

    let mut mirror = Cube::new();
    mirror.set_transform(&(Matrix::translation(WALL_CENTER / 2.0 - 1.0, WALL_HEIGHT / 2.0, WALL_CENTER - WALL_THICKNESS - 0.05) * Matrix::scaling(2.0, 0.6, 0.03)));
    mirror.material.pattern = Some(Box::new(SolidPattern::new(Color::DARK_GRAY)));
    mirror.material.ambient = 0.01;
    mirror.material.diffuse = 0.01;
    mirror.material.specular = 1.0;
    mirror.material.shininess = 200.0;
    mirror.material.reflective = 1.00;
    mirror.casts_shadow = false;
    mirror.set_index(world.next_id);
    world.add_object(Box::new(mirror));

    let mut sphere = Sphere::new();
    sphere.set_transform(&(Matrix::translation(0.0, 0.5, WALL_CENTER - 1.0) * Matrix::scaling(0.5, 0.5, 0.5)));
    sphere.material.pattern = Some(Box::new(SolidPattern::new(Color::new(0.02, 0.2, 0.03))));
    sphere.material.ambient = 0.2;
    sphere.material.diffuse = 0.2;
    sphere.material.transparency = 0.9;
    sphere.material.refractive_index = 1.5;
    sphere.material.reflective = 0.7;
    sphere.material.specular = 0.7;
    sphere.casts_shadow = false;
    sphere.set_index(world.next_id);
    world.add_object(Box::new(sphere));

    let light = PointLight::new(Tuple::new_point(-1.0, 2.9, -1.0), Color::new(0.8, 0.8, 0.8));
    world.lights.push(light);

    world
}

fn main() {
    let world = initialize_world();

    // Position the camera at the center of the square
    let camera: Camera = Camera::with_transform(
        WIDTH,
        HEIGHT,
        PI / 3.0,
        Matrix::view_transform(
            &Tuple::new_point(2.0, 1.8, -2.0), // Camera at the center
            &Tuple::new_point(1.6, 1.65, -1.0), // Look towards the positive z-axis
            &Tuple::new_vector(0.0, 1.0, 0.0) // Up direction
        ),
        5
    );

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
