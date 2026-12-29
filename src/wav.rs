/// Stereo sound as a 16-bit WAV file.
pub fn wav(frames: &[[f32; 2]], rate: u32) -> Vec<u8> {
    let bytes = (frames.len() * 4) as u32;
    let mut wav = Vec::with_capacity(bytes as usize + 44);
    wav.extend(b"RIFF");
    wav.extend((bytes + 36).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(rate.to_le_bytes());
    wav.extend((rate * 4).to_le_bytes());
    wav.extend([4, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for sample in frames.iter().flatten() {
        wav.extend(((sample.clamp(-1., 1.) * i16::MAX as f32) as i16).to_le_bytes());
    }
    wav
}

/// The same file, resting often.
pub async fn wav_slowly(frames: &[[f32; 2]], rate: u32) -> Vec<u8> {
    const HEADER: usize = 44;
    let mut file = wav(&[], rate);
    file.reserve(frames.len() * 4);
    for part in frames.chunks(4096) {
        crate::rest::rest().await;
        file.extend(&wav(part, rate)[HEADER..]);
    }
    let bytes = (file.len() - HEADER) as u32;
    file[4..8].copy_from_slice(&(bytes + 36).to_le_bytes());
    file[HEADER - 4..HEADER].copy_from_slice(&bytes.to_le_bytes());
    file
}

#[cfg(test)]
#[test]
fn a_file_made_slowly_is_the_same_file() {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    let frames: Vec<[f32; 2]> = (0..10_000).map(|i| [i as f32 / 1e4, -0.5]).collect();
    let mut making = std::pin::pin!(wav_slowly(&frames, 48000));
    let mut context = Context::from_waker(Waker::noop());
    let slow = loop {
        if let Poll::Ready(file) = making.as_mut().poll(&mut context) {
            break file;
        }
    };
    assert_eq!(slow, wav(&frames, 48000));
}
