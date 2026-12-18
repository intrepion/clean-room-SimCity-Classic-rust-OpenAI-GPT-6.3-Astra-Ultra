struct Vertex {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
};

@vertex
fn transform(@location(0) pos: vec2f, @location(1) rgba: vec4f) -> Vertex {
    return Vertex(vec4f(pos, 0., 1.), rgba);
}

@fragment
fn linear(v: Vertex) -> @location(0) vec4f {
    // The render attachment converts linear values back to sRGB on write.
    let c = v.color.rgb;
    return vec4f(select(pow((c + .055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(.04045)), 1.);
}

@fragment
fn encoded(v: Vertex) -> @location(0) vec4f {
    return v.color;
}
