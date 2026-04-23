pub mod api;
pub mod engine;
pub mod pipeline;
pub mod resources;
pub mod state;

use winit::{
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
    tex1_bytes: Vec<u8>,
    tex2_bytes: Vec<u8>,
    is_panning: bool,
}

impl App {
    pub fn new(
        mesh1: &[u8],
        mesh2: &[u8],
        uv1: &[u8],
        uv2: &[u8],
        tex1_bytes: &[u8],
        tex2_bytes: &[u8],
    ) -> Self {
        Self {
            window: None,
            state: None,
            mesh1: mesh1.to_vec(),
            mesh2: mesh2.to_vec(),
            uv1: uv1.to_vec(),
            uv2: uv2.to_vec(),
            tex1_bytes: tex1_bytes.to_vec(),
            tex2_bytes: tex2_bytes.to_vec(),
            is_panning: false,
        }
    }
}

impl ApplicationHandler for App {

    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        if self.window.is_none() {
            let window_attributes = Window::default_attributes().with_title("Model to Model");
            let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

            let state = pollster::block_on(State::new(
                window.clone(),
                &self.mesh1,
                &self.mesh2,
                &self.uv1,
                &self.uv2,
                &self.tex1_bytes,
                &self.tex2_bytes,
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
        if let DeviceEvent::MouseMotion { delta } = event {
            if let Some(state) = self.state.as_mut() {
                if state.is_dragging {
                    state.camera.rotate(delta.0 as f32, delta.1 as f32);
                    self.window.as_ref().unwrap().request_redraw();
                } else if self.is_panning {
                    state.camera.pan(delta.0 as f32, delta.1 as f32);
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

            // Left click — rotate
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                if let Some(app_state) = self.state.as_mut() {
                    app_state.is_dragging = state == ElementState::Pressed;
                }
            }

            // Right click — pan
            WindowEvent::MouseInput { state, button: MouseButton::Right, .. } => {
                self.is_panning = state == ElementState::Pressed;
            }

            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(state) = self.state.as_mut() {
                    let scroll = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(pos) => pos.y as f32 * 0.1,
                    };
                    state.camera.zoom(scroll);
                    self.window.as_ref().unwrap().request_redraw();
                }
            }

            // Arrow keys — percentage
            WindowEvent::KeyboardInput { event: key_event, .. } => {
                if key_event.state == ElementState::Pressed {
                    if let Some(state) = self.state.as_mut() {
                        let step = 0.2;
                        match key_event.logical_key {
                            winit::keyboard::Key::Named(winit::keyboard::NamedKey::ArrowRight) => {
                                let new = (state.percentage + step).min(1.0);
                                state.update_percentage(new);
                                self.window.as_ref().unwrap().request_redraw();
                            }
                            winit::keyboard::Key::Named(winit::keyboard::NamedKey::ArrowLeft) => {
                                let new = (state.percentage - step).max(0.0);
                                state.update_percentage(new);
                                self.window.as_ref().unwrap().request_redraw();
                            }
                            _ => {}
                        }
                    }
                }
            }

            WindowEvent::RedrawRequested => {
                if let Some(state) = self.state.as_mut() {
                    state.render().expect("Render failed");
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


pub struct ModelData {
    pub vertices: Vec<u8>,
    pub uvs: Vec<u8>,
    pub texture: Vec<u8>,
}

pub fn load_glb(path: &str) -> ModelData {
    let (doc, buffers, images) = gltf::import(path).expect("Failed to load GLB");

    let mesh = doc.meshes().next().expect("No mesh found");
    let primitive = mesh.primitives().next().expect("No primitive found");

    println!("Loading: {}", path);
    for (semantic, _) in primitive.attributes() {
        println!("  attribute: {:?}", semantic);
    }

    let positions_raw: Vec<[f32; 3]> = primitive
        .reader(|buf| Some(&buffers[buf.index()]))
        .read_positions()
        .expect("No positions found")
        .collect();

    let count = positions_raw.len();

    let normals_raw: Vec<[f32; 3]> = match primitive
        .reader(|buf| Some(&buffers[buf.index()]))
        .read_normals()
    {
        Some(n) => {
            println!("  normals: found");
            n.collect()
        }
        None => {
            println!("  normals: missing, generating flat normals");
            let indices: Vec<u32> = primitive
                .reader(|buf| Some(&buffers[buf.index()]))
                .read_indices()
                .expect("No indices")
                .into_u32()
                .collect();

            let mut normals = vec![[0.0f32, 0.0, 1.0]; count];
            for tri in indices.chunks(3) {
                if tri.len() < 3 { continue; }
                let a = glam::Vec3::from(positions_raw[tri[0] as usize]);
                let b = glam::Vec3::from(positions_raw[tri[1] as usize]);
                let c = glam::Vec3::from(positions_raw[tri[2] as usize]);
                let n = (b - a).cross(c - a);
                let n = if n.length() > 0.0 { n.normalize() } else { glam::Vec3::Z };
                for &i in tri {
                    normals[i as usize] = n.to_array();
                }
            }
            normals
        }
    };

    let uvs_unindexed: Vec<[f32; 2]> = match primitive
        .reader(|buf| Some(&buffers[buf.index()]))
        .read_tex_coords(0)
    {
        Some(uvs) => {
            println!("  uvs: found");
            uvs.into_f32().collect()
        }
        None => {
            println!("  uvs: missing, using zeroes");
            vec![[0.0, 0.0]; count]
        }
    };

    let indices: Vec<u32> = primitive
        .reader(|buf| Some(&buffers[buf.index()]))
        .read_indices()
        .expect("No indices found")
        .into_u32()
        .collect();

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

    let texture = extract_base_color_texture(&primitive, &images);

    ModelData {
        vertices: bytemuck::cast_slice(&vertices).to_vec(),
        uvs: bytemuck::cast_slice(&uvs).to_vec(),
        texture,
    }
}

fn extract_base_color_texture(
    primitive: &gltf::Primitive,
    images: &[gltf::image::Data],
) -> Vec<u8> {
    use image::{RgbaImage, ImageFormat};

    let image_data = primitive
        .material()
        .pbr_metallic_roughness()
        .base_color_texture()
        .map(|info| &images[info.texture().source().index()]);

    let rgba = match image_data {
        None => {
            println!("  texture: missing, using white fallback");
            RgbaImage::from_raw(1, 1, vec![255, 255, 255, 255]).unwrap()
        }
        Some(data) => {
            println!("  texture: found ({}x{})", data.width, data.height);
            match data.format {
                gltf::image::Format::R8G8B8A8 => {
                    RgbaImage::from_raw(data.width, data.height, data.pixels.clone())
                        .expect("Failed to create RGBA image")
                }
                gltf::image::Format::R8G8B8 => {
                    let pixels: Vec<u8> = data.pixels
                        .chunks(3)
                        .flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255])
                        .collect();
                    RgbaImage::from_raw(data.width, data.height, pixels)
                        .expect("Failed to create RGBA image")
                }
                fmt => {
                    println!("  texture: unsupported format {:?}, using white fallback", fmt);
                    RgbaImage::from_raw(1, 1, vec![255, 255, 255, 255]).unwrap()
                }
            }
        }
    };

    let mut png_bytes: Vec<u8> = Vec::new();
    rgba.write_to(
        &mut std::io::Cursor::new(&mut png_bytes),
        ImageFormat::Png
    ).expect("Failed to encode texture");

    png_bytes
}


fn main() {
    let model1 = load_glb("src/assets/model1.glb");
    let model2 = load_glb("src/assets/model2.glb");

    let event_loop = winit::event_loop::EventLoop::new().unwrap();

    let mut app = App::new(
        &model1.vertices,
        &model2.vertices,
        &model1.uvs,
        &model2.uvs,
        &model1.texture,
        &model2.texture,
    );

    event_loop.run_app(&mut app).unwrap();
}