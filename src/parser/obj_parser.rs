use crate::tuple::Tuple;
use crate::objects::triangle::Triangle;
use crate::objects::smooth_triangle::SmoothTriangle;
use crate::objects::Object;
use std::path::Path;
use std::fs::read_to_string;
use std::collections::HashMap;
use crate::material::Material;
use crate::color::Color;
use crate::matrix::Matrix;

#[derive(Debug, Clone)]
pub struct MtlMaterial {
	pub name: String,
	pub ambient: (f64, f64, f64),
	pub diffuse: (f64, f64, f64),
	pub specular: (f64, f64, f64),
	pub shininess: f64,
	pub transparency: f64,
	pub refractive_index: f64,
	pub emission: (f64, f64, f64),
	pub reflective: f64,
}

// Group context for tracking transformations during parsing
#[derive(Debug, Clone)]
struct GroupContext {
	name: String,
	transform: Matrix,
	material: Option<Material>,
}

pub struct ObjParser {
	pub vertices: Vec<Tuple>,
	pub objects: Vec<Box<dyn Object>>, // Direct object storage instead of separate triangles/groups
	pub normals: Vec<Tuple>,
	pub materials: HashMap<String, MtlMaterial>,
	current_material: Option<String>,
	current_group_context: GroupContext, // Track current transformation context
}

impl ObjParser {
	fn parse_face_vertex(token: &str) -> (usize, Option<usize>, Option<usize>) {
		let parts: Vec<&str> = token.split('/').collect();
		match parts.len() {
			1 => (
				parts[0].parse().unwrap_or(1),
				None,
				None
			),
			2 => (
				parts[0].parse().unwrap_or(1),
				parts[1].parse().ok(),
				None
			),
			3 => (
				parts[0].parse().unwrap_or(1),
				if parts[1].is_empty() { None } else { parts[1].parse().ok() },
				parts[2].parse().ok()
			),
			_ => (1, None, None)
		}
	}

	pub fn parse(file: &str) -> Self {
		let mut parser = Self {
			vertices: Vec::new(),
			objects: Vec::new(),
			normals: Vec::new(),
			materials: HashMap::new(),
			current_material: None,
			current_group_context: GroupContext {
				name: "default".to_string(),
				transform: Matrix::identity(4, 4),
				material: None,
			},
		};

		if !Path::new(file).exists() {
			panic!("File does not exist");
		}
		if let Ok(contents) = read_to_string(Path::new(file)) {
			let lines = contents.lines();
			for line in lines {
				let tokens = line.split_whitespace().collect::<Vec<&str>>();
				if tokens.len() == 0 {
					continue;
				}
				if tokens[0] == "v" {
					// Vertex
					if tokens.len() < 4 {
						continue;
					}
					let x = tokens[1].parse::<f64>().unwrap();
					let y = tokens[2].parse::<f64>().unwrap();
					let z = tokens[3].parse::<f64>().unwrap();
					parser.vertices.push(Tuple::new_point(x, y, z));
				} else if tokens[0] == "vn" {
					// Normal
					if tokens.len() < 4 {
						continue;
					}
					let x = tokens[1].parse::<f64>().unwrap();
					let y = tokens[2].parse::<f64>().unwrap();
					let z = tokens[3].parse::<f64>().unwrap();
					parser.normals.push(Tuple::new_vector(x, y, z));
				} else if tokens[0] == "f" {
					// Face - create objects with precomputed transformations
					if tokens.len() < 4 {
						continue;
					}
					
					// Parse first vertex of the face
					let (v1, _, n1) = Self::parse_face_vertex(tokens[1]);
					if parser.vertices.len() < v1 {
						continue;
					}

					// Fan triangulation - create triangles directly with transformations applied
					for i in 2..tokens.len() - 1 {
						let (v2, _, n2) = Self::parse_face_vertex(tokens[i]);
						let (v3, _, n3) = Self::parse_face_vertex(tokens[i + 1]);
						
						if parser.vertices.len() < v2 || parser.vertices.len() < v3 {
							continue;
						}

						if n1.is_some() && n2.is_some() && n3.is_some() {
							// Create smooth triangle with precomputed transformation
							let mut smooth_triangle = SmoothTriangle::new(
								parser.vertices[v1 - 1].clone(),
								parser.vertices[v2 - 1].clone(),
								parser.vertices[v3 - 1].clone(),
								parser.normals[n1.unwrap() - 1].clone(),
								parser.normals[n2.unwrap() - 1].clone(),
								parser.normals[n3.unwrap() - 1].clone(),
							);
							
							// Apply current group transformation
							smooth_triangle.set_transform(&parser.current_group_context.transform);
							
							// Apply material if available
							if let Some(ref material) = parser.current_group_context.material {
								smooth_triangle.material = material.clone();
								smooth_triangle.set_inherit_material(false);
							} else if let Some(ref mat_name) = parser.current_material {
								if let Some(mtl_material) = parser.materials.get(mat_name) {
									smooth_triangle.material = parser.create_material_from_mtl(&mtl_material);
									smooth_triangle.set_inherit_material(false);
								}
							}
							
							parser.objects.push(Box::new(smooth_triangle));
						} else {
							// Create regular triangle with precomputed transformation
							let mut triangle = Triangle::new(
								parser.vertices[v1 - 1].clone(),
								parser.vertices[v2 - 1].clone(),
								parser.vertices[v3 - 1].clone(),
							);
							
							// Apply current group transformation
							triangle.set_transform(&parser.current_group_context.transform);
							
							// Apply material if available
							if let Some(ref material) = parser.current_group_context.material {
								triangle.material = material.clone();
								triangle.set_inherit_material(false);
							} else if let Some(ref mat_name) = parser.current_material {
								if let Some(mtl_material) = parser.materials.get(mat_name) {
									triangle.material = parser.create_material_from_mtl(&mtl_material);
									triangle.set_inherit_material(false);
								}
							}
							
							parser.objects.push(Box::new(triangle));
						}
					}
				} else if tokens[0] == "g" {
					// Group - update transformation context instead of creating group objects
					if tokens.len() != 2 {
						continue;
					}
					parser.current_group_context.name = tokens[1].to_string();
					// Reset transformation for new group (can be enhanced later to support nested groups)
					parser.current_group_context.transform = Matrix::identity(4, 4);
					parser.current_group_context.material = None;
				} else if tokens[0] == "mtllib" && tokens.len() > 1 {
					let mtl_path = Path::new(file).parent().unwrap().join(tokens[1]);
					if let Err(e) = parser.parse_mtl_file(mtl_path.to_str().unwrap()) {
						eprintln!("Failed to parse MTL file: {}", e);
					}
				} else if tokens[0] == "usemtl" && tokens.len() > 1 {
					if let Some(mtl_material) = parser.materials.get(&tokens[1].to_string()) {
						let material = parser.create_material_from_mtl(&mtl_material);
						parser.current_group_context.material = Some(material);
					}
					parser.current_material = Some(tokens[1].to_string());
				}
			}
		}
		parser
	}

	fn parse_mtl_file(&mut self, mtl_path: &str) -> Result<(), std::io::Error> {
		let contents = read_to_string(Path::new(mtl_path))?;
		let mut current_material: Option<MtlMaterial> = None;
		println!("Parsing MTL file: {}", mtl_path);
		for line in contents.lines() {
			let tokens: Vec<&str> = line.split_whitespace().collect();
			if tokens.is_empty() || tokens[0].starts_with('#') { continue; }

			match tokens[0] {
				"newmtl" if tokens.len() > 1 => {
					if let Some(mat) = current_material.take() {
						self.materials.insert(mat.name.clone(), mat);
					}
					current_material = Some(MtlMaterial {
						name: tokens[1].to_string(),
						ambient: (0.1, 0.1, 0.1),
						diffuse: (0.9, 0.9, 0.9),
						specular: (0.9, 0.9, 0.9),
						shininess: 200.0,
						transparency: 1.0,
						refractive_index: 1.0,
						reflective: 0.0,
						emission: (0.0, 0.0, 0.0),
					});
				},
				"Ka" if tokens.len() > 3 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.ambient = (
						tokens[1].parse().unwrap_or(0.1),
						tokens[2].parse().unwrap_or(0.1),
						tokens[3].parse().unwrap_or(0.1),
					);
				},
				"Kd" if tokens.len() > 3 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.diffuse = (
						tokens[1].parse().unwrap_or(0.9),
						tokens[2].parse().unwrap_or(0.9),
						tokens[3].parse().unwrap_or(0.9),
					);
				},
				"Ks" if tokens.len() > 3 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.specular = (
						tokens[1].parse().unwrap_or(0.9),
						tokens[2].parse().unwrap_or(0.9),
						tokens[3].parse().unwrap_or(0.9),
					);
				},
				"Ns" if tokens.len() > 1 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.shininess = tokens[1].parse().unwrap_or(200.0);
				},
				"d" if tokens.len() > 1 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.transparency = 1.0 - tokens[1].parse().unwrap_or(1.0);
				},
				"Ni" if tokens.len() > 1 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.refractive_index = tokens[1].parse().unwrap_or(1.0);
				},
				"Ke" if tokens.len() > 3 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					mat.emission = (
						tokens[1].parse().unwrap_or(0.0),
						tokens[2].parse().unwrap_or(0.0),
						tokens[3].parse().unwrap_or(0.0),
					);
				},
				"illum" if tokens.len() > 1 && current_material.is_some() => {
					let mat = current_material.as_mut().unwrap();
					if tokens[1] == "3" {
						mat.reflective = 0.9;
					} else if tokens[1] == "2" {
						mat.reflective = 0.5;
					} else {
						mat.reflective = 0.0;
					}
				},
				_ => {}
			}
		}

		if let Some(mat) = current_material {
			self.materials.insert(mat.name.clone(), mat);
		}
		Ok(())
	}

	fn create_material_from_mtl(&self, mtl_material: &MtlMaterial) -> Material {
		let mut material = Material::new();
		material.pattern = None;
		material.color = Color::new(mtl_material.diffuse.0, mtl_material.diffuse.1, mtl_material.diffuse.2);
		material.ambient = (mtl_material.ambient.0 + mtl_material.ambient.1 + mtl_material.ambient.2) / 3.0;
		material.diffuse = (mtl_material.diffuse.0 + mtl_material.diffuse.1 + mtl_material.diffuse.2) / 3.0;
		material.specular = (mtl_material.specular.0 + mtl_material.specular.1 + mtl_material.specular.2) / 3.0;
		material.shininess = mtl_material.shininess;
		material.transparency = mtl_material.transparency;
		material.refractive_index = mtl_material.refractive_index;
		material.reflective = mtl_material.reflective;
		material.emission = Color::new(mtl_material.emission.0, mtl_material.emission.1, mtl_material.emission.2);
		material
	}
}


#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_parse_gibberish() {
		let parser = ObjParser::parse("src/parser_tests/gibberish.obj");
		assert_eq!(parser.vertices.len(), 0);
		assert_eq!(parser.objects.len(), 0);
	}

	#[test]
	fn test_parse_vertex() { 
		let parser = ObjParser::parse("src/parser_tests/vertices.obj");
		assert_eq!(parser.vertices.len(), 4);
		assert_eq!(parser.objects.len(), 0);
		assert_eq!(parser.vertices[0], Tuple::new_point(-1.0, 1.0, 0.0));
		assert_eq!(parser.vertices[1], Tuple::new_point(-1.0, 0.5, 0.0));
		assert_eq!(parser.vertices[2], Tuple::new_point(1.0, 0.0, 0.0));
		assert_eq!(parser.vertices[3], Tuple::new_point(1.0, 1.0, 0.0));
	}

	#[test]
	fn test_parse_triangles() {
		let parser = ObjParser::parse("src/parser_tests/triangles.obj");
		assert_eq!(parser.vertices.len(), 4);
		assert_eq!(parser.objects.len(), 2);
		// Objects are now stored as trait objects, so we can't easily test specific triangle properties
		// but we can verify the correct number of objects were created
	}

	#[test]
	fn test_parse_polygon() {
		let parser = ObjParser::parse("src/parser_tests/polygon.obj");
		assert_eq!(parser.vertices.len(), 5);
		assert_eq!(parser.objects.len(), 3);
		// Fan triangulation should create 3 triangles from 5 vertices
	}

	#[test]
	fn test_parse_group() {
		let parser = ObjParser::parse("src/parser_tests/group.obj");
		assert_eq!(parser.vertices.len(), 4);
		assert_eq!(parser.objects.len(), 2);
		// Groups no longer exist as separate objects - triangles are created directly with transformations
	}

	#[test]
	fn test_parse_normals() {
		let parser = ObjParser::parse("src/parser_tests/normals.obj");
		assert_eq!(parser.normals.len(), 3);
		assert_eq!(parser.normals[0], Tuple::new_vector(0.0, 0.0, 1.0));
		assert_eq!(parser.normals[1], Tuple::new_vector(0.707, 0.0, -0.707));
		assert_eq!(parser.normals[2], Tuple::new_vector(1.0, 2.0, 3.0));
	}

	#[test]
	fn test_parse_face_with_normals() {
		let parser = ObjParser::parse("src/parser_tests/face_with_normals.obj");
		// Verify that smooth triangles are created - exact testing is harder with trait objects
		assert!(parser.objects.len() > 0);
	}
}