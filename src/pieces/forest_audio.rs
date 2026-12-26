use std::f32::consts::TAU;

pub const RATE: u32 = 22050;
const SECONDS: usize = 48;
const LEVEL: f32 = 4.4;

pub fn forest_samples() -> Vec<[f32; 2]> {
    let n = RATE as usize * SECONDS;
    let overlap = RATE as usize * 2;
    let mut result = Vec::with_capacity(n + overlap);
    let mut state = 0x7123abcdu32;
    let mut low = [0.0f32; 2];
    let mut water = [0.0f32; 2];
    for i in 0..n + overlap {
        let t = i as f32 / RATE as f32;
        let mut frame = [0.0; 2];
        for ch in 0..2 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let noise = (state as f64 / u32::MAX as f64 * 2.0 - 1.0) as f32;
            low[ch] += 0.007 * (noise - low[ch]);
            water[ch] += 0.18 * (noise - water[ch]);
            let gust = 0.65 + 0.24 * (TAU * t / 16.0 + ch as f32 * 0.3).sin();
            let flow = 0.75 + 0.12 * (TAU * t / 6.0).sin();
            let mut drops = 0.0;
            for k in 0..5 {
                let period = 1.6 + k as f32 * 0.8;
                let age = (t + k as f32 * 0.39 + ch as f32 * 0.08) % period;
                drops += (TAU * (310.0 + 139.0 * k as f32) * age + 22.0 * (-age * 8.0).exp()).sin()
                    * (-age * 18.0).exp()
                    * 0.012;
            }
            frame[ch] = LEVEL * (low[ch] * gust * 0.65 + water[ch] * flow * 0.13 + drops);
        }
        result.push(frame);
    }
    for i in 0..overlap {
        let a = i as f32 / overlap as f32;
        let tail = result[n + i];
        for (head, end) in result[i].iter_mut().zip(tail) {
            *head = end * (1.0 - a) + *head * a;
        }
    }
    result.truncate(n);
    result
}

pub fn forest_wav() -> Vec<u8> {
    let samples = forest_samples();
    let bytes = (samples.len() * 4) as u32;
    let mut wav = Vec::with_capacity(bytes as usize + 44);
    wav.extend(b"RIFF");
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 4).to_le_bytes());
    wav.extend(4u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for frame in samples {
        for sample in frame {
            wav.extend(((sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes());
        }
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stereo_loop_has_bounded_levels_and_seam() {
        let s = forest_samples();
        assert_eq!(s.len(), RATE as usize * SECONDS);
        let peak = s.iter().flatten().map(|x| x.abs()).fold(0.0, f32::max);
        let rms = (s.iter().flatten().map(|x| x * x).sum::<f32>() / (s.len() * 2) as f32).sqrt();
        assert!(peak < 0.9 && rms > 0.08 && rms < 0.16, "{peak} {rms}");
        for (first, last) in s[0].iter().zip(s[s.len() - 1]) {
            assert!((first - last).abs() < 0.035 * LEVEL);
        }
        assert_ne!(s[100][0], s[100][1]);
        let wav = forest_wav();
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), RATE);
        assert_eq!(
            u32::from_le_bytes(wav[28..32].try_into().unwrap()),
            RATE * 4
        );
        assert_eq!(u16::from_le_bytes(wav[22..24].try_into().unwrap()), 2);
        assert_eq!(u16::from_le_bytes(wav[34..36].try_into().unwrap()), 16);
        assert_eq!(wav.len(), 44 + s.len() * 4);
    }
}
