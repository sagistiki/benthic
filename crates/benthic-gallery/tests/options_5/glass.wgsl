// Drawn on the GPU, around egui's own drawing:
//   the backdrop: a gradient of four colours, with ornaments and grain
//   glass: a shape that bends, blurs and lights what is behind it
// (The blur of the backdrop is in blur.wgsl.)
//
// All positions are in physical pixels. Colours are gamma sRGB, as egui's own are.

struct Globals {
    screen: vec2f,   // pixels
    ppp: f32,        // pixels per point
    time: f32,
    kind: f32,       // which gradient: 0 mesh, 1 linear, 2 aurora, 3 halo
    grain: f32,
    dark: f32,       // 1 on a dark page, 0 on a light one
    ornaments: f32,
    stops: array<vec4f, 4>, // OKLab
    change: vec4f,   // the gradient being changed to, and how far along the change is
}
@group(0) @binding(0) var<uniform> g: Globals;

@vertex
fn vs_full(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var corners = array<vec2f, 3>(vec2f(-1.0, -1.0), vec2f(3.0, -1.0), vec2f(-1.0, 3.0));
    return vec4f(corners[vi], 0.0, 1.0);
}

// --------------------------------------------------------------------------
// Backdrop

fn oklab_to_linear(c: vec3f) -> vec3f {
    let l_ = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
    let m_ = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
    let s_ = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    return vec3f(
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    );
}

fn to_gamma(c: vec3f) -> vec3f {
    let x = clamp(c, vec3f(0.0), vec3f(1.0));
    return mix(12.92 * x, 1.055 * pow(x, vec3f(1.0 / 2.4)) - 0.055, step(vec3f(0.0031308), x));
}

fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

// The four stops as one smooth ramp, 0 to 1.
fn ramp(t: f32) -> vec3f {
    let x = clamp(t, 0.0, 1.0) * 3.0;
    let i = i32(min(floor(x), 2.0));
    let f = smoothstep(0.0, 1.0, x - f32(i));
    return mix(g.stops[i].xyz, g.stops[i + 1].xyz, f);
}

fn gradient(uv: vec2f, aspect: f32, kind: f32) -> vec3f {
    let a = vec2f(aspect, 1.0);
    let t = g.time;
    if kind < 0.5 {
        // Mesh: each colour has a place it drifts around, and pulls on what is near it.
        var at = array<vec2f, 4>(
            vec2f(0.50 + 0.30 * sin(t * 0.11), 1.02 + 0.06 * cos(t * 0.17)),
            vec2f(0.92 + 0.10 * cos(t * 0.19), 0.20 + 0.12 * sin(t * 0.23)),
            vec2f(0.12 + 0.14 * cos(t * 0.15), 0.34 + 0.12 * sin(t * 0.20)),
            vec2f(0.70 + 0.16 * sin(t * 0.13), 0.66 + 0.10 * cos(t * 0.25)),
        );
        var acc = vec3f(0.0);
        var total = 0.0;
        for (var i = 0; i < 4; i++) {
            let d = (uv - at[i]) * a;
            let w = 1.0 / pow(dot(d, d) + 0.015, 1.7);
            acc += g.stops[i].xyz * w;
            total += w;
        }
        return acc / total;
    } else if kind < 1.5 {
        // Linear: across a slowly turning diagonal, with a slight wave in it.
        let angle = 2.0 + 0.25 * sin(t * 0.1);
        let dir = vec2f(cos(angle), sin(angle));
        let s = dot((uv - 0.5) * a, dir) / 0.75 + 0.5 + 0.05 * sin(uv.x * 5.0 + t * 0.3);
        return ramp(s);
    } else if kind < 2.5 {
        // Aurora: bands of light that sway over the deep colour.
        var lab = g.stops[0].xyz;
        for (var k = 1; k < 4; k++) {
            let kf = f32(k);
            let y = 0.22 * kf + 0.02 + 0.10 * sin(uv.x * (1.6 + kf) + t * 0.16 * kf) + 0.04 * sin(uv.x * 7.0 - t * 0.21);
            let glow = exp(-pow((uv.y - y) / (0.10 + 0.02 * kf), 2.0));
            lab = mix(lab, g.stops[k].xyz, glow * 0.9);
        }
        return lab;
    }
    // Halo: rings of colour around a point that wanders.
    let c = vec2f(0.5 + 0.12 * sin(t * 0.14), 0.40 + 0.08 * cos(t * 0.11));
    let r = length((uv - c) * a);
    return ramp(1.0 - r / 0.95);
}

@fragment
fn fs_backdrop(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = pos.xy / g.ppp; // points
    let size = g.screen / g.ppp;
    let uv = p / size;
    var lab = gradient(uv, size.x / size.y, g.kind);
    if 0.001 < g.change.y {
        // One kind of gradient dissolving into another.
        lab = mix(lab, gradient(uv, size.x / size.y, g.change.x), g.change.y);
    }
    var col = to_gamma(oklab_to_linear(lab));

    // Ornaments: crisp shapes, so that glass has something to bend.
    if 0.0 < g.ornaments {
        let ink = mix(vec3f(0.0), vec3f(1.0), g.dark);
        let c = vec2f(size.x * 0.30, size.y - 196.0);
        let r = length(p - c);
        var rings = 0.0;
        for (var k = 0; k < 4; k++) {
            rings += 1.0 - smoothstep(0.5, 1.6, abs(r - (34.0 + 30.0 * f32(k))));
        }
        let disc = 1.0 - smoothstep(19.0, 20.2, r);
        // A field of dots that thins out toward one side.
        let cell = 16.0;
        let q = p - (floor(p / cell) + 0.5) * cell;
        let fade = smoothstep(size.x * 0.40, size.x * 0.95, p.x) * (1.0 - smoothstep(110.0, 190.0, abs(p.y - (size.y - 196.0))));
        let dots = (1.0 - smoothstep(1.3, 2.3, length(q))) * fade;
        let amount = clamp(rings * 0.30 + disc * 0.75 + dots * 0.55, 0.0, 1.0) * g.ornaments;
        col = mix(col, ink, amount * mix(0.16, 0.42, g.dark));
    }

    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}

// Grain: two sizes of noise, -1 to 1. It is laid over the backdrop where it is
// shown, not drawn into it: bent through glass, grain turns into streaks.
fn grain(pixel: vec2f) -> f32 {
    return hash(floor(pixel)) + hash(floor(pixel * 0.5) + 19.7) - 1.0;
}

// --------------------------------------------------------------------------
// The backdrop on screen, and glass over it.

@group(1) @binding(0) var sharp: texture_2d<f32>;
@group(1) @binding(1) var soft: texture_2d<f32>;
@group(1) @binding(2) var samp: sampler;
@group(1) @binding(3) var hazy: texture_2d<f32>;
@group(1) @binding(4) var mid: texture_2d<f32>;

@fragment
fn fs_show(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    var col = textureSampleLevel(sharp, samp, pos.xy / g.screen, 0.0).rgb;
    // Strongest in the mid tones.
    let luma = dot(col, vec3f(0.299, 0.587, 0.114));
    col += grain(pos.xy) * g.grain * (0.55 + 0.9 * (1.0 - abs(luma * 2.0 - 1.0)));
    return vec4f(clamp(col, vec3f(0.0), vec3f(1.0)), 1.0);
}

struct Pane {
    rect: vec4f,  // centre.xy, half size.xy
    shape: vec4f, // corner extent, corner power, rim width (points), how far the rim bends light (points)
    look: vec4f,  // blur 0 sharp, 1 light, 2 deep; how much the tint adapts to what is behind; shadow; vibrancy
    tint: vec4f,  // colour, and how much of it
    extra: vec4f, // how far colours part at the rim, rim light, shadow, grain inside
    other: vec4f, // a second shape it flows into: centre.xy, half size.xy
    joint: vec4f, // that shape's corner extent and power; how wide the flow between them (0: none); opacity
    more: vec4f,  // how much the flat top magnifies (1: not at all); unused
}
@group(2) @binding(0) var<uniform> u: Pane;

@vertex
fn vs_pane(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var corners = array<vec2f, 6>(
        vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0),
        vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
    );
    let room = 44.0 * g.ppp; // for the shadow
    var lo = u.rect.xy - u.rect.zw;
    var hi = u.rect.xy + u.rect.zw;
    if 0.0 < u.joint.z {
        lo = min(lo, u.other.xy - u.other.zw);
        hi = max(hi, u.other.xy + u.other.zw);
    }
    let c = (lo + hi) * 0.5;
    let p = c + corners[vi] * ((hi - lo) * 0.5 + vec2f(room));
    return vec4f(p.x / g.screen.x * 2.0 - 1.0, 1.0 - p.y / g.screen.y * 2.0, 0.0, 1.0);
}

// Distance to the edge of a box with superellipse corners: negative inside.
fn rounded(p: vec2f, centre: vec2f, half: vec2f, r: f32, n: f32) -> f32 {
    let q = abs(p - centre) - (half - vec2f(r));
    let o = max(q, vec2f(0.0));
    return min(max(q.x, q.y), 0.0) + pow(pow(o.x, n) + pow(o.y, n), 1.0 / n) - r;
}

// Distance to the pane's edge; with a second shape, the two flow into one like liquid.
fn edge(p: vec2f) -> f32 {
    let a = rounded(p, u.rect.xy, u.rect.zw, u.shape.x, u.shape.y);
    let k = u.joint.z;
    if k <= 0.0 {
        return a;
    }
    let b = rounded(p, u.other.xy, u.other.zw, u.joint.x, u.joint.y);
    let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

// What is behind, at a pixel, blurred to `level`: 0 sharp, 1 lightly (about 4 points),
// 2 halfway (about 10), 3 deeply (about 38).
fn behind(at: vec2f, level: f32) -> vec3f {
    let uv = at / g.screen;
    if level <= 1.0 {
        return mix(textureSampleLevel(sharp, samp, uv, 0.0).rgb, textureSampleLevel(hazy, samp, uv, 0.0).rgb, level);
    }
    if level <= 2.0 {
        return mix(textureSampleLevel(hazy, samp, uv, 0.0).rgb, textureSampleLevel(mid, samp, uv, 0.0).rgb, level - 1.0);
    }
    return mix(textureSampleLevel(mid, samp, uv, 0.0).rgb, textureSampleLevel(soft, samp, uv, 0.0).rgb, level - 2.0);
}

fn luma_of(c: vec3f) -> f32 {
    return dot(c, vec3f(0.299, 0.587, 0.114));
}

@fragment
fn fs_pane(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = pos.xy;
    let d = edge(p);
    let inside = 1.0 - smoothstep(-0.8, 0.8, d);

    // The shadow it casts: a little lower than the pane, soft.
    let below = edge(p - vec2f(0.0, 6.0 * g.ppp));
    let fall = 1.0 - smoothstep(-12.0 * g.ppp, 26.0 * g.ppp, below);
    let shadow = u.look.z * fall * fall * 0.8 * u.extra.z;
    if inside <= 0.001 {
        return vec4f(0.0, 0.0, 0.0, shadow * u.joint.w);
    }

    let slope = vec2f(edge(p + vec2f(1.0, 0.0)) - edge(p - vec2f(1.0, 0.0)), edge(p + vec2f(0.0, 1.0)) - edge(p - vec2f(0.0, 1.0)));
    let out_dir = normalize(slope + vec2f(1e-5, 0.0));

    // A lens: flat on top, its rim falling to the edge like a quarter circle. Light through
    // the sloping rim is bent toward the middle, so what is behind the edge is magnified
    // into it; red, green and blue bend a little differently.
    let rim_width = u.shape.z * g.ppp;
    let s = 1.0 - clamp(-d / rim_width, 0.0, 1.0); // 0 on the flat top, 1 at the edge
    let curve = 1.0 - sqrt(max(1.0 - s * s, 0.0));
    let bend = curve * u.shape.w * g.ppp;
    // The rim is clearer than the body: blur thins toward the edge.
    let level = u.look.x * (1.0 - 0.7 * curve);
    let spread = u.extra.x;
    // A magnifying top shows what is nearer its middle.
    let q = u.rect.xy + (p - u.rect.xy) / max(u.more.x, 0.01);
    var col = vec3f(
        behind(q - out_dir * bend * (1.0 - spread), level).r,
        behind(q - out_dir * bend, level).g,
        behind(q - out_dir * bend * (1.0 + spread), level).b,
    );

    // Vibrancy: colours behind glass come through fuller.
    col = mix(vec3f(luma_of(col)), col, u.look.w);

    // The tint, deeper where what is behind is far from it: words on glass stay readable
    // over a bright photo by night or a dark one by day.
    let around = luma_of(textureSampleLevel(soft, samp, p / g.screen, 0.0).rgb);
    let away = abs(around - luma_of(u.tint.rgb));
    let amount = clamp(u.tint.a + u.look.y * away * away, 0.0, 0.9);
    col = mix(col, u.tint.rgb, amount);

    // Light from the upper left: it catches the rim where it faces the light, and again on
    // the far side where it comes back through the glass (the two opposite highlights).
    let light = normalize(vec2f(-0.55, -0.83));
    let facing = dot(out_dir, light);
    let spec = pow(max(facing, 0.0), 3.0) + 0.65 * pow(max(-facing, 0.0), 3.0);
    let rim_line = 1.0 - smoothstep(0.0, 1.6 * g.ppp, -d);
    let fresnel = pow(s, 5.0);
    let add = mix(0.65, 1.0, g.dark) * u.extra.y;
    col += (rim_line * (0.10 + 0.85 * spec) + fresnel * (0.05 + 0.30 * spec)) * add;
    // The rim's inner side, turned from the light, is a touch darker: the glass has thickness.
    col *= 1.0 - 0.10 * curve * max(-facing, 0.0);
    // On a light page a faint shade marks the edges the light misses.
    col *= 1.0 - 0.14 * rim_line * (1.0 - g.dark) * (1.0 - min(spec, 1.0));
    col += grain(p) * g.grain * u.extra.w * min(u.look.x, 1.0);
    col = clamp(col, vec3f(0.0), vec3f(1.0));

    let alpha = u.joint.w;
    return vec4f(col * inside, inside + shadow * (1.0 - inside)) * alpha;
}
