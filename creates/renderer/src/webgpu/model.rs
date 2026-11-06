use super::pipeline::Vertex;
use super::texture::Texture;
use std::ops::Range;
use std::path::Path;
use wgpu::util::DeviceExt;

pub struct Material {
    pub name: String,
    pub bind_group: wgpu::BindGroup,
}
pub struct Mesh {
    pub name: String,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub num_elements: u32,
    pub material_index: usize,
}
pub struct Model {
    pub name: String,
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
}

impl Model {
    //byte上からのmodel生成
    pub async fn load_obj_from_bytes(
        obj_bytes: &[u8],
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        model_name: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut reader = std::io::Cursor
    }
}
