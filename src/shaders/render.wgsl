struct Vertex {
    pos: vec3<f32>,
    _pad1: f32,
    normal: vec3<f32>,
    _pad2: f32
};

struct UV {
    start: vec2<f32>,
    end: vec2<f32>
};

struct RenderUniforms {
    mvp: mat4x4<f32>, // 64
    num_verts: u32, // 4
    percentage: f32, // 4
    _pad1: vec2<f32> // 8
};

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv_start: vec2<f32>,
    @location(2) uv_end: vec2<f32>
};

@group(0) @binding(0) var<storage, read> mesh: array<Vertex>;
@group(0) @binding(1) var<storage, read> uvs: array<UV>;

@group(1) @binding(0) var texture1: texture_2d<f32>;
@group(1) @binding(1) var sampler1: sampler;
@group(1) @binding(2) var texture2: texture_2d<f32>;
@group(1) @binding(3) var sampler2: sampler;

@group(2) @binding(0) var<uniform> uniforms: RenderUniforms;

@vertex
fn vs(@builtin(vertex_index) idx: u32) -> VOut {
    var out: VOut;
    let v = mesh[idx];
    
    out.pos = uniforms.mvp * vec4<f32>(v.pos, 1.0);
    out.normal = v.normal;
    out.uv_start = uvs[idx].start;
    out.uv_end = uvs[idx].end;
    
    return out;
}

@fragment
fn fs(in: VOut) -> @location(0) vec4<f32> {
    let color1 = textureSample(texture1, sampler1, in.uv_start);
    let color2 = textureSample(texture2, sampler2, in.uv_end);
    let base_color = mix(color1, color2, uniforms.percentage);
    
    let light_dir = normalize(vec3<f32>(0.5, 1.0, 0.5)); 
    let normal = normalize(in.normal);
    
    let diff = max(dot(normal, light_dir), 0.0);
    let ambient = 0.15;
    let lighting = diff + ambient;
    
    return vec4<f32>(base_color.rgb * lighting, base_color.a);
}