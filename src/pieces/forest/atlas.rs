//! Needle sprays, snow and bark, painted once at startup.
//!
//! Texels are premultiplied: red is needle or bark brightness, green is snow, blue is
//! snow brightness and alpha is coverage.
use super::Random;
use macroquad::prelude::{vec2, Rect, Vec2};
use std::f32::consts::PI;

pub const SIZE: usize = 2048;

#[derive(Clone, Copy)]
pub enum Tile {
    /// A bough from above, its stem along the middle.
    Spray(usize),
    /// A bough from the side, twigs hanging from a stem near the top edge.
    Curtain(usize),
    /// A bough end-on, twigs falling to both sides.
    Fan(usize),
    /// Grainy snow, ragged along both long edges.
    Pillow(usize),
    Bark,
    /// One sparse twig.
    Feather(usize),
}
impl Tile {
    fn pixels(self) -> (usize, usize, usize, usize) {
        match self {
            Tile::Spray(i) => (i * 1024, 0, 1024, 512),
            Tile::Curtain(i) => (i * 1024, 512, 1024, 512),
            Tile::Fan(i) => (i * 512, 1024, 512, 512),
            Tile::Pillow(i) => (i * 1024, 1536, 1024, 256),
            Tile::Bark => (0, 1792, 1024, 256),
            Tile::Feather(i) => (1024 + i * 512, 1792, 512, 256),
        }
    }
    pub fn uv(self) -> Rect {
        let (x, y, w, h) = self.pixels();
        let s = SIZE as f32;
        let inset = match self {
            Tile::Bark => 2. * GUTTER as f32,
            _ => 4.,
        };
        Rect::new(
            (x as f32 + inset) / s,
            (y as f32 + inset) / s,
            (w as f32 - 2. * inset) / s,
            (h as f32 - 2. * inset) / s,
        )
    }
}

/// Clear texels around the bark, the one opaque tile, which would otherwise
/// bleed into its neighbours as the texture shrinks.
const GUTTER: usize = 28;

/// Where the stem of a curtain and a fan sits, as a fraction of the tile from its top.
pub const STEM: f32 = 0.16;

/// How far a spray's side twigs reach along its stem, relative to the longest.
pub fn spray_profile(s: f32) -> f32 {
    (0.45 + 1.7 * s).min(1.) * (1.08 - s).max(0.12).powf(0.7)
}

struct Canvas {
    texels: Vec<u8>,
    random: Random,
}

struct Blob {
    at: Vec2,
    radius: f32,
}

/// Smooth noise in 0..1.
fn noise(p: Vec2) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let f = f * f * (3. - 2. * f);
    let at = |x: f32, y: f32| {
        super::hash((cell.x + x) as i32 as u32 ^ ((cell.y + y) as i32 as u32).wrapping_mul(7349))
    };
    let top = at(0., 0.) + (at(1., 0.) - at(0., 0.)) * f.x;
    let bottom = at(0., 1.) + (at(1., 1.) - at(0., 1.)) * f.x;
    top + (bottom - top) * f.y
}

impl Canvas {
    fn over(&mut self, x: usize, y: usize, color: [f32; 3], alpha: f32) {
        let i = (y * SIZE + x) * 4;
        for (k, value) in [color[0], color[1], color[2], 1.].into_iter().enumerate() {
            let old = self.texels[i + k] as f32;
            self.texels[i + k] = (old * (1. - alpha) + value * alpha * 255. + 0.5) as u8;
        }
    }

    /// Tapers from one width to the other and brightens toward its end.
    fn stroke(&mut self, tile: Tile, a: Vec2, b: Vec2, width: (f32, f32), color: [f32; 3]) {
        let (tx, ty, tw, th) = tile.pixels();
        let reach = width.0.max(width.1) + 1.;
        let low = (a.min(b) - reach).max(Vec2::splat(5.));
        let high = (a.max(b) + reach).min(vec2(tw as f32, th as f32) - 6.);
        let line = b - a;
        let length2 = line.length_squared().max(1e-3);
        let mut y = low.y.floor();
        while y <= high.y {
            let mut x = low.x.floor();
            while x <= high.x {
                let p = vec2(x, y);
                let s = ((p - a).dot(line) / length2).clamp(0., 1.);
                let half = 0.5 * (width.0 + (width.1 - width.0) * s);
                let cover = (half + 0.5 - (p - a - line * s).length()).clamp(0., 1.);
                if cover > 0. {
                    let shade = (color[0] * (0.6 + 0.75 * s)).min(1.);
                    let color = [shade, color[1], color[2]];
                    self.over(tx + x as usize, ty + y as usize, color, cover);
                }
                x += 1.;
            }
            y += 1.;
        }
    }

    /// A twig that sags along its length, needles on every side.
    fn twig(&mut self, tile: Tile, from: Vec2, angle: f32, length: f32, sag: f32, light: f32) {
        let steps = (length / 1.6).ceil().max(2.) as usize;
        let mut p = from;
        let mut heading = angle;
        let needle = 7. + 4. * (length / 120.).min(1.);
        for i in 0..steps {
            let s = i as f32 / steps as f32;
            let direction = Vec2::from_angle(heading);
            let next = p + direction * length / steps as f32;
            let bright = light * (0.45 + 0.55 * s);
            self.stroke(
                tile,
                p,
                next,
                (2.4 - 1.4 * s, 2.3 - 1.4 * s),
                [bright * 0.5, 0., 0.],
            );
            for side in [-1., 1.] {
                let spread = side * self.random.range(0.15, 0.95);
                let size = needle * self.random.range(0.7, 1.15) * (1. - 0.35 * s);
                let shade = (bright * self.random.range(0.55, 1.35)).min(1.);
                let tip = p + Vec2::from_angle(heading + spread) * size;
                self.stroke(tile, p, tip, (1.15, 0.45), [shade, 0., 0.]);
            }
            heading += sag * (PI / 2. - heading).clamp(-1., 1.) / steps as f32;
            p = next;
        }
    }

    /// A twig carrying smaller ones.
    fn branchlet(&mut self, tile: Tile, from: Vec2, angle: f32, length: f32, sag: f32, light: f32) {
        let children = (length / 19.) as usize;
        for i in 0..children {
            let s = (i as f32 + 0.6) / children as f32;
            let bend = angle + sag * (PI / 2. - angle).clamp(-1., 1.) * s * 0.5;
            let at = from + Vec2::from_angle(bend) * length * s;
            let side = if i % 2 == 0 { -1. } else { 1. };
            let turn = side * self.random.range(0.3, 1.15);
            let size = length * (1. - s * 0.8) * self.random.range(0.2, 0.5);
            self.twig(tile, at, bend + turn, size, sag, light * (0.5 + 0.4 * s));
        }
        self.twig(tile, from, angle, length, sag, light);
    }

    /// Rounded snow over a set of blobs, lit from above and broken at its edges.
    fn snow(&mut self, tile: Tile, blobs: &[Blob], from_above: bool) {
        let (tx, ty, w, h) = tile.pixels();
        let mut field = vec![0f32; w * h];
        for blob in blobs {
            let low = (blob.at - blob.radius).max(Vec2::splat(5.));
            let high = (blob.at + blob.radius).min(vec2(w as f32, h as f32) - 6.);
            for y in low.y.max(0.) as usize..=high.y.max(0.) as usize {
                for x in low.x.max(0.) as usize..=high.x.max(0.) as usize {
                    let d = (vec2(x as f32, y as f32) - blob.at).length_squared()
                        / (blob.radius * blob.radius);
                    if d < 1. {
                        field[y * w + x] += (1. - d) * (1. - d);
                    }
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                let v = &mut field[y * w + x];
                if *v > 0. {
                    let p = vec2(x as f32, y as f32);
                    let rough = noise(p / 31.) * 0.35 + noise(p / 11.) * 0.3 + noise(p / 4.) * 0.35;
                    *v = (*v * 1.4).min(2.6) + (rough - 0.5) * 1.35 * (*v * 5.).min(1.);
                }
            }
        }
        let height = |v: f32| v.max(0.).sqrt();
        // Snow shades the needles it rests on.
        for y in 6..h - 6 {
            for x in 6..w - 6 {
                let above = field[(y - 6) * w + x].max(field[y * w + x - 5]);
                if above > 0.2 {
                    let i = ((ty + y) * SIZE + tx + x) * 4;
                    self.texels[i] = (self.texels[i] as f32 * 0.45) as u8;
                }
            }
        }
        let mut edge = vec![];
        for y in 6..h - 6 {
            for x in 6..w - 6 {
                let v = field[y * w + x];
                let cover = ((v - 0.15) / 0.6).clamp(0., 1.);
                if cover <= 0. {
                    continue;
                }
                if cover < 1. {
                    edge.push(vec2(x as f32, y as f32));
                }
                let rise = height(field[(y + 3) * w + x]) - height(field[(y - 3) * w + x]);
                let across = height(field[y * w + x + 3]) - height(field[y * w + x - 3]);
                let light = if from_above {
                    0.66 + 1.5 * across + 0.7 * rise
                } else {
                    0.5 + 1.7 * rise + 0.6 * across
                };
                let p = vec2(x as f32, y as f32);
                let grain = noise(p / 13.) * 0.5 + noise(p / 5.) * 0.5 - 0.5;
                let light = light + grain * 0.8 + self.random.range(-0.08, 0.08);
                let light = light.clamp(0.04, 1.);
                self.over(tx + x, ty + y, [0.2, 1., light], cover);
            }
        }
        // Needles keep poking through where the snow thins.
        for p in edge {
            if self.random.range(0., 1.) < 0.1 {
                let tip = p + Vec2::from_angle(self.random.range(-0.9, 1.5)) * 11.;
                let shade = self.random.range(0.25, 0.8);
                self.stroke(tile, p, tip, (1.8, 0.7), [shade, 0., 0.]);
            }
        }
    }

    /// Snow lying in runs along a twig.
    fn dusting(&mut self, blobs: &mut Vec<Blob>, from: Vec2, heading: Vec2, size: f32) {
        let start = self.random.range(0.0, 0.3);
        let end = self.random.range(0.45, 0.88);
        let steps = ((end - start) * heading.length() / (size * 0.4)).ceil() as usize;
        for i in 0..steps {
            let s = start + (end - start) * i as f32 / steps as f32;
            blobs.push(Blob {
                at: from + heading * s + vec2(0., self.random.range(-0.25, 0.25) * size),
                radius: size * (1.15 - 0.55 * s) * self.random.range(0.7, 1.2),
            });
        }
    }

    fn spray(&mut self, i: usize) {
        let tile = Tile::Spray(i);
        let middle = 256.;
        // Snow cracks off some stretches of the bough.
        let bare = |s: f32| (s * 23. + i as f32 * 2.1).sin() + 0.4 * (s * 51.).cos() < -0.4;
        let mut blobs = vec![];
        for k in 0..50 {
            let s = k as f32 / 50.;
            let side = if k % 2 == 0 { -1. } else { 1. };
            let profile = spray_profile(s);
            // Uneven sides, so that no bough tapers along a straight line.
            let ragged = 0.78 + 0.3 * (s * 21. + side * 1.7 + i as f32).sin();
            let length = 205. * profile * ragged * self.random.range(0.62, 1.08);
            let angle = side * self.random.range(0.75, 1.12) * (1. - 0.35 * s);
            let from = vec2(8. + s * 930., middle);
            let light = self.random.range(0.55, 0.95);
            self.branchlet(tile, from, angle, length, 0., light);
            if !bare(s) && self.random.range(0., 1.) < 0.3 {
                let size = self.random.range(15., 27.) * (1.15 - 0.5 * s);
                self.dusting(&mut blobs, from, Vec2::from_angle(angle) * length, size);
            }
        }
        self.twig(tile, vec2(6., middle), 0., 1004., 0., 0.7);
        for k in 0..70 {
            let s = 0.06 + 0.8 * k as f32 / 70.;
            if !bare(s) {
                blobs.push(Blob {
                    at: vec2(8. + s * 990., middle + self.random.range(-9., 9.)),
                    radius: self.random.range(20., 34.) * (1.2 - 0.7 * s),
                });
            }
        }
        self.snow(tile, &blobs, true);
    }

    fn curtain(&mut self, i: usize) {
        let tile = Tile::Curtain(i);
        let stem = 512. * STEM;
        let mut blobs = vec![];
        for k in 0..46 {
            let s = (k as f32 + self.random.range(0., 1.)) / 46.;
            let profile = (0.5 + 1.5 * s).min(1.) * (1.06 - s).max(0.1).powf(0.55);
            let length = 325. * profile * self.random.range(0.4, 1.05);
            let angle = self.random.range(0.35, 1.05);
            let light = self.random.range(0.4, 0.95);
            let from = vec2(8. + s * 930., stem);
            self.branchlet(tile, from, angle, length, 0.9, light);
        }
        self.twig(tile, vec2(6., stem), -0.02, 990., 0.05, 0.6);
        for k in 0..80 {
            let s = 0.05 + 0.86 * k as f32 / 80.;
            if (s * 19. + i as f32 * 2.7).sin() + 0.5 * (s * 43.).cos() < -0.3 {
                continue;
            }
            let radius = self.random.range(15., 32.) * (1.2 - s * 0.6);
            blobs.push(Blob {
                at: vec2(s * 990., stem - radius * 0.35),
                radius,
            });
        }
        self.snow(tile, &blobs, false);
    }

    fn fan(&mut self, i: usize) {
        let tile = Tile::Fan(i);
        let from = vec2(256., 512. * STEM + 14.);
        for k in 0..22 {
            let side = if k % 2 == 0 { -1. } else { 1. };
            let down = self.random.range(-0.15, 1.35);
            let angle = if side > 0. { down } else { PI - down };
            let length = self.random.range(70., 200.) * (1. + 0.6 * down.max(0.));
            let light = self.random.range(0.35, 0.95);
            let sag = if side > 0. { 0.8 } else { 1.0 };
            self.branchlet(tile, from, angle, length.min(310.), sag, light);
        }
        let mut blobs = vec![];
        let slide = self.random.range(0., 6.);
        for k in 0..26 {
            let side = k as f32 / 12.5 - 1. + self.random.range(-0.05, 0.05);
            if (side * 5. + slide).sin() + 0.4 * (side * 13. + slide).cos() < -0.35 {
                continue;
            }
            let radius = self.random.range(13., 36.) * (1.15 - 0.6 * side.abs());
            blobs.push(Blob {
                at: from + vec2(side * 135., 52. * side * side - radius * 0.3),
                radius,
            });
        }
        self.snow(tile, &blobs, false);
    }

    fn pillow(&mut self, i: usize) {
        let mut blobs = vec![];
        for k in 0..58 {
            for row in 0..5 {
                let ragged = if row == 0 || row == 4 { 8. } else { 4. };
                blobs.push(Blob {
                    at: vec2(
                        24. + k as f32 * 16.5,
                        58. + row as f32 * 35. + self.random.range(-ragged, ragged),
                    ),
                    radius: self.random.range(32., 42.),
                });
            }
        }
        self.snow(Tile::Pillow(i), &blobs, true);
        for _ in 0..90 {
            let low = self.random.range(0., 1.) < 0.5;
            let out = self.random.range(0.5, 1.) * if low { 1. } else { -1. };
            let from = vec2(
                self.random.range(20., 990.),
                128. + out * self.random.range(70., 95.),
            );
            let tip = from + vec2(self.random.range(6., 22.), out * 20.);
            let shade = self.random.range(0.3, 0.9);
            self.stroke(Tile::Pillow(i), from, tip, (2.6, 0.9), [shade, 0., 0.]);
        }
    }

    fn bark(&mut self) {
        let (tx, ty, w, h) = Tile::Bark.pixels();
        for y in GUTTER..h - GUTTER {
            for x in GUTTER..w - GUTTER {
                self.over(tx + x, ty + y, [0.3, 0., 0.], 1.);
            }
        }
        for _ in 0..2600 {
            let a = vec2(self.random.range(30., 955.), self.random.range(34., 222.));
            let b = a + vec2(self.random.range(8., 38.), self.random.range(-4., 4.));
            let shade = self.random.range(0.05, 0.75);
            let width = self.random.range(1.5, 5.);
            self.stroke(Tile::Bark, a, b, (width, 1.), [shade, 0., 0.]);
        }
        // Wind-driven snow keeps to one side of every trunk.
        let blobs: Vec<Blob> = (0..80)
            .map(|_| Blob {
                at: vec2(
                    self.random.range(50., 974.),
                    152. + self.random.range(-1f32, 1.).powi(3) * 38.,
                ),
                radius: self.random.range(4., 11.),
            })
            .collect();
        self.snow(Tile::Bark, &blobs, false);
    }

    fn feather(&mut self, i: usize) {
        let tile = Tile::Feather(i);
        let from = vec2(6., 60.);
        for k in 0..9 {
            let s = 0.12 + 0.09 * k as f32;
            let side = if (k + i).is_multiple_of(2) { -1. } else { 1. };
            let at = from + vec2(s * 470., 95. * s * s);
            let length = 120. * (1.05 - s) * self.random.range(0.6, 1.1);
            self.twig(tile, at, 0.35 * s + side * 0.6, length, 0.5, 0.8);
        }
        self.twig(tile, from, 0.02, 480., 0.45, 0.8);
    }
}

pub fn paint() -> Vec<u8> {
    let mut canvas = Canvas {
        texels: vec![0; SIZE * SIZE * 4],
        random: Random::new(0),
    };
    let paired: [fn(&mut Canvas, usize); 4] = [
        Canvas::spray,
        Canvas::curtain,
        Canvas::pillow,
        Canvas::feather,
    ];
    for i in 0..2 {
        for (k, paint) in paired.iter().enumerate() {
            canvas.random = Random::new((k * 10 + i) as u32 + 100);
            paint(&mut canvas, i);
        }
    }
    for i in 0..4 {
        canvas.random = Random::new(i as u32 + 200);
        canvas.fan(i);
    }
    canvas.random = Random::new(300);
    canvas.bark();
    canvas.texels
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A twig cut off by the edge of its tile shows as a straight line on the tree.
    #[test]
    fn foliage_fades_out_before_the_edge_of_its_tile() {
        let texels = paint();
        let alpha = |x: usize, y: usize| texels[(y * SIZE + x) * 4 + 3] as usize;
        let pairs = (0..2).flat_map(|i| {
            [
                Tile::Spray(i),
                Tile::Curtain(i),
                Tile::Pillow(i),
                Tile::Feather(i),
            ]
        });
        for tile in pairs.chain((0..4).map(Tile::Fan)) {
            let (x, y, w, h) = tile.pixels();
            let mean = |sum: usize, count: usize| sum / count;
            let middle = (0..w)
                .flat_map(|dx| (0..h).map(move |dy| (dx, dy)))
                .map(|(dx, dy)| alpha(x + dx, y + dy))
                .sum();
            assert!(
                mean(middle, w * h) > 8,
                "{:?} is nearly empty",
                tile.pixels()
            );
            for (name, row) in [("top", 6), ("bottom", h - 7)] {
                let edge = (0..w).map(|dx| alpha(x + dx, y + row)).sum();
                assert!(mean(edge, w) < 6, "{name} of {:?} is cut", tile.pixels());
            }
            let end = (0..h).map(|dy| alpha(x + w - 7, y + dy)).sum();
            assert!(mean(end, h) < 12, "end of {:?} is cut", tile.pixels());
            // The others start on the stem, inside the crown.
            if let Tile::Fan(_) = tile {
                let start = (0..h).map(|dy| alpha(x + 6, y + dy)).sum();
                assert!(mean(start, h) < 6, "start of {:?} is cut", tile.pixels());
            }
        }
    }
}
