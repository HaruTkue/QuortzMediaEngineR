use crate::webgpu::light::LightUniform;

use super::pipeline::Vertex;
use super::texture::Texture;
use std::ops::Range;
use wgpu::naga::BuiltIn::Vertices;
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
        let obj_bytes = std::fs::read(file_name)?;
        let mut reader = std::io::BufReader::new(std::io::Cursor::new(obj_bytes));
        let (models, _materials) =
            tobj::tokio::load_obj_buf(&mut reader, &tobj::GPU_LOAD_OPTIONS, |_p| async move {
                Err(tobj::LoadError::OpenFileFailed)
            })
            .await?;

        let mut meshes = Vec::new();
        for m in models {
            let mut vertices = Vec::new();
            for i in 0..m.mesh.positions.len() / 3 {
                vertices.push(Vertex {
                    position: [
                        m.mesh.positions[i * 3],
                        m.mesh.positions[i * 3 + 1],
                        m.mesh.positions[i * 3 + 2],
                    ],
                    tex_coords: if !m.mesh.texcoords.is_empty() {
                        [
                            m.mesh.texcoords[i * 2],
                            1.0 - m.mesh.texcoord_indices[i * 2 + 1],
                        ]
                    } else {
                        [0.0, 0.0]
                    },
                    normal: if !m.mesh.normals.is_empty() {
                        [
                            m.mesh.normals[i * 3],
                            m.mesh.normals[i * 3 + 1],
                            m.mesh.normals[i * 3 + 2],
                        ]
                    } else {
                        [0.0, 1.0, 0.0]
                    },
                    color: [1.0, 1.0, 1.0],
                });
            }
            let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Vertex Buffer", file_name)),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{:?} Index Buffer", file_name)),
                contents: bytemuck::cast_slice(&m.mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
            meshes.push(Mesh {
                name: m.name,
                vertex_buffer,
                index_buffer,
                num_elements: m.mesh.indices.len() as u32,
                material_index: m.mesh.material_id.unwrap_or(0),
            });
        }
        let dummy_img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            1,
            1,
            image::Rgba([255, 255, 255, 255]),
        ));
        let default_texture = Texture::from_image(device, queue, &dummy_img, Some("Default T"));
        let default_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView((&default_texture.view)),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&default_texture.sampler),
                },
            ],
            label: Some("Default Material Bind Group"),
        });
        let materials = vec![Material {
            name: "default".to_string(),
            bind_group: default_bind_group,
        }];
        Ok(Self {
            name: file_name.to_string(),
            meshes,
            materials,
        })
    }
}

pub trait DrawModel<'a> {
    fn draw_mesh_instanced(
        &mut self,
        mesh: &'a Mesh,
        material: &'a Material,
        instances: Range<u32>,
        camera_bind_group: &'a wgpu::BindGroup,
        light_bind_group: &'a wgpu::BindGroup,
    );
    fn draw_model_instanced(
        
    )
}
