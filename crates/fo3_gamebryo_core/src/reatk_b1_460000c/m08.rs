//! m08: 0x0047a850, 0x00475f70, 0x004647c0, 0x00479c00.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x0047a850: normal welding ----

/// 3D point with the standard vector operations used by the trace.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pt {
    /// x
    pub x: f32,
    /// y
    pub y: f32,
    /// z
    pub z: f32,
}

impl Pt {
    /// Construct.
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    /// Subtraction (canon point-difference seam operation).
    pub fn sub(self, other: Pt) -> Pt {
        Pt::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
    /// Addition.
    pub fn add(self, other: Pt) -> Pt {
        Pt::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
    /// Euclidean length.
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    /// In-place normalize; a zero vector is left unchanged in the draft
    /// (canon behavior for a zero length is outside the verified trace).
    pub fn normalize(&mut self) {
        let len = self.length();
        if len != 0.0 {
            self.x /= len;
            self.y /= len;
            self.z /= len;
        }
    }
}

/// 3x3 matrix (row-major).
pub type Mat3 = [[f32; 3]; 3];

/// Standard matrix product a * b.
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// Standard matrix-times-point.
pub fn mat_apply(m: &Mat3, p: &Pt) -> Pt {
    Pt::new(
        m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z,
        m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z,
        m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z,
    )
}

/// World transform stub.
#[derive(Clone, Copy)]
pub struct Transform {
    /// Rotation part.
    pub rotation: Mat3,
    /// Translation part.
    pub translation: Pt,
    /// Scale part.
    pub scale: f32,
}

impl Transform {
    /// Identity transform.
    pub fn identity() -> Self {
        Self {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: Pt::new(0.0, 0.0, 0.0),
            scale: 1.0,
        }
    }
}

/// Weld entry: (first, second, best distance).
#[derive(Clone, Copy)]
pub struct WeldEntry {
    /// First index.
    pub first: u32,
    /// Second index.
    pub second: u32,
    /// Best distance.
    pub best: f32,
}

/// Pair map with 37 buckets. The hash function of canon is
/// unidentified; the draft uses key % 37 as the named seam choice and
/// enumerates buckets in order, entries in insertion order.
pub struct PairMap {
    /// Buckets.
    pub buckets: Vec<Vec<(u32, WeldEntry)>>,
    /// Scan cursor: (bucket, index).
    pub cursor: Option<(usize, usize)>,
}

impl PairMap {
    /// New map with n zeroed buckets.
    pub fn new(n: usize) -> Self {
        Self { buckets: vec![Vec::new(); n], cursor: None }
    }
    fn bucket(&self, key: u32) -> usize {
        (key as usize) % self.buckets.len()
    }
    /// Lookup seam.
    pub fn get(&self, key: u32) -> Option<WeldEntry> {
        let b = self.bucket(key);
        self.buckets[b].iter().find(|(k, _)| *k == key).map(|(_, e)| *e)
    }
    /// Insert/update seam.
    pub fn insert(&mut self, key: u32, entry: WeldEntry) {
        let b = self.bucket(key);
        if let Some(slot) = self.buckets[b].iter_mut().find(|(k, _)| *k == key) {
            slot.1 = entry;
        } else {
            self.buckets[b].push((key, entry));
        }
    }
    /// Begin enumeration (canon first-position seam).
    pub fn start_scan(&mut self) {
        self.cursor = Some((0, 0));
    }
    /// Advance enumeration (canon next seam): returns (key, entry).
    pub fn next_scan(&mut self) -> Option<(u32, WeldEntry)> {
        let (mut b, mut i) = self.cursor?;
        loop {
            if b >= self.buckets.len() {
                self.cursor = None;
                return None;
            }
            if i < self.buckets[b].len() {
                let item = self.buckets[b][i];
                self.cursor = Some((b, i + 1));
                return Some(item);
            }
            b += 1;
            i = 0;
        }
    }
}

/// Geometry for welding.
pub struct WeldGeometry {
    /// Identity token (canon pointer identity).
    pub id: usize,
    /// Vertices.
    pub vertices: Vec<Pt>,
    /// Normals.
    pub normals: Vec<Pt>,
    /// World transform.
    pub world: Transform,
    /// Recorded data mark seam calls.
    pub mark_log: Vec<u32>,
    /// Whether geometry data exists (null data in canon yields null
    /// vertex/normal pointers and an early false).
    pub data_present: bool,
}

/// Seams for welding.
pub struct WeldSeams {
    /// World positions seam: geometry -> position array.
    pub positions: Box<dyn FnMut(&WeldGeometry) -> Option<Vec<Pt>>>,
    /// Inverse world rotation seam.
    pub inv_rot: Box<dyn FnMut(&Transform) -> Mat3>,
    /// Approximate equality seam: (a, b, epsilon) -> bool.
    pub approx: Box<dyn FnMut(f32, f32, f32) -> bool>,
    /// Transform derivation seam (result unused by the trace).
    pub derive: Box<dyn FnMut(&Transform)>,
}

/// 0x0047a850: weld target normals to the nearest source normals.
/// Null or identical geometries, missing data, or empty arrays return
/// false. The combined rotation is (target inverse seam) * (source
/// world rotation). For each target vertex, the nearest source position
/// (strictly below the running best, starting at the threshold or
/// f32::MAX when negative) is recorded in the pair map; an existing
/// entry is replaced when approximately equal (the new entry then
/// links to the existing first index) or when strictly better. The
/// map is then enumerated: each entry rotates the source normal into
/// the target normal slot and normalizes it; a linked second index
/// copies the normal (and, when adjusting, the vertex). Adjustment
/// offsets vertices along normals via the scale-by-10 seam operation
/// (modeled as componentwise scaling by 10.0 followed by assignment;
/// the exact member semantics are a verification-phase item), skipping
/// the source when it equals the last-welded global. Changed data is
/// marked (3). The global last-welded id is updated at the end.
#[allow(clippy::too_many_arguments)]
pub fn weld_normals(
    source: &mut WeldGeometry,
    target: &mut WeldGeometry,
    threshold: f32,
    adjust: bool,
    seams: &mut WeldSeams,
    last_welded: &mut Option<usize>,
) -> bool {
    let mut map = PairMap::new(37);
    let mut changed = false;
    if source.id == target.id || !source.data_present || !target.data_present {
        return false;
    }
    let source_count = source.normals.len();
    let target_count = target.normals.len();
    if source.vertices.is_empty() || source_count == 0 || target.vertices.is_empty() || target_count == 0 {
        return false;
    }
    let source_positions = match (seams.positions)(source) {
        Some(p) => p,
        None => return false,
    };
    let target_positions = match (seams.positions)(target) {
        Some(p) => p,
        None => return false,
    };
    (seams.derive)(&target.world);
    let rotation = mat_mul(&(seams.inv_rot)(&target.world), &source.world.rotation);
    let mut minimum = f32::MAX;
    for outer in 0..target_count {
        let mut best_idx = source_count;
        let mut best_dist = if threshold >= 0.0 { threshold } else { f32::MAX };
        for inner in 0..source_count {
            let d = target_positions[outer].sub(source_positions[inner]).length();
            if d < best_dist {
                best_idx = inner;
                best_dist = d;
            }
            if d < minimum {
                minimum = d;
            }
        }
        let _ = minimum;
        if best_idx < source_count {
            let mut entry = WeldEntry { first: outer as u32, second: target_count as u32, best: best_dist };
            match map.get(best_idx as u32) {
                Some(existing) => {
                    if (seams.approx)(entry.best, existing.best, 0.001) {
                        entry.second = existing.first;
                        map.insert(best_idx as u32, entry);
                    } else if entry.best < existing.best {
                        map.insert(best_idx as u32, entry);
                    }
                }
                None => map.insert(best_idx as u32, entry),
            }
        }
    }
    map.start_scan();
    let mut iter_count: u32 = 0;
    while let Some((key, existing)) = map.next_scan() {
        iter_count += 1;
        let rotated = mat_apply(&rotation, &source.normals[key as usize]);
        target.normals[existing.first as usize] = rotated;
        target.normals[existing.first as usize].normalize();
        if (existing.second as usize) < target_count {
            let v = target.normals[existing.first as usize];
            target.normals[existing.second as usize] = v;
            iter_count += 1;
        }
        if adjust {
            if *last_welded != Some(source.id) {
                let n = source.normals[key as usize];
                source.vertices[key as usize] = Pt::new(n.x * 10.0, n.y * 10.0, n.z * 10.0);
            }
            let n = target.normals[existing.first as usize];
            target.vertices[existing.first as usize] = Pt::new(n.x * 10.0, n.y * 10.0, n.z * 10.0);
            if (existing.second as usize) < target_count {
                let v = target.vertices[existing.first as usize];
                target.vertices[existing.second as usize] = v;
            }
        }
        changed = true;
    }
    let _ = iter_count;
    if changed {
        if adjust {
            source.mark_log.push(3);
        }
        target.mark_log.push(3);
    }
    *last_welded = Some(source.id);
    changed
}


/// Re-export of the split part (400-line module rule).
pub use super::p08::*;
