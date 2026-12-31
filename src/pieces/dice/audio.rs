use std::f64::consts::TAU;

/// Resting often.
pub async fn soundscape() -> Vec<u8> {
    let rate = 24000u32;
    let seconds = 96;
    let count = rate as usize * seconds;
    let mut frames = Vec::with_capacity(count);
    for i in 0..count {
        if i % 2048 == 0 {
            crate::rest().await;
        }
        let phase = i as f64 / count as f64;
        let mut stereo = [0.; 2];
        for (voice, cycles) in [10560., 15840., 21139., 26400., 31651.].iter().enumerate() {
            let k = voice as f64;
            let breath = (0.5 + 0.5 * (TAU * (phase * (3. + k) + k * 0.17)).sin()).powi(3);
            let fundamental =
                (TAU * (cycles * phase) + 0.32 * (TAU * (phase * 2. + k * 0.2)).sin()).sin();
            let glass = (TAU * ((cycles * 2. + 17.) * phase)).sin() * 0.14;
            let sample = (fundamental + glass) * (0.0025 + breath * 0.010);
            let pan = 0.35 * (TAU * (phase + k * 0.2)).sin();
            stereo[0] += sample * (0.7 - pan);
            stereo[1] += sample * (0.7 + pan);
        }
        frames.push(stereo.map(|sample| (sample * 12.) as f32));
    }
    crate::wav_slowly(&frames, rate).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    #[test]
    fn sound_is_quiet_stereo_and_periodic_at_the_seam() {
        let mut making = std::pin::pin!(soundscape());
        let mut context = Context::from_waker(Waker::noop());
        let wav = loop {
            if let Poll::Ready(wav) = making.as_mut().poll(&mut context) {
                break wav;
            }
        };
        let samples: Vec<i16> = wav[44..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|v| i16::from_le_bytes([v[0], v[1]]))
            .collect();
        let peak = samples.iter().map(|x| x.unsigned_abs()).max().unwrap();
        assert!(peak > 3000 && peak < 30000);
        let rms = (samples
            .iter()
            .map(|x| (*x as f64 / i16::MAX as f64).powi(2))
            .sum::<f64>()
            / samples.len() as f64)
            .sqrt();
        println!(
            "dice source: peak {:.2} dBFS, RMS {:.2} dBFS",
            20. * (peak as f64 / i16::MAX as f64).log10(),
            20. * rms.log10()
        );
        assert!(rms > 0.06 && rms < 0.18);
        for channel in 0..2 {
            let seam =
                (samples[channel] as i32 - samples[samples.len() - 2 + channel] as i32).abs();
            assert!(seam < 2160, "seam step {seam}");
        }
    }
}
