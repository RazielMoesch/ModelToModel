


use wgpu::util::DeviceExt;

use crate::{
    engine::engine::Engine, 
    pipeline::{compute::Compute, render::Render},
    resources::resources::{self, ComputeUniforms, RenderUniforms}
};



pub struct Transitioner {
    
    pub vertex_count: u32,

    // Buffers

    pub mesh1: wgpu::Buffer,
    pub mesh2: wgpu::Buffer,
    pub out_mesh: wgpu::Buffer,
    pub out_uvb: wgpu::Buffer,
    pub compute_ub: wgpu::Buffer,
    pub render_ub: wgpu::Buffer,

    // Bind Groups

    pub compute_bg0: wgpu::BindGroup,
    pub compute_bg1: wgpu::BindGroup,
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
        sampler: &wgpu::Sampler,

    ) -> Self { 

        

        let mut vertex_count: u32;

        if mesh1.len() > mesh2.len() {
            vertex_count = (mesh1.len() / 32) as u32;
        } 
        else {
            vertex_count = (mesh2.len() / 32) as u32;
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
                label: Some("UV 1 Buffer"),
                contents: uv1,
                usage: wgpu::BufferUsages::STORAGE 
            }
        );

        let uv2_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("UV 2 Buffer"),
                contents: uv2,
                usage: wgpu::BufferUsages::STORAGE
            }
        );
        

        let out_mesh_buffer = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("Output Mesh Buffer"),
                size: (vertex_count * 32) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false
            }
        );

        let out_uv_buffer = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("Output UV Buffer"),
                size: (vertex_count * 32) as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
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
                wgpu::BindGroupEntry { binding: 1, resource: uv1_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: mesh2_buffer.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: uv2_buffer.as_entire_binding() },

                ]
            }
        );

        let compute_bg1 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Compute Bind Group 1"),
                layout: &compute.layout1,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: out_mesh_buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: out_uv_buffer.as_entire_binding() }
                ]
            }
        );

        let compute_bg2 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Compute Bind Group 2"),
                layout: &compute.layout2,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: compute_ub.as_entire_binding() }
                ]
            }
        );

        let render_bg0 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Render Bind Group 0"),
                layout:  &render.layout0,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: out_mesh_buffer.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: out_uv_buffer.as_entire_binding() }
                ]
            }
        );

        

        let render_bg1 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Render Bind Group 0"),
                layout: &render.layout1,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&tex1_view)
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler)
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&tex2_view)
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&sampler)
                    }
                    
                ]
            }
        );

        let render_ub = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("Render Uniforms Buffer"),
                size: 80,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false
            }
        );

        let render_bg2 = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("Render Bind Group 2"),
                layout: &render.layout2,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: render_ub.as_entire_binding()
                    }
                ]
            }
        );


        Self {

            vertex_count: vertex_count as u32,
            mesh1: mesh1_buffer,
            mesh2: mesh2_buffer,
            out_mesh: out_mesh_buffer,
            out_uvb: out_uv_buffer,
            compute_ub: compute_ub,
            render_ub: render_ub,
            compute_bg0: compute_bg0,
            compute_bg1:  compute_bg1,
            compute_bg2: compute_bg2,
            render_bg0: render_bg0,
            render_bg1: render_bg1,
            render_bg2:  render_bg2

        }

    }

    pub fn update( 
        &mut self,
        queue: &wgpu::Queue,
        compute_uniforms: &ComputeUniforms,
        render_uniforms: &RenderUniforms,

     ) {

        queue.write_buffer(&self.compute_ub, 0, bytemuck::bytes_of(compute_uniforms));
        queue.write_buffer( &self.render_ub, 0, bytemuck::bytes_of(render_uniforms));

     }

    pub fn record(
        &self,
        compute_pipeline: &Compute,
        render_pipeline: &Render,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView
    ) {

            compute_pipeline.record(
                encoder,
                &self.compute_bg0,
                &self.compute_bg1,
                &self.compute_bg2,
                self.vertex_count
            );

            render_pipeline.record(
                encoder,
                view,
                depth_view,
                &self.render_bg0,
                &self.render_bg1,
                &self.render_bg2,
                self.vertex_count
            );
        

    }

}