use macroquad::math::{dvec3, DQuat, DVec3};
#[path = "geometry.rs"]
pub mod geometry;
use geometry::Solid;

const STEP: f64 = 1. / 120.;
const BOUNDS: DVec3 = DVec3::new(3.9, 2.25, 1.8);

#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub position: DVec3,
    pub velocity: DVec3,
    pub spin: DVec3,
    pub orientation: DQuat,
    pub radius: f64,
    pub mass: f64,
    pub inertia: f64,
}
impl Body {
    fn drift(&mut self, dt: f64) {
        self.position += self.velocity * dt;
        self.orientation = (DQuat::from_scaled_axis(self.spin * dt) * self.orientation).normalize();
    }
    fn point_velocity(&self, p: DVec3) -> DVec3 {
        self.velocity + self.spin.cross(p - self.position)
    }
}

pub struct Dance {
    pub bodies: [Body; 5],
    pub solids: [Solid; 5],
    pub collisions: usize,
    pub pair_collisions: usize,
    accumulator: f64,
    previous: [Body; 5],
}
impl Default for Dance {
    fn default() -> Self {
        let solids = std::array::from_fn(Solid::new);
        let positions = [
            (-2.65, 0.85, 0.45),
            (-1.1, -0.95, 0.0),
            (0., 0.95, -0.65),
            (1.35, -0.85, 0.6),
            (2.65, 0.8, -0.2),
        ];
        let bodies = std::array::from_fn(|i| {
            let radius = [1.05, 0.93, 1.0, 1.0, 0.95][i];
            let mass = 1. + i as f64 * 0.2;
            Body {
                position: dvec3(positions[i].0, positions[i].1, positions[i].2),
                velocity: dvec3(
                    (i as f64 * 2.3 + 0.4).cos(),
                    (i as f64 * 1.9).sin() * 0.7,
                    (i as f64 + 1.).cos() * 0.7,
                ) * 0.13,
                spin: dvec3(0.041 + i as f64 * 0.003, 0.065 - i as f64 * 0.004, 0.028),
                orientation: DQuat::from_scaled_axis(dvec3(0.4, 0.7, 0.2) * i as f64),
                radius,
                mass,
                inertia: mass * radius * radius * solids[i].inertia,
            }
        });
        Self {
            bodies,
            previous: bodies,
            solids,
            collisions: 0,
            pair_collisions: 0,
            accumulator: 0.,
        }
    }
}

struct Hull {
    vertices: Vec<DVec3>,
    normals: Vec<DVec3>,
    edges: Vec<DVec3>,
}
impl Hull {
    fn new(b: &Body, s: &Solid) -> Self {
        let vertices: Vec<_> = s
            .vertices
            .iter()
            .map(|v| b.position + b.orientation * (*v * b.radius))
            .collect();
        Self {
            normals: s.faces.iter().map(|(n, _)| b.orientation * *n).collect(),
            edges: s
                .edges
                .iter()
                .map(|(a, b)| (vertices[*b] - vertices[*a]).normalize())
                .collect(),
            vertices,
        }
    }
    fn support(&self, n: DVec3) -> Vec<DVec3> {
        let max = self
            .vertices
            .iter()
            .map(|v| v.dot(n))
            .fold(f64::NEG_INFINITY, f64::max);
        self.vertices
            .iter()
            .copied()
            .filter(|v| max - v.dot(n) < 1e-7)
            .collect()
    }
}

fn axis_gap(a: &Hull, b: &Hull, n: DVec3) -> (f64, DVec3) {
    let project = |h: &Hull| {
        h.vertices
            .iter()
            .map(|v| v.dot(n))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            })
    };
    let (al, ah) = project(a);
    let (bl, bh) = project(b);
    if bl - ah > al - bh {
        (bl - ah, n)
    } else {
        (al - bh, -n)
    }
}

fn separating_axis(a: &Hull, b: &Hull) -> Option<DVec3> {
    let mut best = (f64::NEG_INFINITY, DVec3::X);
    for n in a.normals.iter().chain(&b.normals).copied().chain(
        a.edges
            .iter()
            .flat_map(|x| b.edges.iter().map(move |y| x.cross(*y))),
    ) {
        if n.length_squared() < 1e-12 {
            continue;
        }
        let gap = axis_gap(a, b, n.normalize());
        if gap.0 > 0. {
            return None;
        }
        if gap.0 > best.0 {
            best = gap;
        }
    }
    Some(best.1)
}

fn segment_contact(a: DVec3, end_a: DVec3, b: DVec3, end_b: DVec3) -> DVec3 {
    let u = end_a - a;
    let v = end_b - b;
    let w = a - b;
    let on_a = |p: DVec3| a + u * ((p - a).dot(u) / u.length_squared()).clamp(0., 1.);
    let on_b = |p: DVec3| b + v * ((p - b).dot(v) / v.length_squared()).clamp(0., 1.);
    let mut pairs = vec![
        (a, on_b(a)),
        (end_a, on_b(end_a)),
        (on_a(b), b),
        (on_a(end_b), end_b),
    ];
    let den = u.length_squared() * v.length_squared() - u.dot(v).powi(2);
    if den.abs() > 1e-12 {
        let s = (u.dot(v) * v.dot(w) - v.length_squared() * u.dot(w)) / den;
        let t = (u.length_squared() * v.dot(w) - u.dot(v) * u.dot(w)) / den;
        if (0. ..=1.).contains(&s) && (0. ..=1.).contains(&t) {
            pairs.push((a + u * s, b + v * t));
        }
    }
    let (a, b) = pairs
        .into_iter()
        .min_by(|(a, b), (c, d)| a.distance_squared(*b).total_cmp(&c.distance_squared(*d)))
        .unwrap();
    (a + b) * 0.5
}

fn contact_point(a: &Hull, b: &Hull, n: DVec3) -> DVec3 {
    let a = a.support(n);
    let b = b.support(-n);
    if a.len() == 1 {
        return a[0];
    }
    if b.len() == 1 {
        return b[0];
    }
    if a.len() == 2 && b.len() == 2 {
        return segment_contact(a[0], a[1], b[0], b[1]);
    }
    // Clip the incident feature to the reference face, including parallel face contacts.
    let (mut polygon, face) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let center = face.iter().sum::<DVec3>() / face.len() as f64;
    let u = (face[0] - center).normalize();
    let v = n.cross(u);
    let mut face = face;
    face.sort_by(|a, b| {
        (*a - center)
            .dot(v)
            .atan2((*a - center).dot(u))
            .total_cmp(&(*b - center).dot(v).atan2((*b - center).dot(u)))
    });
    if polygon.len() > 2 {
        polygon.sort_by(|a, b| {
            (*a - center)
                .dot(v)
                .atan2((*a - center).dot(u))
                .total_cmp(&(*b - center).dot(v).atan2((*b - center).dot(u)))
        });
    }
    for i in 0..face.len() {
        let p = face[i];
        let edge = face[(i + 1) % face.len()] - p;
        let mut side = edge.cross(n).normalize();
        if side.dot(center - p) > 0. {
            side = -side;
        }
        let input = std::mem::take(&mut polygon);
        if input.is_empty() {
            return center;
        }
        for j in 0..input.len() {
            let a = input[j];
            let b = input[(j + 1) % input.len()];
            let da = side.dot(a - p);
            let db = side.dot(b - p);
            if da <= 1e-9 {
                polygon.push(a);
            }
            if (da < 0.) != (db < 0.) {
                polygon.push(a + (b - a) * da / (da - db));
            }
        }
    }
    if polygon.is_empty() {
        center
    } else {
        polygon.iter().sum::<DVec3>() / polygon.len() as f64
    }
}

fn impulse(a: &mut Body, b: Option<&mut Body>, point: DVec3, normal: DVec3) -> bool {
    let ra = point - a.position;
    let mut speed = -a.point_velocity(point).dot(normal);
    let mut inverse = 1. / a.mass + ra.cross(normal).length_squared() / a.inertia;
    if let Some(b) = b.as_ref() {
        speed += b.point_velocity(point).dot(normal);
        inverse += 1. / b.mass + (point - b.position).cross(normal).length_squared() / b.inertia;
    }
    if speed >= -1e-10 {
        return false;
    }
    let j = normal * (-2. * speed / inverse);
    a.velocity -= j / a.mass;
    a.spin -= ra.cross(j) / a.inertia;
    if let Some(b) = b {
        b.velocity += j / b.mass;
        b.spin += (point - b.position).cross(j) / b.inertia;
    }
    true
}

impl Dance {
    pub fn energy(&self) -> f64 {
        self.bodies
            .iter()
            .map(|b| {
                0.5 * (b.mass * b.velocity.length_squared() + b.inertia * b.spin.length_squared())
            })
            .sum()
    }
    pub fn advance(&mut self, dt: f64) {
        self.accumulator += dt;
        while self.accumulator >= STEP - 1e-12 {
            self.step();
            self.accumulator -= STEP;
        }
    }
    pub fn render_bodies(&self) -> [Body; 5] {
        let t = (self.accumulator / STEP).clamp(0., 1.);
        std::array::from_fn(|i| {
            let mut b = self.bodies[i];
            b.position = self.previous[i].position.lerp(b.position, t);
            b.orientation = self.previous[i].orientation.slerp(b.orientation, t);
            b
        })
    }
    fn step(&mut self) {
        self.previous = self.bodies;
        for b in &mut self.bodies {
            b.drift(STEP);
        }
        let hulls: Vec<_> = self
            .bodies
            .iter()
            .zip(&self.solids)
            .map(|(b, s)| Hull::new(b, s))
            .collect();
        for (i, hull) in hulls.iter().enumerate() {
            for axis in 0..3 {
                for sign in [-1., 1.] {
                    let mut n = DVec3::ZERO;
                    n[axis] = sign;
                    let points = hull.support(n);
                    if points[0][axis] * sign >= BOUNDS[axis] {
                        let p = points.iter().sum::<DVec3>() / points.len() as f64;
                        if impulse(&mut self.bodies[i], None, p, n) {
                            self.collisions += 1;
                        }
                    }
                }
            }
            for (j, other) in hulls.iter().enumerate().skip(i + 1) {
                if self.bodies[i]
                    .position
                    .distance_squared(self.bodies[j].position)
                    > (self.bodies[i].radius + self.bodies[j].radius).powi(2)
                {
                    continue;
                }
                if let Some(n) = separating_axis(hull, other) {
                    let p = contact_point(hull, other, n);
                    let (left, right) = self.bodies.split_at_mut(j);
                    if impulse(&mut left[i], Some(&mut right[0]), p, n) {
                        self.collisions += 1;
                        self.pair_collisions += 1;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_hours_conserve_linear_plus_rotational_energy() {
        let mut d = Dance::default();
        let initial = d.energy();
        let mut worst: f64 = 0.;
        for _ in 0..6 * 3600 * 60 {
            d.advance(1. / 60.);
            worst = worst.max((d.energy() / initial - 1.).abs());
            for (b, s) in d.bodies.iter().zip(&d.solids) {
                assert!(b.position.is_finite());
                assert!(Hull::new(b, s)
                    .vertices
                    .iter()
                    .all(|v| v.abs().cmple(BOUNDS + DVec3::splat(0.02)).all()));
            }
        }
        println!(
            "six hours: {} contacts, {} polyhedron pairs, relative energy error {worst:e}",
            d.collisions, d.pair_collisions
        );
        assert!(d.pair_collisions > 100);
        assert!(worst < 1e-10);
    }
    #[test]
    fn off_center_polyhedron_impact_changes_spin_and_conserves_momentum() {
        let mut d = Dance::default();
        for (i, b) in d.bodies.iter_mut().enumerate() {
            b.position = dvec3(30. + i as f64 * 4., 0., 0.);
            b.velocity = DVec3::ZERO;
            b.spin = DVec3::ZERO;
        }
        d.bodies[0].position = DVec3::ZERO;
        d.bodies[0].radius = 1.;
        d.bodies[0].orientation = DQuat::from_rotation_arc(dvec3(1., 1., 1.).normalize(), DVec3::X);
        d.bodies[0].inertia = d.bodies[0].mass * d.solids[0].inertia;
        d.bodies[1].radius = 1.;
        d.bodies[1].orientation = DQuat::IDENTITY;
        d.bodies[1].inertia = d.bodies[1].mass * d.solids[1].inertia;
        d.bodies[1].position = dvec3(1. + 1. / 3_f64.sqrt() + 0.01, 0.2, 0.1);
        d.bodies[0].velocity = DVec3::X * 0.1;
        let expected_impulse =
            0.2 / (1. / d.bodies[0].mass + 1. / d.bodies[1].mass + 0.05 / d.bodies[1].inertia);
        let energy = d.energy();
        let momentum = |d: &Dance| d.bodies.iter().map(|b| b.velocity * b.mass).sum::<DVec3>();
        let angular = |d: &Dance| {
            d.bodies
                .iter()
                .map(|b| b.position.cross(b.velocity * b.mass) + b.spin * b.inertia)
                .sum::<DVec3>()
        };
        let p = momentum(&d);
        let l = angular(&d);
        // Other bodies are stationary and cannot receive a wall impulse.
        for _ in 0..600 {
            d.advance(STEP);
            if d.pair_collisions > 0 {
                break;
            }
        }
        assert!(d.pair_collisions > 0);
        assert!(d.bodies[0].spin.length() < 1e-10);
        assert!(
            (d.bodies[1].spin - dvec3(0., -0.1, 0.2) * expected_impulse / d.bodies[1].inertia)
                .length()
                < 1e-10
        );
        assert!(d.bodies[1].spin.length() > 0.01);
        assert!((d.energy() - energy).abs() < 1e-12);
        assert!((momentum(&d) - p).length() < 1e-12);
        assert!((angular(&d) - l).length() < 1e-12);
    }
    #[test]
    fn polyhedra_can_pass_inside_overlapping_bounding_spheres() {
        let d = Dance::default();
        let mut a = d.bodies[1];
        let mut b = a;
        a.orientation = DQuat::IDENTITY;
        b.orientation = DQuat::IDENTITY;
        a.position = DVec3::ZERO;
        b.position = DVec3::X * 1.5 * a.radius;
        assert!(a.position.distance(b.position) < a.radius + b.radius);
        assert!(
            separating_axis(&Hull::new(&a, &d.solids[1]), &Hull::new(&b, &d.solids[1])).is_none()
        );
    }
    #[test]
    fn vertex_edge_and_face_contact_witnesses_are_on_the_features() {
        let d = Dance::default();
        let mut a = d.bodies[0];
        let mut b = d.bodies[1];
        a.position = DVec3::ZERO;
        a.radius = 1.;
        a.orientation = DQuat::from_rotation_arc(dvec3(1., 1., 1.).normalize(), DVec3::X);
        b.radius = 1.;
        b.orientation = DQuat::IDENTITY;
        b.position = dvec3(1. + 1. / 3_f64.sqrt(), 0.1, 0.1);
        let p = contact_point(
            &Hull::new(&a, &d.solids[0]),
            &Hull::new(&b, &d.solids[1]),
            DVec3::X,
        );
        assert!(p.distance(DVec3::X) < 1e-10);
        a = b;
        a.position = DVec3::ZERO;
        b.position = dvec3(2. / 3_f64.sqrt(), 0.4, 0.);
        let p = contact_point(
            &Hull::new(&a, &d.solids[1]),
            &Hull::new(&b, &d.solids[1]),
            DVec3::X,
        );
        assert!(p.distance(dvec3(1. / 3_f64.sqrt(), 0.2, 0.)) < 1e-10);
        let edge = |vertices| Hull {
            vertices,
            normals: vec![],
            edges: vec![],
        };
        let a = edge(vec![dvec3(0., -1., 0.), dvec3(0., 1., 0.)]);
        let b = edge(vec![dvec3(0., 0., -1.), dvec3(0., 0., 1.)]);
        assert!(contact_point(&a, &b, DVec3::X).length() < 1e-10);
        let p = segment_contact(DVec3::ZERO, DVec3::X, dvec3(2., -1., 0.), dvec3(3., 1., 0.));
        assert!(p.distance(dvec3(1.6, -0.3, 0.)) < 1e-10);
    }

    #[test]
    fn edge_cross_axes_detect_separation_missed_by_face_normals() {
        let d = Dance::default();
        let mut a = d.bodies[1];
        let mut b = a;
        a.radius = 1.;
        a.position = DVec3::ZERO;
        a.orientation = DQuat::IDENTITY;
        b.radius = 1.;
        b.position = dvec3(1.362537932660158, 0.9039953404484269, 0.36411795199321584);
        b.orientation = DQuat::from_xyzw(
            -0.628010889114797,
            0.6481732931687307,
            -0.13140605832889557,
            -0.41012943446003436,
        );
        let a = Hull::new(&a, &d.solids[1]);
        let b = Hull::new(&b, &d.solids[1]);
        assert!(a
            .normals
            .iter()
            .chain(&b.normals)
            .all(|n| axis_gap(&a, &b, *n).0 < 0.));
        assert!(separating_axis(&a, &b).is_none());
    }

    #[test]
    fn rendering_interpolates_between_fixed_physics_steps() {
        let mut d = Dance::default();
        d.advance(STEP * 2.);
        let a = d.render_bodies();
        d.advance(STEP * 0.25);
        let b = d.render_bodies();
        for i in 0..5 {
            assert!(
                (b[i].position - a[i].position - d.bodies[i].velocity * STEP * 0.25).length()
                    < 1e-12
            );
            assert!(a[i].orientation.dot(b[i].orientation).abs() < 1.);
        }
    }

    #[test]
    fn frame_partition_does_not_change_the_dance() {
        let mut a = Dance::default();
        let mut b = Dance::default();
        for _ in 0..600 {
            a.advance(1. / 60.);
        }
        b.advance(10.);
        for (a, b) in a.bodies.iter().zip(&b.bodies) {
            assert!(a.position.distance(b.position) < 1e-10);
            assert!(a.spin.distance(b.spin) < 1e-10);
        }
    }
}
