use macroquad::math::{dvec3, DVec3};

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub position: DVec3,
    pub velocity: DVec3,
    pub spin: DVec3,
    pub radius: f64,
    pub mass: f64,
}

pub struct Dance {
    pub bodies: [Body; 5],
    pub collisions: usize,
}
impl Default for Dance {
    fn default() -> Self {
        let positions = [
            (-3.2, 0.8),
            (-1.5, -1.0),
            (0.0, 1.15),
            (1.7, -0.95),
            (3.3, 0.9),
        ];
        Self {
            bodies: std::array::from_fn(|i| Body {
                position: dvec3(positions[i].0, positions[i].1, (i as f64 * 1.7).sin() * 0.3),
                velocity: dvec3(
                    (i as f64 * 2.3 + 0.4).cos(),
                    (i as f64 * 1.9).sin() * 0.7,
                    (i as f64 + 1.).cos() * 0.3,
                ) * 0.10,
                spin: dvec3(0.031 + i as f64 * 0.003, 0.045 - i as f64 * 0.004, 0.018),
                radius: 0.78,
                mass: 1. + i as f64 * 0.2,
            }),
            collisions: 0,
        }
    }
}
impl Dance {
    pub fn energy(&self) -> f64 {
        self.bodies
            .iter()
            .map(|b| {
                0.5 * b.mass * b.velocity.length_squared()
                    + 0.2 * b.mass * b.radius.powi(2) * b.spin.length_squared()
            })
            .sum()
    }

    pub fn advance(&mut self, mut dt: f64) {
        // Exact collision times keep the enclosing spheres from tunnelling, without energy correction.
        let bounds = dvec3(4.85, 2.35, 1.3);
        while dt > 1e-10 {
            let mut soon = dt;
            let mut event = None;
            for (i, a) in self.bodies.iter().enumerate() {
                for axis in 0..3 {
                    let v = a.velocity[axis];
                    if v.abs() > 1e-12 {
                        let wall = (bounds[axis] - a.radius) * v.signum();
                        let hit = (wall - a.position[axis]) / v;
                        if hit >= -1e-10 && hit < soon {
                            soon = hit.max(0.);
                            event = Some((i, i, axis));
                        }
                    }
                }
                for (j, b) in self.bodies.iter().enumerate().skip(i + 1) {
                    let p = b.position - a.position;
                    let v = b.velocity - a.velocity;
                    let pv = p.dot(v);
                    let vv = v.length_squared();
                    let c = p.length_squared() - (a.radius + b.radius).powi(2);
                    let disc = pv * pv - vv * c;
                    if pv < 0. && disc >= 0. && vv > 1e-14 {
                        let hit = (-pv - disc.sqrt()) / vv;
                        if hit >= -1e-9 && hit < soon {
                            soon = hit.max(0.);
                            event = Some((i, j, 0));
                        }
                    }
                }
            }
            for b in &mut self.bodies {
                b.position += b.velocity * soon;
            }
            dt -= soon;
            if let Some((i, j, axis)) = event {
                if i == j {
                    self.bodies[i].velocity[axis] *= -1.;
                } else {
                    let a = self.bodies[i];
                    let b = self.bodies[j];
                    let n = (b.position - a.position).normalize();
                    let impulse =
                        2. * (b.velocity - a.velocity).dot(n) / (1. / a.mass + 1. / b.mass);
                    self.bodies[i].velocity += n * (impulse / a.mass);
                    self.bodies[j].velocity -= n * (impulse / b.mass);
                }
                self.collisions += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_hours_of_elastic_motion_conserve_total_kinetic_energy() {
        let mut dance = Dance::default();
        let initial = dance.energy();
        let mut worst: f64 = 0.;
        for _ in 0..6 * 3600 * 60 {
            dance.advance(1. / 60.);
            worst = worst.max((dance.energy() / initial - 1.).abs());
            for b in dance.bodies {
                assert!(b.position.is_finite());
                assert!(b.position.abs().cmple(dvec3(4.071, 1.571, 0.521)).all());
            }
        }
        println!(
            "six hours: {} collisions, maximum relative kinetic-energy error {worst:e}",
            dance.collisions
        );
        assert!(dance.collisions > 1000);
        assert!(worst < 1e-10);
    }
    #[test]
    fn unequal_masses_exchange_momentum_at_contact() {
        let mut dance = Dance::default();
        for (i, b) in dance.bodies.iter_mut().enumerate() {
            b.position = dvec3(-3. + i as f64, 1.5, 0.);
            b.velocity = DVec3::ZERO;
            b.radius = 0.05;
        }
        dance.bodies[0].position = dvec3(-1., 0., 0.);
        dance.bodies[1].position = dvec3(1., 0., 0.);
        dance.bodies[0].radius = 0.78;
        dance.bodies[1].radius = 0.78;
        dance.bodies[0].velocity = dvec3(0.1, 0., 0.);
        dance.bodies[1].velocity = dvec3(-0.1, 0., 0.);
        let energy = dance.energy();
        dance.advance(3.);
        assert_eq!(dance.collisions, 1);
        assert!((dance.bodies[0].velocity.x + 0.11818181818181818).abs() < 1e-12);
        assert!((dance.bodies[1].velocity.x - 0.08181818181818182).abs() < 1e-12);
        let momentum = dance.bodies[0].velocity + dance.bodies[1].velocity * 1.2;
        assert!((momentum - dvec3(-0.02, 0., 0.)).length() < 1e-12);
        assert!((dance.energy() - energy).abs() < 1e-12);
    }

    #[test]
    fn collision_exchanges_momentum_and_is_independent_of_step_size() {
        let mut fine = Dance::default();
        let mut coarse = Dance::default();
        for _ in 0..6000 {
            fine.advance(0.01);
        }
        coarse.advance(60.);
        assert!(fine.collisions > 0);
        for (a, b) in fine.bodies.iter().zip(coarse.bodies) {
            assert!((a.position - b.position).length() < 1e-8);
            assert!((a.velocity - b.velocity).length() < 1e-8);
        }
    }
}
