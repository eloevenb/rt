use crate::tuple::Tuple;
use crate::objects::triangle::Triangle;
use crate::objects::smooth_triangle::SmoothTriangle;
use crate::objects::group::Group;
use crate::objects::Object;
use std::path::Path;
use std::fs::read_to_string;
use std::collections::HashMap;
use crate::material::Material;
use crate::color::Color;
use crate::patterns::solid::SolidPattern;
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

pub struct Parser {
	pub vertices: Vec<Tuple>,
	pub triangles: Vec<Triangle>,
	pub smooth_triangles: Vec<SmoothTriangle>,
	pub normals: Vec<Tuple>,
	pub default_group: Group,
	pub next_index: usize,
	pub groups: Vec<Group>,
	pub indices: Vec<usize>,
	pub materials: HashMap<String, MtlMaterial>,
	current_material: Option<String>,
	last_group_index: usize,
}

impl Parser {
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

	pub fn parse(file: &str, next_index: usize) -> Self {
		let mut parser = Self {
			vertices: Vec::new(),
			triangles: Vec::new(),
			smooth_triangles: Vec::new(),
			normals: Vec::new(),
			default_group: Group::new(next_index),
			next_index,
			groups: Vec::new(),
			indices: Vec::new(),
			materials: HashMap::new(),
			current_material: None,
			last_group_index: 0,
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
					// Face
					if tokens.len() < 4 {
						continue;
					}
					
					// Parse first vertex of the face
					let (v1, _, n1) = Self::parse_face_vertex(tokens[1]);
					if parser.vertices.len() < v1 {
						continue;
					}

					// Fan triangulation
					for i in 2..tokens.len() - 1 {
						let (v2, _, n2) = Self::parse_face_vertex(tokens[i]);
						let (v3, _, n3) = Self::parse_face_vertex(tokens[i + 1]);
						
						if parser.vertices.len() < v2 || parser.vertices.len() < v3 {
							continue;
						}

						let _triangle = if n1.is_some() && n2.is_some() && n3.is_some() {
							// Create smooth triangle with normals
							let mut smooth_triangle = SmoothTriangle::new(
								parser.next_index,
								parser.vertices[v1 - 1].clone(),
								parser.vertices[v2 - 1].clone(),
								parser.vertices[v3 - 1].clone(),
								parser.normals[n1.unwrap() - 1].clone(),
								parser.normals[n2.unwrap() - 1].clone(),
								parser.normals[n3.unwrap() - 1].clone(),
							);
							if !parser.groups.is_empty() {
								if let Some(last_group) = parser.groups.get_mut(parser.last_group_index) {
									last_group.add_object(smooth_triangle.get_index());
									smooth_triangle.set_parent(Some(last_group.get_index()));
								}
							}
							smooth_triangle.set_inherit_material(true);
							if !parser.materials.is_empty() && parser.current_material.is_some() {
								smooth_triangle.material = parser.create_material_from_mtl(&parser.materials[parser.current_material.as_ref().unwrap()]);
							}
							parser.indices.push(smooth_triangle.get_index());
							parser.smooth_triangles.push(smooth_triangle);
							parser.next_index += 1;
							continue;
						} else {
							// Create regular triangle
							let mut triangle = Triangle::new(
								parser.next_index,
								parser.vertices[v1 - 1].clone(),
								parser.vertices[v2 - 1].clone(),
								parser.vertices[v3 - 1].clone(),
							);
							if !parser.groups.is_empty() {
								if let Some(last_group) = parser.groups.get_mut(parser.last_group_index) {
									last_group.add_object(triangle.get_index());
									let group_index = last_group.get_index();
									triangle.set_parent(Some(group_index));
								}
							}
							triangle.set_inherit_material(true);
							if !parser.materials.is_empty() && parser.current_material.is_some() {
								triangle.material = parser.create_material_from_mtl(&parser.materials[parser.current_material.as_ref().unwrap()]);
							}
							parser.indices.push(triangle.get_index());
							parser.triangles.push(triangle);
							parser.next_index += 1;
						};
					}
				} else if tokens[0] == "g" {
					// Group
					if tokens.len() != 2 {
						continue;
					}
					let mut found = false;
					for i in 0..parser.groups.len() {
						if parser.groups[i].name == tokens[1] {
							parser.last_group_index = i;
							found = true;
							break;
						}
					}
					if !found {
						parser.last_group_index = parser.groups.len();
						let mut g = Group::new_with_name(parser.next_index, tokens[1]);
						if !parser.materials.is_empty() && parser.current_material.is_some() {
							g.set_inherit_material(false);
							g.material = parser.create_material_from_mtl(&parser.materials[parser.current_material.as_ref().unwrap()]);
						} else {
							g.set_inherit_material(true);
						}
						parser.indices.push(g.get_index());
						parser.groups.push(g);
						parser.next_index += 1;
					}
				} else if tokens[0] == "mtllib" && tokens.len() > 1 {
					let mtl_path = Path::new(file).parent().unwrap().join(tokens[1]);
					if let Err(e) = parser.parse_mtl_file(mtl_path.to_str().unwrap()) {
						eprintln!("Failed to parse MTL file: {}", e);
					}
				} else if tokens[0] == "usemtl" && tokens.len() > 1 {
					let material = parser.create_material_from_mtl(&parser.materials[&tokens[1].to_string()]);
					if !parser.groups.is_empty() {
						if let Some(last_group) = parser.groups.get_mut(parser.last_group_index) {
							last_group.set_material(material);
							last_group.set_inherit_material(false);
						}
					}
					parser.current_material = Some(tokens[1].to_string());
				}
			}
		}
		let mut default_group = Group::new(parser.next_index);
		for triangle in parser.triangles.iter_mut() {
			if triangle.parent.is_none() {
				default_group.add_object(triangle.get_index());
				triangle.set_parent(Some(parser.next_index));
			}
		}
		for smooth_triangle in parser.smooth_triangles.iter_mut() {
			if smooth_triangle.parent.is_none() {
				default_group.add_object(smooth_triangle.get_index());
				smooth_triangle.set_parent(Some(parser.next_index));
			}
		}
		for group in parser.groups.iter_mut() {
			default_group.add_object(group.get_index());
			group.set_parent(Some(parser.next_index));
		}
		parser.default_group = default_group;
		parser
	}

	fn parse_mtl_file(&mut self, mtl_path: &str) -> Result<(), std::io::Error> {
		let contents = read_to_string(Path::new(mtl_path))?;
		let mut current_material: Option<MtlMaterial> = None;
		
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
					let mut mat = current_material.as_mut().unwrap();
					mat.ambient = (
						tokens[1].parse().unwrap_or(0.1),
						tokens[2].parse().unwrap_or(0.1),
						tokens[3].parse().unwrap_or(0.1),
					);
				},
				"Kd" if tokens.len() > 3 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
					mat.diffuse = (
						tokens[1].parse().unwrap_or(0.9),
						tokens[2].parse().unwrap_or(0.9),
						tokens[3].parse().unwrap_or(0.9),
					);
				},
				"Ks" if tokens.len() > 3 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
					mat.specular = (
						tokens[1].parse().unwrap_or(0.9),
						tokens[2].parse().unwrap_or(0.9),
						tokens[3].parse().unwrap_or(0.9),
					);
				},
				"Ns" if tokens.len() > 1 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
					mat.shininess = tokens[1].parse().unwrap_or(200.0);
				},
				"d" if tokens.len() > 1 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
					mat.transparency = 1.0 - tokens[1].parse().unwrap_or(1.0);
				},
				"Ni" if tokens.len() > 1 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
					mat.refractive_index = tokens[1].parse().unwrap_or(1.0);
				},
				"Ke" if tokens.len() > 3 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
					mat.emission = (
						tokens[1].parse().unwrap_or(0.0),
						tokens[2].parse().unwrap_or(0.0),
						tokens[3].parse().unwrap_or(0.0),
					);
				},
				"illum" if tokens.len() > 1 && current_material.is_some() => {
					let mut mat = current_material.as_mut().unwrap();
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
		let parser = Parser::parse("src/parser_tests/gibberish.obj", 0);
		assert_eq!(parser.vertices.len(), 0);
		assert_eq!(parser.triangles.len(), 0);
	}

	#[test]
	fn test_parse_vertex() { 
		let parser = Parser::parse("src/parser_tests/vertices.obj", 0);
		assert_eq!(parser.vertices.len(), 4);
		assert_eq!(parser.triangles.len(), 0);
		assert_eq!(parser.vertices[0], Tuple::new_point(-1.0, 1.0, 0.0));
		assert_eq!(parser.vertices[1], Tuple::new_point(-1.0, 0.5, 0.0));
		assert_eq!(parser.vertices[2], Tuple::new_point(1.0, 0.0, 0.0));
		assert_eq!(parser.vertices[3], Tuple::new_point(1.0, 1.0, 0.0));
	}

	#[test]
	fn test_parse_triangles() {
		let parser = Parser::parse("src/parser_tests/triangles.obj", 0);
		assert_eq!(parser.vertices.len(), 4);
		assert_eq!(parser.triangles.len(), 2);
		assert_eq!(parser.triangles[0].p1, Tuple::new_point(-1.0, 1.0, 0.0));
		assert_eq!(parser.triangles[0].p2, Tuple::new_point(-1.0, 0.0, 0.0));
		assert_eq!(parser.triangles[0].p3, Tuple::new_point(1.0, 0.0, 0.0));
		assert_eq!(parser.triangles[1].p1, Tuple::new_point(-1.0, 1.0, 0.0));
		assert_eq!(parser.triangles[1].p2, Tuple::new_point(1.0, 0.0, 0.0));
		assert_eq!(parser.triangles[1].p3, Tuple::new_point(1.0, 1.0, 0.0));
		let g = parser.default_group;
		assert_eq!(g.object_indices.len(), 2);
		assert_eq!(g.object_indices[0], 0);
		assert_eq!(g.object_indices[1], 1);
	}

	#[test]
	fn test_parse_polygon() {
		let parser = Parser::parse("src/parser_tests/polygon.obj", 0);
		assert_eq!(parser.vertices.len(), 5);
		assert_eq!(parser.triangles.len(), 3);
		assert_eq!(parser.triangles[0].p1, parser.vertices[0]);
		assert_eq!(parser.triangles[0].p2, parser.vertices[1]);
		assert_eq!(parser.triangles[0].p3, parser.vertices[2]);
		assert_eq!(parser.triangles[1].p1, parser.vertices[0]);
		assert_eq!(parser.triangles[1].p2, parser.vertices[2]);
		assert_eq!(parser.triangles[1].p3, parser.vertices[3]);
		assert_eq!(parser.triangles[2].p1, parser.vertices[0]);
		assert_eq!(parser.triangles[2].p2, parser.vertices[3]);
		assert_eq!(parser.triangles[2].p3, parser.vertices[4]);
	}

	#[test]
	fn test_parse_group() {
		let parser = Parser::parse("src/parser_tests/group.obj", 0);
		assert_eq!(parser.vertices.len(), 4);
		assert_eq!(parser.triangles.len(), 2);
		assert_eq!(parser.groups.len(), 2);
		assert_eq!(parser.groups[0].object_indices.len(), 1);
		assert_eq!(parser.groups[0].object_indices[0], 1);
		assert_eq!(parser.groups[1].object_indices.len(), 1);
		assert_eq!(parser.groups[1].object_indices[0], 3);
	}

	#[test]
	fn test_parse_normals() {
		let parser = Parser::parse("src/parser_tests/normals.obj", 0);
		assert_eq!(parser.normals.len(), 3);
		assert_eq!(parser.normals[0], Tuple::new_vector(0.0, 0.0, 1.0));
		assert_eq!(parser.normals[1], Tuple::new_vector(0.707, 0.0, -0.707));
		assert_eq!(parser.normals[2], Tuple::new_vector(1.0, 2.0, 3.0));
	}

	#[test]
	fn test_parse_face_with_normals() {
		let parser = Parser::parse("src/parser_tests/face_with_normals.obj", 0);
		let t1 = parser.default_group.object_indices[0];
		let _t2 = parser.default_group.object_indices[1];
		assert_eq!(parser.smooth_triangles[t1].p1, parser.vertices[0]);
		assert_eq!(parser.smooth_triangles[t1].p2, parser.vertices[1]);
		assert_eq!(parser.smooth_triangles[t1].p3, parser.vertices[2]);
		assert_eq!(parser.smooth_triangles[t1].n1, parser.normals[2]);
		assert_eq!(parser.smooth_triangles[t1].n2, parser.normals[0]);
		assert_eq!(parser.smooth_triangles[t1].n3, parser.normals[1]);
	}
}