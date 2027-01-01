struct Flat {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    /// The shape, and its setting.
    @location(1) @interpolate(flat) kind: vec2<f32>,
    /// The alpha is how much it covers what is behind: 0 only adds light.
    @location(2) color: vec4<f32>,
}

/// Flat shapes for light, rings and bars. `uv` runs from -1 to 1.
@fragment
fn fragment(in: Flat) -> @location(0) vec4<f32> {
    let p = in.uv;
    let r = length(p);
    let shape = i32(in.kind.x + 0.5);
    let k = in.kind.y;
    let soft = fwidth(r) * 1.2 + 0.0001;
    var m = 0.0;
    if (shape == 0) { // glow
        let f = max(1.0 - r, 0.0);
        m = f * f * f;
    } else if (shape == 1) { // ring, k is its width
        m = smoothstep(1.0, 1.0 - soft, r) * smoothstep(1.0 - k - soft, 1.0 - k, r);
    } else if (shape == 2) { // bar, k is width divided by height
        let q = max(abs(p) * vec2<f32>(k, 1.0) - vec2<f32>(k - 0.8, 0.2), vec2<f32>(0.0));
        let d = length(q) - 0.8;
        m = clamp(0.5 - d / (fwidth(p.y) * 1.2 + 0.002), 0.0, 1.0);
    } else if (shape == 3) { // disc with a brighter edge
        m = smoothstep(1.0, 1.0 - soft, r) * (0.35 + 0.65 * smoothstep(0.55, 1.0, r));
    } else if (shape == 4) { // slash: a crescent, k is how far it has faded
        let a = atan2(p.x, p.y) / 1.9;
        let band = smoothstep(1.0, 0.92, r) * smoothstep(0.55 + 0.35 * abs(a), 0.95, r);
        m = band * smoothstep(1.0, 0.7, abs(a)) * (1.0 - k);
    } else if (shape == 5) { // dashed ring that turns
        let a = fract(atan2(p.y, p.x) / 6.2831853 * 18.0 + globals.time * 0.6);
        m = smoothstep(1.0, 1.0 - soft, r) * smoothstep(1.0 - k - soft, 1.0 - k, r) * smoothstep(0.60, 0.52, a);
    } else if (shape == 6) { // petal
        let d = abs(p.x) - (1.0 - p.y * p.y) * 0.55;
        m = smoothstep((fwidth(d) * 1.2 + 0.002), 0.0, d);
    } else if (shape == 8) { // warning: fills from the middle, k is how far
        let edge = smoothstep(1.0, 1.0 - soft, r) * smoothstep(0.90 - soft, 0.90, r);
        m = max(edge, smoothstep(k, k - 0.05, r) * 0.55 + step(r, 1.0) * 0.16);
    } else if (shape == 9) { // warning strip: fills along its length
        let side = max(smoothstep(0.90, 0.94, abs(p.x)), smoothstep(0.985, 0.99, abs(p.y)));
        m = max(side, step(p.y * 0.5 + 0.5, k) * 0.45 + 0.15);
    } else if (shape == 10) { // ring with two gaps, up and down; k is its width
        let gap = smoothstep(0.900, 0.913, abs(normalize(p + 0.00001).y));
        m = smoothstep(1.0, 1.0 - soft, r) * smoothstep(1.0 - k - soft, 1.0 - k, r) * (1.0 - gap);
    } else if (shape == 11) { // puddle, with a wandering edge
        let a = atan2(p.y, p.x);
        let e = 0.90 + 0.06 * sin(a * 5.0 + k * 9.0) + 0.04 * sin(a * 11.0 - k * 5.0 + globals.time);
        let bubble = smoothstep(0.55, 0.9, noise(p * 5.0 + vec2<f32>(k * 20.0, globals.time * 0.7)));
        m = smoothstep(e, e - 0.05, r) * (0.60 + 0.35 * smoothstep(e - 0.2, e, r) + 0.4 * bubble);
    } else if (shape == 12) { // lightning along y
        let j = noise(vec2<f32>(p.y * 5.0 + k * 40.0, globals.time * 22.0)) - 0.5;
        let j2 = noise(vec2<f32>(p.y * 14.0 + k * 11.0, globals.time * 31.0)) - 0.5;
        let x = abs(p.x + (j * 1.3 + j2 * 0.5) * (1.0 - p.y * p.y));
        m = smoothstep(0.10, 0.0, x) * 1.5 + smoothstep(0.55, 0.0, x) * 0.35;
    } else if (shape == 13) { // ribbon: bright where it begins, along y
        let x = 1.0 - abs(p.x);
        m = x * x * smoothstep(0.0, 1.0, p.y * 0.5 + 0.5);
    } else if (shape == 14) { // a shaft of light, with dust that drifts through it
        let x = max(1.0 - abs(p.x), 0.0);
        let dust = noise(vec2<f32>(p.x * 3.0 + k * 17.0, p.y * 1.5 - globals.time * 0.12)) * 0.6 + noise(vec2<f32>(p.x * 9.0 - globals.time * 0.1, p.y * 4.0 + k)) * 0.4;
        m = x * x * smoothstep(-1.0, -0.2, p.y) * smoothstep(1.0, 0.5, p.y) * (0.45 + 0.9 * dust);
    } else if (shape == 15) { // a mark on the ground with a torn edge, k makes each one different
        let a = atan2(p.y, p.x);
        let torn = noise(vec2<f32>(a * 3.0 + k * 31.0, r * 3.0 + k * 7.0)) * 0.30 + noise(p * 7.0 + k * 19.0) * 0.30;
        m = smoothstep(0.95, 0.45, r + torn);
    } else if (shape == 16) { // soft shade under a thing
        let f = max(1.0 - r * r, 0.0);
        m = f * f;
    } else { // arrow head, pointing up
        let d = max(abs(p.x) * 1.1 + p.y * 0.75 - 0.62, -p.y - 0.55 + abs(p.x) * 0.55);
        m = smoothstep((fwidth(d) * 1.2 + 0.002), 0.0, d);
    }
    return vec4<f32>(in.color.rgb * m, in.color.a * m);
}
