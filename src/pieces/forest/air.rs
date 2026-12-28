//! What hangs in the air: snow falling near and far, and mist between the trees.
use super::{ground, noise, smoothstep, snow::shaders, stream, Random, EYE, WANDER};
use crate::geometry::{sheet, Blend, Chunk, Drawing, Look, Painting, StaticGeometry, Texture};
use macroquad::prelude::*;
use miniquad::{TextureWrap, VertexAttribute, VertexFormat};

/// Flakes, and the metres of forest they fill.
const NEAR: (usize, f32) = (2160, 13.);
const BEYOND: [(usize, f32); 2] = [(2200, 20.), (4200, 54.)];
/// How far off each sheet of mist stands, give or take how far it is bowed.
pub const BOW: f32 = 1.5;
pub const SHEETS: [f32; 7] = [9., 14., 20., 28., 37., 48., 62.];
const CLOUD_TEXELS: usize = 128;

/// Snow behind the nearest mist and among it, and snow before it. Whatever is drawn hides what
/// is drawn later behind it, so the mist goes between them.
pub fn snowfall(shadow: &Drawing) -> [StaticGeometry; 2] {
    [&BEYOND[..], &[NEAR]].map(|falls| flakes(falls, shadow))
}

fn flakes(falls: &[(usize, f32)], shadow: &Drawing) -> StaticGeometry {
    let mut random = Random::new(8800);
    let mut chunk = Chunk::default();
    for (count, space) in falls {
        for _ in 0..*count {
            let first = (chunk.vertices.len() / 7) as u16;
            let own = [(); 4].map(|_| random.range(0., 1.));
            for corner in [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]] {
                chunk.vertices.extend(&own[..3]);
                chunk.vertices.extend(corner);
                chunk.vertices.extend([own[3], *space]);
            }
            chunk.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
    }
    // Only the nearest space holds what falls before all the mist, and is drawn after it.
    let own = format!(
        "const float NEAREST={:?};\nconst float MISTED={:?};\n",
        NEAR.1,
        SHEETS[0] + BOW + WANDER.z
    );
    let [vertex, fragment] = shaders(
        &own,
        include_str!("flakes.vert"),
        include_str!("flakes.frag"),
    );
    StaticGeometry::upload(
        &Look {
            vertex: &vertex,
            fragment: &fragment,
            attributes: &[
                VertexAttribute::new("place", VertexFormat::Float3),
                VertexAttribute::new("corner", VertexFormat::Float2),
                VertexAttribute::new("kind", VertexFormat::Float2),
            ],
            textures: &[("Shadow", Texture::Drawn(shadow))],
            blend: Blend::Over,
        },
        vec![chunk],
    )
}

/// Soft clouds of two unlike patterns, in red and green.
fn paint_clouds() -> Vec<u8> {
    let tiled = |x: usize, y: usize, seed: u32| {
        let p = vec2(x as f32, y as f32) / CLOUD_TEXELS as f32;
        let layers = [(4, 0.5), (8, 0.28), (16, 0.14), (32, 0.08)];
        let sum: f32 = layers
            .iter()
            .map(|&(cells, share)| share * noise(p * cells as f32, cells, seed + cells as u32))
            .sum();
        (sum * 255.) as u8
    };
    let texel = |i: usize| {
        let (x, y) = (i % CLOUD_TEXELS, i / CLOUD_TEXELS);
        [tiled(x, y, 60), tiled(x, y, 160), 0, 255]
    };
    (0..CLOUD_TEXELS * CLOUD_TEXELS).flat_map(texel).collect()
}

/// Upright sheets of mist from far to near, following the ground and thickest over low ground.
pub fn mist(shadow: &Drawing) -> StaticGeometry {
    const HEIGHTS: [f32; 6] = [0., 0.5, 1.2, 2.4, 4.2, 7.];
    let mut chunks = vec![];
    for (i, away) in SHEETS.iter().enumerate().rev() {
        let z = EYE.z - away;
        let half = away * 2.1 + 2.;
        let columns = (half * 2. / 1.6) as usize;
        let mut vertices = vec![];
        for height in HEIGHTS {
            for column in 0..columns {
                let x = EYE.x + half * (2. * column as f32 / (columns - 1) as f32 - 1.);
                // Bowed, so that no trunk line shows where it stands.
                let z = z + BOW * (x * 0.21 + i as f32 * 2.).sin();
                let floor = ground(x, z).max(stream::WATER);
                let low = 1. - smoothstep(0.6, 2.6, floor - stream::WATER);
                vertices.push([x, floor + height, z, height, 0.35 + 0.65 * low]);
            }
        }
        sheet(&mut chunks, &vertices, columns);
    }
    let [vertex, fragment] = shaders("", include_str!("mist.vert"), include_str!("mist.frag"));
    StaticGeometry::upload(
        &Look {
            vertex: &vertex,
            fragment: &fragment,
            attributes: &[
                VertexAttribute::new("position", VertexFormat::Float3),
                VertexAttribute::new("lie", VertexFormat::Float2),
            ],
            textures: &[
                (
                    "Clouds",
                    Texture::Painted(Painting {
                        texels: paint_clouds(),
                        size: CLOUD_TEXELS as u32,
                        wrap: TextureWrap::Repeat,
                    }),
                ),
                ("Shadow", Texture::Drawn(shadow)),
            ],
            blend: Blend::Over,
        },
        chunks,
    )
}
