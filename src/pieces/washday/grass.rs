//! Where the grass stands.
use lull::noise::{noise, smoothstep};
use lull::synth::Random;
use lull::washday_cloth::{Cut, SHEETS};

/// Of each stem: where it is rooted, how tall and wide it is, which way and how far it leans, a
/// number of its own, and whether it bears seed.
pub const FLOATS: usize = 8;
pub type Stem = [f32; FLOATS];

/// Farthest first.
pub fn stems() -> Vec<Stem> {
    let mut random = Random::new(20);
    let mut stems: Vec<Stem> = vec![];
    let mut stand = |random: &mut Random, x: f32, z: f32, tall: f32, wide: f32, seed: bool| {
        let lean = random.range(0.05, 0.55) * if seed { 0.55 } else { 1. };
        stems.push([
            x,
            z,
            tall,
            wide,
            random.range(0., std::f32::consts::TAU),
            lean,
            random.share(),
            seed as u8 as f32,
        ]);
    };
    // The yard, as thick in the picture far off as near.
    for _ in 0..15000 {
        let z = 1. / (1. - 0.97 * random.share()).powf(0.95);
        let x = z * random.range(-1.02, 1.02);
        let clump = noise(x * 1.7 + 40., z * 1.7);
        let worn = smoothstep(0.25, 0.9, (z - 3.9 - 0.1 * x).abs());
        let rank = smoothstep(0.50, 0.85, noise(x * 0.55 + 9., z * 0.42)) * smoothstep(2.9, 4.6, z);
        let tall =
            random.range(0.10, 0.27) * (0.55 + 0.9 * clump + 1.1 * rank) * (0.6 + 0.4 * worn);
        let wide = random.range(0.0028, 0.0055) * (1. + 0.09 * z);
        stand(&mut random, x, z, tall, wide, false);
        if random.share() < 0.035 * smoothstep(0.45, 0.7, clump) * worn {
            let tall = random.range(0.30, 0.52);
            stand(&mut random, x, z, tall, 0.0032, true);
        }
    }
    // Nobody mows behind the near line, and the light comes through what has grown there.
    for _ in 0..150 {
        let x = random.range(-3.2, 0.5);
        let z = SHEETS[0].depth(x) + random.range(0.18, 0.85);
        let clump = noise(x * 1.9 + 7., 3.3);
        if clump > 0.36 {
            let (tall, wide) = (
                random.range(0.62, 1.02) * (0.7 + 0.5 * clump),
                random.range(0.0045, 0.0085),
            );
            let seed = random.share() < 0.5;
            stand(&mut random, x, z, tall, wide, seed);
        }
    }
    for _ in 0..46 {
        let x = random.range(0.4, 3.2);
        let z = SHEETS[1].depth(x) + random.range(0.2, 0.9);
        let (tall, wide) = (random.range(0.55, 0.9), random.range(0.0032, 0.0045));
        let seed = random.share() < 0.6;
        stand(&mut random, x, z, tall, wide, seed);
    }
    // Before the eye, too near to be sharp.
    for _ in 0..150 {
        let z = random.range(0.55, 1.5);
        let across: f32 = random.range(-0.95, 0.95);
        let low = 0.20 + 0.16 * across.abs().powi(2);
        let (tall, wide) = (
            random.range(0.55, 1.15) * low * (0.7 + 0.5 * z),
            random.range(0.003, 0.006),
        );
        stand(&mut random, across * z, z, tall, wide, false);
    }
    for (across, z, tall) in [
        (-0.80, 0.95, 0.50),
        (-0.66, 1.15, 0.42),
        (-0.03, 1.10, 0.43),
        (0.03, 1.32, 0.50),
        (0.60, 1.05, 0.47),
        (0.69, 0.90, 0.56),
        (0.77, 1.25, 0.60),
        (0.33, 1.4, 0.40),
    ] {
        stand(&mut random, across * z, z, tall, 0.0034, true);
    }
    stems.sort_by(|a, b| b[1].total_cmp(&a[1]));
    stems
}

/// Those that stand between a sheet and the light.
pub fn behind(cut: &Cut, stems: &[Stem]) -> Vec<Stem> {
    stems
        .iter()
        .filter(|stem| {
            let past = stem[1] - cut.depth(stem[0]);
            let aside = stem[0] - cut.from.x;
            (0.05..1.7).contains(&past) && (-1.6..cut.wide + 0.4).contains(&aside) && stem[2] > 0.28
        })
        .copied()
        .collect()
}

/// Two triangles to each of so many parts of a stem.
pub fn strip(parts: usize) -> (Vec<f32>, Vec<u16>) {
    let (mut vertices, mut inrandoms) = (vec![], vec![]);
    for i in 0..=parts {
        let up = i as f32 / parts as f32;
        vertices.extend([-1., up, 1., up]);
        if i > 0 {
            let a = 2 * i as u16;
            inrandoms.extend([a - 2, a - 1, a, a - 1, a + 1, a]);
        }
    }
    (vertices, inrandoms)
}
