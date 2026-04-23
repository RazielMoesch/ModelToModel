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

struct ComputeUniforms {
    percentage: f32,
    mesh1_count: u32,
    mesh2_count: u32,
    _pad1: u32
};

@group(0) @binding(0) var<storage, read> mesh1: array<Vertex>;
@group(0) @binding(1) var<storage, read> uv1: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read> mesh2: array<Vertex>;
@group(0) @binding(3) var<storage, read> uv2: array<vec2<f32>>;

@group(1) @binding(0) var<storage, read_write> out_mesh: array<Vertex>;
@group(1) @binding(1) var<storage, read_write> out_uv: array<UV>;

@group(2) @binding(0) var<uniform> uniforms: ComputeUniforms;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let idx = id.x;
    let target_count = max(uniforms.mesh1_count, uniforms.mesh2_count);

    if (idx >= target_count) { return; }

    let r = select(0.0, f32(idx) / f32(target_count - 1u), target_count > 1u);

    let idx1 = r * f32(max(1u, uniforms.mesh1_count) - 1u);
    let min1 = u32(floor(idx1));
    let max1 = min(min1 + 1u, uniforms.mesh1_count - 1u);
    let f1 = fract(idx1);

    let idx2 = r * f32(max(1u, uniforms.mesh2_count) - 1u);
    let min2 = u32(floor(idx2));
    let max2 = min(min2 + 1u, uniforms.mesh2_count - 1u);
    let f2 = fract(idx2);

    let p1 = mix(mesh1[min1].pos, mesh1[max1].pos, f1);
    let p2 = mix(mesh2[min2].pos, mesh2[max2].pos, f2);
    let n1 = mix(mesh1[min1].normal, mesh1[max1].normal, f1);
    let n2 = mix(mesh2[min2].normal, mesh2[max2].normal, f2);

    var out_v: Vertex;
    out_v.pos = mix(p1, p2, uniforms.percentage);
    out_v.normal = normalize(mix(n1, n2, uniforms.percentage));
    
    out_mesh[idx] = out_v;

    out_uv[idx].start = mix(uv1[min1], uv1[max1], f1);
    out_uv[idx].end = mix(uv2[min2], uv2[max2], f2);
}