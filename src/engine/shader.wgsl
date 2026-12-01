struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    fog_color: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(1) @binding(0)
var block_textures: texture_2d_array<f32>;
@group(1) @binding(1)
var block_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) tex_index: u32,
    @location(3) light_ao: f32,
    @location(4) tint: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) tex_index: u32,
    @location(2) light_ao: f32,
    @location(3) tint: vec3<f32>,
    @location(4) dist: f32,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = camera.view_proj * vec4<f32>(in.position, 1.0);
    out.uv = in.uv;
    out.tex_index = in.tex_index;
    out.light_ao = in.light_ao;
    out.tint = in.tint;
    out.dist = distance(camera.camera_pos.xyz, in.position);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(block_textures, block_sampler, in.uv, i32(in.tex_index));
    if (tex_color.a < 0.08) {
        discard;
    }

    // Vibrant color enhancement (subtle saturation + contrast boost)
    let base_rgb = tex_color.rgb * in.tint;
    let luma = dot(base_rgb, vec3<f32>(0.299, 0.587, 0.114));
    let saturated = mix(vec3<f32>(luma), base_rgb, 1.18);
    let vibrant = clamp((saturated - 0.5) * 1.06 + 0.5, vec3<f32>(0.0), vec3<f32>(1.0));

    // Warm sunlight + cool shadow tint
    let shadow_tint = mix(vec3<f32>(0.88, 0.92, 1.04), vec3<f32>(1.04, 1.02, 0.96), in.light_ao);
    let lit_color = vibrant * in.light_ao * shadow_tint;

    // Smooth distance fog
    let fog_start = 72.0;
    let fog_end = 144.0;
    let fog_factor = clamp((in.dist - fog_start) / (fog_end - fog_start), 0.0, 1.0);
    let final_rgb = mix(lit_color, camera.fog_color.rgb, fog_factor);

    return vec4<f32>(final_rgb, tex_color.a);
}
