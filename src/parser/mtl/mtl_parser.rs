use std::collections::HashMap;

use crate::color::Color;
use crate::material::Material;
use crate::parser::{ParseError, ParseResult};

pub struct MtlParser;

impl MtlParser {
    pub fn parse_file(path: &str) -> ParseResult<HashMap<String, Material>> {
        let content =
            std::fs::read_to_string(path).map_err(|e| ParseError::IoError(e.to_string()))?;
        Self::parse_content(&content)
    }

    pub fn parse_content(content: &str) -> ParseResult<HashMap<String, Material>> {
        let mut map: HashMap<String, Material> = HashMap::new();
        let mut current_name: Option<String> = None;
        let mut current_mat: Option<Material> = None;

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(cmd) = parts.next() else { continue };
            match cmd {
                "newmtl" => {
                    // commit previous
                    if let (Some(name), Some(mat)) = (current_name.take(), current_mat.take()) {
                        map.insert(name, mat);
                    }
                    if let Some(name) = parts.next() {
                        current_name = Some(name.to_string());
                        current_mat = Some(Material::new());
                    }
                }
                // Ambient color (now stored as Color)
                "Ka" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some((r, g, b)) = parse_rgb(parts) {
                            mat.ambient = Color::new(r, g, b);
                        }
                    }
                }
                // Diffuse color
                "Kd" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some((r, g, b)) = parse_rgb(parts) {
                            mat.diffuse = Color::new(r, g, b);
                            mat.diffuse = Color::new(r, g, b);
                        }
                    }
                }
                // Specular color (store average as scalar specular)
                "Ks" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some((r, g, b)) = parse_rgb(parts) {
                            mat.specular = Color::new(r, g, b);
                        }
                    }
                }
                // Emissive color
                "Ke" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some((r, g, b)) = parse_rgb(parts) {
                            mat.emission = Color::new(r, g, b);
                        }
                    }
                }
                // Shininess (0..1000 typically)
                "Ns" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some(ns) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            mat.shininess = ns;
                        }
                    }
                }
                // Dissolve (alpha). d=1 fully opaque; d<1 => transparent
                "d" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some(d) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            mat.transparency = (1.0 - d).clamp(0.0, 1.0);
                        }
                    }
                }
                // Alternative transparency (often Tr = 1 - d)
                "Tr" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some(tr) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            mat.transparency = tr.clamp(0.0, 1.0);
                        }
                    }
                }
                // Index of refraction
                "Ni" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some(ni) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
                            mat.refractive_index = ni.max(0.0001);
                        }
                    }
                }
                // Illumination model (optional heuristic)
                "illum" => {
                    if let Some(mat) = current_mat.as_mut() {
                        if let Some(model) = parts.next().and_then(|s| s.parse::<i32>().ok()) {
                            if model >= 5 {
                                mat.reflective = mat.reflective.max(0.2);
                            }
                        }
                    }
                }
                // Texture maps (store file paths; ignore options like -o, -s for now)
                "map_Ka" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.ambient = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                "map_Kd" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.diffuse = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                "map_Ks" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.specular = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                "map_Ke" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.emissive = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                "map_Ns" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.shininess = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                "map_d" | "map_Tr" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.alpha = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                "bump" | "map_Bump" | "map_bump" => {
                    if let Some(mat) = current_mat.as_mut() {
                        let path = parts.collect::<Vec<_>>().join(" ");
                        let mut tex = mat.textures.clone().unwrap_or_default();
                        tex.bump = Some(path);
                        mat.textures = Some(tex);
                    }
                }
                _ => {}
            }
        }

        // commit last
        if let (Some(name), Some(mat)) = (current_name.take(), current_mat.take()) {
            map.insert(name, mat);
        }

        Ok(map)
    }
}

fn parse_rgb<'a>(mut parts: impl Iterator<Item = &'a str>) -> Option<(f64, f64, f64)> {
    let r = parts.next()?.parse::<f64>().ok()?;
    let g = parts.next()?.parse::<f64>().ok()?;
    let b = parts.next()?.parse::<f64>().ok()?;
    Some((r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic_mtl() {
        let mtl = "\n# test\nnewmtl red\nKd 1 0 0\nKa 0.1 0.1 0.1\nKs 0.5 0.5 0.5\nNs 100\nd 0.8\nNi 1.3\n";
        let map = MtlParser::parse_content(mtl).unwrap();
        let m = map.get("red").unwrap();
        assert_eq!(m.diffuse, Color::new(1.0, 0.0, 0.0));
        assert_eq!(m.ambient, Color::new(0.1, 0.1, 0.1));
        assert_eq!(m.specular, Color::new(0.5, 0.5, 0.5));
        assert!((m.shininess - 100.0).abs() < 1e-9);
        assert!((m.transparency - 0.2).abs() < 1e-9);
        assert!((m.refractive_index - 1.3).abs() < 1e-9);
    }
}
