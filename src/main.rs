
pub mod api;
pub mod engine;
pub mod pipeline;
pub mod resources;
pub mod state;

use winit:: {
    application::ApplicationHandler, event::*, window::Window
    
};

use crate::state::state::State;
use std::sync::Arc;


struct App {

    window: Option<Arc<Window>>,
    state: Option<State>,
    mesh1: Vec<u8>,
    mesh2: Vec<u8>,
    uv1: Vec<u8>,
    uv2: Vec<u8>,
    tex1_bytes: Option<Vec<u8>>,
    tex2_bytes: Option<Vec<u8>>,
    sampler: Option<wgpu::Sampler>,
    mesh1_count: u32,
    mesh2_count: u32

}

impl App {
    pub fn new(
        mesh1: &[u8],
        mesh2: &[u8],
        uv1: &[u8],
        uv2: &[u8],
        tex1_bytes: &[u8],
        tex2_bytes: &[u8],
        sampler: wgpu::Sampler,
        mesh1_count: u32,
        mesh2_count: u32
    ) -> Self {
        Self {
            window: None,
            state: None,
            mesh1: mesh1.to_vec(),
            mesh2: mesh2.to_vec(),
            uv1: uv1.to_vec(),
            uv2: uv2.to_vec(),
            tex1_bytes: Some(tex1_bytes.to_vec()),
            tex2_bytes: Some(tex2_bytes.to_vec()),
            sampler: Some(sampler),
            mesh1_count,
            mesh2_count
        }
    }
}

impl ApplicationHandler for App {

    
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        
        if self.window.is_none() {

            let window_attributes = Window::default_attributes().with_title("Model to Model Demo");
            let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

            let state = pollster::block_on(State::new(
                window.clone(),
                &self.mesh1,
                &self.mesh2,
                &self.uv1,
                &self.uv2,
                &self.tex1_bytes.take().expect("Texture 1 Missing"),
                &self.tex2_bytes.take().expect("Texture 2 Missing"),
                self.sampler.take().expect("Sampler Missing")
            ));

            self.window = Some(window);
            self.state = Some(state);

            self.window.as_ref().unwrap().request_redraw();

        }

    }

    fn device_event(
            &mut self,
            _: &winit::event_loop::ActiveEventLoop,
            _: DeviceId,
            event: DeviceEvent,
        ) {
        

            if let Some(state) = self.state.as_mut() {

                if state.is_dragging {

                    if let DeviceEvent::MouseMotion{delta} = event {

                        state.camera.rotate(delta.0 as f32, delta.1 as f32);
                        self.window.as_ref().unwrap().request_redraw();

                    }

                }

            }

    }

    fn window_event(
            &mut self,
            event_loop: &winit::event_loop::ActiveEventLoop,
            _: winit::window::WindowId,
            event: WindowEvent,
        ) {
        
            match event {

                WindowEvent::CloseRequested => {
                    event_loop.exit();
                }

                WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                    if let Some(app_state) = self.state.as_mut() {
                        app_state.is_dragging = state == ElementState::Pressed;
                    }
                }

                WindowEvent::RedrawRequested => {

                    if let Some(state) = self.state.as_mut() {
                        state.render().expect("Error Calling Render Method in state");
                        self.window.as_ref().unwrap().request_redraw();
                    }

                }

                WindowEvent::Resized(new_size) => {
                    if let Some(state) = self.state.as_mut() {
                        state.resize(new_size);
                    }
                }

                _ => {}
 
            }

    }

}


pub struct MeshData {
    pub vertices: Vec<u8>,
    pub uvs: Vec<u8>,
}

pub fn load_gltf(path: &str) -> MeshData {
    let (doc, buffers, _) = gltf::import(path).expect("Failed to load glTF");

    let mesh = doc.meshes().next().expect("No mesh found");
    let primitive = mesh.primitives().next().expect("No primitive found");
    let reader = primitive.reader(|buf| Some(&buffers[buf.index()]));

    let positions_raw: Vec<[f32; 3]> = reader
        .read_positions()
        .expect("No positions")
        .collect();

    let normals_raw: Vec<[f32; 3]> = reader
        .read_normals()
        .expect("No normals")
        .collect();

    let uvs_unindexed: Vec<[f32; 2]> = reader
        .read_tex_coords(0)
        .expect("No UVs")
        .into_f32()
        .collect();

    let indices: Vec<u32> = reader
        .read_indices()
        .expect("No indices")
        .into_u32()
        .collect();

    // Flatten: one vertex entry per index
    let positions: Vec<[f32; 3]> = indices.iter().map(|&i| positions_raw[i as usize]).collect();
    let normals: Vec<[f32; 3]>   = indices.iter().map(|&i| normals_raw[i as usize]).collect();
    let uvs_raw: Vec<[f32; 2]>   = indices.iter().map(|&i| uvs_unindexed[i as usize]).collect();

    let mut vertices: Vec<f32> = Vec::with_capacity(positions.len() * 8);
    for (pos, normal) in positions.iter().zip(normals.iter()) {
        vertices.extend_from_slice(pos);
        vertices.push(0.0);
        vertices.extend_from_slice(normal);
        vertices.push(0.0);
    }

    let mut uvs: Vec<f32> = Vec::with_capacity(uvs_raw.len() * 2);
    for uv in &uvs_raw {
        uvs.extend_from_slice(uv);
    }

    MeshData {
        vertices: bytemuck::cast_slice(&vertices).to_vec(),
        uvs: bytemuck::cast_slice(&uvs).to_vec(),
    }
}

fn main() {
    

    let event_loop = winit::event_loop::EventLoop::new().unwrap();

    let model1 = load_gltf("model1.gltf");
    let model2 = load_gltf("model2.gltf");

    let mut app = App::new(
        
        &model1.vertices,
        &model2.vertices,
        &model1.uvs,
        &model2.uvs,
        include_bytes!("../assets/tex1.png"),
        include_bytes!("../assets/tex2.png"),

    );

    event_loop.run_app(&mut app).unwrap();
    
}
