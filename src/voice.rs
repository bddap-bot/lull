use std::future::Future;

/// One of the sounds a piece is made of.
pub trait Voiced: Copy + PartialEq + Send + 'static {
    /// Whether it sounds all the while, its end running into its beginning.
    fn goes_round(self) -> bool;
    /// Makes it as a WAV file, resting often.
    fn sound(self, rate: u32) -> impl Future<Output = Vec<u8>> + Send;
}

/// Something heard now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue<V> {
    pub voice: V,
    pub volume: f32,
}
