use std::f64::consts::TAU;

pub const RADIUS_METRES: f64 = 8000.;
pub const GRAVITY: f64 = 9.81;

pub fn angular_speed() -> f64 {
    (GRAVITY / RADIUS_METRES).sqrt()
}

pub fn pressure_ratio(height: f64) -> f64 {
    let r = RADIUS_METRES;
    (-angular_speed().powi(2) * (2. * r * height - height * height) / (2. * 287. * 288.)).exp()
}

pub fn phases(t: f64) -> [f32; 4] {
    [
        (GRAVITY * 9_f64.hypot(21.) / 100.).sqrt(),
        (GRAVITY * 17_f64.hypot(37.) / 100.).sqrt(),
        0.1177,
        0.04313,
    ]
    .map(|speed| (t * speed).rem_euclid(TAU) as f32)
}

pub fn swell(t: f64) -> f64 {
    0.5 + 0.23 * (t * 0.1177).sin() + 0.17 * (t * 0.04313 + 1.7).sin()
}

#[derive(Default)]
pub struct Washes {
    next: f64,
    serial: u64,
}

impl Washes {
    pub fn advance(&mut self, t: f64) -> Option<(usize, f32)> {
        if t < self.next {
            return None;
        }
        self.serial = self.serial.wrapping_add(1);
        let hash = self.serial.wrapping_mul(0x9e3779b97f4a7c15);
        self.next = t + 3.7 + ((hash >> 32) & 65535) as f64 / 65535. * 1.9;
        Some((
            (hash >> 61) as usize,
            (2.1 * (0.31 + 0.24 * swell(t))) as f32,
        ))
    }
}

pub fn wash(seed: u32) -> Vec<u8> {
    let rate = 24000u32;
    let count = rate * 10;
    let mut wav = Vec::with_capacity(44 + count as usize * 4);
    wav.extend(b"RIFF");
    wav.extend((36 + count * 4).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(rate.to_le_bytes());
    wav.extend((rate * 4).to_le_bytes());
    wav.extend([4, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend((count * 4).to_le_bytes());
    let mut rng = seed.wrapping_add(17);
    let mut low = [0.; 2];
    let mut mid = [0.; 2];
    for i in 0..count {
        let t = i as f64 / rate as f64;
        let envelope = (std::f64::consts::PI * t / 10.).sin().powi(2);
        for channel in 0..2 {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            let noise = rng as f64 / u32::MAX as f64 * 2. - 1.;
            low[channel] += 0.014 * (noise - low[channel]);
            mid[channel] += 0.23 * (noise - mid[channel]);
            let ripples = 0.7 + 0.3 * (t * (4.3 + seed as f64 * 0.13) + channel as f64).sin();
            let bubble_t = (t + seed as f64 * 0.71 + channel as f64 * 0.13)
                .rem_euclid(1.31 + seed as f64 * 0.07);
            let bubble = (TAU * (740. * bubble_t - 180. * bubble_t * bubble_t)).sin()
                * (-bubble_t * 23.).exp()
                * (1. - (-bubble_t * 180.).exp());
            let sample =
                envelope * (low[channel] * 1.05 + mid[channel] * ripples * 0.14 + bubble * 0.025);
            wav.extend(((sample.clamp(-0.95, 0.95) * i16::MAX as f64) as i16).to_le_bytes());
        }
    }
    wav
}

fn hash_grid(x: i32, y: i32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    (n ^ (n >> 16)) as f32 / u32::MAX as f32
}

fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let smooth = |f: f32| f * f * (3. - 2. * f);
    let (u, v) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let mix = |a, b, t| a * (1. - t) + b * t;
    mix(
        mix(hash_grid(i, j), hash_grid(i + 1, j), u),
        mix(hash_grid(i, j + 1), hash_grid(i + 1, j + 1), u),
        v,
    )
}

fn unwrapped_relief(x: f32, z: f32) -> f32 {
    let mut p = [x * 0.21, z * 0.21];
    let mut value = 0.;
    let mut weight = 0.5;
    for _ in 0..4 {
        value += weight * noise(p[0], p[1]);
        p = [p[0] * 1.6 - p[1] * 1.2 + 3.1, p[0] * 1.2 + p[1] * 1.6 + 3.1];
        weight *= 0.5;
    }
    let bend = 2.8 * (z * 0.095).sin() + 1.8 * (z * 0.23 + 0.8).sin();
    let bank = (((x - bend).abs() - 1.1) / 3.4).clamp(0., 1.);
    let near =
        (value * 1.5 + 0.13 * noise(x * 0.65, z * 0.65)) * bank * bank * (3. - 2. * bank) - 0.22;
    let continent = noise(x * 0.026, z * 0.026) * 0.7 + noise(x * 0.061 + 18., z * 0.061) * 0.3;
    let far = (continent - 0.44) * 3.2;
    let blend = ((z - 14.) / 34.).clamp(0., 1.);
    near * (1. - blend) + far * blend
}

pub fn relief(x: f32, z: f32) -> f32 {
    let half = (RADIUS_METRES / 100.) as f32 * std::f32::consts::PI;
    let u = ((x.abs() / half - 0.65) / 0.35).clamp(0., 1.);
    let blend = u * u * (3. - 2. * u) * 0.5;
    unwrapped_relief(x, z) * (1. - blend) + unwrapped_relief(x - x.signum() * 2. * half, z) * blend
}

pub fn terrain_pixels() -> Vec<u8> {
    let mut pixels = Vec::with_capacity(2048 * 2048 * 4);
    for z in 0..2048 {
        for x in 0..2048 {
            let h = relief(
                ((x as f32 + 0.5) / 2048. - 0.5)
                    * (RADIUS_METRES / 100.) as f32
                    * std::f32::consts::TAU,
                (z as f32 + 0.5) * 0.25 - 256.,
            );
            let encoded = ((h + 0.25) * 0.5 * 65535.).round() as u16;
            pixels.extend([(encoded >> 8) as u8, encoded as u8, 0, 255]);
        }
    }
    pixels
}

pub fn grain_pixels() -> Vec<u8> {
    (0..256 * 256)
        .flat_map(|i| {
            let n = (hash_grid(i % 256, i / 256) * 255.) as u8;
            [n, n, n, 255]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terrain_joins_around_the_whole_world_and_the_eye_is_above_it() {
        let half = (RADIUS_METRES / 100.) as f32 * std::f32::consts::PI;
        for z in -256..256 {
            assert!((relief(-half, z as f32) - relief(half, z as f32)).abs() < 0.0001);
        }
        for i in 0..100 {
            let x = -3.56 + i as f32 * 0.0012;
            let water = 80. - (80_f32.powi(2) - x * x).sqrt();
            assert!(water + relief(x, -8.).max(0.) < 0.328);
        }
    }
    #[test]
    fn rotating_air_column_and_surface_gravity() {
        assert!((angular_speed().powi(2) * RADIUS_METRES - 9.81).abs() < 1e-10);
        assert!((TAU / angular_speed() - 179.4).abs() < 0.1);
        assert_eq!(pressure_ratio(0.), 1.);
        assert!((pressure_ratio(8000.) - 0.6221).abs() < 0.001);
    }
    #[test]
    fn hours_keep_bounded_phases_and_irregular_washes() {
        let mut washes = Washes::default();
        let mut times = Vec::new();
        let mut seen = [false; 8];
        assert_ne!(phases(0.), phases(1.));
        for i in 0..60 * 60 * 6 * 10 {
            let t = i as f64 * 0.1;
            assert!(phases(t)
                .iter()
                .all(|v| v.is_finite() && *v >= 0. && *v <= TAU as f32));
            if let Some((index, gain)) = washes.advance(t) {
                assert!(index < 8 && gain > 0.6 && gain < 1.2);
                seen[index] = true;
                times.push(t);
            }
        }
        assert!(seen.into_iter().all(|x| x));
        let gaps: Vec<_> = times.windows(2).map(|p| p[1] - p[0]).collect();
        assert!(gaps.iter().all(|g| *g >= 3.7 && *g < 5.7));
        assert!(gaps.iter().any(|g| *g < 4.) && gaps.iter().any(|g| *g > 5.4));
    }
    #[test]
    fn washes_have_silent_ends_and_headroom() {
        for seed in 0..8 {
            let wav = wash(seed);
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 24000);
            assert_eq!(
                u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize,
                wav.len() - 44
            );
            let samples: Vec<_> = wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|x| i16::from_le_bytes([x[0], x[1]]))
                .collect();
            let rms = (samples
                .iter()
                .map(|s| (*s as f64 / 32767.).powi(2))
                .sum::<f64>()
                / samples.len() as f64)
                .sqrt();
            assert!(rms > 0.02 && rms < 0.15);
            assert_eq!(&samples[..2], &[0, 0]);
            assert_eq!(&samples[samples.len() - 2..], &[0, 0]);
            assert!(samples.iter().map(|s| s.unsigned_abs()).max().unwrap() < 20000);
        }
    }
}
