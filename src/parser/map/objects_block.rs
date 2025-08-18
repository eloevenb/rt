use std::collections::HashMap;

use crate::acceleration::bvh;
use crate::material::Material;
use crate::matrix::Matrix;
use crate::objects::cone::Cone;
use crate::objects::cube::Cube;
use crate::objects::cylinder::Cylinder;
use crate::objects::group::Group;
use crate::objects::plane::Plane;
use crate::objects::smooth_triangle::SmoothTriangle;
use crate::objects::sphere::Sphere;
use crate::objects::triangle::Triangle;
use crate::objects::Object;
use crate::parser::map::map_parser::ObjExternalRefs;
use crate::parser::map::{AttrItem, AttrValue, BlockKind, BlockReader, PrimitiveKind};
use crate::parser::mtl::MtlParser;
use crate::parser::obj::ObjParser;
use crate::parser::{CommonToken, ParseError, ParseResult, Position};
use crate::tuple::Tuple;
use std::path::Path;

#[derive(Debug, Default, Clone)]
struct TransformBuilder {
    translate: Option<(f64, f64, f64)>,
    scale: Option<(f64, f64, f64)>,
    rotate: Option<(f64, f64, f64)>,
}

impl TransformBuilder {
    fn to_matrix(&self) -> Matrix {
        let mut m = Matrix::identity(4, 4);
        if let Some((sx, sy, sz)) = self.scale {
            m = Matrix::scaling(sx, sy, sz) * m;
        }
        if let Some((rx, ry, rz)) = self.rotate {
            m = Matrix::rotation_z(rz) * Matrix::rotation_y(ry) * Matrix::rotation_x(rx) * m;
        }
        if let Some((tx, ty, tz)) = self.translate {
            m = Matrix::translation(tx, ty, tz) * m;
        }
        m
    }
}

fn tuple3(key: &str, v: AttrValue, pos: Position) -> ParseResult<(f64, f64, f64)> {
    match v {
        AttrValue::Tuple(xs) if xs.len() == 3 => Ok((xs[0], xs[1], xs[2])),
        AttrValue::Tuple(xs) => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", AttrValue::Tuple(xs)),
            reason: "expected 3 components".into(),
        }),
        _ => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", v),
            reason: format!("expected tuple (x, y, z) at offset {}", pos.offset),
        }),
    }
}

fn as_f64(key: &str, v: AttrValue, pos: Position) -> ParseResult<f64> {
    match v {
        AttrValue::Float(f) => Ok(f),
        AttrValue::Int(i) => Ok(i as f64),
        _ => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", v),
            reason: format!("expected number at offset {}", pos.offset),
        }),
    }
}

fn as_bool(key: &str, v: AttrValue, pos: Position) -> ParseResult<bool> {
    match v {
        AttrValue::Bool(b) => Ok(b),
        _ => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", v),
            reason: format!("expected boolean at offset {}", pos.offset),
        }),
    }
}

fn as_ident_or_string(key: &str, v: AttrValue, pos: Position) -> ParseResult<String> {
    match v {
        AttrValue::Ident(s) => Ok(s),
        AttrValue::String(s) => Ok(s),
        _ => Err(ParseError::InvalidValue {
            property: key.into(),
            value: format!("{:?}", v),
            reason: format!("expected identifier or string at offset {}", pos.offset),
        }),
    }
}

/// Parse `objects { ... }` returning a flat Vec of objects built inside.
pub struct ObjectsBlock;

impl ObjectsBlock {
    pub fn parse_block(
        tokens: &[(CommonToken, Position)],
        start_index: usize,
        materials: &HashMap<String, Material>,
    ) -> ParseResult<(Vec<Box<dyn Object>>, Vec<ObjExternalRefs>, usize)> {
        let mut rdr = BlockReader::new(tokens, start_index);
        let mut objects: Vec<Box<dyn Object>> = Vec::new();
        let mut refs: Vec<ObjExternalRefs> = Vec::new();

        loop {
            match rdr.next_item()? {
                AttrItem::End => break,
                AttrItem::Attribute { key, key_pos, .. } => {
                    return Err(ParseError::UnexpectedToken {
                        expected: "group | primitive block".into(),
                        found: key,
                        position: key_pos.offset,
                    });
                }
                AttrItem::SubBlockStart { kind, .. } => {
                    match kind {
                        BlockKind::Group => {
                            // Expect '{' at rdr.index()
                            if !matches!(
                                tokens.get(rdr.index()).map(|t| &t.0),
                                Some(CommonToken::LeftBrace)
                            ) {
                                return Err(ParseError::UnexpectedToken {
                                    expected: "'{'".into(),
                                    found: format!(
                                        "{}",
                                        tokens
                                            .get(rdr.index())
                                            .map(|t| &t.0)
                                            .unwrap_or(&CommonToken::Eof)
                                    ),
                                    position: tokens
                                        .get(rdr.index())
                                        .map(|t| t.1.offset)
                                        .unwrap_or(0),
                                });
                            }
                            let (group, mut grefs, end_i) =
                                parse_group_block(tokens, rdr.index() + 1, materials)?;
                            objects.push(group);
                            refs.append(&mut grefs);
                            rdr = BlockReader::new(tokens, end_i);
                        }
                        BlockKind::Primitive(pk) => {
                            if !matches!(
                                tokens.get(rdr.index()).map(|t| &t.0),
                                Some(CommonToken::LeftBrace)
                            ) {
                                return Err(ParseError::UnexpectedToken {
                                    expected: "'{'".into(),
                                    found: format!(
                                        "{}",
                                        tokens
                                            .get(rdr.index())
                                            .map(|t| &t.0)
                                            .unwrap_or(&CommonToken::Eof)
                                    ),
                                    position: tokens
                                        .get(rdr.index())
                                        .map(|t| t.1.offset)
                                        .unwrap_or(0),
                                });
                            }
                            let (obj, mut orefs, end_i) =
                                parse_primitive_block(pk, tokens, rdr.index() + 1, materials)?;
                            objects.push(obj);
                            if let Some(r) = orefs.take() {
                                refs.push(r);
                            }
                            rdr = BlockReader::new(tokens, end_i);
                        }
                        BlockKind::Object => {
                            return Err(ParseError::Custom(
                                "'object' block is not implemented".into(),
                            ));
                        }
                        other => {
                            return Err(ParseError::UnexpectedToken {
                                expected: "group or primitive".into(),
                                found: format!("{:?}", other),
                                position: tokens.get(rdr.index()).map(|t| t.1.offset).unwrap_or(0),
                            });
                        }
                    }
                }
            }
        }

        Ok((objects, refs, rdr.index()))
    }
}

fn parse_group_block(
    tokens: &[(CommonToken, Position)],
    start_index: usize,
    materials: &HashMap<String, Material>,
) -> ParseResult<(Box<dyn Object>, Vec<ObjExternalRefs>, usize)> {
    let mut rdr = BlockReader::new(tokens, start_index);
    let mut group = Group::new();
    let mut tf = TransformBuilder::default();
    let mut inherit_material: Option<bool> = None;
    let mut use_bvh: bool = false;
    let mut material_name: Option<String> = None;
    let mut name: Option<String> = None;
    let mut refs: Vec<ObjExternalRefs> = Vec::new();

    loop {
        match rdr.next_item()? {
            AttrItem::End => break,
            AttrItem::Attribute {
                key,
                value,
                key_pos,
            } => match key.as_str() {
                "translate" => {
                    tf.translate = Some(tuple3(&key, value, key_pos)?);
                }
                "scale" => {
                    tf.scale = Some(tuple3(&key, value, key_pos)?);
                }
                "rotate" => {
                    tf.rotate = Some(tuple3(&key, value, key_pos)?);
                }
                "inherit_material" => {
                    inherit_material = Some(as_bool(&key, value, key_pos)?);
                }
                "bvh" => {
                    use_bvh = as_bool(&key, value, key_pos)?;
                }
                "material" => {
                    material_name = Some(as_ident_or_string(&key, value, key_pos)?);
                }
                "name" => {
                    name = Some(as_ident_or_string(&key, value, key_pos)?);
                }
                other => {
                    return Err(ParseError::UnexpectedToken {
                        expected: "known group attribute".into(),
                        found: other.into(),
                        position: key_pos.offset,
                    })
                }
            },
            AttrItem::SubBlockStart {
                kind: BlockKind::Objects,
                ..
            } => {
                if !matches!(
                    tokens.get(rdr.index()).map(|t| &t.0),
                    Some(CommonToken::LeftBrace)
                ) {
                    return Err(ParseError::UnexpectedToken {
                        expected: "'{'".into(),
                        found: format!(
                            "{}",
                            tokens
                                .get(rdr.index())
                                .map(|t| &t.0)
                                .unwrap_or(&CommonToken::Eof)
                        ),
                        position: tokens.get(rdr.index()).map(|t| t.1.offset).unwrap_or(0),
                    });
                }
                let (children, mut subrefs, end_i) =
                    ObjectsBlock::parse_block(tokens, rdr.index() + 1, materials)?;
                for o in children {
                    group.add_object(o);
                }
                refs.append(&mut subrefs);
                rdr = BlockReader::new(tokens, end_i);
            }
            AttrItem::SubBlockStart { kind, pos } => {
                return Err(ParseError::UnexpectedToken {
                    expected: "objects { ... }".into(),
                    found: format!("{:?}", kind),
                    position: pos.offset,
                });
            }
        }
    }

    // Build BVH if requested, replacing children with a single BVH root
    if use_bvh {
        let mut children: Vec<Box<dyn Object>> = Vec::new();
        std::mem::swap(&mut children, &mut group.objects);
        if !children.is_empty() {
            let bvh_root = bvh::create_bvh(children, 2);
            group.objects.push(bvh_root);
        }
    }

    group.set_transform(&tf.to_matrix());
    if let Some(inh) = inherit_material {
        group.set_inherit_material(inh);
    }
    if let Some(n) = name {
        group.name = n;
    }
    if let Some(mn) = material_name {
        let mat = materials
            .get(&mn)
            .ok_or_else(|| ParseError::Custom(format!("unknown material '{mn}'")))?
            .clone();
        group.set_material(mat);
    }

    Ok((Box::new(group), refs, rdr.index()))
}

fn parse_primitive_block(
    kind: PrimitiveKind,
    tokens: &[(CommonToken, Position)],
    start_index: usize,
    materials: &HashMap<String, Material>,
) -> ParseResult<(Box<dyn Object>, Option<ObjExternalRefs>, usize)> {
    let mut rdr = BlockReader::new(tokens, start_index);
    let mut tf = TransformBuilder::default();
    let mut casts_shadow: Option<bool> = None;
    let mut inherit_material: Option<bool> = None;
    let mut material_name: Option<String> = None;
    let mut obj_file: Option<String> = None;
    let mut mtl_file: Option<String> = None;
    let mut use_bvh: bool = false;

    // Specifics
    let mut p1: Option<Tuple> = None;
    let mut p2: Option<Tuple> = None;
    let mut p3: Option<Tuple> = None;
    let mut n1: Option<Tuple> = None;
    let mut n2: Option<Tuple> = None;
    let mut n3: Option<Tuple> = None;
    let mut min_y: Option<f64> = None;
    let mut max_y: Option<f64> = None;
    let mut closed: Option<bool> = None;

    loop {
        match rdr.next_item()? {
            AttrItem::End => break,
            AttrItem::Attribute {
                key,
                value,
                key_pos,
            } => {
                match key.as_str() {
                    // shared
                    "translate" => {
                        tf.translate = Some(tuple3(&key, value, key_pos)?);
                    }
                    "scale" => {
                        tf.scale = Some(tuple3(&key, value, key_pos)?);
                    }
                    "rotate" => {
                        tf.rotate = Some(tuple3(&key, value, key_pos)?);
                    }
                    "casts_shadow" => {
                        casts_shadow = Some(as_bool(&key, value, key_pos)?);
                    }
                    "inherit_material" => {
                        inherit_material = Some(as_bool(&key, value, key_pos)?);
                    }
                    "material" => {
                        material_name = Some(as_ident_or_string(&key, value, key_pos)?);
                    }

                    // triangle-like
                    "p1" => {
                        let (x, y, z) = tuple3(&key, value, key_pos)?;
                        p1 = Some(Tuple::new_point(x, y, z));
                    }
                    "p2" => {
                        let (x, y, z) = tuple3(&key, value, key_pos)?;
                        p2 = Some(Tuple::new_point(x, y, z));
                    }
                    "p3" => {
                        let (x, y, z) = tuple3(&key, value, key_pos)?;
                        p3 = Some(Tuple::new_point(x, y, z));
                    }
                    "n1" => {
                        let (x, y, z) = tuple3(&key, value, key_pos)?;
                        n1 = Some(Tuple::new_vector(x, y, z));
                    }
                    "n2" => {
                        let (x, y, z) = tuple3(&key, value, key_pos)?;
                        n2 = Some(Tuple::new_vector(x, y, z));
                    }
                    "n3" => {
                        let (x, y, z) = tuple3(&key, value, key_pos)?;
                        n3 = Some(Tuple::new_vector(x, y, z));
                    }

                    // cylinder/cone
                    "min" | "minimum" => {
                        min_y = Some(as_f64(&key, value, key_pos)?);
                    }
                    "max" | "maximum" => {
                        max_y = Some(as_f64(&key, value, key_pos)?);
                    }
                    "closed" => {
                        closed = Some(as_bool(&key, value, key_pos)?);
                    }

                    // obj model
                    "obj_file" => {
                        obj_file = Some(as_ident_or_string(&key, value, key_pos)?);
                    }
                    "mtl_file" => {
                        mtl_file = Some(as_ident_or_string(&key, value, key_pos)?);
                    }
                    "bvh" => {
                        use_bvh = as_bool(&key, value, key_pos)?;
                    }

                    other => {
                        return Err(ParseError::UnexpectedToken {
                            expected: "known object attribute".into(),
                            found: other.into(),
                            position: key_pos.offset,
                        })
                    }
                }
            }
            AttrItem::SubBlockStart { kind, pos } => {
                return Err(ParseError::UnexpectedToken {
                    expected: "no nested blocks inside primitive".into(),
                    found: format!("{:?}", kind),
                    position: pos.offset,
                });
            }
        }
    }

    // Build object and set per-type flags before boxing
    let (obj_box, external): (Box<dyn Object>, Option<ObjExternalRefs>) = match kind {
        PrimitiveKind::Sphere => {
            let mut s = Sphere::new();
            if let Some(v) = casts_shadow {
                s.casts_shadow = v;
            }
            (Box::new(s), None)
        }
        PrimitiveKind::Plane => {
            let mut p = Plane::new();
            if let Some(v) = casts_shadow {
                p.casts_shadow = v;
            }
            (Box::new(p), None)
        }
        PrimitiveKind::Cube => {
            let mut c = Cube::new();
            if let Some(v) = casts_shadow {
                c.casts_shadow = v;
            }
            (Box::new(c), None)
        }
        PrimitiveKind::Cylinder => {
            let mut c = Cylinder::new();
            if let Some(v) = min_y {
                c.minimum = Some(v);
            }
            if let Some(v) = max_y {
                c.maximum = Some(v);
            }
            if let Some(v) = closed {
                c.closed = v;
            }
            if let Some(v) = casts_shadow {
                c.casts_shadow = v;
            }
            (Box::new(c), None)
        }
        PrimitiveKind::Cone => {
            let mut c = Cone::new();
            if let Some(v) = min_y {
                c.minimum = Some(v);
            }
            if let Some(v) = max_y {
                c.maximum = Some(v);
            }
            if let Some(v) = closed {
                c.closed = v;
            }
            if let Some(v) = casts_shadow {
                c.casts_shadow = v;
            }
            (Box::new(c), None)
        }
        PrimitiveKind::Triangle => {
            let (p1, p2, p3) = (
                p1.ok_or_else(|| ParseError::MissingProperty("p1".into()))?,
                p2.ok_or_else(|| ParseError::MissingProperty("p2".into()))?,
                p3.ok_or_else(|| ParseError::MissingProperty("p3".into()))?,
            );
            // Triangle always casts shadow = true in current implementation
            (Box::new(Triangle::new(p1, p2, p3)), None)
        }
        PrimitiveKind::SmoothTriangle => {
            let (pp1, pp2, pp3) = (
                p1.ok_or_else(|| ParseError::MissingProperty("p1".into()))?,
                p2.ok_or_else(|| ParseError::MissingProperty("p2".into()))?,
                p3.ok_or_else(|| ParseError::MissingProperty("p3".into()))?,
            );
            let (nn1, nn2, nn3) = (
                n1.ok_or_else(|| ParseError::MissingProperty("n1".into()))?,
                n2.ok_or_else(|| ParseError::MissingProperty("n2".into()))?,
                n3.ok_or_else(|| ParseError::MissingProperty("n3".into()))?,
            );
            let mut st = SmoothTriangle::new(pp1, pp2, pp3, nn1, nn2, nn3);
            if let Some(v) = casts_shadow {
                st.casts_shadow = v;
            }
            (Box::new(st), None)
        }
        PrimitiveKind::Obj => {
            let path = obj_file.ok_or_else(|| ParseError::MissingProperty("obj_file".into()))?;
            // First parse to discover mtllibs
            let model = ObjParser::parse_file(&path)?;
            // Load MTL files
            let mut mtl_map: HashMap<String, Material> = HashMap::new();
            let obj_dir = Path::new(&path)
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| Path::new(".").to_path_buf());
            let mut mtls = model.mtllibs.clone();
            if let Some(extra) = mtl_file.clone() {
                mtls.push(extra);
            }
            for m in &mtls {
                let mtl_path = if Path::new(m).is_absolute() {
                    Path::new(m).to_path_buf()
                } else {
                    obj_dir.join(m)
                };
                if let Ok(parsed) = MtlParser::parse_file(mtl_path.to_str().unwrap()) {
                    for (k, v) in parsed {
                        mtl_map.insert(k, v);
                    }
                }
            }

            // Re-parse applying materials to faces when available
            let model = if mtl_map.is_empty() {
                model
            } else {
                ObjParser::parse_file_with_mtl_map(&path, Some(&mtl_map))?
            };
            let mut g = model.root.clone();
            if use_bvh {
                let mut children: Vec<Box<dyn Object>> = Vec::new();
                std::mem::swap(&mut children, &mut g.objects);
                if !children.is_empty() {
                    let bvh_root = bvh::create_bvh(children, 2);
                    g.objects.push(bvh_root);
                }
            }
            // propagate inherit flag to group
            if let Some(inh) = inherit_material {
                g.set_inherit_material(inh);
            }
            // external references
            let mut mtls = model.mtllibs.clone();
            if let Some(extra) = mtl_file {
                mtls.push(extra);
            }
            let refs = ObjExternalRefs {
                obj_path: Some(path),
                mtllibs: mtls,
                material_names: model.material_names.clone(),
            };
            (Box::new(g), Some(refs))
        }
    };

    // Apply shared settings via trait after boxing
    let mut obj = obj_box;
    obj.set_transform(&tf.to_matrix());
    if let Some(inh) = inherit_material {
        obj.set_inherit_material(inh);
    }
    if let Some(name) = material_name {
        let mat = materials
            .get(&name)
            .ok_or_else(|| ParseError::Custom(format!("unknown material '{name}'")))?
            .clone();
        obj.set_material(mat);
    }

    Ok((obj, external, rdr.index()))
}
