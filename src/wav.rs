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
