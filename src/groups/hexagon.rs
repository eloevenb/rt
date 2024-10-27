use crate::objects::Object;
use crate::objects::group::Group;
use crate::matrix::Matrix;
use crate::objects::sphere::Sphere;
use crate::objects::cylinder::Cylinder;
use std::collections::HashMap;
use std::f64::consts::PI;
use crate::color::Color;

pub fn hexagon(next_index: usize, object_hashmap: &mut HashMap<usize, Box<dyn Object>>) -> usize {
	let mut index = next_index;
	let mut hexagon = Group::new(index);
	for n in 0..6 {
		index = hexagon_side(index, object_hashmap);
		if let Some(object) = object_hashmap.get_mut(&(index - 1)) {
			object.set_transform(&(Matrix::rotation_y(n as f64 * PI / 3.0)));
			hexagon.add_object(index - 1);
		}
	}
	for i in hexagon.object_indices.iter() {
		let Some(object) = object_hashmap.get_mut(i) else {
			panic!("Object not found");
		};
		object.set_parent(Some(index));
	}
	hexagon.set_index(index);
	object_hashmap.insert(index, Box::new(hexagon));
	index
}

pub fn hexagon_corner(next_index: usize, object_hashmap: &mut HashMap<usize, Box<dyn Object>>) -> usize {
	let mut corner = Sphere::new(next_index);
	corner.material.color = Color::RED;
	corner.material.ambient = 0.3;
	corner.material.diffuse = 0.5;
	corner.material.specular = 0.2;
	corner.material.shininess = 100.0;
	corner.casts_shadow = true;
	corner.set_inherit_material(true);
	corner.set_index(next_index);
	corner.set_transform(&(Matrix::translation(0.0, 0.0, -1.0) * Matrix::scaling(0.25, 0.25, 0.25)));
	object_hashmap.insert(next_index, Box::new(corner));
	next_index + 1
}

pub fn hexagon_edge(next_index: usize, object_hashmap: &mut HashMap<usize, Box<dyn Object>>) -> usize {
	let mut edge = Cylinder::new(next_index);
	edge.material.color = Color::RED;
	edge.material.ambient = 0.3;
	edge.material.diffuse = 0.5;
	edge.material.specular = 0.2;
	edge.material.shininess = 100.0;
	edge.casts_shadow = true;
	edge.set_inherit_material(true);
	edge.set_index(next_index);
	edge.set_transform(&(
		Matrix::translation(0.0, 0.0, -1.0) 
		* Matrix::rotation_y(-PI / 6.0) 
		* Matrix::rotation_z(-PI / 2.0) 
		* Matrix::scaling(0.25, 1.0, 0.25)
	));
	edge.minimum = Some(0.0);
	edge.maximum = Some(1.0);
	object_hashmap.insert(next_index, Box::new(edge));
	next_index + 1
}

pub fn hexagon_side(next_index: usize, object_hashmap: &mut HashMap<usize, Box<dyn Object>>) -> usize {
	let corner_index = hexagon_corner(next_index, object_hashmap);
	let edge_index = hexagon_edge(corner_index, object_hashmap);
	let mut side = Group::new(edge_index);

	side.add_object(corner_index - 1);
	side.add_object(edge_index - 1);
	side.set_index(edge_index);
	side.set_inherit_material(true);
	object_hashmap.insert(edge_index, Box::new(side));
	let Some(object) = object_hashmap.get_mut(&(edge_index - 1)) else {
		panic!("Object not found");
	};
	object.set_parent(Some(edge_index));
	let Some(object) = object_hashmap.get_mut(&(corner_index - 1)) else {
		panic!("Object not found");
	};
	object.set_parent(Some(edge_index));
	edge_index + 1
}
