use super::pipeline::Vertex;
use super::texture::Texture;
use std::ops::Range;
use std::path::Path;
use std::ptr::null;
use wgpu::util::DeviceExt;
use wgpu;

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
    pub async fn load_obj_from_bytes(
        obj_bytes: &[u8],
        device:  &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        model_name: &str,  
    ) -> Result<Self , Box<dyn std::error::Error>> {
        let mut reader = std::io::Cursor::new(obj_bytes);
        let (models , _materials) = tobj::load_obj_buf(
            &mut reader,
            &tobj::GPU_LOAD_OPTIONS,
            |_p| Err(tobj::LoadError::OpenFileFailed),
        )?;
        let dummy_img = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb([255,255,255]),
        ));
        let default_texture = Texture::from_image(device, queue, &dummy_img, Some("Default Texture"));
        let default_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor{
            layout,
            entries: &[
                wgpu::BindGroupEntry{
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&default_texture.view),
                },
                wgpu::BindGroupEntry{
                    binding: 1 ,
                    resource: wgpu::BindingResource::Sampler(&default_texture.sampler),
                },
            ],
            label: Some("Default Material Bind Group"),
        });
        let materials = vec![Material {
            name: "default".to_string(),
            bind_group: default_bind_group,
        }];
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
                        [m.mesh.texcoords[i*2] , 1.0 - m.mesh.texcoords[i* 2 + 1]]
                    }else{
                        [0.0,0.0]
                    },
                    normal: if !m.mesh.normals.is_empty(){
                        [
                            m.mesh.normals[i * 3],
                            m.mesh.normals[i * 3 +1 ],
                            m.mesh.normals[i * 3 + 2]
                        ]
                        
                    }else{
                        [0.0 , 0.0, 0.0]
                    },
                    
                    color: [1.0 , 1.0 , 1.0],
                });
            }
            let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
                label: Some(&format!("{} Vertex Buffer" , model_name)),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor{
                label: Some(&format!("{} Index Buffer" , model_name)),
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

        Ok(Self {
            name: model_name.to_string(),
            meshes,
            materials
        })

    }


    //パスからのオブジェクト読み込み
/// ファイルパスから OBJ / MTL / テクスチャを非同期読み込み（非WASM用）
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn load_obj(
        file_name: &str,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        use std::path::Path;

        let obj_path = Path::new(file_name);
        let containing_folder = obj_path.parent().unwrap_or_else(|| Path::new(""));

        let obj_bytes = tokio::fs::read(file_name).await?;
        let mut reader = std::io::Cursor::new(obj_bytes);

        let (models, obj_materials) =
            tobj::load_obj_buf_async(&mut reader, &tobj::GPU_LOAD_OPTIONS, |p| async move {
                let mtl_path = containing_folder.join(p);
                let mat_bytes = tokio::fs::read(&mtl_path)
                    .await
                    .map_err(|_| tobj::LoadError::OpenFileFailed)?;
                tobj::load_mtl_buf(&mut std::io::Cursor::new(mat_bytes))
            })
            .await?;

        let dummy_img = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
            1,
            1,
            image::Rgba([255, 255, 255, 255]),
        ));

        let mut materials = Vec::new();
        if let Ok(obj_mats) = obj_materials {
            for m in obj_mats {
                let texture = if let Some(ref diffuse_texture_path) = m.diffuse_texture {
                    if !diffuse_texture_path.is_empty() {
                        let texture_path = containing_folder.join(diffuse_texture_path);
                        match tokio::fs::read(&texture_path).await {
                            Ok(bytes) => Texture::from_bytes(device, queue, &bytes, &m.name)
                                .unwrap_or_else(|_| {
                                    Texture::from_image(device, queue, &dummy_img, Some(&m.name))
                                }),
                            Err(_) => Texture::from_image(device, queue, &dummy_img, Some(&m.name)),
                        }
                    } else {
                        Texture::from_image(device, queue, &dummy_img, Some(&m.name))
                    }
                } else {
                    Texture::from_image(device, queue, &dummy_img, Some(&m.name))
                };

                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&texture.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&texture.sampler),
                        },
                    ],
                    label: Some(&format!("material bind group:{}", m.name)),
                });

                materials.push(Material {
                    name: m.name,
                    bind_group,
                });
            }
        }

        // マテリアルが取得できなかった場合のみデフォルトを構築
        if materials.is_empty() {
            let default_texture =
                Texture::from_image(device, queue, &dummy_img, Some("Default texture"));
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&default_texture.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&default_texture.sampler),
                    },
                ],
                label: Some("Default Material Bind Group"),
            });
            materials.push(Material {
                name: "default".to_string(),
                bind_group,
            });
        }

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
                        [m.mesh.texcoords[i * 2], 1.0 - m.mesh.texcoords[i * 2 + 1]]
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
                label: Some(&format!("{} Vertex Buffer", file_name)),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });

            let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&format!("{} Index Buffer", file_name)),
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
        &mut self,
        model: &'a Model,
        instances: Range<u32>,
        camera_bind_group: &'a wgpu::BindGroup,
        light_bind_group: &'a wgpu::BindGroup,
    );
}

impl<'a, 'b> DrawModel<'b> for wgpu::RenderPass<'a>
where
    'b: 'a,
{
    fn draw_mesh_instanced(
        &mut self,
        mesh: &'b Mesh,
        material: &'b Material,
        instances: Range<u32>,
        camera_bind_group: &'b wgpu::BindGroup,
        light_bind_group: &'b wgpu::BindGroup,
    ) {
        self.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        self.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        self.set_bind_group(0, camera_bind_group, &[]);
        self.set_bind_group(1, light_bind_group, &[]);
        self.set_bind_group(2, &material.bind_group, &[]);
        self.draw_indexed(0..mesh.num_elements, 0, instances);
    }

    fn draw_model_instanced(
        &mut self,
        model: &'b Model,
        instances: Range<u32>,
        camera_bind_group: &'b wgpu::BindGroup,
        light_bind_group: &'b wgpu::BindGroup,
    ) {
        for mesh in &model.meshes {
            let material = &model.materials[mesh.material_index.min(model.materials.len() - 1)];
            self.draw_mesh_instanced(
                mesh,
                material,
                instances.clone(),
                camera_bind_group,
                light_bind_group,
            );
        }
    }
}