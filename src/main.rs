use minifb::{Key, Window, WindowOptions};
use rt::objects::Object;
use rt::tuple::Tuple;
use rt::color::Color;
use rt::matrix::Matrix;
use rt::objects::plane::Plane;
use rt::material::Material;
use rt::world::World;
use rt::camera::Camera;
use std::f64::consts::PI;
use std::fs;
use rt::patterns::checker::CheckerPattern;
use rt::patterns::solid::SolidPattern;
use rt::objects::group::Group;
use rt::objects::cube::Cube;
use rt::light::PointLight;
const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn initialize_world() -> World {
    let mut world = World::new();
    let wall_width = 1.0 / 20.0;
    let mirror_depth = wall_width / 10.0;
    
    let mut floor = Plane::new(world.next_id);
    floor.material.pattern = Some(Box::new(CheckerPattern::new_with_transform(
        Box::new(SolidPattern::new(Color::DARK_GRAY)),
        Box::new(SolidPattern::new(Color::LIGHT_GRAY)),
        Matrix::scaling(0.5, 0.5, 0.5)
    )));
    floor.material.ambient = 0.5;
    floor.material.diffuse = 0.4;
    floor.material.specular = 0.5;
    floor.material.shininess = 200.0;
    floor.material.reflective = 0.3;
    floor.casts_shadow = false;
    world.add_object(Box::new(floor));
    
    let mut ceiling = Plane::new(world.next_id);
    ceiling.set_transform(&(Matrix::translation(0.0, 2.0, 0.0)));
    ceiling.material.pattern = Some(Box::new(SolidPattern::new(Color::WHITE)));
    ceiling.material.ambient = 0.3;
    ceiling.material.diffuse = 0.7;
    ceiling.material.specular = 0.0;
    ceiling.casts_shadow = false;
    world.add_object(Box::new(ceiling));

    let mut left_wall = Cube::new(world.next_id);
    left_wall.set_transform(&(Matrix::translation(-1.0, 1.0, 0.0) * Matrix::rotation_y(PI / 2.0) * Matrix::scaling(1.0, 1.0, wall_width)));
    left_wall.set_material(Material::plank(0.3, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 11234));
    left_wall.material.ambient = 0.3;
    left_wall.material.diffuse = 0.7;
    left_wall.material.specular = 0.0;
    left_wall.casts_shadow = false;
    world.add_object(Box::new(left_wall));

    let mut right_wall = Cube::new(world.next_id);
    right_wall.set_transform(&(Matrix::translation(1.0, 1.0, 0.0) * Matrix::rotation_y(PI / 2.0) * Matrix::scaling(1.0, 1.0, wall_width)));
    right_wall.set_material(Material::plank(0.3, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 11234));
    right_wall.material.ambient = 0.3;
    right_wall.material.diffuse = 0.7;
    right_wall.material.specular = 0.0;
    right_wall.casts_shadow = false;
    world.add_object(Box::new(right_wall));

    let mut back_wall = Cube::new(world.next_id);
    back_wall.set_transform(&(Matrix::translation(0.0, 1.0, -1.0) * Matrix::scaling(1.0, 1.0, wall_width)));
    back_wall.set_material(Material::plank(0.3, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 89734));
    back_wall.material.ambient = 0.3;
    back_wall.material.diffuse = 0.7;
    back_wall.material.specular = 0.0;
    back_wall.casts_shadow = false;
    world.add_object(Box::new(back_wall));

    let mut front_wall = Cube::new(world.next_id);
    front_wall.set_transform(&(Matrix::translation(0.0, 1.0, 1.0) * Matrix::scaling(1.0, 1.0, wall_width)));
    front_wall.set_material(Material::plank(0.3, 0.7, Color::new(0.49,0.36,0.24), Color::new(0.64, 0.454, 0.286), Color::new(0.39,0.26,0.18), 0.2, 11234));
    front_wall.material.ambient = 0.3;
    front_wall.material.diffuse = 0.7;
    front_wall.material.specular = 0.0;
    front_wall.casts_shadow = false;
    world.add_object(Box::new(front_wall));

    let mut mirror = Cube::new(world.next_id);
    mirror.set_transform(
        &(Matrix::translation(0.0, 1.0, 1.0 - mirror_depth - wall_width)
          * Matrix::scaling(0.4, 0.5, mirror_depth)
    ));
    mirror.material.pattern = None;
    mirror.material.color = Color::new(0.0, 0.0, 0.0);
    mirror.material.ambient = 0.1;
    mirror.material.diffuse = 0.1;
    mirror.material.specular = 0.8;
    mirror.material.shininess = 400.0;
    mirror.material.reflective = 0.9;
    mirror.casts_shadow = false;
    world.add_object(Box::new(mirror));

    let mut room = Group::new(world.next_id);
    for i in 0..world.objects.len() {
        room.add_object(world.objects[&i].get_index());
        if let Some(object) = world.objects.get_mut(&i) {
            object.as_mut().set_parent(Some(room.get_index()));
        }
    }
    room.set_transform(&(Matrix::scaling(3.0, 1.5, 3.0)));
    world.add_object(Box::new(room));

    let light = PointLight::new(Tuple::new_point(-4.0, 1.5, -4.0), Color::new(1.0, 1.0, 1.0));
    world.lights.push(light);

    world
}

fn main() {
    let world = initialize_world();

    let camera: Camera = Camera::with_transform(
        WIDTH,
        HEIGHT,
        PI / 3.0,
        Matrix::view_transform(
            &Tuple::new_point(0.0, 1.5, -2.0),
            &Tuple::new_point(0.0, 1.4, 0.0),
            &Tuple::new_vector(0.0, 1.0, 0.0)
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
