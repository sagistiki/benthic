// --------------------------------------------------------------------------
// Glass

struct Pane {
    rect: vec4f,  // centre.xy, half size.xy
    shape: vec4f, // corner extent, corner power, rim width (points), how far the rim bends light (points)
    look: vec4f,  // blur 0 sharp, 1 lightly, 2 halfway, 3 deeply; how much the tint adapts; shadow; vibrancy
    tint: vec4f,  // colour, and how much of it
    extra: vec4f, // how far colours part at the rim, rim light, 1 when words sit on it, unused
    other: vec4f, // a second shape it flows into: centre.xy, half size.xy
    joint: vec4f, // that shape's corner extent and power; how wide the flow (0: none); opacity
    more: vec4f,  // how much the flat top magnifies (1: not at all), unused...
    view: vec4f,  // screen size in pixels, pixels per point, 1 by night
    vp: vec4f,    // the viewport it is drawn in (the whole screen): min, size, in pixels
}
@group(0) @binding(0) var<uniform> u: Pane;
@group(1) @binding(0) var sharp: texture_2d<f32>;
@group(1) @binding(1) var soft: texture_2d<f32>;
@group(1) @binding(2) var samp: sampler;
@group(1) @binding(3) var hazy: texture_2d<f32>;
@group(1) @binding(4) var mid: texture_2d<f32>;

@vertex
fn vs_pane(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4f {
    var corners = array<vec2f, 6>(
        vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0),
        vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
    );
    let room = 44.0 * u.view.z; // for the shadow
    var lo = u.rect.xy - u.rect.zw;
    var hi = u.rect.xy + u.rect.zw;
    if 0.0 < u.joint.z {
        lo = min(lo, u.other.xy - u.other.zw);
        hi = max(hi, u.other.xy + u.other.zw);
    }
    let c = (lo + hi) * 0.5;
    let p = c + corners[vi] * ((hi - lo) * 0.5 + vec2f(room));
    let n = (p - u.vp.xy) / max(u.vp.zw, vec2f(1.0));
    return vec4f(n.x * 2.0 - 1.0, 1.0 - n.y * 2.0, 0.0, 1.0);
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

// What is beneath, at a pixel, blurred to `level`: 0 sharp, 1 lightly (about 4 points),
// 2 halfway (about 10), 3 deeply (about 38).
fn beneath(at: vec2f, level: f32) -> vec3f {
    let uv = at / u.view.xy;
    if level <= 1.0 {
        return mix(textureSampleLevel(sharp, samp, uv, 0.0).rgb, textureSampleLevel(hazy, samp, uv, 0.0).rgb, level);
    }
    if level <= 2.0 {
        return mix(textureSampleLevel(hazy, samp, uv, 0.0).rgb, textureSampleLevel(mid, samp, uv, 0.0).rgb, level - 1.0);
    }
    return mix(textureSampleLevel(mid, samp, uv, 0.0).rgb, textureSampleLevel(soft, samp, uv, 0.0).rgb, level - 2.0);
}

@fragment
fn fs_pane(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = pos.xy;
    let ppp = u.view.z;
    let dark = u.view.w;
    let alpha = u.joint.w;
    let d = edge(p);
    let inside = 1.0 - smoothstep(-0.8, 0.8, d);

    // The shadow it casts: a little lower than the pane, soft.
    let below = edge(p - vec2f(0.0, 6.0 * ppp));
    let fall = 1.0 - smoothstep(-12.0 * ppp, 26.0 * ppp, below);
    let shadow = u.look.z * fall * fall * 0.8;
    if inside <= 0.001 {
        return vec4f(0.0, 0.0, 0.0, shadow * alpha);
    }

    let slope = vec2f(edge(p + vec2f(1.0, 0.0)) - edge(p - vec2f(1.0, 0.0)), edge(p + vec2f(0.0, 1.0)) - edge(p - vec2f(0.0, 1.0)));
    let out_dir = normalize(slope + vec2f(1e-5, 0.0));

    // A lens: flat on top, its rim falling to the edge like a quarter circle. Light through
    // the sloping rim is bent toward the middle, so what is behind the edge is magnified
    // into it; red, green and blue bend a little differently.
    let rim_width = u.shape.z * ppp;
    let s = 1.0 - clamp(-d / rim_width, 0.0, 1.0); // 0 on the flat top, 1 at the edge
    let curve = 1.0 - sqrt(max(1.0 - s * s, 0.0));
    let bend = curve * u.shape.w * ppp;
    // The rim is clearer than the body: blur thins toward the edge.
    let level = u.look.x * (1.0 - 0.7 * curve);
    let spread = u.extra.x;
    // A magnifying top shows what is nearer its middle.
    let q = u.rect.xy + (p - u.rect.xy) / max(u.more.x, 0.01);
    var col = vec3f(
        beneath(q - out_dir * bend * (1.0 - spread), level).r,
        beneath(q - out_dir * bend, level).g,
        beneath(q - out_dir * bend * (1.0 + spread), level).b,
    );

    // Vibrancy: colours behind glass come through fuller.
    col = mix(vec3f(luma_of(col)), col, u.look.w);

    // The tint, deeper where what is beneath is far from it: words on glass stay readable
    // over a bright picture by night or a dark one by day.
    let around = luma_of(textureSampleLevel(soft, samp, p / u.view.xy, 0.0).rgb);
    let away = abs(around - luma_of(u.tint.rgb));
    let amount = clamp(u.tint.a + u.look.y * away * away, 0.0, 0.9);
    col = mix(col, u.tint.rgb, amount);

    // A floor for words on glass: by night what shows through is never lighter than 0.42, by
    // day never darker than 0.58 (so the theme's text keeps 4.5:1). It acts only over very
    // bright or very dark backdrops.
    if 0.5 < u.extra.z {
        let l = luma_of(col);
        let t = luma_of(u.tint.rgb);
        if 0.5 < dark && 0.42 < l {
            col = mix(col, u.tint.rgb, clamp((l - 0.42) / max(l - t, 0.01), 0.0, 1.0));
        } else if dark <= 0.5 && l < 0.58 {
            col = mix(col, u.tint.rgb, clamp((0.58 - l) / max(t - l, 0.01), 0.0, 1.0));
        }
    }

    // Light from the upper left (in either reading direction): it catches the rim where it
    // faces the light, and again on the far side where it comes back through the glass.
    let light = normalize(vec2f(-0.55, -0.83));
    let facing = dot(out_dir, light);
    let spec = pow(max(facing, 0.0), 3.0) + 0.65 * pow(max(-facing, 0.0), 3.0);
    let rim_line = 1.0 - smoothstep(0.0, 1.6 * ppp, -d);
    let fresnel = pow(s, 5.0);
    let add = mix(0.65, 1.0, dark) * u.extra.y;
    col += (rim_line * (0.10 + 0.85 * spec) + fresnel * (0.05 + 0.30 * spec)) * add;
    // The rim's inner side, turned from the light, is a touch darker: the glass has thickness.
    col *= 1.0 - 0.10 * curve * max(-facing, 0.0);
    // On a light page a faint shade marks the edges the light misses.
    col *= 1.0 - 0.14 * rim_line * (1.0 - dark) * (1.0 - min(spec, 1.0));
    col = clamp(col, vec3f(0.0), vec3f(1.0));

    return vec4f(col * inside, inside + shadow * (1.0 - inside)) * alpha;
}
