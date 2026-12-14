//! Indexed triangle geometry. Position and normal indices are independent.
use crate::{Hit, Material, Ray, Shape, ShapeData};
use glam::{Mat4, Vec3};
use std::{
    io::{self, BufRead},
    path::Path,
};

#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    pub vertices: [usize; 3],
    pub normals: Option<[usize; 3]>,
}

#[derive(Debug, Clone, Copy)]
pub struct TriangleHit {
    pub t: f32,
    /// Weights for corners 0, 1, and 2, respectively.
    pub weights: Vec3,
}

impl Triangle {
    /// Two-sided Möller–Trumbore intersection, in mesh-local coordinates.
    pub fn hit(&self, vertices: &[Vec3], ray: &Ray, t_min: f32, t_max: f32) -> Option<TriangleHit> {
        let [a, b, c] = self.vertices.map(|i| vertices[i]);
        let e1 = b - a;
        let e2 = c - a;
        let p = ray.direction().cross(e2);
        let det = e1.dot(p);
        let scale = e1.length() * e2.length() * ray.direction().length();
        if !det.is_finite() || det.abs() <= 1e-7 * scale {
            return None;
        }
        let offset = ray.origin() - a;
        let u = offset.dot(p) / det;
        if !(0.0..=1.0).contains(&u) {
            return None;
        }
        let q = offset.cross(e1);
        let v = ray.direction().dot(q) / det;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }
        let t = e2.dot(q) / det;
        (t.is_finite() && t >= 0.0 && t >= t_min && t <= t_max).then_some(TriangleHit {
            t,
            weights: Vec3::new(1.0 - u - v, u, v),
        })
    }
}

#[derive(Debug, Clone)]
pub struct PolyMesh {
    data: ShapeData,
    bounds: [Vec3; 2],
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    triangles: Vec<Triangle>,
}

impl PolyMesh {
    pub fn new(
        vertices: Vec<Vec3>,
        normals: Vec<Vec3>,
        triangles: Vec<Triangle>,
        transform: Mat4,
        material: Material,
    ) -> io::Result<Self> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid mesh: nonfinite geometry, zero normal, invalid index, or degenerate triangle",
            )
        };
        if vertices.iter().any(|v| !v.is_finite())
            || normals
                .iter()
                .any(|n| !n.is_finite() || n.length_squared() <= 0.0)
        {
            return Err(invalid());
        }
        for triangle in &triangles {
            if triangle.vertices.iter().any(|&i| i >= vertices.len())
                || triangle
                    .normals
                    .is_some_and(|ns| ns.iter().any(|&i| i >= normals.len()))
            {
                return Err(invalid());
            }
            let [a, b, c] = triangle.vertices.map(|i| vertices[i]);
            let cross = (b - a).cross(c - a);
            if !cross.is_finite() || cross.length_squared() <= 0.0 {
                return Err(invalid());
            }
        }
        let min = vertices
            .iter()
            .copied()
            .fold(Vec3::splat(f32::INFINITY), Vec3::min);
        let max = vertices
            .iter()
            .copied()
            .fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
        Ok(Self {
            bounds: [min, max],
            data: ShapeData::new(transform, material),
            vertices,
            normals: normals.into_iter().map(Vec3::normalize).collect(),
            triangles,
        })
    }
    pub fn vertices(&self) -> &[Vec3] {
        &self.vertices
    }
    pub fn normals(&self) -> &[Vec3] {
        &self.normals
    }
    pub fn triangles(&self) -> &[Triangle] {
        &self.triangles
    }
    pub fn triangle_vertices(&self, triangle: &Triangle) -> [Vec3; 3] {
        triangle.vertices.map(|i| self.vertices[i])
    }
    pub fn triangle_normals(&self, triangle: &Triangle) -> Option<[Vec3; 3]> {
        triangle.normals.map(|ns| ns.map(|i| self.normals[i]))
    }

    pub fn load_obj(
        path: impl AsRef<Path>,
        transform: Mat4,
        material: Material,
    ) -> io::Result<Self> {
        Self::read_obj(
            io::BufReader::new(std::fs::File::open(path)?),
            transform,
            material,
        )
    }

    /// Triangles only. Ignores texture indices and scene/material metadata.
    /// Missing normals use the geometric face normal; quads must be triangulated.
    pub fn read_obj(reader: impl BufRead, transform: Mat4, material: Material) -> io::Result<Self> {
        let mut vertices = Vec::new();
        let mut normals = Vec::new();
        let mut triangles = Vec::new();
        for (line_no, line) in reader.lines().enumerate() {
            let line = line?;
            let words: Vec<_> = line
                .split('#')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .collect();
            let error = |message: &str| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("OBJ line {}: {message}", line_no + 1),
                )
            };
            let index = |s: &str, count: usize| -> io::Result<usize> {
                let n: i64 = s.parse().map_err(|_| error("invalid index"))?;
                let i = if n > 0 {
                    n - 1
                } else if n < 0 {
                    count as i64 + n
                } else {
                    -1
                };
                if i < 0 || i >= count as i64 {
                    return Err(error("index out of range"));
                }
                Ok(i as usize)
            };
            match words.first().copied() {
                Some("v" | "vn") => {
                    if words.len() != 4 {
                        return Err(error("expected three coordinates"));
                    }
                    let mut xyz = [0.0; 3];
                    for (out, word) in xyz.iter_mut().zip(&words[1..]) {
                        *out = word
                            .parse::<f32>()
                            .map_err(|_| error("invalid coordinate"))?;
                    }
                    let v = Vec3::from_array(xyz);
                    if !v.is_finite() {
                        return Err(error("nonfinite coordinate"));
                    }
                    if words[0] == "v" {
                        vertices.push(v);
                    } else {
                        if v.length_squared() <= 0.0 {
                            return Err(error("zero normal"));
                        }
                        normals.push(v);
                    }
                }
                Some("f") => {
                    if words.len() != 4 {
                        return Err(error(
                            "only triangular faces supported; triangulate before export",
                        ));
                    }
                    let mut vs = [0; 3];
                    let mut ns = [0; 3];
                    let mut normal_count = 0;
                    for (corner, word) in words[1..].iter().enumerate() {
                        let parts: Vec<_> = word.split('/').collect();
                        if parts.len() > 3 {
                            return Err(error("invalid face corner"));
                        }
                        vs[corner] = index(parts[0], vertices.len())?;
                        if parts.len() == 3 && !parts[2].is_empty() {
                            ns[corner] = index(parts[2], normals.len())?;
                            normal_count += 1;
                        }
                    }
                    if normal_count != 0 && normal_count != 3 {
                        return Err(error("all corners must supply normals or none"));
                    }
                    triangles.push(Triangle {
                        vertices: vs,
                        normals: (normal_count == 3).then_some(ns),
                    });
                }
                _ => {}
            }
        }
        if triangles.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "OBJ contains no triangles",
            ));
        }
        Self::new(vertices, normals, triangles, transform, material)
    }
}

impl Shape for PolyMesh {
    fn data(&self) -> &ShapeData {
        &self.data
    }
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let local = self.data.transform.local_ray(ray);
        // A single mesh-wide bounds rejection; triangle search remains linear.
        let mut near = t_min.max(0.0);
        let mut far = t_max;
        for axis in 0..3 {
            let origin = local.origin()[axis];
            let direction = local.direction()[axis];
            if direction == 0.0 {
                if origin < self.bounds[0][axis] || origin > self.bounds[1][axis] {
                    return None;
                }
            } else {
                let a = (self.bounds[0][axis] - origin) / direction;
                let b = (self.bounds[1][axis] - origin) / direction;
                near = near.max(a.min(b));
                far = far.min(a.max(b));
                if near > far {
                    return None;
                }
            }
        }
        let mut closest = t_max;
        let mut result = None;
        // Deliberately linear: no BVH or other triangle acceleration.
        for triangle in &self.triangles {
            if let Some(hit) = triangle.hit(&self.vertices, &local, t_min, closest) {
                let [a, b, c] = self.triangle_vertices(triangle);
                let face = (b - a).cross(c - a).normalize();
                let normal = self
                    .triangle_normals(triangle)
                    .map_or(face, |[n0, n1, n2]| {
                        (hit.weights.x * n0 + hit.weights.y * n1 + hit.weights.z * n2)
                            .try_normalize()
                            .unwrap_or(face)
                    });
                closest = hit.t;
                result = Some(self.data.hit_record(ray, hit.t, normal));
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mesh(s: &str) -> io::Result<PolyMesh> {
        PolyMesh::read_obj(s.as_bytes(), Mat4::IDENTITY, Material::lambert(Vec3::ONE))
    }
    const BASE: &str = "v 0 0 0\nv 1 0 0\nv 0 1 0\n";
    #[test]
    fn barycentric_normal_and_parameter() {
        let m = mesh(&format!(
            "{BASE}vn 0 0 1\nvn 1 0 1\nvn 0 1 1\nf 1//1 2//2 3//3"
        ))
        .unwrap();
        let ray = Ray::new(Vec3::new(0.25, 0.25, 2.0), -2.0 * Vec3::Z);
        let h = m.hit(&ray, 0.0, 10.0).unwrap();
        assert_eq!(h.t, 1.0);
        assert!(
            h.normal.abs_diff_eq(
                (0.5 * Vec3::Z
                    + 0.25 * Vec3::new(1.0, 0.0, 1.0).normalize()
                    + 0.25 * Vec3::new(0.0, 1.0, 1.0).normalize())
                .normalize(),
                1e-6
            )
        );
        assert!(m.hit(&ray, 1.1, 10.0).is_none());
        assert!(
            m.hit(&Ray::new(Vec3::new(0.8, 0.8, 1.0), -Vec3::Z), 0.0, 10.0)
                .is_none()
        );
        assert!(m.hit(&Ray::new(Vec3::Z, Vec3::X), 0.0, 10.0).is_none());
        assert!(m.hit(&Ray::new(Vec3::Z, Vec3::Z), 0.0, 10.0).is_none());
    }
    #[test]
    fn obj_indices_errors_and_hard_edges() {
        let m = mesh(&format!(
            "{BASE}vn 0 0 1\nvn 0 0 -1\nf -3//1 -2//1 -1//1\nf 1/8/2 3/9/2 2/7/2"
        ))
        .unwrap();
        assert_eq!(
            m.triangles[0].vertices,
            m.triangles[1].vertices.map(|i| if i == 1 {
                2
            } else if i == 2 {
                1
            } else {
                0
            })
        );
        assert_ne!(m.triangles[0].normals, m.triangles[1].normals);
        for face in ["f 0 2 3", "f 1 2 4", "f 1 2 3 1", "f 1//1 2 3", "f 1 1 2"] {
            assert!(mesh(&format!("{BASE}{face}")).is_err(), "{face}");
        }
        assert!(mesh("v NaN 0 0").is_err());
    }
    #[test]
    fn nearest_triangle_and_transform() {
        let mut m = mesh(&format!(
            "{BASE}v 0 0 -1\nv 1 0 -1\nv 0 1 -1\nf 4 5 6\nf 1 2 3"
        ))
        .unwrap();
        m.data = ShapeData::new(
            Mat4::from_scale(Vec3::new(2.0, 3.0, 4.0)),
            Material::lambert(Vec3::ONE),
        );
        let h = m
            .hit(
                &Ray::new(Vec3::new(0.5, 0.75, 2.0), -2.0 * Vec3::Z),
                0.0,
                10.0,
            )
            .unwrap();
        assert_eq!(h.t, 1.0);
        assert_eq!(h.normal, Vec3::Z);
        let back = m
            .hit(&Ray::new(Vec3::new(0.5, 0.75, -2.0), Vec3::Z), 0.0, 10.0)
            .unwrap();
        assert!(!back.front_face);
        assert_eq!(back.normal, -Vec3::Z);
    }
}
