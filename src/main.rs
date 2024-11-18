use clap::Parser;
use minifb::{Key, Window, WindowOptions};
use rt::acceleration::bvh::BVH;
use rt::camera::Camera;
use rt::canvas::Canvas;
use rt::color::Color;
use rt::config::CliArgs;
use rt::light::PointLight;
use rt::material::Material;
use rt::matrix::Matrix;
use rt::objects::Object;
use rt::objects::{cube::Cube, group::Group, plane::Plane};
use rt::patterns::{checker::CheckerPattern, solid::SolidPattern};
use rt::tuple::Tuple;
use rt::world::World;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn initialize_world(args: &CliArgs) -> World {
    let mut world = World::new();

    let wall_width = 1.0 / 20.0;
    let mirror_depth = 1.0 / 20.0;
    let mut walls_material = Material::plank(
        0.2,
        0.8,
        Color::new(0.49, 0.36, 0.24),
        Color::new(0.64, 0.454, 0.286),
        Color::new(0.39, 0.26, 0.18),
        0.2,
        11234,
    );
    walls_material.ambient = 0.3;
    walls_material.diffuse = 0.7;
    walls_material.specular = 0.0;

    let mut walls_group_indices: Vec<usize> = Vec::new();

    let mut left_wall = Cube::new(world.next_id);
    left_wall.set_transform(
        &(Matrix::translation(-1.0, 1.0, 0.0)
            * Matrix::rotation_y(PI / 2.0)
            * Matrix::scaling(1.0, 1.0, wall_width)),
    );
    left_wall.set_inherit_material(true);
    walls_group_indices.push(left_wall.get_index());
    world.add_object(Box::new(left_wall));

    let mut right_wall = Cube::new(world.next_id);
    right_wall.set_transform(
        &(Matrix::translation(1.0, 1.0, 0.0)
            * Matrix::rotation_y(PI / 2.0)
            * Matrix::scaling(1.0, 1.0, wall_width)),
    );
    right_wall.set_inherit_material(true);
    walls_group_indices.push(right_wall.get_index());
    world.add_object(Box::new(right_wall));

    let mut back_wall = Cube::new(world.next_id);
    back_wall.set_transform(
        &(Matrix::translation(0.0, 1.0, -1.0) * Matrix::scaling(1.0, 1.0, wall_width)),
    );
    back_wall.set_inherit_material(true);
    walls_group_indices.push(back_wall.get_index());
    world.add_object(Box::new(back_wall));

    let mut front_wall = Cube::new(world.next_id);
    front_wall.set_transform(
        &(Matrix::translation(0.0, 1.0, 1.0) * Matrix::scaling(1.0, 1.0, wall_width)),
    );
    front_wall.set_inherit_material(true);
    walls_group_indices.push(front_wall.get_index());
    world.add_object(Box::new(front_wall));

    let mut walls_group = Group::new(world.next_id);
    for index in walls_group_indices.clone() {
        walls_group.add_object(index);
        if let Some(object) = world.objects.get_mut(&index) {
            object.set_parent(Some(walls_group.get_index()));
        }
    }
    walls_group.set_material(walls_material);
    let walls_group_index = walls_group.get_index();
    world.add_object(Box::new(walls_group));

    let mut floor = Plane::new(world.next_id);
    floor.material.pattern = Some(Box::new(CheckerPattern::new_with_transform(
        Box::new(SolidPattern::new(Color::DARK_GRAY)),
        Box::new(SolidPattern::new(Color::LIGHT_GRAY)),
        Matrix::scaling(0.5, 0.5, 0.5),
    )));
    floor.material.ambient = 0.5;
    floor.material.diffuse = 0.4;
    floor.material.specular = 0.5;
    floor.material.shininess = 201.0;
    floor.material.reflective = 0.3;
    floor.casts_shadow = false;
    world.add_object(Box::new(floor));

    let mut ceiling = Plane::new(world.next_id);
    ceiling.set_transform(&(Matrix::translation(0.0, 2.0, 0.0)));
    ceiling.material.pattern = Some(Box::new(SolidPattern::new(Color::WHITE)));
    ceiling.material.ambient = 0.3;
    ceiling.material.diffuse = 0.5;
    ceiling.material.specular = 0.0;
    ceiling.casts_shadow = false;
    world.add_object(Box::new(ceiling));

    let mut mirror = Cube::new(world.next_id);
    mirror.set_transform(
        &(Matrix::translation(0.0, 0.75, 1.0 - mirror_depth - wall_width)
        * Matrix::scaling(0.3, 0.7, mirror_depth)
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
    for i in walls_group_index..world.next_id {
        room.add_object(i);
        if let Some(object) = world.objects.get_mut(&i) {
            object.as_mut().set_parent(Some(room.get_index()));
        }
    }
    room.set_transform(&(Matrix::scaling(5.0, 2.0, 5.0)));
    world.add_object(Box::new(room));

    if let Some(obj_path) = &args.obj_path {
        let mut parser = rt::parser::Parser::parse(&obj_path, world.next_id);
        eprintln!("Total objects: {}", parser.next_index);
        eprintln!("Triangles : {}", parser.triangles.len());
        eprintln!("Smooth triangles : {}", parser.smooth_triangles.len());
        eprintln!("Vertices : {}", parser.vertices.len());
        eprintln!("Groups  : {}", parser.groups.len());
        eprintln!("Materials : {}", parser.materials.len());
        for triangle in parser.triangles {
            let triangle_index = triangle.get_index();
            world.add_object_with_index(Box::new(triangle), triangle_index);
        }
        for smooth_triangle in parser.smooth_triangles {
            let smooth_triangle_index = smooth_triangle.get_index();
            world.add_object_with_index(Box::new(smooth_triangle), smooth_triangle_index);
        }
        for group in parser.groups {
            let group_index = group.get_index();
            world.add_object_with_index(Box::new(group), group_index);
        }
        let default_group_index = parser.default_group.get_index();
        parser.default_group.set_transform(
            &(Matrix::translation(0.0, 0.0, 0.2)
                * Matrix::scaling(0.3, 0.3, 0.3)),
        );
        parser.default_group.material.color = Color::new(0.4, 0.4, 0.4);
        parser.default_group.material.transparency = 0.0;
        parser.default_group.material.reflective = 0.5;
        parser.default_group.material.ambient = 0.2;
        parser.default_group.material.diffuse = 0.3;
        parser.default_group.material.specular = 0.4;
        parser.default_group.material.shininess = 1000.0;

        world
            .group_children
            .insert(default_group_index, parser.indices.clone());
        world.add_object_with_index(Box::new(parser.default_group), default_group_index);
        world.next_id = parser.next_index;

        for (&group_idx, children) in &world.group_children {
            let mut filtered_objects: HashMap<usize, Box<dyn Object>> = HashMap::new();
            for (idx, obj) in world.objects.iter() {
                if children.contains(&idx) {
                    filtered_objects.insert(*idx, obj.clone_box());
                }
            }
            let bvh = BVH::new(&mut filtered_objects, 7);
            let group = world.objects.get_mut(&group_idx).unwrap();
            group.set_bvh(bvh);
        }
    }

    let light = PointLight::new(Tuple::new_point(0.0, 1.5, -4.0), Color::new(1.0, 1.0, 1.0));
    world.lights.push(light);

    world
}

// REFACTORING TO DO FOR BVH : GROUPS SHOULD NOT IMPLEMENT OBJECT, AND SHOULD BE STORED IN A DIFFERENT ARRAY

fn render_threads(num_threads: usize, camera: Arc<Camera>, world: Arc<World>, canvas: Arc<Mutex<Canvas>>) -> Vec<std::thread::JoinHandle<()>> {
    let computed_pixels: Arc<Mutex<Vec<(usize, usize)>>> = Arc::new(Mutex::new(
        (0..camera.hsize * camera.vsize)
            .map(|i| (i % camera.hsize, i / camera.hsize))
            .collect(),
    ));
    let mut handles = vec![];

    for _ in 0..num_threads {
        let computed_pixels = Arc::clone(&computed_pixels);
        let camera = Arc::clone(&camera);
        let world = Arc::clone(&world);
        let canvas = Arc::clone(&canvas);

        let thread_handle = std::thread::spawn(move || {
            loop {
                let xy = computed_pixels.lock().unwrap().pop();
                if xy.is_none() {
                    break;
                }
                let (x, y) = xy.unwrap();
                let ray = camera.ray_for_pixel(x, y);
                let color = world.color_at(&ray, camera.max_reflections);

                // Lock the canvas to write the pixel
                {
                    let mut canvas = canvas.lock().unwrap();
                    canvas.write_pixel(x, y, color.to_u32());
                }
            }
        });
        handles.push(thread_handle);
    }
    handles
}

fn main() {
    let args: CliArgs = CliArgs::parse();
    let world = initialize_world(&args);
    let camera: Camera = Camera::with_transform(
        args.width,
        args.height,
        PI / 3.0,
        Matrix::view_transform(
            &Tuple::new_point(0.0, 1.5, -4.0),
            &Tuple::new_point(0.0, 1.5, -3.0),
            &Tuple::new_vector(0.0, 1.0, 0.0),
        ),
        2,
    );
    let mut window = Window::new(
        "Ray Tracer",
        args.width,
        args.height,
        WindowOptions::default(),
    )
    .unwrap_or_else(|e| {
        panic!("{}", e);
    });

    let canvas = Arc::new(Mutex::new(Canvas::new(camera.hsize, camera.vsize)));

    let mut handles = vec![];
    if args.multi_threading {
        handles = render_threads(args.threads.unwrap(), Arc::new(camera), Arc::new(world), Arc::clone(&canvas));
    } else {
        let single_thread_canvas = camera.render(&world);
        let mut canvas_lock = canvas.lock().unwrap();
        *canvas_lock = single_thread_canvas;
    }

    let mut last_update = Instant::now();
    let update_interval = Duration::new(5, 0);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        if last_update.elapsed() >= update_interval {
            let canvas_lock = canvas.lock().unwrap();
            window.update_with_buffer(canvas_lock.get_pixels(), args.width, args.height).unwrap();
            last_update = Instant::now();
        }
    }
    for handle in handles {
        handle.join().unwrap();
    }

    let final_canvas = Arc::try_unwrap(canvas).unwrap().into_inner().unwrap();
    let ppm = final_canvas.to_ppm();
    fs::write(args.output, ppm).unwrap();
}