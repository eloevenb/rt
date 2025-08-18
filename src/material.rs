use crate::color::Color;
use crate::light::PointLight;
use crate::matrix::Matrix;
use crate::objects::Object;
use crate::patterns::outline::OutlinePattern;
use crate::patterns::perlin_noise::PerlinNoisePattern;
use crate::patterns::ring::RingPattern;
use crate::patterns::solid::SolidPattern;
use crate::patterns::Pattern;
use crate::tuple::Tuple;

#[derive(Debug, Clone, Default)]
pub struct MaterialTextures {
    pub ambient: Option<String>,   // map_Ka
    pub diffuse: Option<String>,   // map_Kd
    pub specular: Option<String>,  // map_Ks
    pub emissive: Option<String>,  // map_Ke
    pub shininess: Option<String>, // map_Ns
    pub alpha: Option<String>,     // map_d or map_Tr
    pub bump: Option<String>,      // map_Bump / bump (normal map)
}

#[derive(Debug)]
pub struct Material {
    pub ambient: Color,
    pub diffuse: Color,
    pub specular: Color,
    pub shininess: f64,
    pub pattern: Option<Box<dyn Pattern>>,
    pub reflective: f64,
    pub transparency: f64,
    pub refractive_index: f64,
    pub emission: Color,
    pub textures: Option<MaterialTextures>,
}

impl Clone for Material {
    fn clone(&self) -> Self {
        Material {
            ambient: self.ambient,
            diffuse: self.diffuse,
            specular: self.specular,
            shininess: self.shininess,
            pattern: self.pattern.as_ref().map(|p| p.clone_box()),
            reflective: self.reflective,
            transparency: self.transparency,
            refractive_index: self.refractive_index,
            emission: self.emission,
            textures: self.textures.clone(),
        }
    }
}

impl Material {
    pub fn new() -> Material {
        Material {
            ambient: Color::new(0.1, 0.1, 0.1),
            diffuse: Color::new(0.9, 0.9, 0.9),
            specular: Color::new(0.9, 0.9, 0.9),
            shininess: 200.0,
            reflective: 0.0,
            transparency: 0.0,
            refractive_index: 1.0,
            emission: Color::new(0.0, 0.0, 0.0),
            pattern: None,
            textures: None,
        }
    }

    pub fn lighting(
        &self,
        light: &PointLight,
        object: &dyn Object,
        position: &Tuple,
        eye_vector: &Tuple,
        normal_vector: &Tuple,
        in_shadow: bool,
    ) -> Color {
        // Base color comes from pattern if present, otherwise neutral (1,1,1).
        // Material components (ambient/diffuse/specular) carry the color/intensity.
        let base_color: Color = if let Some(pattern) = &self.pattern {
            pattern.pattern_at_object(&*object, position)
        } else {
            Color::WHITE
        };
        let light_color = light.intensity;
        let light_vector = (light.position.clone() - position.clone()).normalize();
        // Ambient: base modulated by ambient color and light intensity
        let ambient = (base_color * self.ambient) * light_color;
        let light_dot_normal = light_vector.dot(&normal_vector);
        let diffuse;
        let specular;
        if light_dot_normal < 0.0 || in_shadow {
            diffuse = Color::new(0.0, 0.0, 0.0);
            specular = Color::new(0.0, 0.0, 0.0);
        } else {
            // Diffuse: base modulated by diffuse color, light intensity and angle
            diffuse = ((base_color * self.diffuse) * light_color) * light_dot_normal;
            let reflect_vector = (-light_vector).reflect(&normal_vector);
            let reflect_dot_eye = reflect_vector.dot(&eye_vector);
            if reflect_dot_eye <= 0.0 {
                specular = Color::new(0.0, 0.0, 0.0);
            } else {
                let factor = reflect_dot_eye.powf(self.shininess);
                // Specular: colored highlight modulated by light intensity
                specular = (self.specular * light_color) * factor;
            }
        }
        ambient + diffuse + specular + self.emission
    }

    pub fn plank(
        width: f64,
        grain_frequency: f64,
        wood_color: Color,
        grain_color: Color,
        outline_color: Color,
        outline_width: f64,
        seed: u32,
    ) -> Material {
        let mut plank_material = Material::new();
        plank_material.pattern = Some(Box::new(OutlinePattern::new(
            Box::new(PerlinNoisePattern::new_with_transform(
                Box::new(RingPattern::new_with_transform(
                    Box::new(SolidPattern::new(wood_color)),
                    Box::new(SolidPattern::new(grain_color)),
                    Matrix::scaling(width, 1.0, 1.0),
                )),
                grain_frequency,
                seed,
                Matrix::scaling(width, 1.0, 1.0),
            )),
            outline_color,
            outline_width * width,
        )));
        plank_material.ambient = Color::new(0.3, 0.3, 0.3);
        plank_material.diffuse = Color::new(0.5, 0.5, 0.5);
        plank_material.specular = Color::new(0.1, 0.1, 0.1);
        plank_material.reflective = 0.02;
        plank_material.shininess = 200.0;
        plank_material
    }

    pub fn metal(
        roughness: f64,
        reflectivity: f64,
        base_color: Color,
        grain_color: Color,
        grain_frequency: f64,
        seed: u32,
    ) -> Material {
        let mut metal_material = Material::new();
        metal_material.pattern = Some(Box::new(PerlinNoisePattern::new_with_transform(
            Box::new(RingPattern::new_with_transform(
                Box::new(SolidPattern::new(base_color)),
                Box::new(SolidPattern::new(grain_color)),
                Matrix::scaling(roughness, 1.0, 1.0),
            )),
            grain_frequency,
            seed,
            Matrix::scaling(roughness, 1.0, 1.0),
        )));
        metal_material.ambient = Color::new(0.1, 0.1, 0.1);
        metal_material.diffuse = Color::new(0.9, 0.9, 0.9);
        metal_material.specular = Color::new(0.9, 0.9, 0.9);
        metal_material.reflective = reflectivity;
        metal_material
    }

    pub fn glass() -> Material {
        let mut glass_material = Material::new();
        glass_material.ambient = Color::new(0.0, 0.0, 0.0);
        glass_material.diffuse = Color::new(0.0, 0.0, 0.0);
        glass_material.specular = Color::new(0.9, 0.9, 0.9);
        glass_material.shininess = 300.0;
        glass_material.reflective = 0.9;
        glass_material.transparency = 0.9;
        glass_material.refractive_index = 1.5;
        glass_material
    }
}

impl PartialEq for Material {
    fn eq(&self, other: &Self) -> bool {
        self.ambient == other.ambient
            && self.diffuse == other.diffuse
            && self.specular == other.specular
            && self.shininess == other.shininess
            && self.reflective == other.reflective
    }
}
