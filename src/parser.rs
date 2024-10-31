use crate::tuple::Tuple;
use crate::objects::triangle::Triangle;
use crate::objects::smooth_triangle::SmoothTriangle;
use crate::objects::group::Group;
use crate::objects::Object;
use std::path::Path;
use std::fs::read_to_string;
use std::collections::HashMap;

pub struct Parser {
	pub vertices: Vec<Tuple>,
	pub triangles: Vec<Triangle>,
	pub smooth_triangles: Vec<SmoothTriangle>,
	pub normals: Vec<Tuple>,
	pub default_group: Group,
	pub next_index: usize,
	pub groups: Vec<Group>,
	pub indices: Vec<usize>,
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
		let mut vertices = Vec::new();
		let mut triangles = Vec::new();
		let mut smooth_triangles = Vec::new();
		let mut normals = Vec::new();
		let mut groups: Vec<Group> = Vec::new();
		let mut index = next_index;
		let mut last_group_index = 0;
		let mut indices: Vec<usize> = Vec::new();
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
					vertices.push(Tuple::new_point(x, y, z));
				} else if tokens[0] == "vn" {
					// Normal
					if tokens.len() < 4 {
						continue;
					}
					let x = tokens[1].parse::<f64>().unwrap();
					let y = tokens[2].parse::<f64>().unwrap();
					let z = tokens[3].parse::<f64>().unwrap();
					normals.push(Tuple::new_vector(x, y, z));
				} else if tokens[0] == "f" {
					// Face
					if tokens.len() < 4 {
						continue;
					}
					
					// Parse first vertex of the face
					let (v1, _, n1) = Self::parse_face_vertex(tokens[1]);
					if vertices.len() < v1 {
						continue;
					}

					// Fan triangulation
					for i in 2..tokens.len() - 1 {
						let (v2, _, n2) = Self::parse_face_vertex(tokens[i]);
						let (v3, _, n3) = Self::parse_face_vertex(tokens[i + 1]);
						
						if vertices.len() < v2 || vertices.len() < v3 {
							continue;
						}

						let _triangle = if n1.is_some() && n2.is_some() && n3.is_some() {
							// Create smooth triangle with normals
							let mut smooth_triangle = SmoothTriangle::new(
								index,
								vertices[v1 - 1].clone(),
								vertices[v2 - 1].clone(),
								vertices[v3 - 1].clone(),
								normals[n1.unwrap() - 1].clone(),
								normals[n2.unwrap() - 1].clone(),
								normals[n3.unwrap() - 1].clone(),
							);
							if !groups.is_empty() {
								if let Some(last_group) = groups.get_mut(last_group_index) {
									last_group.add_object(smooth_triangle.get_index());
									smooth_triangle.set_parent(Some(last_group.get_index()));
								}
							}
							smooth_triangle.set_inherit_material(true);
							indices.push(smooth_triangle.get_index());
							smooth_triangles.push(smooth_triangle);
							index += 1;
							continue;
						} else {
							// Create regular triangle
							let mut triangle = Triangle::new(
								index,
								vertices[v1 - 1].clone(),
								vertices[v2 - 1].clone(),
								vertices[v3 - 1].clone(),
							);
							if !groups.is_empty() {
								if let Some(last_group) = groups.get_mut(last_group_index) {
									last_group.add_object(triangle.get_index());
									let group_index = last_group.get_index();
									triangle.set_parent(Some(group_index));
								}
							}
							triangle.set_inherit_material(true);
							indices.push(triangle.get_index());
							triangles.push(triangle);
							index += 1;
						};
					}
				} else if tokens[0] == "g" {
					// Group
					if tokens.len() != 2 {
						continue;
					}
					let mut found = false;
					for i in 0..groups.len() {
						if groups[i].name == tokens[1] {
							last_group_index = i;
							found = true;
							break;
						}
					}
					if !found {
						last_group_index = groups.len();
						let mut g = Group::new_with_name(index, tokens[1]);
						g.set_inherit_material(true);
						indices.push(g.get_index());
						groups.push(g);
						index += 1;
					}
				}
			}
		}
		let mut default_group = Group::new(index);
		for triangle in triangles.iter_mut() {
			if triangle.parent.is_none() {
				default_group.add_object(triangle.get_index());
				triangle.set_parent(Some(index));
			}
		}
		for smooth_triangle in smooth_triangles.iter_mut() {
			if smooth_triangle.parent.is_none() {
				default_group.add_object(smooth_triangle.get_index());
				smooth_triangle.set_parent(Some(index));
			}
		}
		for group in groups.iter_mut() {
			default_group.add_object(group.get_index());
			group.set_parent(Some(index));
		}
		Self { vertices, triangles, smooth_triangles, normals, default_group, next_index: index + 1, groups, indices }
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