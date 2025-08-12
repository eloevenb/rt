use clap::Parser;
use eframe::egui;
use rt::camera::Camera;
use rt::canvas::Canvas;
use rt::color::Color;
use rt::config::CliArgs;
use rt::light::PointLight;
use rt::map_parser::MapParser;
use rt::matrix::Matrix;
use rt::objects::Object;
use rt::objects::plane::Plane;
use rt::patterns::{checker::CheckerPattern, solid::SolidPattern};
use rt::tuple::Tuple;
use rt::world::World;
use std::f64::consts::PI;
use std::fs;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

struct RayTracerApp {
    canvas: Arc<Mutex<Canvas>>,
    texture: Option<egui::TextureHandle>,
    camera_width: usize,
    camera_height: usize,
}

impl RayTracerApp {
    fn new(canvas: Arc<Mutex<Canvas>>, camera_width: usize, camera_height: usize) -> Self {
        Self {
            canvas,
            texture: None,
            camera_width,
            camera_height,
        }
    }
}

impl eframe::App for RayTracerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Ray Tracer");
            
            // Create texture from canvas if not already created
            if self.texture.is_none() {
                let canvas_lock = self.canvas.lock().unwrap();
                let pixels = canvas_lock.get_pixels();
                
                // Convert u32 pixels to ColorImage
                let mut color_image = egui::ColorImage::new(
                    [self.camera_width, self.camera_height],
                    egui::Color32::BLACK,
                );
                
                for (i, &pixel) in pixels.iter().enumerate() {
                    let color = Color::from_u32(pixel);
                    let r = (color.red().clamp(0.0, 1.0) * 255.0) as u8;
                    let g = (color.green().clamp(0.0, 1.0) * 255.0) as u8;
                    let b = (color.blue().clamp(0.0, 1.0) * 255.0) as u8;
                    color_image.pixels[i] = egui::Color32::from_rgb(r, g, b);
                }
                
                self.texture = Some(ctx.load_texture(
                    "raytracer_image",
                    color_image,
                    egui::TextureOptions::NEAREST,
                ));
            }
            
            // Display the image
            if let Some(texture) = &self.texture {
                let available_size = ui.available_size();
                let image_size = texture.size_vec2();
                
                // Calculate scaling to fit the available space while maintaining aspect ratio
                let scale_x = available_size.x / image_size.x;
                let scale_y = available_size.y / image_size.y;
                let scale = scale_x.min(scale_y);
                
                let scaled_size = image_size * scale;
                
                ui.image((texture.id(), scaled_size));
            }
        });
    }
}

fn initialize_world(_args: &CliArgs) -> World {
    let mut world = World::new();
    
    // Create a simple default scene with a sphere and plane
    let mut floor = Plane::new();
    floor.material.pattern = Some(Box::new(CheckerPattern::new_with_transform(
        Box::new(SolidPattern::new(Color::WHITE)),
        Box::new(SolidPattern::new(Color::BLACK)),
        Matrix::scaling(0.5, 0.5, 0.5),
    )));
    floor.material.reflective = 0.1;
    world.add_object(Box::new(floor));

    // Add a simple sphere
    let mut sphere = rt::objects::sphere::Sphere::new();
    sphere.set_transform(&Matrix::translation(0.0, 1.0, 0.0));
    sphere.material.color = Color::new(1.0, 0.2, 1.0);
    sphere.material.diffuse = 0.7;
    sphere.material.specular = 0.3;
    world.add_object(Box::new(sphere));

    // Add lighting
    let light = PointLight::new(Tuple::new_point(-10.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0));
    world.lights.push(light);

    eprintln!("Using simple default scene. Consider using one of the example scenes:");
    eprintln!("  cargo run examples/simple_scene.map");
    eprintln!("  cargo run examples/glass_reflections.map");
    eprintln!("  cargo run examples/complex_geometry.map");

    world
}

// REFACTORING TO DO FOR BVH : GROUPS SHOULD NOT IMPLEMENT OBJECT, AND SHOULD BE STORED IN A DIFFERENT ARRAY

// Master-worker multi-threading implementation
fn render_threaded(
    world: Arc<World>,
    camera: Arc<Camera>,
    canvas: Arc<Mutex<Canvas>>,
    num_threads: usize,
) {
    println!("Starting master-worker rendering with {} threads", num_threads);
    
    // Create work queue - each work item is a pixel coordinate
    let total_pixels = camera.hsize * camera.vsize;
    let (work_sender, work_receiver) = mpsc::channel::<(usize, usize)>();
    let (result_sender, result_receiver) = mpsc::channel::<(usize, usize, u32)>();
    
    // Share the work receiver among all worker threads
    let work_receiver = Arc::new(Mutex::new(work_receiver));
    
    // Spawn worker threads
    let mut handles = Vec::new();
    for thread_id in 0..num_threads {
        let world = Arc::clone(&world);
        let camera = Arc::clone(&camera);
        let work_receiver = Arc::clone(&work_receiver);
        let result_sender = result_sender.clone();
        
        let handle = thread::spawn(move || {
            loop {
                // Try to get work from the queue
                let work = {
                    let receiver = work_receiver.lock().unwrap();
                    receiver.recv()
                };
                
                match work {
                    Ok((x, y)) => {
                        // Render this pixel
                        let ray = camera.ray_for_pixel(x, y);
                        let color = world.color_at(&ray, camera.max_reflections);
                        
                        // Send result back to master
                        if result_sender.send((x, y, color.to_u32())).is_err() {
                            break; // Master thread has finished
                        }
                    }
                    Err(_) => {
                        // No more work available
                        break;
                    }
                }
            }
            println!("Worker thread {} finished", thread_id);
        });
        
        handles.push(handle);
    }
    
    // Master thread: distribute work
    thread::spawn(move || {
        for y in 0..camera.vsize {
            for x in 0..camera.hsize {
                if work_sender.send((x, y)).is_err() {
                    return; // Workers have shut down
                }
            }
        }
        // Close the work channel to signal no more work
        drop(work_sender);
    });
    
    // Master thread: collect results and update canvas
    let mut pixels_completed = 0;
    let progress_interval = total_pixels / 20; // Report progress every 5%
    
    for (x, y, pixel) in result_receiver {
        // Write pixel to canvas
        {
            let mut canvas_lock = canvas.lock().unwrap();
            canvas_lock.write_pixel(x, y, pixel);
        }
        
        pixels_completed += 1;
        
        // Progress reporting
        if pixels_completed % progress_interval == 0 || pixels_completed == total_pixels {
            let progress = (pixels_completed as f64 / total_pixels as f64) * 100.0;
            println!("Progress: {:.1}% ({}/{} pixels)", progress, pixels_completed, total_pixels);
        }
        
        // Break if all pixels are done
        if pixels_completed >= total_pixels {
            break;
        }
    }
    
    // Wait for all worker threads to finish
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("Rendering complete!");
}

fn main() {
    let mut args: CliArgs = CliArgs::parse();
    
    // If output is the default "output.ppm" and we have a map file, derive output from map path
    if args.output == "output.ppm" && args.map_path.is_some() {
        let map_path = args.map_path.as_ref().unwrap();
        if let Some(stem) = std::path::Path::new(map_path).file_stem() {
            if let Some(parent) = std::path::Path::new(map_path).parent() {
                let new_output = parent.join(format!("{}.ppm", stem.to_string_lossy()));
                args.output = new_output.to_string_lossy().to_string();
            } else {
                args.output = format!("{}.ppm", stem.to_string_lossy());
            }
        }
    }
    
    // Load scene from map file if provided, otherwise use default scene
    let (world, camera) = if let Some(map_path) = &args.map_path {
        match load_scene_from_map(map_path, &args) {
            Ok((w, c)) => (w, c),
            Err(e) => {
                eprintln!("Error loading map file: {}", e);
                eprintln!("Using default scene instead");
                let world = initialize_world(&args);
                let camera = Camera::with_transform(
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
                (world, camera)
            }
        }
    } else {
        let world = initialize_world(&args);
        let camera = Camera::with_transform(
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
        (world, camera)
    };
    
    let camera_width = camera.hsize;
    let camera_height = camera.vsize;
    let camera_arc = Arc::new(camera);
    let canvas = Arc::new(Mutex::new(Canvas::new(camera_width, camera_height)));

    if args.multi_threading {
        render_threaded(Arc::new(world), camera_arc, Arc::clone(&canvas), args.threads.unwrap_or(4));
    } else {
        let single_thread_canvas = camera_arc.render(&world);
        let mut canvas_lock = canvas.lock().unwrap();
        *canvas_lock = single_thread_canvas;
    }

    // Try to create window for interactive viewing, but continue even if it fails
    // Skip window creation entirely in test mode
    if !args.test {
        println!("Creating window with full native controls (resize, move, minimize, maximize)...");
        
        let options = eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([camera_width as f32, camera_height as f32])
                .with_min_inner_size([400.0, 300.0])
                .with_resizable(true)
                .with_title("Ray Tracer"),
            ..Default::default()
        };
        
        let app = RayTracerApp::new(Arc::clone(&canvas), camera_width, camera_height);
        
        if let Err(e) = eframe::run_native("Ray Tracer", options, Box::new(|_cc| Ok(Box::new(app)))) {
            eprintln!("Failed to create window: {}", e);
            eprintln!("The rendering completed successfully - use --test flag to skip window display.");
        }
    } else {
        println!("Test mode: skipping window display, rendering to file only");
    }

    let final_canvas = Arc::try_unwrap(canvas).unwrap().into_inner().unwrap();
    let ppm = final_canvas.to_ppm();
    fs::write(&args.output, ppm).unwrap();
    eprintln!("Output written to {}", args.output);
}

fn load_scene_from_map(map_path: &str, args: &CliArgs) -> Result<(World, Camera), String> {
    let parser = MapParser::new();
    let config = parser.parse_file(map_path)?;
    
    let world = parser.build_world(&config)?;
    
    // Use camera from map if available, otherwise use CLI args for dimensions
    let camera = if let Some(_) = config.camera {
        parser.build_camera(&config)?
    } else {
        // Create default camera with CLI dimensions
        Camera::with_transform(
            args.width,
            args.height,
            PI / 3.0,
            Matrix::view_transform(
                &Tuple::new_point(0.0, 1.5, -4.0),
                &Tuple::new_point(0.0, 1.5, -3.0),
                &Tuple::new_vector(0.0, 1.0, 0.0),
            ),
            2,
        )
    };
    
    Ok((world, camera))
}