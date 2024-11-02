use crate::objects::{Object, Bounds};
use crate::ray::Ray;
use crate::objects::Intersection;
use std::collections::HashMap;
use crate::matrix::Matrix;

#[derive(Debug)]
pub struct BVHNode {
    bounds: Bounds,
    left: Option<Box<BVHNode>>,
    right: Option<Box<BVHNode>>,
    object_indices: Vec<usize>,
    transform: Matrix,
    inverse_transform: Matrix,
}

#[derive(Debug)]
pub struct BVH {
    root: Option<BVHNode>,
    bounds_cache: HashMap<usize, Bounds>,
	depth: usize,
}

impl BVH {
    pub fn new(objects: &mut HashMap<usize, Box<dyn Object>>, depth: usize) -> Self {
        let mut bvh = Self {
            root: None,
            bounds_cache: HashMap::new(),
			depth,
        };
		
		for (&idx, obj) in objects.iter() {
			if !obj.is_group() {
				bvh.bounds_cache.insert(idx, obj.get_local_bounds().transform(&obj.get_transform()));
			}
		}

        for (&idx, obj) in objects.iter() {
            if obj.is_group() {
                let bounds = obj.get_bounds(objects).transform(&obj.get_transform());
                bvh.bounds_cache.insert(idx, bounds);
            }
        }

        let root_groups: Vec<usize> = objects.keys()
            .filter(|&&idx| objects[&idx].is_group() && (objects[&idx].get_parent().is_none() || objects[&idx].get_parent().unwrap() == idx))
            .copied()
            .collect();

        let non_group_indices: Vec<usize> = objects.keys()
            .filter(|&&idx| !objects[&idx].is_group())
            .copied()
            .collect();

        if root_groups.is_empty() {
            bvh.root = Some(bvh.build_node(objects, &non_group_indices, bvh.depth, Matrix::identity(4,4)));
        } else {
            bvh.root = Some(bvh.build_node(objects, &root_groups, bvh.depth, Matrix::identity(4,4)));
        }

        bvh
    }

    fn build_node(&self, objects: &HashMap<usize, Box<dyn Object>>, object_indices: &[usize], depth: usize, parent_transform: Matrix) -> BVHNode {
        if object_indices.len() == 1 {
            let idx = object_indices[0];
            let obj = &objects[&idx];
            
            if obj.is_group() {
                let transform = parent_transform * obj.get_transform().inverse();
                let children: Vec<usize> = obj.get_children();
                
                if children.is_empty() {
                    return BVHNode {
                        bounds: self.bounds_cache[&idx].clone(),
                        left: None,
                        right: None,
                        object_indices: vec![idx],
                        inverse_transform: obj.get_transform().inverse(),
                        transform: obj.get_transform().clone(),
                    };
                }

                if children.len() >= 2 {
                    let (left_indices, right_indices) = self.split_objects(&children);
                    let left_node = self.build_node(objects, &left_indices, depth - 1, transform);
                    let right_node = self.build_node(objects, &right_indices, depth - 1, transform);
                    let bounds = left_node.bounds.merge(&right_node.bounds);
                    return BVHNode {
                        bounds,
                        left: Some(Box::new(left_node)),
                        right: Some(Box::new(right_node)),
                        object_indices: vec![idx],
                        inverse_transform: obj.get_transform().inverse(),
                        transform: obj.get_transform().clone(),
                    };
                } else {
                    let child_node = self.build_node(objects, &children, depth - 1, transform);
                    return BVHNode {
                        bounds: self.bounds_cache[&idx].clone(),
                        left: Some(Box::new(child_node)),
                        right: None,
                        object_indices: vec![idx],
                        inverse_transform: obj.get_transform().inverse(),
                        transform: obj.get_transform().clone(),
                    };
                }
            } else {
                return BVHNode {
                    bounds: self.bounds_cache[&idx].clone(),
                    left: None,
                    right: None,
                    object_indices: vec![idx],
                    inverse_transform: obj.get_transform().inverse(),
                    transform: obj.get_transform().clone(),
                };
            }
        }

        if object_indices.len() <= 4 || depth == 0 {
            return BVHNode {
                bounds: self.compute_bounds_for_objects(object_indices),
                left: None,
                right: None,
                object_indices: object_indices.to_vec(),
                inverse_transform: parent_transform,
                transform: Matrix::identity(4,4),
            };
        }

        let (left_indices, right_indices) = self.split_objects(object_indices);
        
        let left = Box::new(self.build_node(objects, &left_indices, depth - 1, parent_transform));
        let right = Box::new(self.build_node(objects, &right_indices, depth - 1, parent_transform));
        
        let bounds = left.bounds.merge(&right.bounds);

        BVHNode {
            bounds,
            left: Some(left),
            right: Some(right),
            object_indices: Vec::new(),
            inverse_transform: parent_transform,
            transform: Matrix::identity(4,4),
        }
    }

    fn compute_bounds_for_objects(&self, object_indices: &[usize]) -> Bounds {
        let mut bounds = self.bounds_cache[&object_indices[0]].clone();
        for &idx in object_indices.iter().skip(1) {
            bounds = bounds.merge(&self.bounds_cache[&idx]);
        }
        bounds
    }

    fn split_objects(&self, object_indices: &[usize]) -> (Vec<usize>, Vec<usize>) {
        let axis = self.find_best_split_axis(object_indices);
        let mut indices = object_indices.to_vec();
        
        indices.sort_by(|&a, &b| {
            let center_a = self.bounds_cache[&a].center().coordinates[axis];
            let center_b = self.bounds_cache[&b].center().coordinates[axis];
            center_a.partial_cmp(&center_b).unwrap_or(std::cmp::Ordering::Equal)
        });

        let mid = indices.len() / 2;
        let left = indices[..mid].to_vec();
        let right = indices[mid..].to_vec();
        (left, right)
    }

    fn find_best_split_axis(&self, object_indices: &[usize]) -> usize {
        let mut max_spread = 0.0;
        let mut best_axis = 0;

        for axis in 0..3 {
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;

            for &idx in object_indices {
				if self.bounds_cache.contains_key(&idx) {
					let center = self.bounds_cache[&idx].center().coordinates[axis];
					min = min.min(center);
					max = max.max(center);
				} else {
					eprintln!("Bounds cache does not contain key : {}", idx);
				}
            }

            let spread = max - min;
            if spread > max_spread {
                max_spread = spread;
                best_axis = axis;
            }
        }

        best_axis
    }

    pub fn intersect(&self, ray: &Ray, objects: &HashMap<usize, Box<dyn Object>>) -> Vec<Intersection> {
        let mut intersections = Vec::new();
        if let Some(root) = &self.root {
            root.intersect(ray, objects, &mut intersections);
        }
        
        if intersections.len() > 1 {
            intersections.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
        }
        intersections
    }
}

impl BVHNode {
    fn intersect(&self, ray: &Ray, objects: &HashMap<usize, Box<dyn Object>>, intersections: &mut Vec<Intersection>) {
        let local_ray = if self.inverse_transform != Matrix::identity(4,4) {
            ray.transform(self.inverse_transform)
        } else {
            ray.clone()
        };

        if !self.bounds.intersects(&local_ray) {
            return;
        }

        if !self.object_indices.is_empty() {
            for &idx in &self.object_indices {
                if objects[&idx].is_group() {
                    eprintln!("Group in leaf node of BVH");
                    // intersections.extend(objects[&idx].intersect(&transformed_ray, objects));
                } else {
                    intersections.extend(objects[&idx].intersect(&local_ray, objects));
                }
            }
        } else {
            if let Some(left) = &self.left {
                left.intersect(&local_ray, objects, intersections);
            }
            if let Some(right) = &self.right {
                right.intersect(&local_ray, objects, intersections);
            }
        }
    }
} 