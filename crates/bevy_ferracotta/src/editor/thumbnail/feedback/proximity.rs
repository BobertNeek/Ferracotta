//! Nearest surface samples. A bounding box alone cannot establish contact.
use super::*;

type Face = [usize; 3];

struct Node {
    lo: Vec3,
    hi: Vec3,
    children: Option<Box<[Node; 2]>>,
    faces: Vec<Face>,
}

impl Node {
    fn build(points: &[Vec3], mut faces: Vec<Face>) -> Self {
        let mut lo = Vec3::INFINITY;
        let mut hi = Vec3::NEG_INFINITY;
        for &i in faces.iter().flatten() {
            lo = lo.min(points[i]);
            hi = hi.max(points[i]);
        }
        let children = if faces.len() > 12 {
            let span = hi - lo;
            let axis = if span.x >= span.y.max(span.z) {
                0
            } else if span.y >= span.z {
                1
            } else {
                2
            };
            let mid = faces.len() / 2;
            let key = |f: &Face| f.iter().map(|&i| points[i][axis]).sum::<f32>();
            faces.select_nth_unstable_by(mid, |a, b| key(a).total_cmp(&key(b)));
            let right = faces.split_off(mid);
            Some(Box::new([Self::build(points, std::mem::take(&mut faces)), Self::build(points, right)]))
        } else {
            None
        };
        Self { lo, hi, faces, children }
    }

    fn distance2(&self, p: Vec3) -> f32 {
        p.distance_squared(p.clamp(self.lo, self.hi))
    }

    fn nearest(&self, p: Vec3, s: &Surface, best: &mut (f32, bool)) {
        if self.distance2(p) >= best.0 {
            return;
        }
        if let Some(pair) = &self.children {
            let i = usize::from(pair[0].distance2(p) > pair[1].distance2(p));
            pair[i].nearest(p, s, best);
            pair[1 - i].nearest(p, s, best);
            return;
        }
        for &f in &self.faces {
            let [a, b, c] = f.map(|i| s.points[i]);
            let q = closest(p, a, b, c);
            let d = p.distance_squared(q);
            if d < best.0 {
                let [u, v, w] = f.map(|i| s.normals[i]);
                *best = (d, (p - q).dot(u + v + w) < 0.);
            }
        }
    }
}

// Project onto the triangle plane if inside, otherwise onto the nearest edge.
fn closest(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let n = (b - a).cross(c - a);
    let edges = [(a, b), (b, c), (c, a)];
    if n.length_squared() > 1e-20 && edges.iter().all(|&(v, w)| n.dot((w - v).cross(p - v)) >= 0.) {
        return p - n * ((p - a).dot(n) / n.length_squared());
    }
    let mut best = a;
    for (v, w) in edges {
        let d = w - v;
        let q = v + d * ((p - v).dot(d) / d.length_squared().max(1e-20)).clamp(0., 1.);
        if p.distance_squared(q) < p.distance_squared(best) {
            best = q;
        }
    }
    best
}

pub(super) struct Surface {
    pub id: Option<u32>,
    pub side: bool,
    pub points: Vec<Vec3>,
    normals: Vec<Vec3>,
    tree: Node,
}

pub(super) struct Contact {
    pub gap: f32,
    pub inside: f32,
    pub depth: f32,
}

impl Surface {
    pub fn new(id: Option<u32>, side: bool, m: &BakedMesh, tf: Transform) -> Self {
        let points: Vec<_> = m.positions.iter().map(|&p| tf.transform_point(Vec3::from_array(p))).collect();
        let normals =
            m.normals.iter().map(|&n| (tf.rotation * (Vec3::from_array(n) / tf.scale)).normalize_or_zero()).collect();
        let faces = m.indices.as_chunks::<3>().0.iter().map(|t| t.map(|i| i as usize)).collect();
        let tree = Node::build(&points, faces);
        Self { id, side, points, normals, tree }
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        (self.tree.lo, self.tree.hi)
    }
    pub fn center(&self) -> Vec3 {
        (self.tree.lo + self.tree.hi) * 0.5
    }
    pub fn overlaps(&self, o: &Self) -> bool {
        self.tree.lo.cmple(o.tree.hi).all() && o.tree.lo.cmple(self.tree.hi).all()
    }
    pub fn coincident(&self, o: &Self) -> bool {
        self.points.len() == o.points.len()
            && self.points.iter().zip(&o.points).all(|(p, q)| p.distance_squared(*q) < 1e-8)
    }
    pub fn probe(&self, o: &Self) -> Contact {
        let mut gap = f32::INFINITY;
        let mut depth = 0_f32;
        let mut inside = 0;
        let mut total = 0;
        for &p in self.points.iter().step_by(self.points.len().div_ceil(512)) {
            total += 1;
            let mut hit = (f32::INFINITY, false);
            o.tree.nearest(p, o, &mut hit);
            let d = hit.0.sqrt();
            gap = gap.min(d);
            // Orient distance with vertex normals, independent of triangle winding.
            if hit.1 && d > 0.001 && o.tree.distance2(p) == 0. {
                inside += 1;
                depth = depth.max(d);
                gap = 0.;
            }
        }
        Contact { gap, inside: inside as f32 / total as f32, depth }
    }
}
