//! A small pumped reed organ. Each key lets air past a brass tongue, which swings through its slot
//! and chops the air. Nothing else makes the tone: the harder the air, the wider the swing and the
//! keener the sound, and below a certain pressure the tongue stops before the air does.
use crate::rest::rest;
use crate::synth::{ease, Band, Random};
use std::f32::consts::{PI, TAU};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub at: f32,
    pub until: f32,
    /// MIDI number.
    pub note: f32,
    /// How far the key is pressed, and so how much air it lets by.
    pub open: f32,
}

/// How the bellows press: seconds, and how hard from then on.
pub type Push = (f32, f32);

pub struct Part {
    pub keys: Vec<Key>,
    pub pushes: Vec<Push>,
    /// The seconds in which the air is running out, and not only let go.
    pub tires: Range<f32>,
    /// When the tongues choke: the air goes on, and nothing swings in it.
    pub chokes: f32,
    pub lasting: f32,
    pub seed: u32,
}

/// Below this pressure no tongue keeps swinging.
const HOLDS: f32 = 0.10;

struct Tongue {
    key: Key,
    pitch: f32,
    phase: f32,
    swing: f32,
    /// How unevenly it was filed.
    lean: f32,
    thick: f32,
    soft: f32,
    quick: f32,
    loud: f32,
    flow: f32,
    grit: Band,
}

/// What is pressed between two pushes.
pub fn eased(pushes: &[Push], at: f32) -> f32 {
    let next = pushes.partition_point(|push| push.0 <= at);
    match (next.checked_sub(1).map(|i| pushes[i]), pushes.get(next)) {
        (None, _) => 0.,
        (Some(push), None) => push.1,
        (Some((from, was)), Some((to, will))) => {
            was + (will - was) * ease((at - from) / (to - from))
        }
    }
}

/// One ear's worth, before the yard.
pub async fn play(part: &Part, rate: f32) -> Vec<f32> {
    let count = (part.lasting * rate) as usize;
    let mut random = Random::new(part.seed);
    let mut heard = vec![0.; count];
    let mut waiting: Vec<Tongue> = part
        .keys
        .iter()
        // Two tongues to a key, and the second a little sharp of the first.
        .flat_map(|&key| [(key, 0., 1.), (key, 1., 0.55)])
        .map(|(key, second, share)| {
            let pitch = 440. * ((key.note - 69.) / 12.).exp2();
            // Filed by hand, and the same tongue is always off by the same.
            let own = crate::noise::hash((key.note * 2.) as i32, 4 + second as i32);
            Tongue {
                key,
                pitch: pitch * (1. + 0.0016 * (own - 0.5))
                    + second * (0.5 + 0.6 * own + pitch * 0.0012),
                phase: random.share(),
                swing: 0.,
                lean: 0.10 + 0.16 * own,
                thick: 0.16 + 0.10 * own,
                soft: 0.022 + pitch / 13000.,
                quick: 95. * (pitch / 300.).powf(0.6) * random.range(0.8, 1.25),
                // A short tongue speaks softly.
                loud: share * 0.8 * (330. / pitch).powf(0.35),
                flow: 0.,
                grit: Band::default(),
            }
        })
        .collect();
    waiting.sort_by(|a, b| b.key.at.total_cmp(&a.key.at));
    let mut sounding: Vec<Tongue> = vec![];
    // The case: a dark box with a cloth front.
    const CASE: [(f32, f32, f32); 5] = [
        (268., 2.2, 0.55),
        (540., 2.6, 0.85),
        (905., 3.2, 0.55),
        (1480., 3.0, 0.42),
        (2450., 2.6, 0.20),
    ];
    let mut case = CASE.map(|(pitch, sharp, _)| {
        let mut band = Band::default();
        band.tune(pitch, sharp, rate);
        band
    });
    let (mut front, mut hiss) = (Band::default(), Band::default());
    front.tune(3500., 0.65, rate);
    hiss.tune(1500., 0.6, rate);
    let mut grit = random.fork();
    let grain = (rate / 48000.).sqrt();
    let mut shiver = 0.;
    let mut thud = 0.;
    let (mut thudding, falls) = (0., (-1. / (0.011 * rate)).exp());
    let mut rattle = 0_f32;
    let (mut beat, mut click) = (0_f32, Band::default());
    click.tune(1900., 1.1, rate);
    let tread = random.range(0.72, 0.9);

    for (i, heard) in heard.iter_mut().enumerate() {
        if i % 1024 == 0 {
            rest().await;
        }
        let t = i as f32 / rate;
        while waiting.last().is_some_and(|tongue| tongue.key.at <= t) {
            let tongue = waiting.pop().unwrap();
            thudding += 0.014 * tongue.key.open;
            sounding.push(tongue);
        }
        // Two feet never tread alike, and cloth bellows give.
        shiver += 9. / rate * (grit.noise() * 14. - shiver);
        beat += tread / rate;
        let wanted = eased(&part.pushes, t);
        if beat >= 1. {
            beat -= 1.;
            thudding += 0.011 * wanted.min(0.6);
        }
        // The less air there is, the less steadily it comes.
        let fails = 0.05 + 0.17 * ease((0.46 - wanted) / 0.3);
        let pressure = wanted * (1. + 0.055 * (TAU * beat).sin() + fails * shiver);
        // Without enough of it the tongue hardly gets round: it rattles in the slot, and sags.
        let buckles = if part.tires.contains(&t) {
            ease((0.40 - wanted) / 0.24) * ease((wanted - 0.03) / 0.08)
        } else {
            0.
        };
        rattle = (rattle + (21. + 7. * shiver) / rate).fract();
        let caught = 1. - 0.62 * buckles * (PI * rattle).sin().powi(6);
        let noise = grain * grit.noise();
        let (mut voice, mut air) = (0., 0.);
        for tongue in &mut sounding {
            let lifts = ease((t - tongue.key.at) / 0.035);
            let shuts = ease((tongue.key.until - t) / 0.07);
            let blown = (pressure * caught * tongue.key.open * lifts * shuts).max(0.);
            // The swing grows by itself until it is as wide as the air can drive it.
            let most = (blown - HOLDS).max(0.);
            let grows = tongue.quick * (most * 2.2 - tongue.swing * tongue.swing) - 2.;
            let (grows, starts) = if t < part.chokes {
                (grows.max(-38.), blown * 1.1)
            } else {
                (-30., 0.)
            };
            tongue.swing += (tongue.swing * grows + starts) / rate;
            // Hard air holds a tongue back a little.
            // And it speaks from a little under its note, until it swings as wide as it will.
            let spoken = (tongue.swing / (most * 2.2).sqrt().max(0.05)).min(1.);
            let tone = tongue.pitch
                * (1. + 0.0055 * (0.55 - blown.min(1.)) - 0.015 * (1. - spoken) - 0.013 * buckles);
            tongue.phase = (tongue.phase + tone / rate).fract();
            let x = 1.25 * tongue.swing * (TAU * tongue.phase).sin() + tongue.lean * tongue.swing;
            let gap = |x: f32| 0.5 * (x + (x * x + tongue.soft * tongue.soft).sqrt());
            let slot = gap(x) + 0.72 * gap(-x - tongue.thick * (0.4 + tongue.swing)) + 0.02;
            let flow = blown.sqrt() * slot;
            let (_, rough) = tongue.grit.through(noise, 2300., 0.7, rate);
            voice += tongue.loud * (flow - tongue.flow) * rate / (TAU * 420.);
            tongue.flow = flow;
            air += rough * flow * (0.5 + 0.5 * tongue.swing) + 0.5 * noise * blown.sqrt() * 0.05;
        }
        if t >= part.chokes {
            let ragged = 0.35 + 0.65 * (PI * rattle).sin().powi(2);
            air += 1.3 * noise * ragged * pressure.max(0.) * ease((t - part.chokes) / 0.06);
        }
        sounding.retain(|tongue| {
            let sounds = t < tongue.key.until + 0.06;
            thudding += if sounds { 0. } else { 0.005 };
            sounds
        });
        thudding *= falls;
        thud += 0.02 * (thudding * (1. + 2. * grit.noise()) - thud);
        let raw = voice + 0.30 * air;
        let mut boxed = 0.16 * raw;
        for (band, (_, _, loud)) in case.iter_mut().zip(CASE) {
            boxed += loud * band.pass(raw).1;
        }
        let (covered, _) = front.pass(boxed);
        let stroke = 0.4 + 0.6 * (TAU * beat).sin().max(0.);
        let (_, leak) = hiss.pass(noise * pressure.max(0.) * stroke);
        let (_, tock) = click.pass(thudding * noise);
        *heard = covered + 0.024 * leak + thud + 0.9 * tock;
    }
    heard
}

/// How the air goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fails {
    /// It sinks, is pumped up again with what is left, and sinks for good.
    Twice,
    /// It leaks away, and the reed hangs on by less and less of it.
    Slowly,
    /// It is there and then it is not.
    AtOnce,
    /// It has gone down to a thread and comes back, for somebody has the note. It catches once more
    /// and breaks off.
    Held,
    /// Pumped up again it breaks up while it is still rising, and then there is only air.
    Rising,
}

/// A breath that is not enough. The bellows are pressed harder when it is already too late.
pub fn spent(from: f32, gives_out: f32, loud: f32, fails: Fails, random: &mut Random) -> Vec<Push> {
    let held = gives_out - from;
    let mut pushes = vec![
        (from - 0.25, 0.),
        (from + 0.15, 0.58 * loud),
        (from + 0.30 * held, loud),
        (from + 0.52 * held, 0.84 * loud),
    ];
    let before = |early: f32, press: f32| (gives_out - early, press);
    let sinks = match fails {
        Fails::Twice => {
            let (sinks, comes) = (random.range(0.19, 0.25), random.range(0.50, 0.62));
            vec![
                before(1.75, 0.50 * loud),
                before(1.25, sinks),
                before(0.80, comes),
                before(0.25, 0.21),
            ]
        }
        Fails::Slowly => vec![
            before(1.5, 0.48 * loud),
            before(0.9, 0.30),
            before(0.3, 0.19),
        ],
        Fails::Rising => {
            pushes.retain(|push| push.0 < gives_out - 3.0);
            pushes.extend([
                before(2.75, 0.42 * loud),
                before(2.10, 0.17),
                before(1.60, 0.19),
                before(1.40, 0.24),
                before(1.05, 0.78 * loud),
                before(0.82, 0.30),
                before(0.52, 0.90 * loud),
                before(0.43, 0.16),
                before(0.36, 0.20),
                before(0.27, 1.05 * loud),
                before(0.21, 0.24),
                before(0.10, 1.20 * loud),
                before(-0.14, 0.34),
                before(-0.26, 0.42),
                before(-0.60, 0.16),
                before(-1.3, 0.),
            ]);
            return pushes;
        }
        Fails::Held => {
            pushes.retain(|push| push.0 < gives_out - 2.3);
            pushes.extend([
                before(1.95, 0.50 * loud),
                before(1.45, 0.25),
                before(0.85, 0.60 * loud),
                before(0.10, 0.50 * loud),
                before(-0.10, 0.06),
                before(-0.20, 0.06),
                before(-0.28, 0.66 * loud),
                before(-0.45, 0.52),
                before(-0.60, 0.05),
                before(-0.90, 0.),
            ]);
            return pushes;
        }
        Fails::AtOnce => vec![
            before(0.7, 0.58 * loud),
            before(0.2, 0.40 * loud),
            before(0., 0.17),
        ],
    };
    // A short climb is hardly begun when it starts to go.
    pushes.retain(|push| push.0 < sinks[0].0 - 0.15);
    pushes.extend(sinks);
    // A thread of it is left, and then only air.
    pushes.extend([
        (gives_out + 0.35, 0.145),
        (gives_out + 0.62, 0.085),
        (gives_out + 1.3, 0.03),
        (gives_out + 2.1, 0.),
    ]);
    pushes
}

/// A breath that is enough.
pub fn breath(from: f32, until: f32, loud: f32) -> Vec<Push> {
    let held = until - from;
    vec![
        (from - 0.3, 0.),
        (from + 0.1, 0.55 * loud),
        (from + 0.45 * held, loud),
        (until - 0.25 * held.min(4.), 0.7 * loud),
        (until, 0.34 * loud),
        (until + 0.5, 0.),
    ]
}

/// How much a key's loudness follows the line: the middle of it leans in.
pub fn leans(along: f32) -> f32 {
    0.82 + 0.18 * (PI * along.clamp(0., 1.)).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bellows_are_pressed_in_order() {
        let mut random = Random::new(3);
        for fails in [
            Fails::Twice,
            Fails::Slowly,
            Fails::AtOnce,
            Fails::Held,
            Fails::Rising,
        ] {
            for i in 0..40 {
                let pushes = spent(0.4, 2.2 + 0.2 * i as f32, 1., fails, &mut random);
                assert!(
                    pushes.windows(2).all(|pair| pair[0].0 < pair[1].0),
                    "{fails:?}"
                );
            }
        }
    }
}
