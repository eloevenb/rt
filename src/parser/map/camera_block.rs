use crate::camera::Camera;
use crate::matrix::Matrix;
use crate::parser::map::BlockKind;
use crate::parser::map::{AttrItem, AttrValue, BlockReader, MapBlock};
use crate::parser::{ParseError, ParseResult, Position};
use crate::tuple::Tuple;

#[derive(Debug, Default)]
pub struct CameraBlock {
    width: Option<usize>,
    height: Option<usize>,
    fov: Option<f64>,
    from: Option<Tuple>,
    to: Option<Tuple>,
    up: Option<Tuple>,
    max_reflections: Option<usize>,
}

impl CameraBlock {
    pub fn new() -> Self {
        Self::default()
    }

    // Helpers to convert attribute values
    fn as_usize(key: &str, v: AttrValue, pos: Position) -> ParseResult<usize> {
        match v {
            AttrValue::Int(i) if i >= 0 => Ok(i as usize),
            AttrValue::Float(f) if f >= 0.0 && f.fract() == 0.0 => Ok(f as usize),
            _ => Err(ParseError::InvalidValue {
                property: key.into(),
                value: format!("{:?}", v),
                reason: format!("expected non-negative integer at offset {}", pos.offset),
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

    fn as_tuple3(key: &str, v: AttrValue, pos: Position) -> ParseResult<(f64, f64, f64)> {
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

    pub fn parse_block(
        tokens: &[(crate::parser::CommonToken, Position)],
        start_index: usize,
    ) -> ParseResult<(Camera, usize)> {
        let mut rdr = BlockReader::new(tokens, start_index);
        let mut blk = CameraBlock::new();

        loop {
            match rdr.next_item()? {
                AttrItem::Attribute {
                    key,
                    value,
                    key_pos,
                } => {
                    blk.on_attribute(&key, value, key_pos)?;
                }
                AttrItem::SubBlockStart { kind, pos } => {
                    // Camera has no child blocks
                    return Err(ParseError::UnexpectedToken {
                        expected: "no nested block inside camera".into(),
                        found: format!("{:?}", kind),
                        position: pos.offset,
                    });
                }
                AttrItem::End => break,
            }
        }

        let cam = blk.finish()?;
        Ok((cam, rdr.index()))
    }
}

impl MapBlock for CameraBlock {
    const KIND: BlockKind = BlockKind::Camera;
    type Output = Camera;

    fn on_attribute(&mut self, key: &str, value: AttrValue, key_pos: Position) -> ParseResult<()> {
        match key {
            "width" => {
                self.width = Some(Self::as_usize(key, value, key_pos)?);
            }
            "height" => {
                self.height = Some(Self::as_usize(key, value, key_pos)?);
            }
            "fov" => {
                self.fov = Some(Self::as_f64(key, value, key_pos)?);
            }
            "from" => {
                let (x, y, z) = Self::as_tuple3(key, value, key_pos)?;
                self.from = Some(Tuple::new_point(x, y, z));
            }
            "to" => {
                let (x, y, z) = Self::as_tuple3(key, value, key_pos)?;
                self.to = Some(Tuple::new_point(x, y, z));
            }
            "up" => {
                let (x, y, z) = Self::as_tuple3(key, value, key_pos)?;
                self.up = Some(Tuple::new_vector(x, y, z));
            }
            "max_reflections" => {
                self.max_reflections = Some(Self::as_usize(key, value, key_pos)?);
            }
            other => {
                return Err(ParseError::UnexpectedToken {
                    expected: "known camera attribute".into(),
                    found: other.into(),
                    position: key_pos.offset,
                });
            }
        }
        Ok(())
    }

    fn finish(self) -> ParseResult<Self::Output> {
        let width = self
            .width
            .ok_or_else(|| ParseError::MissingProperty("width".into()))?;
        let height = self
            .height
            .ok_or_else(|| ParseError::MissingProperty("height".into()))?;
        let fov = self
            .fov
            .ok_or_else(|| ParseError::MissingProperty("fov".into()))?;
        let from = self
            .from
            .ok_or_else(|| ParseError::MissingProperty("from".into()))?;
        let to = self
            .to
            .ok_or_else(|| ParseError::MissingProperty("to".into()))?;
        let up = self
            .up
            .ok_or_else(|| ParseError::MissingProperty("up".into()))?;
        let max_reflections = self
            .max_reflections
            .ok_or_else(|| ParseError::MissingProperty("max_reflections".into()))?;

        let transform = Matrix::view_transform(&from, &to, &up);
        Ok(Camera::with_transform(
            width,
            height,
            fov,
            transform,
            max_reflections,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{CommonToken, CommonTokenizer, TokenizeOptions};

    fn tokenize(input: &str) -> Vec<(CommonToken, Position)> {
        let mut opts = TokenizeOptions::default();
        opts.keep_comments = false;
        opts.keep_whitespace = false;
        // Ensure "camera" is recognized as a keyword in tests
        opts.keywords.insert("camera".to_string());
        let t = CommonTokenizer::with_options(opts);
        t.tokenize_with_positions(input).unwrap()
    }

    #[test]
    fn builds_camera_from_block() {
        let input = r#"
            camera {
                width = 160;
                height = 120;
                fov = 1.5707963267948966; // PI/2
                from = (0, 0, -5);
                to = (0, 0, 0);
                up = (0, 1, 0);
                max_reflections = 5;
            }
        "#;

        let tokens = tokenize(input);

        // Find "camera" keyword (or identifier, for robustness)
        let mut i = 0usize;
        while i < tokens.len() {
            match &tokens[i].0 {
                CommonToken::Keyword(k) | CommonToken::Identifier(k) if k == "camera" => break,
                _ => i += 1,
            }
        }
        assert!(i < tokens.len(), "did not find 'camera' token");

        // Find the opening '{' after camera
        let mut j = i + 1;
        while j < tokens.len() && !matches!(tokens[j].0, CommonToken::LeftBrace) {
            j += 1;
        }
        assert!(j < tokens.len(), "did not find '{{' after camera");

        let (camera, end_i) = CameraBlock::parse_block(&tokens, j + 1).unwrap();
        assert!(end_i > j);

        assert_eq!(camera.hsize, 160);
        assert_eq!(camera.vsize, 120);
        assert!((camera.fov - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        assert_eq!(camera.max_reflections, 5);

        let expected = Matrix::view_transform(
            &Tuple::new_point(0.0, 0.0, -5.0),
            &Tuple::new_point(0.0, 0.0, 0.0),
            &Tuple::new_vector(0.0, 1.0, 0.0),
        );
        assert_eq!(camera.transform, expected);
    }

    #[test]
    fn errors_on_missing_required_fields() {
        let input = r#"
            camera { width = 100; height = 50; }
        "#;
        let tokens = tokenize(input);

        // Find "camera"
        let mut i = 0usize;
        while i < tokens.len() {
            match &tokens[i].0 {
                CommonToken::Keyword(k) | CommonToken::Identifier(k) if k == "camera" => break,
                _ => i += 1,
            }
        }
        assert!(i < tokens.len(), "did not find 'camera' token");

        // Find the opening '{' after camera
        let mut j = i + 1;
        while j < tokens.len() && !matches!(tokens[j].0, CommonToken::LeftBrace) {
            j += 1;
        }
        assert!(j < tokens.len(), "did not find '{{' after camera");

        assert!(matches!(
            CameraBlock::parse_block(&tokens, j + 1),
            Err(ParseError::MissingProperty(_))
        ));
    }
}
