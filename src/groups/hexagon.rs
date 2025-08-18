use crate::color::Color;
use crate::matrix::Matrix;
use crate::objects::cylinder::Cylinder;
use crate::objects::group::Group;
use crate::objects::sphere::Sphere;
use crate::objects::Object;
use std::f64::consts::PI;

pub fn hexagon() -> Group {
    let mut hexagon = Group::new();

    // Create 6 sides directly instead of using indices
    for n in 0..6 {
        // Create a side (corner + edge group)
        let mut corner = Sphere::new();
        let base_corner = Color::RED;
        corner.material.ambient = base_corner * 0.3;
        corner.material.diffuse = base_corner * 0.5;
        corner.material.specular = Color::new(0.2, 0.2, 0.2);
        corner.material.shininess = 100.0;
        corner.casts_shadow = true;
        corner.set_inherit_material(true);
        corner.set_transform(
            &(Matrix::translation(0.0, 0.0, -1.0) * Matrix::scaling(0.25, 0.25, 0.25)),
        );

        let mut edge = Cylinder::new();
        let base_edge = Color::RED;
        edge.material.ambient = base_edge * 0.3;
        edge.material.diffuse = base_edge * 0.5;
        edge.material.specular = Color::new(0.2, 0.2, 0.2);
        edge.material.shininess = 100.0;
        edge.casts_shadow = true;
        edge.set_inherit_material(true);
        edge.set_transform(
            &(Matrix::translation(0.0, 0.0, -1.0)
                * Matrix::rotation_y(-PI / 6.0)
                * Matrix::rotation_z(-PI / 2.0)
                * Matrix::scaling(0.25, 1.0, 0.25)),
        );
        edge.minimum = Some(0.0);
        edge.maximum = Some(1.0);

        let mut side = Group::new();
        side.add_object(Box::new(corner));
        side.add_object(Box::new(edge));
        side.set_inherit_material(true);
        side.set_transform(&(Matrix::rotation_y(n as f64 * PI / 3.0)));

        hexagon.add_object(Box::new(side));
    }

    hexagon
}

pub fn hexagon_corner() -> Sphere {
    let mut corner = Sphere::new();
    let base_corner = Color::RED;
    corner.material.ambient = base_corner * 0.3;
    corner.material.diffuse = base_corner * 0.5;
    corner.material.specular = Color::new(0.2, 0.2, 0.2);
    corner.material.shininess = 100.0;
    corner.casts_shadow = true;
    corner.set_inherit_material(true);
    // corner.set_index(next_index); // Index-based approach removed
    corner
        .set_transform(&(Matrix::translation(0.0, 0.0, -1.0) * Matrix::scaling(0.25, 0.25, 0.25)));
    corner
}

pub fn hexagon_edge() -> Cylinder {
    let mut edge = Cylinder::new();
    let base_edge = Color::RED;
    edge.material.ambient = base_edge * 0.3;
    edge.material.diffuse = base_edge * 0.5;
    edge.material.specular = Color::new(0.2, 0.2, 0.2);
    edge.material.shininess = 100.0;
    edge.casts_shadow = true;
    edge.set_inherit_material(true);
    // edge.set_index(next_index); // Index-based approach removed
    edge.set_transform(
        &(Matrix::translation(0.0, 0.0, -1.0)
            * Matrix::rotation_y(-PI / 6.0)
            * Matrix::rotation_z(-PI / 2.0)
            * Matrix::scaling(0.25, 1.0, 0.25)),
    );
    edge.minimum = Some(0.0);
    edge.maximum = Some(1.0);
    edge
}

pub fn hexagon_side() -> Group {
    // Create corner and edge objects
    let mut corner = Sphere::new();
    let base_corner = Color::RED;
    corner.material.ambient = base_corner * 0.3;
    corner.material.diffuse = base_corner * 0.5;
    corner.material.specular = Color::new(0.2, 0.2, 0.2);
    corner.material.shininess = 100.0;
    corner.casts_shadow = true;
    corner.set_inherit_material(true);
    corner
        .set_transform(&(Matrix::translation(0.0, 0.0, -1.0) * Matrix::scaling(0.25, 0.25, 0.25)));

    let mut edge = Cylinder::new();
    let base_edge = Color::RED;
    edge.material.ambient = base_edge * 0.3;
    edge.material.diffuse = base_edge * 0.5;
    edge.material.specular = Color::new(0.2, 0.2, 0.2);
    edge.material.shininess = 100.0;
    edge.casts_shadow = true;
    edge.set_inherit_material(true);
    edge.set_transform(
        &(Matrix::translation(0.0, 0.0, -1.0)
            * Matrix::rotation_y(-PI / 6.0)
            * Matrix::rotation_z(-PI / 2.0)
            * Matrix::scaling(0.25, 1.0, 0.25)),
    );
    edge.minimum = Some(0.0);
    edge.maximum = Some(1.0);

    // Create side group with direct objects instead of indices
    let mut side = Group::new();
    side.add_object(Box::new(corner));
    side.add_object(Box::new(edge));
    side.set_inherit_material(true);

    side
}
