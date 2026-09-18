use super::pipeline::Vertex;
use super::texture::Texture;
use std::ops::Range;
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
    //obj load
    pub async fn load_obj(
        file_name: &str,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
    ) -> Result<Self, Box<dyn std::error::Error>> {
    }
}
