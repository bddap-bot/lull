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
    // Moved about whole, so that those of a node lie side by side.
    let mut order: Vec<(Bounds, u32)> = items.iter().copied().zip(0..).collect();
    // Twice as far out as it is, which sorts them no less.
    let middle = |bounds: &Bounds| bounds.low + bounds.high;
    let mut nodes: Vec<Node> = Vec::with_capacity(items.len() * 2 / most.max(1) + 1);
    // The stretch of the order a node is to hold, and the node it is part of.
    let mut waiting = vec![(0, items.len(), None::<usize>)];
    let mut after: Vec<Option<usize>> = Vec::with_capacity(nodes.capacity());
    let mut looked = 0;
    while let Some((from, to, parent)) = waiting.pop() {
        looked += to - from;
        if looked > 20_000 {
            looked = 0;
            rest().await;
        }
        let part = &mut order[from..to];
        let (mut bounds, mut spread) = (Bounds::NONE, Bounds::NONE);
        for (item, _) in part.iter() {
            bounds = bounds.with(*item);
            let middle = middle(item);
            spread = spread.with(Bounds {
                low: middle,
                high: middle,
            });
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
        // More than there are items would tell no more.
        let many = BINS.min(count + 2);
        let scale = Vec3::splat(many as f32 * 0.9999) / size.max(Vec3::splat(1e-7));
        let mut bins = [[(Bounds::NONE, 0_u32); BINS]; 3];
        for (item, _) in part.iter() {
            let bin = (middle(item) - spread.low) * scale;
            for (axis, bins) in bins.iter_mut().enumerate() {
                let bin = &mut bins[(bin[axis] as usize).min(BINS - 1)];
                *bin = (bin.0.with(*item), bin.1 + 1);
            }
        }
        let mut best = (
            if count <= most {
                count as f32 * bounds.area()
            } else {
                f32::MAX
            },
            0,
            0,
        );
        for (axis, bins) in bins.iter().enumerate() {
            if size[axis] <= 1e-7 {
                continue;
            }
            let more = |sum: (Bounds, u32), bin: &(Bounds, u32)| match bin.1 {
                0 => sum,
                _ => (sum.0.with(bin.0), sum.1 + bin.1),
            };
            let mut right = [0.; BINS];
            let mut sum = (Bounds::NONE, 0);
            for k in (1..many).rev() {
                sum = more(sum, &bins[k]);
                right[k] = match (sum.1, bins[k].1) {
                    (0, _) => 0.,
                    (_, 0) => right[k + 1],
                    _ => sum.0.area() * sum.1 as f32,
                };
            }
            let mut sum = (Bounds::NONE, 0);
            for k in 0..many - 1 {
                if bins[k].1 == 0 {
                    continue;
                }
                sum = more(sum, &bins[k]);
                if sum.1 == count as u32 {
                    break;
                }
                let cost = 0.8 * bounds.area() + sum.0.area() * sum.1 as f32 + right[k + 1];
                if cost < best.0 {
                    best = (cost, axis, k + 1);
                }
            }
        }
        let cut = if best.2 > 0 {
            let (_, axis, k) = best;
            let mut cut = 0;
            for i in 0..count {
                let bin = (middle(&part[i].0)[axis] - spread.low[axis]) * scale[axis];
                if (bin as usize) < k {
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
    (nodes, order.into_iter().map(|(_, i)| i).collect())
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
