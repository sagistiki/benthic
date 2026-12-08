// --------------------------------------------------------------------------
// The material

struct Material {
    rect: vec4f,            // min.xy, size.xy, in pixels
    stops: array<vec4f, 4>, // OKLab
    params: vec4f,          // time, grain (0 to 1, as on the boards), unused, unused
}
@group(0) @binding(0) var<uniform> m: Material;

// The Mesh: each colour has a place it drifts around, and pulls on what is near it.
// (`mesh_colour` in material.rs is the same on the CPU.)
fn mesh(uv: vec2f, aspect: f32, t: f32) -> vec3f {
    var at = array<vec2f, 4>(
        vec2f(0.50 + 0.30 * sin(t * 0.11), 1.02 + 0.06 * cos(t * 0.17)),
        vec2f(0.92 + 0.10 * cos(t * 0.19), 0.20 + 0.12 * sin(t * 0.23)),
        vec2f(0.12 + 0.14 * cos(t * 0.15), 0.34 + 0.12 * sin(t * 0.20)),
        vec2f(0.70 + 0.16 * sin(t * 0.13), 0.66 + 0.10 * cos(t * 0.25)),
    );
    var acc = vec3f(0.0);
    var total = 0.0;
    for (var i = 0; i < 4; i++) {
        let d = (uv - at[i]) * vec2f(aspect, 1.0);
        let w = 1.0 / pow(dot(d, d) + 0.015, 1.7);
        acc += m.stops[i].xyz * w;
        total += w;
    }
    return acc / total;
}

@fragment
fn fs_material(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let size = max(m.rect.zw, vec2f(1.0));
    let uv = (pos.xy - m.rect.xy) / size;
    var col = to_gamma(oklab_to_linear(mesh(uv, size.x / size.y, m.params.x)));
    // Strongest in the mid tones. (0.11 per unit, as on the boards.)
    let luma = luma_of(col);
    col += grain(pos.xy) * m.params.y * 0.11 * (0.55 + 0.9 * (1.0 - abs(luma * 2.0 - 1.0)));
    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}


// The same, without grain: what glass sees (grain bent through glass turns into streaks).
@fragment
fn fs_material_clean(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let size = max(m.rect.zw, vec2f(1.0));
    let uv = (pos.xy - m.rect.xy) / size;
    return vec4f(clamp(to_gamma(oklab_to_linear(mesh(uv, size.x / size.y, m.params.x))), vec3f(0.0), vec3f(1.0)), 1.0);
}
