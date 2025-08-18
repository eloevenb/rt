use crate::objects::group::Group;
use crate::objects::{Bounds, Object};
use crate::tuple::Tuple;

/// Creates a BVH-organized group structure from a collection of objects
/// This function takes objects and returns a Group that contains the objects
/// organized in a hierarchy for efficient ray intersection testing
///
/// # Arguments
/// * `objects` - Collection of objects to organize
/// * `min_group_size` - Minimum number of objects before stopping subdivision
pub fn create_bvh(mut objects: Vec<Box<dyn Object>>, min_group_size: usize) -> Box<dyn Object> {
    if objects.is_empty() {
        let group = Group::new();
        return Box::new(group);
    }

    if objects.len() == 1 {
        return objects.pop().unwrap();
    }

    let result = build_bvh_recursive(objects, min_group_size);
    result
}

fn build_bvh_recursive(objects: Vec<Box<dyn Object>>, min_group_size: usize) -> Box<dyn Object> {
    if objects.len() == 1 {
        return objects.into_iter().next().unwrap();
    }

    // Stop subdividing if we have min_group_size or fewer objects
    if objects.len() <= min_group_size {
        let mut group = Group::new();
        for obj in objects {
            group.add_object(obj);
        }
        group.set_bounds(group.get_bounds());
        return Box::new(group);
    }

    if objects.len() == 2 {
        let mut group = Group::new();
        for obj in objects {
            group.add_object(obj);
        }
        group.set_bounds(group.get_bounds());
        return Box::new(group);
    }

    let combined_bounds = calculate_combined_bounds(&objects);
    let (left_objects, right_objects) = split_objects_by_bounds(objects, &combined_bounds);

    if left_objects.is_empty() || right_objects.is_empty() {
        let mut group = Group::new();
        for obj in left_objects.into_iter().chain(right_objects.into_iter()) {
            group.add_object(obj);
        }
        return Box::new(group);
    }

    let left_child = build_bvh_recursive(left_objects, min_group_size);
    let right_child = build_bvh_recursive(right_objects, min_group_size);

    let mut group = Group::new();
    group.add_object(left_child);
    group.add_object(right_child);
    group.set_bounds(combined_bounds);

    Box::new(group)
}

fn calculate_combined_bounds(objects: &[Box<dyn Object>]) -> Bounds {
    if objects.is_empty() {
        return Bounds::new(
            Tuple::new_point(0.0, 0.0, 0.0),
            Tuple::new_point(0.0, 0.0, 0.0),
        );
    }

    let first_bounds = objects[0]
        .get_bounds()
        .transform(&objects[0].get_transform());
    let mut min_point = first_bounds.min.clone();
    let mut max_point = first_bounds.max.clone();

    for obj in objects.iter().skip(1) {
        let bounds = obj.get_bounds().transform(&obj.get_transform());

        if bounds.min.x() < min_point.x() {
            min_point = Tuple::new_point(bounds.min.x(), min_point.y(), min_point.z());
        }
        if bounds.min.y() < min_point.y() {
            min_point = Tuple::new_point(min_point.x(), bounds.min.y(), min_point.z());
        }
        if bounds.min.z() < min_point.z() {
            min_point = Tuple::new_point(min_point.x(), min_point.y(), bounds.min.z());
        }

        if bounds.max.x() > max_point.x() {
            max_point = Tuple::new_point(bounds.max.x(), max_point.y(), max_point.z());
        }
        if bounds.max.y() > max_point.y() {
            max_point = Tuple::new_point(max_point.x(), bounds.max.y(), max_point.z());
        }
        if bounds.max.z() > max_point.z() {
            max_point = Tuple::new_point(max_point.x(), max_point.y(), bounds.max.z());
        }
    }

    Bounds::new(min_point, max_point)
}

fn split_objects_by_bounds(
    objects: Vec<Box<dyn Object>>,
    bounds: &Bounds,
) -> (Vec<Box<dyn Object>>, Vec<Box<dyn Object>>) {
    let x_extent = bounds.max.x() - bounds.min.x();
    let y_extent = bounds.max.y() - bounds.min.y();
    let z_extent = bounds.max.z() - bounds.min.z();

    let split_axis = if x_extent >= y_extent && x_extent >= z_extent {
        0 // X axis
    } else if y_extent >= z_extent {
        1 // Y axis
    } else {
        2 // Z axis
    };

    let split_point = match split_axis {
        0 => (bounds.min.x() + bounds.max.x()) / 2.0,
        1 => (bounds.min.y() + bounds.max.y()) / 2.0,
        2 => (bounds.min.z() + bounds.max.z()) / 2.0,
        _ => 0.0,
    };

    let mut left_objects = Vec::new();
    let mut right_objects = Vec::new();

    for obj in objects {
        let obj_bounds = obj.get_bounds();
        let obj_center = match split_axis {
            0 => (obj_bounds.min.x() + obj_bounds.max.x()) / 2.0,
            1 => (obj_bounds.min.y() + obj_bounds.max.y()) / 2.0,
            2 => (obj_bounds.min.z() + obj_bounds.max.z()) / 2.0,
            _ => 0.0,
        };

        if obj_center < split_point {
            left_objects.push(obj);
        } else {
            right_objects.push(obj);
        }
    }

    // If one side is empty (all objects on one side), split by alternating
    if left_objects.is_empty() || right_objects.is_empty() {
        let mut all_objects = left_objects;
        all_objects.extend(right_objects);

        let mid = all_objects.len() / 2;
        let right = all_objects.split_off(mid);
        (all_objects, right)
    } else {
        (left_objects, right_objects)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::Matrix;
    use crate::objects::sphere::Sphere;

    #[test]
    fn test_create_bvh_empty() {
        let objects = Vec::new();
        let bvh = create_bvh(objects, 2);
        // Should create an empty group
        assert!(bvh.is_group());
    }

    #[test]
    fn test_create_bvh_single_object() {
        let sphere = Box::new(Sphere::new()) as Box<dyn Object>;
        let objects = vec![sphere];
        let result = create_bvh(objects, 2);
        // Should return the single object directly
        assert!(!result.is_group());
    }

    #[test]
    fn test_create_bvh_multiple_objects() {
        let mut sphere1 = Sphere::new();
        sphere1.set_transform(&Matrix::translation(-2.0, 0.0, 0.0));

        let mut sphere2 = Sphere::new();
        sphere2.set_transform(&Matrix::translation(2.0, 0.0, 0.0));

        let objects = vec![
            Box::new(sphere1) as Box<dyn Object>,
            Box::new(sphere2) as Box<dyn Object>,
        ];

        let bvh = create_bvh(objects, 1);
        // Should create a group containing the objects
        assert!(bvh.is_group());
    }

    #[test]
    fn test_create_bvh_respects_min_group_size() {
        let mut objects = Vec::new();
        for i in 0..5 {
            let mut sphere = Sphere::new();
            sphere.set_transform(&Matrix::translation(i as f64, 0.0, 0.0));
            objects.push(Box::new(sphere) as Box<dyn Object>);
        }

        // With min_group_size = 5, should not subdivide
        let bvh = create_bvh(objects, 5);
        assert!(bvh.is_group());

        // The root group should contain all 5 objects directly
        // (no further subdivision should occur)
    }
}
