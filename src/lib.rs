#![forbid(unsafe_code)]
//! Craft 3D mesh, transform, and OBJ exporter engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MeshError {
    #[error("vertex index {0} out of bounds")]
    VertexOutOfBounds(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mesh {
    pub name: String,
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[usize; 3]>,
}

impl Mesh {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            vertices: Vec::new(),
            faces: Vec::new(),
        }
    }

    pub fn add_vertex(&mut self, v: Vec3) -> usize {
        self.vertices.push(v);
        self.vertices.len() - 1
    }

    pub fn add_triangle(&mut self, a: usize, b: usize, c: usize) -> Result<(), MeshError> {
        for idx in [a, b, c] {
            if idx >= self.vertices.len() {
                return Err(MeshError::VertexOutOfBounds(idx));
            }
        }
        self.faces.push([a, b, c]);
        Ok(())
    }

    pub fn to_obj(&self) -> String {
        let mut out = format!("o {}\n", self.name);
        for v in &self.vertices {
            out.push_str(&format!("v {} {} {}\n", v.x, v.y, v.z));
        }
        for f in &self.faces {
            out.push_str(&format!("f {} {} {}\n", f[0] + 1, f[1] + 1, f[2] + 1));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mesh_triangle_and_obj_export_aaa() {
        // Arrange
        let mut m = Mesh::new("Tri");
        let a = m.add_vertex(Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        let b = m.add_vertex(Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        });
        let c = m.add_vertex(Vec3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        });

        // Act
        m.add_triangle(a, b, c).unwrap();
        let obj = m.to_obj();

        // Assert
        assert!(obj.contains("o Tri"));
        assert!(obj.contains("f 1 2 3"));
    }

    #[test]
    fn test_out_of_bounds_vertex_fails_fast_aaa() {
        // Arrange
        let mut m = Mesh::new("Bad");

        // Act
        let res = m.add_triangle(0, 1, 2);

        // Assert
        assert_eq!(res, Err(MeshError::VertexOutOfBounds(0)));
    }
}
