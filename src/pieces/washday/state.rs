//! What happens in the yard and when. All of it follows from the shared clock, so that everyone
//! everywhere stands in the same gust.
use crate::noise::{hash, mix, smooth, smoothstep};
use crate::synth::Random;

/// Seconds of a passage, in which the two parts keep to one tune.
pub const PASSAGE: f64 = 600.;
pub const TUNES: usize = 6;
/// Seconds after a gust meets the near sheet at which that falls again in the one that carries.
pub const FALLS: f64 = 4.6;

/// A gust as one place feels it: a rise, a while, and a slower fall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gust {
    /// Seconds of the epoch at which its front meets the near sheet.
    pub at: f64,
    /// Metres a second over the breeze.
    pub hard: f32,
    /// Seconds it blows on the near sheet, and on the far one. None, and it dies on the way.
    pub near: f32,
    pub far: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    pub number: u64,
    pub tune: usize,
    /// Semitones by which the tune is moved.
    pub shift: i32,
    /// Seconds of the epoch at which the reed would have no more air, and is carried.
    pub carried: f64,
}

impl Passage {
    pub fn of(number: u64) -> Self {
        let mut random = Random::new(number as u32);
        random.share();
        Self {
            number,
            tune: crate::hourly_piece(number * 3600, TUNES).unwrap(),
            shift: random.count(0, 4) as i32 - 3,
            carried: number as f64 * PASSAGE + random.range(350., 505.) as f64,
        }
    }
    pub fn at(epoch: f64) -> Self {
        Self::of((epoch.max(0.) / PASSAGE) as u64)
    }
    pub fn begins(&self) -> f64 {
        self.number as f64 * PASSAGE
    }

    /// In the order they come.
    pub fn gusts(&self) -> Vec<Gust> {
        let mut random = Random::new(self.number as u32 ^ 0x6057);
        let carries = Gust {
            at: self.carried - FALLS,
            hard: 4.3,
            near: 3.6,
            far: 7.5,
        };
        let mut gusts = vec![];
        let mut at = self.begins() + random.range(4., 30.) as f64;
        while at < self.begins() + PASSAGE - 14. {
            // Now and then one is as strong as that, and nothing comes of it.
            let hard = random.share() < 0.17;
            let crosses = !hard && random.share() < 0.4;
            let gust = Gust {
                at,
                hard: if hard {
                    random.range(3.1, 3.8)
                } else {
                    random.range(1.1, 2.7)
                },
                near: random.range(1.5, 4.),
                far: if crosses { random.range(1.5, 4.5) } else { 0. },
            };
            // It is still from the last try until the one that matters, and for a while after.
            if (-54. ..30.).contains(&(at - carries.at)) {
                at = carries.at + random.range(34., 60.) as f64;
                gusts.push(carries);
            } else {
                gusts.push(gust);
                at += random.range(17., 52.) as f64;
            }
        }
        gusts
    }
}

/// Where the wind is asked about, by the seconds a front takes to come there from the near sheet.
pub const NEAR: f64 = 0.;
pub const FAR: f64 = 2.8;
/// Which way the wind goes over the ground, to the right and away from the eye, and how many metres
/// that way the near sheet hangs.
pub const WAY: [f32; 2] = [0.30, 0.95];
pub const MET: f32 = 2.08;
/// Seconds a front takes for a metre of that.
pub const SLOW: f32 = 0.947;
/// The wind is told from so many seconds before it meets the near sheet.
pub const EARLY: f32 = 3.;

fn wander(seconds: f64, every: f64, own: i32) -> f32 {
    let at = seconds / every;
    let (i, t) = (at.floor(), (at - at.floor()) as f32);
    let point = |k: f64| hash((k as i64 & 0x7fff_ffff) as i32, own);
    mix(point(i), point(i + 1.), smooth(t))
}

/// The gusts that may be felt about now, for asking many places at once.
pub struct Air {
    epoch: f64,
    breeze: f32,
    gusts: Vec<Gust>,
    /// How near it is to the moment at which the one that carries goes from sheet to sheet, in 0..1.
    pub over: f32,
}
impl Air {
    pub fn at(epoch: f64) -> Self {
        let breeze = 0.08
            + 0.80 * wander(epoch, 9.7, 701) * wander(epoch, 31., 702).sqrt()
            + 0.17 * wander(epoch, 3.1, 703);
        let now = Passage::at(epoch);
        let mut gusts = now.gusts();
        if epoch - now.begins() < 30. && now.number > 0 {
            gusts.extend(Passage::of(now.number - 1).gusts());
        }
        let since = (epoch - now.carried) as f32;
        gusts.retain(|gust| (-8. ..28.).contains(&(epoch - gust.at)));
        Self {
            epoch,
            breeze,
            gusts,
            over: smoothstep(-3.4, -1.9, since) * smoothstep(2.8, 1.2, since),
        }
    }
    /// Metres a second where a front comes so many seconds after it meets the near sheet.
    pub fn blows(&self, after: f64) -> f32 {
        let across = (after / FAR) as f32;
        let felt = |gust: &Gust| {
            let lasts = mix(gust.near, gust.far, across.clamp(0., 1.));
            // What dies on the way is weaker the farther it gets.
            let hard = gust.hard * smoothstep(0., 1.4, lasts);
            let t = (self.epoch - gust.at - after) as f32;
            // Toward its end it draws breath once, where it lasts.
            let sinks = across.clamp(0., 1.) * (-((t - 0.8 * lasts) / 0.6).powi(2)).exp();
            hard * (1. - 0.45 * sinks) * smoothstep(0., 1.9, t) * smoothstep(lasts + 2.6, lasts, t)
        };
        self.breeze + self.gusts.iter().map(felt).sum::<f32>()
    }
}

/// The light of an hour. The mirrors over the wall sink behind it, and others come up.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    /// How much of the mirrors stands clear of the wall, in 0..1.
    pub clear: f32,
    /// How low and yellow they have sunk, in 0..1.
    pub low: f32,
    /// How far evening has come over the sky, in 0..1.
    pub dusk: f32,
    /// Radians by which this bank stands aside from the last.
    pub aside: f32,
}
pub const HOUR: f64 = 3600.;
impl Light {
    pub fn at(epoch: f64) -> Self {
        let hour = (epoch / HOUR).floor();
        let h = ((epoch - hour * HOUR) / HOUR) as f32;
        // Out of sight behind the wall, the next bank takes its place.
        let bank = hour + if h > 0.82 { 1. } else { 0. };
        let own = hash((bank as i64 & 0x7fff_ffff) as i32, 77);
        Self {
            clear: smoothstep(0.66, 0.50, h) + smoothstep(0.885, 0.985, h),
            low: smoothstep(0.02, 0.58, h) * smoothstep(0.90, 0.84, h),
            dusk: smoothstep(0.46, 0.76, h) * smoothstep(0.985, 0.84, h),
            aside: 0.16 * (own - 0.5),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 3_000_000;

    #[test]
    fn one_gust_a_passage_carries_and_the_others_keep_clear_of_it() {
        for number in NOW..NOW + 400 {
            let passage = Passage::of(number);
            let gusts = passage.gusts();
            let at = passage.carried - FALLS;
            assert_eq!(gusts.iter().filter(|gust| gust.at == at).count(), 1);
            for pair in gusts.windows(2) {
                assert!(pair[1].at - pair[0].at > 15., "{number}: {pair:?}");
            }
            assert!(gusts.iter().all(|gust| Passage::at(gust.at) == passage));
        }
    }

    #[test]
    fn the_far_sheet_fills_before_the_near_one_falls() {
        for number in NOW..NOW + 200 {
            let carried = Passage::of(number).carried;
            let felt = |seconds: f64, place| Air::at(carried + seconds).blows(place);
            assert!(felt(-0.8, NEAR) > 3. && felt(-0.1, FAR) > 2.5);
            assert!(felt(2.5, NEAR) < 1.6 && felt(2.5, FAR) > 3.5);
        }
    }

    #[test]
    fn neither_wind_nor_light_jumps() {
        let from = NOW as f64 * PASSAGE;
        let (mut blew, mut lit) = (Air::at(from).blows(1.), Light::at(from));
        for i in 1..72_000 {
            let epoch = from + i as f64 * 0.1;
            let (blows, light) = (Air::at(epoch).blows(1.), Light::at(epoch));
            assert!((blows - blew).abs() < 0.45, "{epoch}: {blew} {blows}");
            assert!((0.05..7.).contains(&blows));
            for (a, b) in [
                (lit.clear, light.clear),
                (lit.low, light.low),
                (lit.dusk, light.dusk),
            ] {
                assert!((a - b).abs() < 0.002 && (0. ..=1.).contains(&b));
            }
            // The next bank comes while none is to be seen.
            assert!(lit.aside == light.aside || light.clear == 0.);
            (blew, lit) = (blows, light);
        }
    }
}
