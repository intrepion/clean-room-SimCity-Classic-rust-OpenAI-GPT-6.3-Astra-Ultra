struct Vertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
}

@vertex
fn vertex(@location(0) position: vec2f, @location(1) uv: vec2f, @location(2) color: vec4f) -> Vertex {
    return Vertex(vec4f(position, 0., 1.), uv, color);
}

@group(0) @binding(0) var atlas: texture_2d<f32>;
@group(0) @binding(1) var filter_atlas: sampler;

@fragment
fn srgb(v: Vertex) -> @location(0) vec4f {
    return v.color * textureSample(atlas, filter_atlas, v.uv);
}

@fragment
fn linear(v: Vertex) -> @location(0) vec4f {
    let pixel = v.color * textureSample(atlas, filter_atlas, v.uv);
    let rgb = pixel.rgb / max(pixel.a, 1.0 / 255.0);
    let linear_rgb = select(pow((rgb + .055) / 1.055, vec3f(2.4)), rgb / 12.92, rgb <= vec3f(.04045));
    return vec4f(linear_rgb * pixel.a, pixel.a);
}
