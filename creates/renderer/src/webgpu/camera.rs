use glam::{Mat4 , Vec3};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Copy , Clone, Pod , Zeroable)]
pub struct CameraUniform{
    pub view_proj: [[]]
}