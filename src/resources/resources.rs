use bytemuck::{Pod, Zeroable};





#[repr(C)]
#[derive(Zeroable, Pod, Clone, Copy)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub _pad1: f32,
    pub normal: [f32; 3],
    pub _pad2: f32
}

#[repr(C)]
#[derive(Zeroable, Pod, Clone, Copy)]
pub struct UV {
    pub start: [f32; 2],
    pub end: [f32; 2]
}

#[repr(C)]
#[derive(Zeroable, Pod, Clone, Copy)]
pub struct ComputeUniforms {
    pub percentage: f32,
    pub mesh1_count: u32,
    pub mesh2_count: u32,
    pub _pad1: u32
}

#[repr(C)]
#[derive(Zeroable, Pod, Clone, Copy)]
pub struct RenderUniforms {
    pub mvp: [ [f32; 4]; 4 ],
    pub num_verts: u32,
    pub percentage: f32,
    pub _pad1: [f32; 2]
}
