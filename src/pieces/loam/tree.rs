//! A tree of boxes to find what a ray meets, walked without a stack: a node that is missed says
//! where to go on.
use lull::rest;
use macroquad::prelude::{vec3, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub low: Vec3,
    pub high: Vec3,
}
impl Bounds {
    pub const NONE: Self = Self {
        low: Vec3::splat(f32::MAX),
        high: Vec3::splat(f32::MIN),
    };
    pub fn with(self, other: Self) -> Self {
        Self {
            low: self.low.min(other.low),
            high: self.high.max(other.high),
        }
    }
    pub fn corners(self) -> impl Iterator<Item = Vec3> {
        (0..8).map(move |i| {
            let side = |k: usize| [self.low[k], self.high[k]][i >> k & 1];
            vec3(side(0), side(1), side(2))
        })
    }
    fn area(self) -> f32 {
        let d = (self.high - self.low).max(Vec3::ZERO);
        d.x * d.y + d.y * d.z + d.z * d.x
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub bounds: Bounds,
    /// The next to look at when this is missed or done with, or -1.
    pub skip: i32,
    /// What it holds of `order`, or none if more nodes follow.
    pub first: u32,
    pub count: u32,
}

const BINS: usize = 12;

/// Nodes in the order a ray that enters all of them walks them, and the order of the items.
pub async fn tree(items: &[Bounds], most: usize, facing: Vec3) -> (Vec<Node>, Vec<u32>) {
    let middle: Vec<Vec3> = items.iter().map(|b| (b.low + b.high) * 0.5).collect();
    let mut order: Vec<u32> = (0..items.len() as u32).collect();
    let mut nodes: Vec<Node> = Vec::with_capacity(items.len() * 2 / most.max(1) + 1);
    // The stretch of the order a node is to hold, and the node to go on to after it, known once
    // that is made.
    let mut waiting = vec![(0, items.len(), None::<usize>)];
    let mut after: Vec<Option<usize>> = Vec::new();
    // Which node begins each stretch, by the stretch it stands before.
    let mut looked = 0;
    while let Some((from, to, parent)) = waiting.pop() {
        looked += to - from;
        if looked > 20_000 {
            looked = 0;
            rest().await;
        }
        let part = &mut order[from..to];
        let (mut bounds, mut spread) = (Bounds::NONE, Bounds::NONE);
        for &i in part.iter() {
            let i = i as usize;
            bounds = bounds.with(items[i]);
            spread.low = spread.low.min(middle[i]);
            spread.high = spread.high.max(middle[i]);
        }
        let at = nodes.len();
        let count = part.len();
        nodes.push(Node {
            bounds,
            skip: -1,
            first: from as u32,
            count: count as u32,
        });
        after.push(parent);
        if count <= 1 {
            continue;
        }
        let size = spread.high - spread.low;
        let mut best = (
            if count <= most {
                count as f32 * bounds.area()
            } else {
                f32::MAX
            },
            0,
            0,
        );
        for axis in 0..3 {
            if size[axis] <= 1e-7 {
                continue;
            }
            let scale = BINS as f32 * 0.9999 / size[axis];
            let mut bins = [(Bounds::NONE, 0usize); BINS];
            for &i in part.iter() {
                let i = i as usize;
                let bin = &mut bins[((middle[i][axis] - spread.low[axis]) * scale) as usize];
                *bin = (bin.0.with(items[i]), bin.1 + 1);
            }
            let mut right = [0.; BINS];
            let mut sum = (Bounds::NONE, 0);
            for k in (1..BINS).rev() {
                sum = (sum.0.with(bins[k].0), sum.1 + bins[k].1);
                right[k] = if sum.1 == 0 {
                    0.
                } else {
                    sum.0.area() * sum.1 as f32
                };
            }
            let mut sum = (Bounds::NONE, 0);
            for k in 0..BINS - 1 {
                sum = (sum.0.with(bins[k].0), sum.1 + bins[k].1);
                if sum.1 == 0 || sum.1 == count {
                    continue;
                }
                let cost = 0.8 * bounds.area() + sum.0.area() * sum.1 as f32 + right[k + 1];
                if cost < best.0 {
                    best = (cost, axis, k + 1);
                }
            }
        }
        let cut = if best.2 > 0 {
            let (_, axis, k) = best;
            let scale = BINS as f32 * 0.9999 / size[axis];
            let mut cut = 0;
            for i in 0..count {
                if (((middle[part[i] as usize][axis] - spread.low[axis]) * scale) as usize) < k {
                    part.swap(i, cut);
                    cut += 1;
                }
            }
            // What faces the eye comes first, so that it hides the rest early.
            if facing[axis] > 0. {
                part.reverse();
                cut = count - cut;
            }
            cut
        } else if count <= most {
            continue;
        } else {
            count / 2
        };
        nodes[at].count = 0;
        waiting.push((from + cut, to, Some(at)));
        waiting.push((from, from + cut, Some(at)));
    }
    // Each node is followed by all beneath it: where that ends is where to skip to.
    let total = nodes.len() as i32;
    let mut end: Vec<i32> = (0..total).map(|i| i + 1).collect();
    for i in (0..nodes.len()).rev() {
        if let Some(parent) = after[i] {
            end[parent] = end[parent].max(end[i]);
        }
        nodes[i].skip = if end[i] >= total { -1 } else { end[i] };
    }
    (nodes, order)
}

#[cfg(test)]
mod tests {
    use super::super::scene::tests::at_once;
    use super::*;
    use macroquad::prelude::vec3;

    fn enters(bounds: &Bounds, from: Vec3, way: Vec3) -> bool {
        let (a, b) = ((bounds.low - from) / way, (bounds.high - from) / way);
        a.min(b).max_element() <= a.max(b).min_element() && a.max(b).min_element() > 0.
    }

    #[test]
    fn a_walk_finds_all_a_ray_enters() {
        let chance = |i: usize, k: u64| lull::loam_state::chance(i as u64, k);
        let items: Vec<_> = (0..3000)
            .map(|i| {
                let at = vec3(chance(i, 0), chance(i, 1), chance(i, 2)) * 50.;
                let half = vec3(chance(i, 3), chance(i, 4), chance(i, 5)) * 2.;
                Bounds {
                    low: at - half,
                    high: at + half,
                }
            })
            .collect();
        for most in [1, 4] {
            let (nodes, order) = at_once(tree(&items, most, Vec3::Y));
            for ray in 0..200 {
                let from = vec3(chance(ray, 6), chance(ray, 7), chance(ray, 8)) * 60. - 5.;
                let way = vec3(chance(ray, 9), chance(ray, 10), chance(ray, 11)) - 0.5;
                let mut found: Vec<u32> = Vec::new();
                let mut at = 0;
                while at >= 0 {
                    let node = &nodes[at as usize];
                    let inside = enters(&node.bounds, from, way);
                    if inside && node.count > 0 {
                        let held = node.first as usize..(node.first + node.count) as usize;
                        found.extend(
                            order[held]
                                .iter()
                                .filter(|i| enters(&items[**i as usize], from, way)),
                        );
                    }
                    at = if inside && node.count == 0 {
                        at + 1
                    } else {
                        node.skip
                    };
                }
                found.sort();
                let all =
                    (0..items.len() as u32).filter(|i| enters(&items[*i as usize], from, way));
                assert_eq!(found, all.collect::<Vec<_>>());
            }
        }
    }
}
