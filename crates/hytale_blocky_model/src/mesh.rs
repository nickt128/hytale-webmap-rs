use glam::{Vec2, Vec3};

pub struct Mesh {
    pub indices: Vec<u32>,
    pub vertices: Vec<Vec3>,
    pub uv: Vec<Vec2>,
}
