//! What is heard in the forest: loops of wind and water that never stop, and details that are made
//! anew each time one happens.
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::task::Poll;

type Frame = [f32; 2];

/// One of the slow waves that add up to gusts.
#[derive(Clone, Copy)]
pub struct Beat {
    /// In an hour, so that the wind comes round when the shaders' clock does.
    pub turns: u32,
    pub strength: f32,
    pub phase: f32,
}
const fn beat(turns: u32, strength: f32, phase: f32) -> Beat {
    Beat {
        turns,
        strength,
        phase,
    }
}
/// Together they leave long lulls.
pub const BEATS: [Beat; 4] = [
    beat(53, 0.15, 3.6),
    beat(101, 0.13, 1.1),
    beat(173, 0.12, 5.2),
    beat(337, 0.06, 0.4),
];
/// The wind between gusts and lulls.
pub const CALM: f32 = 0.48;

/// How hard the wind blows, from still to one.
pub fn gust(seconds: f64) -> f32 {
    let wave = |beat: Beat| {
        let turned = (seconds / 3600. * beat.turns as f64).fract() as f32;
        beat.strength * (TAU * turned + beat.phase).cos()
    };
    CALM + BEATS.into_iter().map(wave).sum::<f32>()
}

/// Lets whoever waits for a sound do something else before more of it is made.
async fn rest() {
    let mut rested = false;
    std::future::poll_fn(|_| {
        if std::mem::replace(&mut rested, true) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    })
    .await
}
/// Samples made between two rests.
const SPELL: usize = 2048;

struct Random(u32);
impl Random {
    fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(2654435769) ^ 0x7123_abcd | 1)
    }
    /// From zero to one.
    fn share(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.share()
    }
    fn count(&mut self, low: usize, high: usize) -> usize {
        low + (self.share() * (high + 1 - low) as f32) as usize
    }
    fn noise(&mut self) -> f32 {
        self.range(-1., 1.)
    }
}

/// Lets the sound about a pitch through.
#[derive(Clone, Copy, Default)]
struct Band {
    gain: f32,
    damping: f32,
    held: [f32; 2],
}
impl Band {
    fn tune(&mut self, pitch: f32, sharpness: f32, rate: f32) {
        self.gain = (PI * (pitch / rate).min(0.45)).tan();
        self.damping = 1. / sharpness;
    }
    /// What lies below the pitch, and what lies about it.
    fn pass(&mut self, x: f32) -> (f32, f32) {
        let [band, low] = self.held;
        let open = 1. / (1. + self.gain * (self.gain + self.damping));
        let over = x - low;
        let about = open * (band + self.gain * over);
        let below = low + self.gain * about;
        self.held = [2. * about - band, 2. * below - low];
        (below, self.damping * about)
    }
}

/// How loud a sound from some way aside is in each ear, from fully left at -1 to right at 1.
fn ears(aside: f32) -> Frame {
    let (right, left) = ((aside.clamp(-1., 1.) + 1.) * 0.5 * FRAC_PI_2).sin_cos();
    [left, right]
}

/// Eases from zero to one.
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn silence(seconds: f32, rate: f32) -> Vec<Frame> {
    vec![[0.; 2]; (seconds * rate) as usize]
}

fn loudness(frames: &[Frame]) -> f32 {
    let power: f32 = frames.iter().flatten().map(|x| x * x).sum();
    (power / (frames.len() * 2) as f32).sqrt()
}

fn peak(frames: &[Frame]) -> f32 {
    frames
        .iter()
        .flatten()
        .fold(0., |most, x| most.max(x.abs()))
}

fn scale(frames: &mut [Frame], by: f32) {
    frames.iter_mut().flatten().for_each(|x| *x *= by);
}

struct Wave {
    turns: f32,
    phase: f32,
    share: f32,
}
/// A slow waver about zero that comes round with its loop.
struct Waver([Wave; 5]);
impl Waver {
    /// Between two paces, in turns a second.
    fn new(random: &mut Random, seconds: f32, paces: (f32, f32)) -> Self {
        Self(std::array::from_fn(|_| {
            let turns = (random.range(paces.0, paces.1) * seconds).round().max(1.);
            Wave {
                turns,
                phase: random.range(0., TAU),
                share: random.range(0.6, 1.),
            }
        }))
    }
    fn at(&self, turned: f32) -> f32 {
        let wave =
            |wave: &Wave| wave.share * (TAU * (wave.turns * turned).fract() + wave.phase).sin();
        self.0.iter().map(wave).sum::<f32>() * 0.4
    }
}

/// A part of the wind's voice.
struct Part {
    pitch: f32,
    sharpness: f32,
    share: f32,
}
const fn part(pitch: f32, sharpness: f32, share: f32) -> Part {
    Part {
        pitch,
        sharpness,
        share,
    }
}

async fn noise(random: &mut Random, count: usize) -> Vec<f32> {
    let mut noise = Vec::with_capacity(count);
    while noise.len() < count {
        let more = SPELL.min(count - noise.len());
        noise.extend((0..more).map(|_| random.noise()));
        rest().await;
    }
    noise
}

/// Air moving through boughs, or water over stones, for as long as its loop lasts. Each part wavers by itself, and
/// rises in pitch as it swells: that tells a wind from a hiss, and a gust from a breaking wave.
async fn wind(
    rate: f32,
    seconds: f32,
    seed: u32,
    parts: &[Part],
    restless: f32,
    aside: f32,
) -> Vec<Frame> {
    const BLOCK: usize = 64;
    let mut random = Random::new(seed);
    let mut heard = silence(seconds, rate);
    let count = heard.len();
    let sides = ears(aside);
    for part in parts {
        let swell = Waver::new(&mut random, seconds, (0.1, 1.5));
        let bend = Waver::new(&mut random, seconds, (0.05, 0.35));
        let middle = noise(&mut random, count).await;
        for (ear, side) in sides.into_iter().enumerate() {
            let own = noise(&mut random, count).await;
            let mut band = Band::default();
            let mut level = 0.;
            // The filter first hears the end of the loop, so the loop runs on into its beginning.
            let before = (rate as usize / 2).next_multiple_of(BLOCK);
            for i in 0..before + count {
                if i % SPELL == 0 {
                    rest().await;
                }
                let at = (i + count - before) % count;
                if i % BLOCK == 0 {
                    let turned = at as f32 / count as f32;
                    let swelling = restless * swell.at(turned);
                    let pitch = part.pitch * (0.3 * bend.at(turned) + 0.5 * swelling).exp2();
                    band.tune(pitch, part.sharpness, rate);
                    level = part.share * side * swelling.exp();
                }
                let (_, about) = band.pass(0.6 * middle[at] + 0.8 * own[at]);
                if i >= before {
                    heard[at][ear] += level * about;
                }
            }
        }
    }
    heard
}

/// How bubbles are strewn: how many, their radii in millimeters, and how far aside they burst.
struct Bubbles {
    count: usize,
    radii: (f32, f32),
    aside: (f32, f32),
}
impl Bubbles {
    /// Rings each as air trapped in water does: the smaller the higher and the shorter, and rising
    /// as it nears the surface. `when` picks the moment, as a share of what is heard; what runs
    /// past the end is heard at the beginning.
    async fn ring(
        &self,
        heard: &mut [Frame],
        rate: f32,
        random: &mut Random,
        mut when: impl FnMut(&mut Random) -> f32,
    ) {
        for _ in 0..self.count {
            rest().await;
            let (least, most) = self.radii;
            let radius = least * (most / least).powf(random.share());
            let fade = 130. / radius + 228. * radius.powf(-1.5);
            let pitch = 3000. / radius;
            let rise = if random.share() < 0.4 {
                random.range(0.02, 0.12) * fade
            } else {
                0.
            };
            let loud = (radius / most).powf(0.3) * random.share().powi(3);
            let sides = ears(random.range(self.aside.0, self.aside.1));
            let first = (when(random) * heard.len() as f32) as usize;
            let (mut turn, mut level) = (0f32, loud);
            let kept = (-fade / rate).exp();
            let count = (5.5 / fade * rate) as usize;
            let soft = 0.0015 * rate;
            for i in 0..count {
                let step = pitch / rate * (1. + rise * i as f32 / rate);
                turn = (turn + step).fract();
                let sample = level * (i as f32 / soft).min(1.) * (TAU * turn).sin();
                let at = (first + i) % heard.len();
                heard[at][0] += sides[0] * sample;
                heard[at][1] += sides[1] * sample;
                level *= kept;
            }
        }
    }
}

/// How loud the stream's bubbles are.
const BABBLE: f32 = 0.09;

/// Loudness of a layer's file, and the most that its peaks reach.
const FULL: f32 = 0.074;
const HIGHEST: f32 = 0.255;

/// Seconds by which a gust reaches the wood on the left before the ear, and the right one after.
const LEAD: f64 = 2.5;

/// A part of the soundscape that never stops.
#[derive(Clone, Copy, Debug)]
pub enum Layer {
    DeepWind,
    /// Spruces.
    LeftWood,
    /// Deeper firs.
    RightWood,
    Needles,
    /// The stream without its bubbles, any of which would be known again when a loop comes round.
    Rush,
}
pub const LAYERS: [Layer; 5] = [
    Layer::DeepWind,
    Layer::LeftWood,
    Layer::RightWood,
    Layer::Needles,
    Layer::Rush,
];
impl Layer {
    /// A WAV file that loops without a seam when played at the rate it is made for. No two last
    /// equally long, so they never fall in with each other the same way.
    pub async fn sound(self, rate: u32) -> Vec<u8> {
        let mut frames = self.frames(rate as f32).await;
        let by = FULL / loudness(&frames);
        rest().await;
        // Noise hides that its peaks are rounded off.
        for x in frames.iter_mut().flatten() {
            *x = HIGHEST * (*x * by / HIGHEST).tanh();
        }
        rest().await;
        crate::wav(&frames, rate)
    }

    async fn frames(self, rate: f32) -> Vec<Frame> {
        match self {
            Self::DeepWind => {
                let parts = [part(110., 0.5, 0.6), part(190., 0.5, 1.)];
                wind(rate, 23., 11, &parts, 0., 0.).await
            }
            Self::LeftWood => {
                let parts = [
                    part(340., 1., 0.8),
                    part(620., 8., 3.),
                    part(960., 8., 1.8),
                    part(1500., 0.7, 0.1),
                ];
                wind(rate, 19., 24, &parts, 0.9, -0.55).await
            }
            Self::RightWood => {
                let parts = [
                    part(270., 1., 0.8),
                    part(470., 8., 3.),
                    part(740., 8., 1.8),
                    part(1300., 0.7, 0.1),
                ];
                wind(rate, 21., 37, &parts, 0.9, 0.55).await
            }
            Self::Needles => {
                let parts = [
                    part(1500., 0.7, 0.8),
                    part(2900., 0.7, 0.6),
                    part(5200., 0.7, 0.3),
                ];
                wind(rate, 17., 41, &parts, 0.9, -0.15).await
            }
            Self::Rush => {
                let parts = [part(1500., 0.5, 1.), part(4000., 0.5, 0.5)];
                wind(rate, 31., 53, &parts, 0.1, 0.1).await
            }
        }
    }

    /// Seconds in which it swells and falls by itself. In the loop that would be heard to come
    /// round, so none of these do when the loop does.
    fn swells(self) -> [f64; 3] {
        match self {
            Self::DeepWind => [5.2, 8.2, 13.7],
            Self::LeftWood => [5.5, 8.7, 11.2],
            Self::RightWood => [3.8, 7.9, 12.0],
            Self::Needles => [4.6, 7.8, 11.7],
            Self::Rush => [22., 55., 89.],
        }
    }

    /// How loud to play it at some moment.
    pub fn level(self, seconds: f64) -> f32 {
        let turn = |period: f64| (seconds / period * std::f64::consts::TAU).sin() as f32;
        let stray = (0.17 * self.swells().map(turn).iter().sum::<f32>()).exp();
        stray
            * match self {
                Self::DeepWind => 0.06 + 0.40 * gust(seconds),
                Self::LeftWood => 0.85 * gust(seconds + LEAD).powf(1.6),
                Self::RightWood => 0.85 * gust(seconds - LEAD).powf(1.6),
                Self::Needles => 0.15 * gust(seconds).powf(2.4),
                Self::Rush => 0.12,
            }
    }
}

/// Something small that happens in the forest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Detail {
    /// The stream babbles for a while. The next comes before it ends.
    Babble,
    /// The stream swallows air under its bank.
    Gurgle,
    /// Shelf ice settles as the water below it moves.
    Ice,
    /// A bough lets its snow go.
    SnowFall,
    /// Frost splits wood, far off.
    Crack,
    /// An owl calls across the valley, or its mate from the other side.
    Owl { mate: bool },
    /// A hoof falls some way aside, in snow or in water.
    Hoof { aside: f32, wet: bool },
}

/// A delay that lets every pitch through alike but scatters it in time.
struct Scatter {
    line: Vec<f32>,
    at: usize,
}
impl Scatter {
    fn new(seconds: f32, rate: f32) -> Self {
        Self {
            line: vec![0.; (seconds * rate) as usize],
            at: 0,
        }
    }
    fn pass(&mut self, x: f32) -> f32 {
        let late = self.line[self.at];
        let kept = x + 0.62 * late;
        self.line[self.at] = kept;
        self.at = (self.at + 1) % self.line.len();
        late - 0.62 * kept
    }
}

/// How trunks and snow answer, for as long as the sound lasts: a dull, scattered tail.
async fn woods(heard: &mut [Frame], rate: f32, near: f32, far: f32, lasting: f32) {
    const PATHS: [f32; 6] = [0.0437, 0.0571, 0.0713, 0.0859, 0.1013, 0.1191];
    let mut scatter = [0.0047, 0.0083, 0.0131, 0.0193].map(|path| Scatter::new(path, rate));
    let mut lines = PATHS.map(|path| vec![0f32; (path * rate) as usize]);
    let kept = PATHS.map(|path| (-6.9 * path / lasting).exp());
    let dull = 1. - (-TAU * 1300. / rate).exp();
    let mut soft = [0f32; 6];
    let mut at = [0; 6];
    for (i, frame) in heard.iter_mut().enumerate() {
        if i % SPELL == 0 {
            rest().await;
        }
        let strewn = scatter
            .iter_mut()
            .fold(0.5 * (frame[0] + frame[1]), |x, scatter| scatter.pass(x));
        let out: [f32; 6] = std::array::from_fn(|k| lines[k][at[k]]);
        let shared = out.iter().sum::<f32>() / 3.;
        for k in 0..6 {
            soft[k] += dull * (kept[k] * (out[k] - shared) - soft[k]);
            lines[k][at[k]] = strewn + soft[k];
            at[k] += 1;
            if at[k] == lines[k].len() {
                at[k] = 0;
            }
        }
        for ear in 0..2 {
            let tail = out[ear] - out[ear + 2] + out[ear + 4];
            frame[ear] = near * frame[ear] + 0.5 * far * tail;
        }
    }
}

struct Tone {
    pitch: f32,
    lasting: f32,
    loud: f32,
}

/// Struck wood or ice: tones that each fade at their own pace, from some moment on.
fn knock(heard: &mut [Frame], rate: f32, at: f32, sides: Frame, tones: &[Tone]) {
    let first = (at * rate) as usize;
    for &Tone {
        pitch,
        lasting,
        loud,
    } in tones
    {
        let count = (6. * lasting * rate) as usize;
        for (i, out) in heard.iter_mut().skip(first).take(count).enumerate() {
            let t = i as f32 / rate;
            let level = loud * (-t / lasting).exp() * (t / 0.0012).min(1.);
            let sample = level * (TAU * pitch * t).sin();
            out[0] += sides[0] * sample;
            out[1] += sides[1] * sample;
        }
    }
}

/// Noise about a pitch, both of which `shape` gives over time as pitch and loudness.
async fn breath(
    heard: &mut [Frame],
    rate: f32,
    random: &mut Random,
    sides: Frame,
    sharpness: f32,
    shape: impl Fn(f32) -> (f32, f32),
) {
    let mut bands = [Band::default(); 2];
    let mut level = 0.;
    for (i, out) in heard.iter_mut().enumerate() {
        if i % SPELL == 0 {
            rest().await;
        }
        if i % 32 == 0 {
            let (pitch, loud) = shape(i as f32 / rate);
            level = loud;
            bands
                .iter_mut()
                .for_each(|b| b.tune(pitch, sharpness, rate));
        }
        let middle = random.noise();
        for (ear, band) in bands.iter_mut().enumerate() {
            let about = band.pass(0.7 * middle + 0.7 * random.noise()).1;
            out[ear] += sides[ear] * level * about;
        }
    }
}

/// Rises over the first seconds, and falls over the last of them.
fn swelling(t: f32, rise: f32, end: f32, fall: f32) -> f32 {
    ease(t / rise) * ease((end - t) / fall)
}

impl Detail {
    /// The sound of it as a WAV file, and how many seconds it lasts. Each seed is another one.
    pub async fn sound(self, seed: u32, rate: u32) -> (Vec<u8>, f32) {
        let frames = self.frames(seed, rate as f32).await;
        rest().await;
        let seconds = frames.len() as f32 / rate as f32;
        (crate::wav(&frames, rate), seconds)
    }

    async fn frames(self, seed: u32, rate: f32) -> Vec<Frame> {
        let mut random = Random::new(seed);
        let random = &mut random;
        let (mut heard, loud) = match self {
            Self::Babble => {
                let mut heard = silence(2.4, rate);
                let bubbles = Bubbles {
                    count: 340,
                    radii: (0.4, 4.),
                    aside: (-0.35, 0.55),
                };
                // Runs follow one another as eddies fill and spill.
                let mut run = (0., 0.);
                let when = |random: &mut Random| {
                    if random.share() < 0.05 {
                        run = (random.range(0., 0.7), random.range(0.04, 0.2));
                    }
                    if random.share() < 0.3 {
                        run.0 + run.1 * random.share()
                    } else {
                        random.range(0., 0.9)
                    }
                };
                bubbles.ring(&mut heard, rate, random, when).await;
                for (i, frame) in heard.iter_mut().enumerate() {
                    let level = swelling(i as f32 / rate, 0.9, 2.2, 0.9);
                    frame.iter_mut().for_each(|x| *x *= level);
                }
                // As loud as its bubbles make it, or each piece would be heard to begin.
                let loud = BABBLE * peak(&heard);
                (heard, loud)
            }
            Self::Gurgle => {
                let mut heard = silence(2.8, rate);
                let aside = random.range(-0.5, 0.8);
                let most = random.range(4.5, 9.);
                let bubbles = Bubbles {
                    count: random.count(14, 44),
                    radii: (most * 0.35, most),
                    aside: (aside - 0.12, aside + 0.12),
                };
                let lasting = random.range(0.12, 0.6);
                bubbles
                    .ring(&mut heard, rate, random, |random| {
                        lasting * random.share().powf(1.3)
                    })
                    .await;
                woods(&mut heard, rate, 1., 0.12, 0.5).await;
                (heard, random.range(0.06, 0.13))
            }
            Self::Ice => {
                let mut heard = silence(2.6, rate);
                let sides = ears(random.range(-0.7, 0.7));
                let mut at = 0.;
                for _ in 0..random.count(3, 9) {
                    let loud = random.share().powi(2) + 0.1;
                    let tones: [Tone; 8] = std::array::from_fn(|_| Tone {
                        pitch: random.range(1800., 6500.),
                        lasting: random.range(0.003, 0.009),
                        loud: loud * random.range(0.3, 1.),
                    });
                    knock(&mut heard, rate, at, sides, &tones);
                    at += random.share().powi(3) * 0.5 + 0.008;
                }
                woods(&mut heard, rate, 0.9, 0.3, 0.5).await;
                (heard, random.range(0.14, 0.24))
            }
            Self::SnowFall => {
                let mut heard = silence(4.5, rate);
                let aside = random.range(-0.8, 0.8);
                let slide = random.range(0.5, 0.9);
                let pitch = random.range(1100., 1700.);
                breath(&mut heard, rate, random, ears(aside), 0.6, |t| {
                    let fallen = (t / slide).min(1.4);
                    (
                        pitch * (1. - 0.45 * fallen),
                        0.35 * swelling(t, slide * 0.8, slide + 0.9, 0.8),
                    )
                })
                .await;
                for _ in 0..random.count(3, 7) {
                    let at = slide + random.share().powi(2) * 0.6;
                    let (heavy, lasting) = (random.range(0.3, 1.), random.range(0.05, 0.11));
                    let sides = ears(aside + random.range(-0.15, 0.15));
                    knock(
                        &mut heard,
                        rate,
                        at,
                        sides,
                        &[Tone {
                            pitch: random.range(55., 85.),
                            lasting,
                            loud: 0.5 * heavy,
                        }],
                    );
                    let first = (at * rate) as usize;
                    let last = first + (8. * lasting * rate) as usize;
                    breath(&mut heard[first..last], rate, random, sides, 0.6, |t| {
                        (
                            380.,
                            1.5 * heavy * (t / 0.006).min(1.) * (-t / lasting).exp(),
                        )
                    })
                    .await;
                }
                // Powder settles after.
                breath(&mut heard, rate, random, ears(aside), 0.6, |t| {
                    (2600., 0.05 * swelling(t - slide, 0.3, 2.4, 1.9))
                })
                .await;
                woods(&mut heard, rate, 0.8, 0.4, 0.9).await;
                (heard, random.range(0.2, 0.32))
            }
            Self::Crack => {
                let mut heard = silence(2.6, rate);
                let sides = ears(random.range(-0.9, 0.9));
                let body = random.range(230., 420.);
                let mut at = 0.01;
                for later in 0..random.count(1, 3) {
                    let loud = if later == 0 {
                        1.
                    } else {
                        random.range(0.2, 0.6)
                    };
                    let tones = [1f32, 1.6, 2.7, 4.1, 6.3].map(|over| Tone {
                        pitch: body * over * random.range(0.9, 1.1),
                        lasting: 0.005 / over.sqrt(),
                        loud: loud * over.powf(-0.4),
                    });
                    knock(&mut heard, rate, at, sides, &tones);
                    at += random.range(0.02, 0.2);
                }
                woods(&mut heard, rate, 0.6, 0.5, 0.9).await;
                (heard, random.range(0.12, 0.2))
            }
            Self::Owl { mate } => {
                let mut heard = silence(4.6, rate);
                let sides = ears(if mate { 0.65 } else { -0.7 });
                let pitch = if mate { 372. } else { 296. } * random.range(0.98, 1.02);
                // When each hoot begins, how long it lasts and how loud it is.
                let mut hoots = vec![
                    (0.05, 0.30, 0.75),
                    (0.62, 0.13, 0.5),
                    (0.84, 0.15, 0.6),
                    (1.38, 0.44, 1.),
                    (2.22, 0.42, 0.85),
                ];
                if random.share() < 0.4 {
                    hoots.pop();
                }
                let hurry = random.range(0.94, 1.08);
                for (at, lasting, loud) in hoots {
                    let first = (at * hurry * rate) as usize;
                    let mut turn = 0f32;
                    for i in 0..(lasting * rate) as usize {
                        let x = i as f32 / (lasting * rate);
                        turn += pitch * (0.8 + 0.2 * (PI * x.powf(0.8)).sin()) / rate;
                        turn = turn.fract();
                        let level = loud * swelling(x, 0.28, 1., 0.45);
                        let tone = (TAU * turn).sin()
                            + 0.35 * (2. * TAU * turn).sin()
                            + 0.12 * (3. * TAU * turn).sin();
                        heard[first + i][0] += sides[0] * level * tone;
                        heard[first + i][1] += sides[1] * level * tone;
                    }
                    let end = first + (lasting * rate) as usize;
                    breath(&mut heard[first..end], rate, random, sides, 3., |t| {
                        (pitch, 0.9 * loud * swelling(t / lasting, 0.2, 1., 0.4))
                    })
                    .await;
                }
                woods(&mut heard, rate, 0.7, 0.45, 1.1).await;
                (heard, random.range(0.09, 0.14))
            }
            Self::Hoof { aside, wet } => {
                let mut heard = silence(1.6, rate);
                let sides = ears(aside);
                if wet {
                    breath(&mut heard, rate, random, sides, 0.6, |t| {
                        let splash = (t / 0.03).min(1.) * (-t / 0.09).exp();
                        (1300. - 900. * t.min(0.6), 0.5 * splash)
                    })
                    .await;
                    let bubbles = Bubbles {
                        count: random.count(16, 30),
                        radii: (2., 6.),
                        aside: (aside - 0.05, aside + 0.05),
                    };
                    bubbles
                        .ring(&mut heard, rate, random, |random| {
                            0.02 + 0.28 * random.share()
                        })
                        .await;
                } else {
                    // Crusts of snow give way one after another.
                    for _ in 0..random.count(14, 22) {
                        let at = 0.25 * (random.share() + random.share()) / 2.;
                        let first = (at * rate) as usize;
                        let lasting = random.range(0.003, 0.008);
                        let last = first + (lasting * rate) as usize;
                        let pitch = random.range(1300., 3200.);
                        let loud = random.share().powi(2);
                        breath(&mut heard[first..last], rate, random, sides, 0.7, |t| {
                            (
                                pitch,
                                loud * swelling(t, lasting / 2., lasting, lasting / 2.),
                            )
                        })
                        .await;
                    }
                }
                woods(&mut heard, rate, 0.7, 0.4, 0.8).await;
                let loud = if wet { 0.10 } else { 0.07 };
                (heard, loud * random.range(0.7, 1.))
            }
        };
        rest().await;
        let count = heard.len();
        let end = 0.4 * rate;
        for (i, frame) in heard.iter_mut().enumerate().skip(count - end as usize) {
            let left = (count - 1 - i) as f32 / end;
            frame.iter_mut().for_each(|x| *x *= left * left);
        }
        let by = loud / peak(&heard);
        scale(&mut heard, by);
        heard
    }
}

/// How a detail is spread over time: the least and the most seconds until the next, the wind it
/// waits for, and what it is.
struct Habit {
    every: (f32, f32),
    wind: (f32, f32),
    detail: Detail,
}
const fn habit(every: (f32, f32), wind: (f32, f32), detail: Detail) -> Habit {
    Habit {
        every,
        wind,
        detail,
    }
}
const HABITS: [Habit; 6] = [
    habit((1., 1.25), (0., 1.), Detail::Babble),
    habit((4., 13.), (0., 1.), Detail::Gurgle),
    habit((14., 48.), (0., 0.62), Detail::Ice),
    habit((32., 90.), (0.48, 0.64), Detail::SnowFall),
    habit((90., 210.), (0., 0.5), Detail::Crack),
    habit((95., 240.), (0., 0.44), Detail::Owl { mate: false }),
];

pub struct Happenings {
    random: Random,
    next: [f64; HABITS.len()],
    answer: Option<f64>,
    now: f64,
}
impl Happenings {
    pub fn new(seed: u32) -> Self {
        Self {
            random: Random::new(seed),
            next: [0.; HABITS.len()],
            answer: None,
            now: f64::NEG_INFINITY,
        }
    }

    /// For the next detail to be like no other.
    pub fn next_seed(&mut self) -> u32 {
        (self.random.share() * 1e9) as u32
    }

    /// What happens on the way to some moment.
    pub fn advance(&mut self, seconds: f64) -> Vec<Detail> {
        let passed = seconds - std::mem::replace(&mut self.now, seconds);
        // After a pause everything would be due at once.
        if !(0. ..1.).contains(&passed) {
            self.answer = None;
            self.next =
                HABITS.map(|habit| seconds + (self.random.range(0.25, 0.8) * habit.every.1) as f64);
        }
        let mut happening = vec![];
        let wind = gust(seconds);
        for (habit, next) in HABITS.iter().zip(&mut self.next) {
            if seconds < *next {
                continue;
            }
            if !(habit.wind.0..=habit.wind.1).contains(&wind) {
                *next = seconds + self.random.range(0.5, 4.) as f64;
                continue;
            }
            *next = seconds + self.random.range(habit.every.0, habit.every.1) as f64;
            happening.push(habit.detail);
            if matches!(habit.detail, Detail::Owl { .. }) && self.random.share() < 0.5 {
                self.answer = Some(seconds + self.random.range(4.5, 8.) as f64);
            }
        }
        if self.answer.is_some_and(|at| seconds >= at) {
            self.answer = None;
            happening.push(Detail::Owl { mate: true });
        }
        happening
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

    /// Enough for what is measured here, and quick to make.
    const RATE: f32 = 11025.;
    const KINDS: [Detail; 9] = [
        Detail::Babble,
        Detail::Gurgle,
        Detail::Ice,
        Detail::SnowFall,
        Detail::Crack,
        Detail::Owl { mate: false },
        Detail::Owl { mate: true },
        Detail::Hoof {
            aside: 0.3,
            wet: true,
        },
        Detail::Hoof {
            aside: -0.3,
            wet: false,
        },
    ];

    /// Makes a sound without resting.
    fn made<T>(making: impl Future<Output = T>) -> T {
        let mut making = std::pin::pin!(making);
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        loop {
            if let Poll::Ready(made) = making.as_mut().poll(&mut context) {
                return made;
            }
        }
    }

    fn frames(wav: &[u8]) -> Vec<Frame> {
        let sample = |a, b| i16::from_le_bytes([a, b]) as f32 / i16::MAX as f32;
        let frame = |&[a, b, c, d]: &[u8; 4]| [sample(a, b), sample(c, d)];
        wav[44..].as_chunks::<4>().0.iter().map(frame).collect()
    }

    #[test]
    fn gusts_keep_no_time_and_come_round_with_the_hour() {
        let at = |i: usize| gust(i as f64 * 0.5) - CALM;
        let hour: Vec<f32> = (0..7200).map(at).collect();
        assert!(hour.iter().all(|wind| (0. ..=1.).contains(&(CALM + wind))));
        assert!((0..100).all(|i| (at(i) - at(7200 + i)).abs() < 1e-3));
        let likeness =
            |lag: usize| -> f32 { (0..7200).map(|i| hour[i] * hour[(i + lag) % 7200]).sum() };
        let itself = likeness(0);
        for lag in 40..1200 {
            let like = likeness(lag) / itself;
            assert!(like < 0.78, "{like} like itself {} s on", lag as f32 / 2.);
        }
    }

    #[test]
    fn a_loop_runs_on_into_its_beginning() {
        let waver = Waver::new(&mut Random::new(1), 23., (0.1, 1.5));
        assert!((waver.at(0.) - waver.at(1.)).abs() < 1e-3);

        // One seam may be smooth by luck.
        let (mut seam, mut inside) = (0., 0.);
        for seed in 0..40 {
            let sound = made(wind(RATE, 1., seed, &[part(470., 8., 1.)], 0.9, 0.));
            let count = sound.len();
            let step = |i: usize| (sound[(i + 1) % count][0] - sound[i][0]).powi(2);
            seam += step(count - 1);
            inside += (0..count).map(step).sum::<f32>() / count as f32;
        }
        assert!(seam < 2. * inside, "{seam} against {inside}");
    }

    #[test]
    fn nothing_in_a_loop_is_known_again() {
        for layer in LAYERS {
            let sound = made(layer.frames(RATE));
            for rounds in 1..=20 {
                let since = (rounds * sound.len()) as f64 / RATE as f64;
                let likeness = layer
                    .swells()
                    .map(|period| (std::f64::consts::TAU * since / period).cos())
                    .iter()
                    .sum::<f64>()
                    / 3.;
                assert!(
                    likeness < 0.6,
                    "{layer:?} swells alike after {rounds} rounds"
                );
            }
            let moment = (RATE * 0.05) as usize;
            let loud: Vec<f32> = sound.chunks_exact(moment).map(loudness).collect();
            for around in loud.windows(20) {
                let usual = around.iter().sum::<f32>() / 20.;
                let over = 20. * (around[10] / usual).log10();
                assert!(over < 6., "{layer:?} stands out by {over:.1} dB");
            }
        }
    }

    #[test]
    fn a_detail_begins_and_ends_in_silence_and_is_never_the_same() {
        for kind in KINDS {
            let sounds = [1, 2, 8].map(|seed| made(kind.frames(seed, RATE)));
            for sound in &sounds {
                let edge = 0.12 * peak(sound);
                assert!(peak(&sound[..2]) < edge, "{kind:?} begins with a click");
                assert!(peak(&sound[sound.len() - 8..]) < edge * 0.01, "{kind:?}");
                assert!((0.04..0.33).contains(&peak(sound)), "{kind:?}");
            }
            assert!(sounds[0] != sounds[1] && sounds[1] != sounds[2], "{kind:?}");
        }
        let [wet, dry] = [true, false].map(|wet| {
            let mut sound = made(Detail::Hoof { aside: 0., wet }.frames(1, RATE));
            let by = 1. / peak(&sound);
            scale(&mut sound, by);
            sound
        });
        assert!(wet.iter().zip(&dry).any(|(a, b)| (a[0] - b[0]).abs() > 0.1));
    }

    #[test]
    fn details_are_seldom_and_wait_for_their_weather() {
        let mut happenings = Happenings::new(5);
        assert!(happenings.next_seed() != happenings.next_seed());
        let mut heard = vec![];
        for i in 0..3 * 3600 * 10 {
            let seconds = i as f64 / 10.;
            for detail in happenings.advance(seconds) {
                heard.push((detail, seconds));
            }
        }
        let times = |kind: Detail| -> Vec<f64> {
            let its = heard.iter().filter(|(detail, _)| *detail == kind);
            its.map(|(_, seconds)| *seconds).collect()
        };
        // How many come in an hour.
        for (kind, few, many) in [
            (Detail::Babble, 3000, 3500),
            (Detail::Gurgle, 300, 600),
            (Detail::Ice, 60, 150),
            (Detail::SnowFall, 30, 80),
            (Detail::Crack, 15, 35),
            (Detail::Owl { mate: false }, 12, 30),
            (Detail::Owl { mate: true }, 4, 18),
        ] {
            let hourly = times(kind).len() / 3;
            assert!((few..many).contains(&hourly), "{kind:?}: {hourly}");
        }
        // Coming back after an hour elsewhere is no louder than staying.
        assert!(happenings.advance(4. * 3600.).is_empty());

        let calls = times(Detail::Owl { mate: false });
        assert!(calls.iter().all(|&at| gust(at) < CALM));
        assert!(times(Detail::SnowFall).iter().all(|&at| gust(at) > CALM));
        for answer in times(Detail::Owl { mate: true }) {
            let since = calls.iter().map(|call| answer - call);
            assert!(since.into_iter().any(|gap| (4.4..8.2).contains(&gap)));
        }
        let gaps = || calls.windows(2).map(|w| w[1] - w[0]);
        let (least, most) = (gaps().fold(f64::MAX, f64::min), gaps().fold(0., f64::max));
        assert!(most > 1.8 * least, "calls keep time: {least} {most}");
    }

    #[test]
    fn ten_minutes_follow_the_wind_and_never_clip() {
        let rate = RATE as u32;
        let layers = LAYERS.map(|layer| frames(&made(layer.sound(rate))));
        let step = rate as usize / 25;
        let mut heard = vec![[0f32; 2]; 600 * 25 * step];
        let mut happenings = Happenings::new(9);
        for (i, part) in heard.chunks_mut(step).enumerate() {
            let loud = LAYERS.map(|layer| layer.level(i as f64 / 25.));
            for (k, frame) in part.iter_mut().enumerate() {
                for (sound, level) in layers.iter().zip(loud) {
                    let from = sound[(i * step + k) % sound.len()];
                    frame[0] += level * from[0];
                    frame[1] += level * from[1];
                }
            }
        }
        // Even if every layer peaked at once, there is room for a detail.
        assert!(layers.iter().all(|sound| peak(sound) <= HIGHEST));
        for second in 0..3600 * 6 {
            let loud = LAYERS.map(|layer| layer.level(second as f64));
            let most = HIGHEST * loud.iter().sum::<f32>();
            assert!(most < 0.67, "{most} at {second} s");
        }

        let apart = |late: f64| -> f32 {
            let apart = |second: usize| {
                let [left, right] = [(Layer::LeftWood, 0.), (Layer::RightWood, late)];
                let [left, right] =
                    [left, right].map(|(wood, late)| wood.level(second as f64 + late));
                (left - right).powi(2)
            };
            (0..600).map(apart).sum()
        };
        assert!(
            apart(2. * LEAD) < apart(-2. * LEAD),
            "gusts come from the left"
        );

        let wind = |second: usize| gust(second as f64 + 1.);
        let mut seconds: Vec<usize> = (0..599).collect();
        seconds.sort_by(|a, b| wind(*a).total_cmp(&wind(*b)));
        let mean = |part: &[usize]| {
            let loud = |second: &usize| loudness(&heard[second * 25 * step..][..50 * step]);
            part.iter().map(loud).sum::<f32>() / part.len() as f32
        };
        let (lull, blow) = (mean(&seconds[..60]), mean(&seconds[539..]));
        assert!(blow > 1.5 * lull, "{lull} {blow}");

        for i in 0..600 * 25 {
            for detail in happenings.advance(i as f64 / 25.) {
                let sound = made(detail.frames(happenings.next_seed(), RATE));
                for (out, from) in heard[i * step..].iter_mut().zip(sound) {
                    out[0] += from[0];
                    out[1] += from[1];
                }
            }
        }
        let (loud, most) = (20. * loudness(&heard).log10(), peak(&heard));
        println!("forest: RMS {loud:.1} dBFS, peak {most:.2}");
        assert!((-31. ..-23.).contains(&loud) && most < 0.7, "{loud} {most}");
    }
}
