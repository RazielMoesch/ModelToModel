

use winit::window::Window;

use std::sync::Arc;

use crate::{
    api::Transitioner, engine::engine::Engine, pipeline::{compute::Compute, render::Render}, resources::{camera::Camera, resources::{ComputeUniforms, RenderUniforms}}
};




pub struct State {

    pub engine: Engine,
    pub compute: Compute,
    pub render: Render,
    pub transitioner: Transitioner,
    pub depth_view: wgpu::TextureView,
    pub percentage: f32,
    pub num_verts: u32,
    pub render_uniforms: RenderUniforms,
    pub compute_uniforms: ComputeUniforms,
    pub camera: Camera,
    pub is_dragging: bool,

}

impl State {

    pub fn create_depth_view(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {

        let size = wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1
        };

        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("Depth Texture"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[]
            }
        );

        texture.create_view(&wgpu::TextureViewDescriptor::default())

    }

    pub async fn new(
        window: Arc<Window>,
        mesh1: &[u8],
        mesh2: &[u8],
        uv1: &[u8],
        uv2: &[u8],
        tex1_view: wgpu::TextureView,
        tex2_view: wgpu::TextureView,
        sampler: wgpu::Sampler
    ) -> Self {

        let engine = Engine::new(window).await;

        let compute = Compute::new(&engine.device);
        let render = Render::new(&engine.device, &engine.config);

        let depth_view = Self::create_depth_view(&engine.device, &engine.config);

        let num_verts: u32;

        let mesh1_count = (mesh1.len() / 32) as u32;
        let mesh2_count = (mesh2.len() / 32) as u32;

        if mesh1_count > mesh2_count {
            num_verts = mesh1_count;
        }
        else {
            num_verts = mesh2_count;
        }


        let compute_uniforms = ComputeUniforms {
            percentage: 0.0,
            mesh1_count: mesh1_count,
            mesh2_count: mesh2_count,
            _pad1: 0
        };

        let camera = Camera::new(engine.config.width as f32, engine.config.height as f32);

        let render_uniforms = RenderUniforms {
            mvp: camera.matrix().to_cols_array_2d(),
            num_verts: num_verts,
            percentage: 0.0,
            _pad1: [0.0, 0.0]
        };

        let transitioner = Transitioner::new(
            &engine.device,
            &compute,
            &render,
            mesh1,
            mesh2,
            uv1,
            uv2,
            &tex1_view,
            &tex2_view,
            &sampler
        );

        Self {
            engine,
            compute,
            render,
            transitioner,
            depth_view: depth_view,
            percentage: 0.0,
            num_verts: num_verts,
            render_uniforms: render_uniforms,
            compute_uniforms: compute_uniforms,
            camera: camera,
            is_dragging: false
        }


    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {

        self.engine.resize(new_size);
        self.camera.resize(new_size.width as f32, new_size.height as f32);
        self.depth_view = Self::create_depth_view(&self.engine.device, &self.engine.config);
        

    }

    pub fn update_percentage(&mut self, new_percentage: f32) {
        self.percentage = new_percentage;
        self.compute_uniforms.percentage = new_percentage;
        self.render_uniforms.percentage = new_percentage;
    }


    pub fn render(&mut self) -> Result<(), wgpu::SurfaceError> {

        let output = self.engine.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.engine.device.create_command_encoder(
            &wgpu::CommandEncoderDescriptor {
                label: Some("Model To Model Encoder")
            }
        );

        self.camera.update();
        self.render_uniforms.mvp = self.camera.matrix().to_cols_array_2d();

        self.transitioner.update(&self.engine.queue, &self.compute_uniforms, &self.render_uniforms);

        self.transitioner.record(&self.compute, &self.render, &mut encoder, &view, &self.depth_view);

        self.engine.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())


    }




}   