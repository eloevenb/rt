use std::collections::HashMap;

use crate::objects::group::Group;
use crate::objects::smooth_triangle::SmoothTriangle;
use crate::objects::triangle::Triangle;
use crate::objects::Object;
use crate::parser::{ParseError, ParseResult};
use crate::tuple::Tuple;

#[derive(Debug, Clone)]
pub struct ObjModel {
    pub root: Group,
    pub mtllibs: Vec<String>,
    pub material_names: Vec<String>,
}

impl ObjModel {
    pub fn empty() -> Self {
        Self {
            root: Group::new(),
            mtllibs: vec![],
            material_names: vec![],
        }
    }
}

#[derive(Debug, Clone)]
enum FaceIndex {
    V(usize),
    VN(usize, usize),      // v//vn
    VTN(usize, (), usize), // v/vt/vn (vt ignored)
}

pub struct ObjParser;

impl ObjParser {
    pub fn parse_file_with_mtl_map(
        path: &str,
        mtl: Option<&std::collections::HashMap<String, crate::material::Material>>,
    ) -> ParseResult<ObjModel> {
        let content =
            std::fs::read_to_string(path).map_err(|e| ParseError::IoError(e.to_string()))?;
        Self::parse_content_with_mtl_map(&content, mtl)
    }

    pub fn parse_file(path: &str) -> ParseResult<ObjModel> {
        let content =
            std::fs::read_to_string(path).map_err(|e| ParseError::IoError(e.to_string()))?;
        Self::parse_content(&content)
    }

    pub fn parse_content(content: &str) -> ParseResult<ObjModel> {
        Self::parse_content_with_mtl_map(content, None)
    }

    pub fn parse_content_with_mtl_map(
        content: &str,
        mtl: Option<&std::collections::HashMap<String, crate::material::Material>>,
    ) -> ParseResult<ObjModel> {
        let mut vertices: Vec<Tuple> = Vec::new();
        let mut normals: Vec<Tuple> = Vec::new();

        let mut mtllibs: Vec<String> = Vec::new();
        let mut material_names: Vec<String> = Vec::new();

        // We maintain subgroups per material name so materials can be applied later per-usemtl
        let mut root = Group::new();
        // group/object names are parsed but currently unused; suppress warning by prefix underscore
        let mut _current_group_name: Option<String> = None;
        let mut subgroups_by_mtl: HashMap<String, Group> = HashMap::new();
        let mut current_mtl: Option<String> = None;

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let mut parts = line.split_whitespace();
            let Some(cmd) = parts.next() else { continue };
            match cmd {
                "v" => {
                    let xs: Vec<f64> = parts.filter_map(|s| s.parse::<f64>().ok()).collect();
                    if xs.len() >= 3 {
                        vertices.push(Tuple::new_point(xs[0], xs[1], xs[2]));
                    }
                }
                "vn" => {
                    let xs: Vec<f64> = parts.filter_map(|s| s.parse::<f64>().ok()).collect();
                    if xs.len() >= 3 {
                        normals.push(Tuple::new_vector(xs[0], xs[1], xs[2]));
                    }
                }
                "f" => {
                    let idxs: Vec<FaceIndex> = parts.filter_map(|p| parse_face_index(p)).collect();
                    if idxs.len() < 3 {
                        continue;
                    }
                    // fan triangulation
                    for i in 1..(idxs.len() - 1) {
                        let a = &idxs[0];
                        let b = &idxs[i];
                        let c = &idxs[i + 1];
                        let mut tri: Box<dyn Object> = match (a, b, c) {
                            (
                                FaceIndex::VTN(ia, _, na),
                                FaceIndex::VTN(ib, _, nb),
                                FaceIndex::VTN(ic, _, nc),
                            ) => {
                                let p1 = vertices[*ia - 1].clone();
                                let p2 = vertices[*ib - 1].clone();
                                let p3 = vertices[*ic - 1].clone();
                                let n1 = normals
                                    .get(*na - 1)
                                    .cloned()
                                    .unwrap_or_else(|| Tuple::new_vector(0.0, 1.0, 0.0));
                                let n2 = normals
                                    .get(*nb - 1)
                                    .cloned()
                                    .unwrap_or_else(|| Tuple::new_vector(0.0, 1.0, 0.0));
                                let n3 = normals
                                    .get(*nc - 1)
                                    .cloned()
                                    .unwrap_or_else(|| Tuple::new_vector(0.0, 1.0, 0.0));
                                Box::new(SmoothTriangle::new(p1, p2, p3, n1, n2, n3))
                            }
                            (
                                FaceIndex::VN(ia, na),
                                FaceIndex::VN(ib, nb),
                                FaceIndex::VN(ic, nc),
                            ) => {
                                let p1 = vertices[*ia - 1].clone();
                                let p2 = vertices[*ib - 1].clone();
                                let p3 = vertices[*ic - 1].clone();
                                let n1 = normals
                                    .get(*na - 1)
                                    .cloned()
                                    .unwrap_or_else(|| Tuple::new_vector(0.0, 1.0, 0.0));
                                let n2 = normals
                                    .get(*nb - 1)
                                    .cloned()
                                    .unwrap_or_else(|| Tuple::new_vector(0.0, 1.0, 0.0));
                                let n3 = normals
                                    .get(*nc - 1)
                                    .cloned()
                                    .unwrap_or_else(|| Tuple::new_vector(0.0, 1.0, 0.0));
                                Box::new(SmoothTriangle::new(p1, p2, p3, n1, n2, n3))
                            }
                            (FaceIndex::V(ia), FaceIndex::V(ib), FaceIndex::V(ic)) => {
                                let p1 = vertices[*ia - 1].clone();
                                let p2 = vertices[*ib - 1].clone();
                                let p3 = vertices[*ic - 1].clone();
                                Box::new(Triangle::new(p1, p2, p3))
                            }
                            _ => {
                                // Mixed forms, fallback to non-smooth if any index missing
                                let (ia, ib, ic) =
                                    (vertex_index(a), vertex_index(b), vertex_index(c));
                                let p1 = vertices[ia - 1].clone();
                                let p2 = vertices[ib - 1].clone();
                                let p3 = vertices[ic - 1].clone();
                                Box::new(Triangle::new(p1, p2, p3))
                            }
                        };

                        // Apply material if provided and a current material is active
                        if let (Some(ref mname), Some(map)) = (&current_mtl, mtl) {
                            if let Some(mat) = map.get(mname) {
                                tri.set_material(mat.clone());
                                tri.set_inherit_material(false);
                            }
                        }

                        // Dispatch to subgroup for current material if set; else to root (or object/group subgroup)
                        if let Some(ref mname) = current_mtl {
                            let entry =
                                subgroups_by_mtl.entry(mname.clone()).or_insert_with(|| {
                                    let mut g = Group::new_with_name(mname);
                                    g.set_inherit_material(true);
                                    g
                                });
                            entry.add_object(tri);
                        } else {
                            root.add_object(tri);
                        }
                    }
                }
                "o" | "g" => {
                    // basic handling: record current name; not creating extra group layer for now
                    _current_group_name = parts.next().map(|s| s.to_string());
                }
                "mtllib" => {
                    for p in parts {
                        mtllibs.push(p.to_string());
                    }
                }
                "usemtl" => {
                    if let Some(name) = parts.next() {
                        current_mtl = Some(name.to_string());
                        material_names.push(name.to_string());
                    }
                }
                _ => { /* ignore other commands for now */ }
            }
        }

        // Attach material subgroups to root so we can later apply materials per subgroup
        for (_k, g) in subgroups_by_mtl.into_iter() {
            root.add_object(Box::new(g));
        }

        Ok(ObjModel {
            root,
            mtllibs,
            material_names,
        })
    }
}

fn parse_face_index(token: &str) -> Option<FaceIndex> {
    if token.contains('/') {
        let mut it = token.split('/');
        let v = it.next()?.parse::<usize>().ok()?;
        let vt = it.next().and_then(|s| {
            if s.is_empty() {
                None
            } else {
                s.parse::<usize>().ok()
            }
        });
        let vn = it.next().and_then(|s| s.parse::<usize>().ok());
        match (vt, vn) {
            (Some(_), Some(n)) => Some(FaceIndex::VTN(v, (), n)),
            (None, Some(n)) => Some(FaceIndex::VN(v, n)),
            _ => Some(FaceIndex::V(v)),
        }
    } else {
        token.parse::<usize>().ok().map(FaceIndex::V)
    }
}

fn vertex_index(fi: &FaceIndex) -> usize {
    match fi {
        FaceIndex::V(i) => *i,
        FaceIndex::VN(i, _) => *i,
        FaceIndex::VTN(i, _, _) => *i,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_simple_vertices_and_faces() {
        let input = "\n# simple square\n\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\n\nf 1 2 3 4\n";
        let model = ObjParser::parse_content(input).unwrap();
        // Expect 2 triangles via fan triangulation
        assert_eq!(model.root.get_children().len(), 2);
    }
}
