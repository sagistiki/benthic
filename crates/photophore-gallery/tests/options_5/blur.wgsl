// A Gaussian blur along one direction: nine taps, taken as five with the sampler's help.

struct Blur {
    step: vec2f,       // one tap's stride, in uv of the source
    inv_target: vec2f, // 1 / the target's size in pixels
}
@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var<uniform> blur: Blur;

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var corners = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(corners[vi], 0.0, 1.0);
}

@fragment
fn fs_blur(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let uv = pos.xy * blur.inv_target;
    let o1 = blur.step * 1.3846153846;
    let o2 = blur.step * 3.2307692308;
    var col = textureSampleLevel(source, samp, uv, 0.0).rgb * 0.2270270270;
    col += textureSampleLevel(source, samp, uv + o1, 0.0).rgb * 0.3162162162;
    col += textureSampleLevel(source, samp, uv - o1, 0.0).rgb * 0.3162162162;
    col += textureSampleLevel(source, samp, uv + o2, 0.0).rgb * 0.0702702703;
    col += textureSampleLevel(source, samp, uv - o2, 0.0).rgb * 0.0702702703;
    return vec4f(col, 1.0);
}
