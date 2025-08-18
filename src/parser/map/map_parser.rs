use crate::camera::Camera;
use crate::parser::map::{
    BlockKind, CameraBlock, LightsBlock, MapEvent, MapStateMachine, MaterialsBlock, ObjectsBlock,
};
use crate::parser::{CommonToken, ParseError, ParseResult, Position};
use crate::parser::{CommonTokenizer, TokenizeOptions};
use crate::world::World;
// import mapstateMachine trait
use crate::parser::traits::*;
use std::collections::HashMap;

/// Output of the map parser. Camera is required (error if missing).
#[derive(Debug)]
pub struct ParsedMap {
    pub camera: Camera,
    pub world: World,
    pub materials: HashMap<String, crate::material::Material>,
    pub obj_references: Vec<ObjExternalRefs>,
}

#[derive(Debug, Clone)]
pub struct ObjExternalRefs {
    pub obj_path: Option<String>,
    pub mtllibs: Vec<String>,
    pub material_names: Vec<String>,
}

#[derive(Debug, Default)]
pub struct MapParser;

impl MapParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse from in-memory content.
    pub fn parse_content(&self, content: &str) -> ParseResult<ParsedMap> {
        // Configure tokenizer: mark block names as keywords
        let mut opts = TokenizeOptions::default();
        opts.keep_comments = false;
        opts.keep_whitespace = false;
        for kw in [
            "camera",
            "lights",
            "materials",
            "objects",
            "light",
            "material",
            "pattern",
            "group",
            "object",
            "sphere",
            "plane",
            "cylinder",
            "cone",
            "cube",
            "smooth_triangle",
            "triangle",
            "obj",
            // pattern kinds
            "solid",
            "stripe",
            "gradient",
            "ring",
            "checker",
            "radial_gradient",
            "blended",
            "perlin_noise",
            "outline",
        ] {
            opts.keywords.insert(kw.to_string());
        }

        let tokenizer = CommonTokenizer::with_options(opts);
        let tokens = tokenizer.tokenize_with_positions(content)?;

        let mut sm = MapStateMachine::new();
        let mut i = 0usize;

        let mut camera: Option<Camera> = None;
        let mut world = World::new();
        let mut materials: HashMap<String, crate::material::Material> = HashMap::new();
        let mut obj_references: Vec<ObjExternalRefs> = Vec::new();

        // Helper to seek a left brace after a block keyword
        fn expect_left_brace(tokens: &[(CommonToken, Position)], idx: usize) -> ParseResult<usize> {
            if let Some((ref tok, pos)) = tokens.get(idx) {
                if matches!(tok, CommonToken::LeftBrace) {
                    Ok(idx + 1)
                } else {
                    Err(ParseError::UnexpectedToken {
                        expected: "'{'".into(),
                        found: format!("{}", tok),
                        position: pos.offset,
                    })
                }
            } else {
                Err(ParseError::UnexpectedEof)
            }
        }

        while i < tokens.len() {
            let (tok, _pos) = &tokens[i];

            match tok {
                CommonToken::Keyword(name) | CommonToken::Identifier(name) => {
                    // Is this a block start?
                    if let Some(kind) = BlockKind::from_ident(name) {
                        // Begin block
                        sm.transition(&MapEvent::BlockStart(kind.clone()))
                            .map_err(|e| ParseError::Custom(format!("{e}")))?;

                        // Expect '{'
                        i = expect_left_brace(&tokens, i + 1)?;

                        match kind {
                            BlockKind::Camera => {
                                // Parse camera block body starting after '{'
                                let (cam, end_i) = CameraBlock::parse_block(&tokens, i)?;
                                camera = Some(cam);
                                i = end_i;
                                // Close block in the state machine
                                sm.transition(&MapEvent::BlockEnd)
                                    .map_err(|e| ParseError::Custom(format!("{e}")))?;
                                continue;
                            }
                            BlockKind::Lights => {
                                // Parse lights block, push lights into world
                                let (lights, end_i) = LightsBlock::parse_block(&tokens, i)?;
                                world.lights.extend(lights);
                                i = end_i;
                                sm.transition(&MapEvent::BlockEnd)
                                    .map_err(|e| ParseError::Custom(format!("{e}")))?;
                                continue;
                            }
                            BlockKind::Materials => {
                                let (mmap, end_i) = MaterialsBlock::parse_block(&tokens, i)?;
                                materials.extend(mmap);
                                i = end_i;
                                sm.transition(&MapEvent::BlockEnd)
                                    .map_err(|e| ParseError::Custom(format!("{e}")))?;
                                continue;
                            }
                            BlockKind::Objects => {
                                let (objs, refs, end_i) =
                                    ObjectsBlock::parse_block(&tokens, i, &materials)?;
                                world.objects.extend(objs);
                                obj_references.extend(refs);
                                i = end_i;
                                sm.transition(&MapEvent::BlockEnd)
                                    .map_err(|e| ParseError::Custom(format!("{e}")))?;
                                continue;
                            }
                            // For now, other blocks are not implemented
                            other => {
                                return Err(ParseError::Custom(format!(
                                    "Block '{other:?}' not implemented yet"
                                )))
                            }
                        }
                    } else {
                        // Not a block start; skip it
                        i += 1;
                    }
                }

                CommonToken::RightBrace => {
                    // If we somehow reach a stray '}', pass it through the SM for a clear error.
                    sm.transition(&MapEvent::BlockEnd)
                        .map_err(|e| ParseError::Custom(format!("{e}")))?;
                    i += 1;
                }

                CommonToken::Eof => break,

                _ => {
                    // Skip other tokens at root (commas, semicolons, etc.)
                    i += 1;
                }
            }
        }

        if !sm.is_final_state() {
            return Err(ParseError::Custom(
                "Unclosed block(s) at end of file".into(),
            ));
        }

        let camera = camera.ok_or_else(|| ParseError::MissingProperty("camera".into()))?;

        Ok(ParsedMap {
            camera,
            world,
            materials,
            obj_references,
        })
    }

    /// Parse from a file path.
    pub fn parse_file(&self, path: &str) -> ParseResult<ParsedMap> {
        let content =
            std::fs::read_to_string(path).map_err(|e| ParseError::IoError(e.to_string()))?;
        self.parse_content(&content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matrix::Matrix;
    use crate::tuple::Tuple;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn parses_camera_block_only() {
        let input = r#"
            camera {
                width = 160;
                height = 120;
                fov = 1.5707963267948966;
                from = (0, 0, -5);
                to = (0, 0, 0);
                up = (0, 1, 0);
                max_reflections = 5;
            }
        "#;

        let parsed = MapParser::new().parse_content(input).unwrap();
        let cam = parsed.camera;

        assert_eq!(cam.hsize, 160);
        assert_eq!(cam.vsize, 120);
        assert!((cam.fov - FRAC_PI_2).abs() < 1e-12);
        assert_eq!(cam.max_reflections, 5);

        let expected = Matrix::view_transform(
            &Tuple::new_point(0.0, 0.0, -5.0),
            &Tuple::new_point(0.0, 0.0, 0.0),
            &Tuple::new_vector(0.0, 1.0, 0.0),
        );
        assert_eq!(cam.transform, expected);

        // World is empty for now
        assert!(parsed.world.objects.is_empty());
        assert!(parsed.world.lights.is_empty());
    }

    #[test]
    fn parses_lights_block() {
        let input = r#"
            camera {
                width = 100; height = 50; fov = 1.0;
                from = (0,0,-5); to = (0,0,0); up = (0,1,0);
                max_reflections = 3;
            }
            lights {
                light { position = (0,1,0); intensity = (1,1,1); }
                light { position = (2,3,4); intensity = (0.5,0.4,0.3); }
            }
        "#;

        let parsed = MapParser::new().parse_content(input).unwrap();
        assert_eq!(parsed.world.lights.len(), 2);
        assert_eq!(
            parsed.world.lights[0].position,
            Tuple::new_point(0.0, 1.0, 0.0)
        );
    }

    #[test]
    fn parses_materials_block() {
        let input = r#"
            camera { width = 100; height = 50; fov = 1.0; from=(0,0,-5); to=(0,0,0); up=(0,1,0); max_reflections=3; }
            materials {
                material { name = mat_red; ambient = (0.2,0.2,0.2); pattern { solid { color = (1,0,0); } } }
            }
        "#;

        let parsed = MapParser::new().parse_content(input).unwrap();
        assert!(parsed.materials.contains_key("mat_red"));
    }

    #[test]
    fn parses_objects_with_primitives_and_group() {
        let input = r#"
            camera { width = 100; height = 50; fov = 1.0; from=(0,0,-5); to=(0,0,0); up=(0,1,0); max_reflections=3; }
            materials {
                material { name = mat_red; pattern { solid { color = (1,0,0) } } }
                material { name = mat_green; pattern { solid { color = (0,1,0) } } }
            }
            objects {
                sphere { material = mat_red; translate = (1, 2, 3); }
                plane { material = mat_green; rotate = (0, 0, 1.5707963267948966); }
                cube { scale = (2,2,2); casts_shadow = false; }
                group {
                    name = grp1;
                    translate = (0, 1, 0);
                    objects {
                        sphere { }
                        triangle { p1=(0,0,0); p2=(1,0,0); p3=(0,1,0); }
                    }
                }
            }
        "#;

        let parsed = MapParser::new().parse_content(input).unwrap();
        // Expect 4 objects total (3 primitives + 1 group)
        assert_eq!(parsed.world.objects.len(), 4);

        // Check one object uses a red solid pattern (approximate material assignment)
        use crate::color::Color;
        let any_match = parsed.world.objects.iter().any(|o| {
            o.get_material()
                .pattern
                .as_ref()
                .map(|p| p.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)) == Color::RED)
                .unwrap_or(false)
        });
        assert!(any_match);

        // Group should be present and have children 2 (sphere + triangle)
        let groups: Vec<_> = parsed
            .world
            .objects
            .iter()
            .filter(|o| o.is_group())
            .collect();
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].get_children().len(), 2);

        // Cube casts_shadow was set to false
        // We can't downcast easily, so assert at least one object does not cast shadow
        assert!(parsed.world.objects.iter().any(|o| !o.casts_shadow()));
    }

    #[test]
    fn parses_all_pattern_kinds_and_material_attrs() {
        use crate::color::Color;

        let input = r#"
            camera {
                width = 64; height = 32; fov = 1.0;
                from = (0,0,-5); to = (0,0,0); up = (0,1,0);
                max_reflections = 3;
            }
            materials {
                // Solid
                material { name = mat_solid; ambient = (0.2, 0.2, 0.2); pattern { solid { color = (1, 0, 0) } } }

                // Stripe with transform and nested subpatterns
                material { name = mat_stripe; pattern { stripe { solid { color = (1,1,1) } solid { color = (0,0,0) } scale = (0.5, 1, 1) } } }

                // Gradient
                material { name = mat_gradient; pattern { gradient { solid { color = (1,0,0) } solid { color = (0,1,0) } } } }

                // Ring
                material { name = mat_ring; pattern { ring { solid { color = (1,0,0) } solid { color = (0,0,1) } } } }

                // Checker
                material { name = mat_checker; pattern { checker { solid { color = (1,1,1) } solid { color = (0,0,0) } } } }

                // Radial gradient
                material { name = mat_radial; pattern { radial_gradient { solid { color = (1,0,0) } solid { color = (0,1,0) } } } }

                // Blended
                material { name = mat_blended; pattern { blended { solid { color = (1,0,0) } solid { color = (0,0,1) } } } }

                // Perlin noise (frequency 0 to make deterministic as inner pattern)
                material { name = mat_perlin; pattern { perlin_noise { solid { color = (0,1,0) } frequency = 0.0; seed = 42 } } }

                // Outline
                material { name = mat_outline; pattern { outline { solid { color = (0,0,1) } outline_color = (1,1,1); outline_width = 0.2 } } }

                // One with full numeric properties
                material {
                    name = mat_props;
                    color = (0.8, 0.7, 0.6);
                    ambient = (0.11, 0.11, 0.11);
                    diffuse = (0.22, 0.22, 0.22);
                    specular = (0.33, 0.33, 0.33);
                    shininess = 123.0;
                    reflective = 0.44;
                    transparency = 0.55;
                    refraction_index = 1.23;
                    emission = (0.01, 0.02, 0.03);
                }
            }
        "#;

        let parsed = MapParser::new().parse_content(input).unwrap();

        // Solid
        {
            let m = parsed.materials.get("mat_solid").expect("mat_solid exists");
            assert_eq!(m.ambient, Color::new(0.2, 0.2, 0.2));
            let p = m.pattern.as_ref().expect("pattern present");
            let c = p.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0));
            assert_eq!(c, Color::RED);
        }

        // Stripe
        {
            let m = parsed.materials.get("mat_stripe").unwrap();
            let p = m.pattern.as_ref().unwrap();
            // Transform should be scaling(0.5,1,1)
            assert_eq!(p.get_transform(), &Matrix::scaling(0.5, 1.0, 1.0));
            // Behavior alternates in x
            assert_eq!(
                p.pattern_at(&Tuple::new_point(0.25, 0.0, 0.0)),
                Color::WHITE
            );
            assert_eq!(p.pattern_at(&Tuple::new_point(1.1, 0.0, 0.0)), Color::BLACK);
        }

        // Gradient
        {
            let m = parsed.materials.get("mat_gradient").unwrap();
            let p = m.pattern.as_ref().unwrap();
            assert_eq!(p.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::RED);
            let mid = p.pattern_at(&Tuple::new_point(0.5, 0.0, 0.0));
            assert!(
                (mid.red() - 0.5).abs() < 1e-9
                    && (mid.green() - 0.5).abs() < 1e-9
                    && (mid.blue() - 0.0).abs() < 1e-9
            );
        }

        // Ring
        {
            let m = parsed.materials.get("mat_ring").unwrap();
            let p = m.pattern.as_ref().unwrap();
            assert_eq!(p.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::RED);
            assert_eq!(p.pattern_at(&Tuple::new_point(1.0, 0.0, 0.0)), Color::BLUE);
        }

        // Checker
        {
            let m = parsed.materials.get("mat_checker").unwrap();
            let p = m.pattern.as_ref().unwrap();
            assert_eq!(p.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::WHITE);
            assert_eq!(
                p.pattern_at(&Tuple::new_point(1.01, 0.0, 0.0)),
                Color::BLACK
            );
        }

        // Radial gradient (basic spot check)
        {
            let m = parsed.materials.get("mat_radial").unwrap();
            let p = m.pattern.as_ref().unwrap();
            assert_eq!(p.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::RED);
        }

        // Blended -> average of red and blue = (0.5, 0, 0.5)
        {
            let m = parsed.materials.get("mat_blended").unwrap();
            let p = m.pattern.as_ref().unwrap();
            let c = p.pattern_at(&Tuple::new_point(0.3, 0.0, 0.7));
            assert!(
                (c.red() - 0.5).abs() < 1e-9
                    && (c.green() - 0.0).abs() < 1e-9
                    && (c.blue() - 0.5).abs() < 1e-9
            );
        }

        // Perlin noise with frequency 0.0 -> same as inner solid green
        {
            let m = parsed.materials.get("mat_perlin").unwrap();
            let p = m.pattern.as_ref().unwrap();
            let c = p.pattern_at(&Tuple::new_point(0.123, 0.456, 0.789));
            assert_eq!(c, Color::GREEN);
        }

        // Outline: near x fractional < width => outline_color (white), else inner (blue)
        {
            let m = parsed.materials.get("mat_outline").unwrap();
            let p = m.pattern.as_ref().unwrap();
            assert_eq!(
                p.pattern_at(&Tuple::new_point(0.05, 0.0, 0.0)),
                Color::WHITE
            );
            assert_eq!(p.pattern_at(&Tuple::new_point(0.3, 0.0, 0.0)), Color::BLUE);
        }

        // Numeric properties material
        {
            let m = parsed.materials.get("mat_props").unwrap();
            assert_eq!(m.ambient, Color::new(0.11, 0.11, 0.11));
            assert_eq!(m.diffuse, Color::new(0.22, 0.22, 0.22));
            assert_eq!(m.specular, Color::new(0.33, 0.33, 0.33));
            assert!((m.shininess - 123.0).abs() < 1e-12);
            assert!((m.reflective - 0.44).abs() < 1e-12);
            assert!((m.transparency - 0.55).abs() < 1e-12);
            assert!((m.refractive_index - 1.23).abs() < 1e-12);
            assert!((m.emission.red() - 0.01).abs() < 1e-12);
            assert!((m.emission.green() - 0.02).abs() < 1e-12);
            assert!((m.emission.blue() - 0.03).abs() < 1e-12);
        }
    }

    #[test]
    fn errors_when_camera_missing() {
        let input = r#"
            // no camera here
        "#;
        let err = MapParser::new().parse_content(input).unwrap_err();
        assert!(matches!(err, ParseError::MissingProperty(prop) if prop == "camera"));
    }

    #[test]
    fn parses_obj_primitive_and_collects_refs() {
        // Minimal OBJ content: square split into two triangles by fan
        let obj_content = "\n# test obj\n\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\n\nusemtl mat_a\nf 1 2 3 4\nmtllib test.mtl\n";

        // Write to a temp file
        let tmpdir = tempfile::tempdir().unwrap();
        let obj_path = tmpdir.path().join("test.obj");
        std::fs::write(&obj_path, obj_content).unwrap();

        let input = format!(
            r#"
            camera {{ width = 64; height = 32; fov = 1.0; from=(0,0,-5); to=(0,0,0); up=(0,1,0); max_reflections=1; }}
            objects {{
                obj {{ obj_file = "{}"; }}
            }}
            "#,
            obj_path.display()
        );

        let parsed = MapParser::new().parse_content(&input).unwrap();

        // World should have one object (the root group from OBJ)
        assert_eq!(parsed.world.objects.len(), 1);
        // The OBJ produced two triangles; they may be nested in subgroups, so count recursively
        let mut leaf_count = 0usize;
        fn count_leaves(o: &Box<dyn crate::objects::Object>, acc: &mut usize) {
            if o.is_group() {
                for ch in o.get_children() {
                    count_leaves(&ch, acc);
                }
            } else {
                *acc += 1;
            }
        }
        for o in &parsed.world.objects {
            count_leaves(o, &mut leaf_count);
        }
        assert_eq!(leaf_count, 2);

        // Collected references include mtllib and used material name
        assert_eq!(parsed.obj_references.len(), 1);
        let r = &parsed.obj_references[0];
        assert!(r.mtllibs.iter().any(|m| m == "test.mtl"));
        assert!(r.material_names.iter().any(|m| m == "mat_a"));
    }
}
