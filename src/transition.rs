use macroquad::prelude::*;

pub struct Fade {
    phase: f32,
}

pub fn selection(now: f64, picked: Option<usize>) -> (usize, Fade) {
    if let Some(piece) = picked {
        return (piece, Fade { phase: 1. });
    }
    let piece = lull::hourly_piece(now as u64, crate::pieces::CATALOG.len()).unwrap();
    let second = now % 3600.;
    let phase = if second < 6. {
        second / 6.
    } else {
        ((second - 3600.) / 4.).max(-1.)
    } as f32;
    (piece, Fade { phase })
}

impl Fade {
    pub fn gain(&self) -> f32 {
        lull::noise::smooth(self.phase.abs())
    }

    pub fn draw(&self) {
        if self.gain() == 1. {
            return;
        }
        // A little light travels across the sky even when the handover is fully opaque.
        let (w, h) = (screen_width(), screen_height());
        let nx = 32;
        let ny = 16;
        let mut mesh = Mesh {
            vertices: vec![],
            indices: vec![],
            texture: None,
        };
        for j in 0..=ny {
            for i in 0..=nx {
                let x = i as f32 / nx as f32;
                let y = j as f32 / ny as f32;
                let r = (x - 0.5 - self.phase * 0.3).powi(2) + (y - 0.56).powi(2);
                let light = (-6. * r).exp();
                let color = Color::new(
                    0.035 + 0.20 * light,
                    0.056 + 0.18 * light,
                    0.12 + 0.23 * light,
                    1. - self.gain(),
                );
                mesh.vertices
                    .push(Vertex::new(x * w, y * h, 0., 0., 0., color));
                if i > 0 && j > 0 {
                    let a = j * (nx + 1) + i;
                    let b = a - nx - 1;
                    mesh.indices.extend([b - 1, b, a, a, a - 1, b - 1]);
                }
            }
        }
        draw_mesh(&mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_shuffle_dips_at_the_hour() {
        let at = 36000.;
        let before = selection(at - 4., None).0;
        let after = selection(at, None).0;
        assert_ne!(before, after);
        for (offset, gain) in [
            (-5., 1.),
            (-4., 1.),
            (-2., 0.5),
            (-0.5, 11. / 256.),
            (0., 0.),
            (1.5, 5. / 32.),
            (3., 0.5),
            (6., 1.),
            (7., 1.),
        ] {
            let (piece, fade) = selection(at + offset, None);
            assert_eq!(piece, if offset < 0. { before } else { after });
            assert_eq!(fade.gain(), gain);
            let (piece, fade) = selection(at + offset, Some(before));
            assert_eq!((piece, fade.gain()), (before, 1.));
        }
    }
}
