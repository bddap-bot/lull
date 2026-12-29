//! Repeatable value noise for what is made at startup.

pub fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

pub fn smooth(f: f32) -> f32 {
    f * f * (3. - 2. * f)
}

pub fn smoothstep(from: f32, to: f32, x: f32) -> f32 {
    smooth(((x - from) / (to - from)).clamp(0., 1.))
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1. - t) + b * t
}

/// In 0..1, one cell to a unit.
pub fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (u, v) = (smooth(x - x.floor()), smooth(y - y.floor()));
    mix(
        mix(hash(i, j), hash(i + 1, j), u),
        mix(hash(i, j + 1), hash(i + 1, j + 1), u),
        v,
    )
}

/// In 0..1, each octave turned and near twice as fine as the last.
pub fn fractal(x: f32, y: f32, octaves: usize) -> f32 {
    let (mut p, mut sum, mut weight) = ([x, y], 0., 0.5);
    let mut total = 0.;
    for _ in 0..octaves {
        sum += weight * noise(p[0], p[1]);
        total += weight;
        p = [p[0] * 1.6 - p[1] * 1.2 + 3.1, p[0] * 1.2 + p[1] * 1.6 + 3.1];
        weight *= 0.5;
    }
    sum / total
}

/// Four fields of noise that repeat, for the shaders to look up.
pub fn grain() -> Vec<u8> {
    (0..256 * 256 * 4)
        .map(|i| (hash(i % 1024 + 5000, i / 1024) * 255.) as u8)
        .collect()
}
