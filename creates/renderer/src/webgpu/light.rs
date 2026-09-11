use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

pub struct LightUniform{
    pub position: [f32; 3],
    pub _padding: u32,
    pub color: [f32;3],
    pub _padding2: u32,
}