use macroquad::math::{dvec3, DVec2, DVec3};

pub struct Solid {
    pub vertices: Vec<DVec3>,
    pub faces: Vec<(DVec3, f64)>,
    pub edges: Vec<(usize, usize)>,
    pub inertia: f64,
}

impl Solid {
    pub fn new(kind: usize) -> Self {
        let phi = (1. + 5_f64.sqrt()) / 2.;
        let mut vertices = Vec::new();
        match kind {
            0 => vertices.extend([
                dvec3(1., 1., 1.),
                dvec3(1., -1., -1.),
                dvec3(-1., 1., -1.),
                dvec3(-1., -1., 1.),
            ]),
            1 | 3 => {
                for x in [-1., 1.] {
                    for y in [-1., 1.] {
                        for z in [-1., 1.] {
                            vertices.push(dvec3(x, y, z));
                        }
                    }
                }
                if kind == 3 {
                    for a in [-1., 1.] {
                        for b in [-1., 1.] {
                            vertices.extend([
                                dvec3(0., a / phi, b * phi),
                                dvec3(a / phi, b * phi, 0.),
                                dvec3(b * phi, 0., a / phi),
                            ]);
                        }
                    }
                }
            }
            2 => {
                for axis in [DVec3::X, DVec3::Y, DVec3::Z] {
                    vertices.extend([axis, -axis]);
                }
            }
            _ => {
                for a in [-1., 1.] {
                    for b in [-1., 1.] {
                        vertices.extend([
                            dvec3(0., a, b * phi),
                            dvec3(a, b * phi, 0.),
                            dvec3(b * phi, 0., a),
                        ]);
                    }
                }
            }
        }
        for v in &mut vertices {
            *v = v.normalize();
        }
        let mut faces: Vec<(DVec3, f64)> = Vec::new();
        for i in 0..vertices.len() {
            for j in i + 1..vertices.len() {
                for k in j + 1..vertices.len() {
                    let mut n = (vertices[j] - vertices[i])
                        .cross(vertices[k] - vertices[i])
                        .normalize_or_zero();
                    if n.length_squared() < 0.9 {
                        continue;
                    }
                    if n.dot(vertices[i]) < 0. {
                        n = -n;
                    }
                    let d = n.dot(vertices[i]);
                    if vertices.iter().any(|v| n.dot(*v) > d + 1e-8) {
                        continue;
                    }
                    if !faces.iter().any(|(p, _)| p.dot(n) > 1. - 1e-8) {
                        faces.push((n, d));
                    }
                }
            }
        }
        let mut edges = Vec::new();
        for i in 0..vertices.len() {
            for j in i + 1..vertices.len() {
                if faces
                    .iter()
                    .filter(|(n, d)| {
                        (n.dot(vertices[i]) - d).abs() < 1e-8
                            && (n.dot(vertices[j]) - d).abs() < 1e-8
                    })
                    .count()
                    == 2
                {
                    edges.push((i, j));
                }
            }
        }
        let mut volume = 0.;
        let mut moment = 0.;
        for (n, d) in &faces {
            let center = *n * *d;
            let mut polygon: Vec<_> = vertices
                .iter()
                .copied()
                .filter(|v| (n.dot(*v) - d).abs() < 1e-8)
                .collect();
            let u = (polygon[0] - center).normalize();
            let v = n.cross(u);
            polygon.sort_by(|a, b| {
                a.dot(v)
                    .atan2(a.dot(u))
                    .total_cmp(&b.dot(v).atan2(b.dot(u)))
            });
            for i in 0..polygon.len() {
                let a = polygon[i];
                let b = polygon[(i + 1) % polygon.len()];
                let vol = center.dot(a.cross(b)).abs() / 6.;
                volume += vol;
                moment += vol
                    * (center.length_squared()
                        + a.length_squared()
                        + b.length_squared()
                        + center.dot(a)
                        + center.dot(b)
                        + a.dot(b))
                    / 10.;
            }
        }
        Self {
            vertices,
            faces,
            edges,
            inertia: (2. / 3.) * moment / volume,
        }
    }
}

/// A face coset followed by two dihedral mirrors selects a face-edge-vertex
/// chamber of A3, B3 or H3. Axes point from each face center to an edge midpoint.
pub struct FaceChamber {
    pub axes: Vec<DVec3>,
    pub apothem: f64,
    pub edge_scale: f64,
    pub mirrors: [DVec2; 2],
}

impl FaceChamber {
    pub fn new(solid: &Solid) -> Self {
        let axes = solid
            .faces
            .iter()
            .map(|(n, d)| {
                let &(a, b) = solid
                    .edges
                    .iter()
                    .find(|&&(a, b)| {
                        (n.dot(solid.vertices[a]) - d).abs() < 1e-8
                            && (n.dot(solid.vertices[b]) - d).abs() < 1e-8
                    })
                    .unwrap();
                ((solid.vertices[a] + solid.vertices[b]) * 0.5 - *n * *d).normalize()
            })
            .collect::<Vec<_>>();
        let (n, d) = solid.faces[0];
        let sides = solid
            .vertices
            .iter()
            .filter(|v| (n.dot(**v) - d).abs() < 1e-8)
            .count();
        // Only vertices on this face determine its in-plane edge distance.
        let apothem = solid
            .vertices
            .iter()
            .filter(|v| (n.dot(**v) - d).abs() < 1e-8)
            .map(|v| v.dot(axes[0]))
            .fold(f64::NEG_INFINITY, f64::max);
        let adjacent = solid
            .faces
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 0)
            .map(|(_, (m, _))| n.dot(*m))
            .fold(-1., f64::max);
        let angle = std::f64::consts::PI / sides as f64;
        Self {
            axes,
            apothem,
            edge_scale: (1. - adjacent * adjacent).sqrt(),
            mirrors: [
                DVec2::new((2. * angle).sin(), -(2. * angle).cos()),
                DVec2::new(angle.sin(), -angle.cos()),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fold(mut q: DVec2, chamber: &FaceChamber) -> DVec2 {
        for mirror in chamber.mirrors {
            q.y = q.y.abs();
            q -= 2. * q.dot(mirror).min(0.) * mirror;
        }
        q.y = q.y.abs();
        q
    }

    #[test]
    fn chambers_are_solid_symmetries_and_match_all_edge_searches() {
        let mut samples = 0;
        for (kind, order) in [24, 48, 48, 120, 120].into_iter().enumerate() {
            let solid = Solid::new(kind);
            let chamber = FaceChamber::new(&solid);
            let chart = |p: DVec3, face: usize| {
                let u = chamber.axes[face];
                let n = solid.faces[face].0;
                dvec3(p.dot(u), p.dot(n.cross(u)), p.dot(n))
            };
            let canonical: Vec<_> = solid.vertices.iter().map(|v| chart(*v, 0)).collect();
            let sides = solid
                .vertices
                .iter()
                .filter(|v| (solid.faces[0].0.dot(**v) - solid.faces[0].1).abs() < 1e-8)
                .count();
            assert_eq!(solid.faces.len() * sides * 2, order);
            for (face, &(n, d)) in solid.faces.iter().enumerate() {
                // Every chart is a full-solid symmetry, not merely a face rotation.
                for &v in &solid.vertices {
                    assert!(canonical.iter().any(|c| c.distance(chart(v, face)) < 1e-8));
                }
                for &(a, b) in &solid.edges {
                    if (n.dot(solid.vertices[a]) - d).abs() > 1e-8
                        || (n.dot(solid.vertices[b]) - d).abs() > 1e-8
                    {
                        continue;
                    }
                    for along in 0..=16 {
                        for radial in 0..=16 {
                            let edge =
                                solid.vertices[a].lerp(solid.vertices[b], along as f64 / 16.);
                            let p = (n * d).lerp(edge, radial as f64 / 16.);
                            let q3 = chart(p, face);
                            let q = fold(DVec2::new(q3.x, q3.y), &chamber);
                            let gap = (chamber.apothem - q.x) * chamber.edge_scale;
                            let mut expected = f64::INFINITY;
                            let mut edge_gap = f64::INFINITY;
                            let mut tangent = 0.;
                            let neighbor_dot = solid
                                .faces
                                .iter()
                                .enumerate()
                                .filter(|(j, _)| *j != face)
                                .map(|(_, (m, _))| n.dot(*m))
                                .fold(-1., f64::max);
                            for (j, &(m, h)) in solid.faces.iter().enumerate() {
                                if j == face {
                                    continue;
                                }
                                let distance = (h - m.dot(p)).abs();
                                expected = expected.min(distance);
                                // At a vertex, a nonadjacent face may tie at zero
                                // gap but its plane intersection is not an edge.
                                if (n.dot(m) - neighbor_dot).abs() < 1e-8 && distance < edge_gap {
                                    edge_gap = distance;
                                    tangent = p.dot(n.cross(m).normalize()).abs();
                                }
                            }
                            assert!((gap - expected).abs() < 1e-8, "kind {kind} face {face}");
                            assert!((q.y - tangent).abs() < 1e-8, "kind {kind} face {face} along {along} radial {radial} q {q:?} tangent {tangent} gap {gap}");
                            assert!(
                                q.y >= -1e-9
                                    && q.x * chamber.mirrors[1].x + q.y * chamber.mirrors[1].y
                                        >= -1e-9
                            );
                            samples += 1;
                        }
                    }
                }
            }
            // The two in-face mirrors also preserve every vertex of the solid.
            for mirror in chamber.mirrors.into_iter().chain([DVec2::Y]) {
                for &p in &canonical {
                    let m = mirror.extend(0.);
                    let reflected = p - 2. * p.dot(m) * m;
                    assert!(canonical.iter().any(|c| c.distance(reflected) < 1e-8));
                }
            }
        }
        eprintln!("chamber edge comparisons: {samples}");
    }

    #[test]
    fn cube_lattice_matches_repeated_reflections() {
        let h = 1. / 3_f64.sqrt();
        for seed in 1..=100 {
            let start = dvec3(0.13, -0.23, 0.31);
            let ray = dvec3(
                (seed as f64).sin(),
                (seed as f64 * 2.3).cos(),
                (seed as f64 * 0.7).sin(),
            )
            .normalize();
            let mut next = (DVec3::splat(h) - ray.signum() * start) / ray.abs();
            let stride = DVec3::splat(2. * h) / ray.abs();
            let mut p = start;
            let mut r = ray;
            let mut previous = 0.;
            for _ in 0..64 {
                let axis = if next.x <= next.y && next.x <= next.z {
                    0
                } else if next.y <= next.z {
                    1
                } else {
                    2
                };
                let t = next[axis];
                next[axis] += stride[axis];
                let unfolded = start + ray * t;
                let folded = unfolded
                    .to_array()
                    .map(|x| h - ((x + h).rem_euclid(4. * h) - 2. * h).abs());
                let times = (DVec3::splat(h) - r.signum() * p) / r.abs();
                let hit = times.min_element();
                p += r * hit;
                assert!((t - previous - hit).abs() < 1e-9);
                assert!(p.distance(DVec3::from_array(folded)) < 1e-9);
                r[axis] = -r[axis];
                previous = t;
            }
        }
    }

    #[test]
    fn regular_solids_and_cube_inertia() {
        for (i, (v, e, f)) in [
            (4, 6, 4),
            (8, 12, 6),
            (6, 12, 8),
            (20, 30, 12),
            (12, 30, 20),
        ]
        .into_iter()
        .enumerate()
        {
            let s = Solid::new(i);
            assert_eq!((s.vertices.len(), s.edges.len(), s.faces.len()), (v, e, f));
            assert!(s
                .faces
                .iter()
                .all(|(_, d)| (d - s.faces[0].1).abs() < 1e-12));
        }
        assert!((Solid::new(1).inertia - 2. / 9.).abs() < 1e-12);
    }
}
