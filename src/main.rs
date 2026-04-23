
pub mod api;
pub mod engine;
pub mod pipeline;
pub mod resources;
pub mod state;

use winit:: {
    application::ApplicationHandler, event::*, event_loop::EventLoop, window::Window
    
};

use crate::state::state::State;



struct App {

    window: Option<Arc<Window>>,
    state: Option<State>,
    mesh1: Vec<u8>,
    mesh2: Vec<u8>,
    uv1: Vec<u8>,
    uv2: Vec<u8>,
    tex1_view: Option<wgpu::TextureView>,
    tex2_view: Option<wgpu::TextureView>,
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
        tex1_view: wgpu::TextureView,
        tex2_view: wgpu::TextureView,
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
            tex1_view: Some(tex1_view),
            tex2_view: Some(tex2_view),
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
                self.tex1_view.take().expect("Texture 1 Missing"),
                self.tex2_view.take().expect("Texture 2 Missing"),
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


fn main() {
    
    
}
