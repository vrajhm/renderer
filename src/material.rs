use glam::Vec3;

/// RGB reflectance in linear color space, plus the Blinn-Phong exponent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    pub diffuse: Vec3,
    pub specular: Vec3,
    pub shininess: f32,
}

impl Material {
    pub fn new(diffuse: Vec3, specular: Vec3, shininess: f32) -> Self {
        assert!(diffuse.is_finite() && diffuse.min_element() >= 0.0);
        assert!(specular.is_finite() && specular.min_element() >= 0.0);
        assert!(shininess.is_finite() && shininess > 0.0);
        Self {
            diffuse,
            specular,
            shininess,
        }
    }

    /// Zero specular reflectance reduces Blinn-Phong to Lambert diffuse shading.
    pub fn lambert(diffuse: Vec3) -> Self {
        Self::new(diffuse, Vec3::ZERO, 1.0)
    }
}
