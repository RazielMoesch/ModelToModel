


use wgpu::util::DeviceExt;

use crate::{
    engine::Engine, 
    pipeline::{compute::Compute, render::Render},
    resources::resources::{self, ComputeUniforms}
};



pub struct Transitioner {
    
    pub vertex_count: u32,

    // Buffers

    pub mesh1: wgpu::Buffer,
    pub mesh2: wgpu::Buffer,
    pub out_mesh: wgpu::Buffer,

    pub compute_ub_data: ComputeUniforms,
    pub compute_ub: wgpu::Buffer,
    pub render_ub: wgpu::Buffer,

    // Bind Groups

    pub compute_bg0: wgpu::BindGroup,
    pub compute_bg1: wgpu::BingGroup,
    pub compute_bg2: wgpu::BindGroup,

    pub render_bg0: wgpu::BindGroup,
    pub render_bg1: wgpu::BindGroup,
    pub render_bg2: wgpu::BindGroup,

}



impl Transitioner {


    pub fn new(
        device: &wgpu::Device,
        compute: &Compute,
        render: &Render,
        mesh1: &[u8],
        mesh2: &[u8],
        uv1: &[u8],
        uv2: &[u8],
        tex1_view: &wgpu::TextureView,
        tex2_view: &wgpu::TextureView,
        sampler: &wgpu::Sampler
    ) -> Self { 

        

        let mut vertex_count;

        if mesh1.len() > mesh2.len() {
            vertex_count = mesh1.len() / 32 as u32;
        } 
        else {
            vertex_count = mesh2.len() / 32 as u32;
        }

        let mesh1_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Mesh 1 Buffer"),
                contents: mesh1,
                usage: wgpu::BufferUsages::STORAGE
            }
        );

        let mesh2_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("Mesh 2 Buffer"),
                contents: mesh2,
                usage: wgpu::BufferUsages::STORAGE,
            }
        );

        let uv1_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("UV 1 Buffer")
            }
        )

        let out_mesh_buffer = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("Output Mesh Buffer"),
                size: (vertex_count * 32) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false
            }
        );

        let compute_ub = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("Compute Uniforms Buffer"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false
            }
        );

        let compute_bg0 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Compute Bind Group 0"),
                layout: &compute.layout0,
                entries: &[

                wgpu::BindGroupEntry { binding: 0, resource: mesh1_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: mesh2_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: mesh2_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: mesh2_buffer.as_entire_binding() },

                ]
            }
        );

        let compute_bg1 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Compute Bind Group 1"),
                layout: &compute.layout1,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0,  }
                ]
            }
        )


        Self {

        }

    }

}