use glam::Vec3;

/// Point source with linear RGB intensity. Irradiance falls off as 1 / distance².
#[derive(Debug, Clone, Copy)]
pub struct PointLight {
    pub position: Vec3,
    pub intensity: Vec3,
}

impl PointLight {
    pub fn new(position: Vec3, intensity: Vec3) -> Self {
        assert!(position.is_finite());
        assert!(intensity.is_finite() && intensity.min_element() >= 0.0);
        Self {
            position,
            intensity,
        }
    }
}
