use macroquad::math::{dvec3, DVec3};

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

#[cfg(test)]
mod tests {
    use super::*;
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
