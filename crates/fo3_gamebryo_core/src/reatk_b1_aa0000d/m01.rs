// Module m01: graph link builder (0x00aa91e0), timed child sweep (0x00aa9660),
// versioned stream load (0x00ab7230), box collision shape builder (0x00ab1490).
use crate::Pt;

// ---- 0x00aa91e0: build yes/no links for a control graph record array ----
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GraphRecord {
    pub kind: i32,
    pub yes: i32,
    pub no: i32,
}

pub struct ControlGraph {
    pub ready: bool,
    pub count: i32,
    pub first: i32,
    pub records: Vec<GraphRecord>,
    pub capacity: i32,
}

impl ControlGraph {
    /// Trace: gated on !ready && count > 0. Appends sentinel kinds 1/2/3 at
    /// count/count+1/count+2 (growing by capacity+10 when count+3 >= capacity),
    /// runs a depth scan over kinds, zeroes the stack array, runs the link
    /// pass, then either records the end index as first (no 7/8 record) or
    /// collapses 7/8 links, frees the three arrays in stack/ends/groups
    /// order, and finally sets ready. The depth scan's nested-start error
    /// path zeroes count and returns without setting ready.
    pub fn build_links<F: FnMut(&'static str)>(&mut self, mut free_array: F) {
        if !self.ready && self.count > 0 {
            let end_index = self.count + 1;
            let beyond = self.count + 2;
            if self.count + 3 >= self.capacity {
                let grow_to = self.capacity + 10;
                self.capacity = grow_to;
            }
            let c = self.count as usize;
            self.records[c].kind = 1;
            self.records[c + 1].kind = 2;
            self.records[c + 2].kind = 3;
            let stack_capacity = self.count / 2;
            let n = stack_capacity.max(0) as usize;
            let mut stack: Vec<i32> = vec![0; n];
            let mut ends: Vec<i32> = vec![0; n];
            let mut groups: Vec<i32> = vec![0; n];
            if n > 0 {
                stack[0] = 0;
            }
            let mut depth: i32 = 0;
            let mut next_id: i32 = 1;
            let mut i: i32 = 0;
            while i < self.count + 1 {
                match self.records[i as usize].kind {
                    1 => {
                        ends[0] = i;
                        if depth != 0 {
                            self.count = 0;
                            return;
                        }
                    }
                    4 | 5 => {
                        depth += 1;
                        stack[depth as usize] = next_id;
                        next_id += 1;
                    }
                    6 => {
                        ends[stack[depth as usize] as usize] = i;
                        depth -= 1;
                    }
                    7 | 8 => {
                        i += 1;
                    }
                    _ => {}
                }
                i += 1;
            }
            for v in stack.iter_mut() {
                *v = 0;
            }
            if n > 0 {
                stack[0] = 0;
                groups[0] = 0;
            }
            depth = 1;
            next_id = 1;
            let mut found = false;
            let mut j: i32 = 0;
            while j < self.count + 1 {
                match self.records[j as usize].kind {
                    1 => {
                        self.records[j as usize].yes = end_index;
                        self.records[j as usize].no = beyond;
                    }
                    6 => {
                        depth -= 1;
                        match stack[(depth - 1) as usize] {
                            0 => {
                                self.records[j as usize].yes = j + 1;
                                self.records[j as usize].no = j + 1;
                            }
                            5 => {
                                self.records[j as usize].yes =
                                    ends[groups[(depth - 1) as usize] as usize];
                                self.records[j as usize].no = j + 1;
                            }
                            4 => {
                                self.records[j as usize].yes = j + 1;
                                self.records[j as usize].no =
                                    ends[groups[(depth - 1) as usize] as usize];
                            }
                            _ => {}
                        }
                    }
                    7 | 8 => {
                        if !found {
                            self.first = j;
                            found = true;
                        }
                        match stack[(depth - 1) as usize] {
                            0 => {
                                self.records[j as usize].yes = self.count;
                                self.records[j as usize].no = self.count;
                            }
                            5 => {
                                self.records[j as usize].yes =
                                    ends[groups[(depth - 1) as usize] as usize];
                                self.records[j as usize].no = j + 2;
                            }
                            4 => {
                                self.records[j as usize].yes = j + 2;
                                self.records[j as usize].no =
                                    ends[groups[(depth - 1) as usize] as usize];
                            }
                            _ => {}
                        }
                        j += 1;
                    }
                    4 | 5 => {
                        stack[depth as usize] = self.records[j as usize].kind;
                        groups[depth as usize] = next_id;
                        next_id += 1;
                        depth += 1;
                        self.records[j as usize].yes = j + 1;
                        self.records[j as usize].no = j + 1;
                    }
                    _ => {}
                }
                j += 1;
            }
            if !found {
                self.first = end_index;
                self.ready = true;
                return;
            }
            let mut kd = self.first;
            if kd < self.count {
                loop {
                    if matches!(self.records[kd as usize].kind, 7 | 8) {
                        loop {
                            let target = self.records[kd as usize].yes;
                            let k = self.records[target as usize].kind;
                            if k == 7 || k == 8 || k == 2 || k == 3 {
                                break;
                            }
                            let next = self.records[target as usize].yes;
                            self.records[kd as usize].yes = next;
                        }
                        loop {
                            let target = self.records[kd as usize].no;
                            let k = self.records[target as usize].kind;
                            if k == 7 || k == 8 || k == 2 || k == 3 {
                                break;
                            }
                            let next = self.records[target as usize].no;
                            self.records[kd as usize].no = next;
                        }
                        kd += 1;
                    }
                    kd += 1;
                    if kd >= self.count {
                        break;
                    }
                }
            }
            free_array("stack");
            free_array("ends");
            free_array("groups");
        }
        self.ready = true;
    }
}

// ---- 0x00aa9660: age node-kind children, removing expired ones ----
#[derive(Clone, Copy, Debug)]
pub struct ChildState {
    pub is_kind: bool,
    pub time: f32,
}

pub struct TimedNode {
    pub time: f32,
    pub first_free: usize,
    pub children: Vec<ChildState>,
}

impl TimedNode {
    /// Trace: delta is (now - time) when time is nonzero, else time itself;
    /// time is then set to now. Indices run from first_free down (post-
    /// decrement test), each kind-matching child gets time-delta clamped at
    /// zero, and a child whose time is exactly zero is removed via the seam.
    pub fn update<R: FnMut(usize)>(&mut self, now: f32, mut remove_at: R) {
        let delta = if self.time != 0.0 { now - self.time } else { self.time };
        self.time = now;
        let mut i = self.first_free;
        while i > 0 {
            i -= 1;
            let child = &mut self.children[i];
            if child.is_kind {
                let mut t = child.time - delta;
                if t < 0.0 {
                    t = 0.0;
                }
                child.time = t;
                if child.time == 0.0 {
                    remove_at(i);
                }
            }
        }
    }
}

// ---- 0x00ab7230: base load, short read, version-gated extra load ----
pub struct StreamLoadOwner {
    pub value: u16,
}

impl StreamLoadOwner {
    /// Trace: base loader first, then the short read into value, then the
    /// extra loader only when version > 15.
    pub fn load<B: FnMut(), R: FnMut() -> u16, E: FnMut()>(
        &mut self,
        version: u32,
        mut base_load: B,
        mut read_short: R,
        mut extra_load: E,
    ) {
        base_load();
        self.value = read_short();
        if version > 15 {
            extra_load();
        }
    }
}

// ---- 0x00ab1490: eight-vertex box shape from a segment and extents ----
/// Trace: direction = start - end; cross with (0,0,1), z zeroed, normalized;
/// forward/reverse vectors scaled by the extents; vertices combine offset
/// (0,0,up) / below (0,0,-down) with reverse/forward plus end then start.
/// When either filter is present, an 8-entry filter array is built with the
/// missing side aliased to the present one, far entries first (0..4), near
/// entries last (4..8). The 36-entry index pattern comes from the seam, the
/// shape is created with (8, vertices, 0, filters, 0, 0, 0, 12, indices),
/// its activation slot is called, and it is returned.
#[allow(clippy::too_many_arguments)]
pub fn make_box_shape<T, P: Fn() -> Vec<u16>, C, A>(
    start: Pt,
    end: Pt,
    forward_extent: f32,
    backward_extent: f32,
    up_extent: f32,
    down_extent: f32,
    near_filter: Option<[f32; 4]>,
    far_filter: Option<[f32; 4]>,
    index_pattern: P,
    mut create: C,
    mut activate: A,
) -> T
where
    C: FnMut(u16, &[Pt], i32, &Option<Vec<[f32; 4]>>, i32, i32, i32, i32, &[u16]) -> T,
    A: FnMut(&T),
{
    let mut vertices = vec![Pt::default(); 8];
    let direction = start.sub(end);
    let vertical = Pt::new(0.0, 0.0, 1.0);
    let mut cross_val = direction.cross(vertical);
    cross_val.z = 0.0;
    cross_val.normalize_in_place();
    let forward_vector = cross_val.scale(forward_extent);
    let reverse_vector = cross_val.scale(-backward_extent);
    let offset = Pt::new(0.0, 0.0, up_extent);
    let below = Pt::new(0.0, 0.0, -down_extent);
    vertices[0] = offset.add(reverse_vector.add(end));
    vertices[1] = offset.add(forward_vector.add(end));
    vertices[2] = below.add(reverse_vector.add(end));
    vertices[3] = below.add(forward_vector.add(end));
    vertices[4] = offset.add(reverse_vector.add(start));
    vertices[5] = offset.add(forward_vector.add(start));
    vertices[6] = below.add(reverse_vector.add(start));
    vertices[7] = below.add(forward_vector.add(start));
    let mut near = near_filter;
    let mut far = far_filter;
    let filters: Option<Vec<[f32; 4]>> = if near.is_some() || far.is_some() {
        if near.is_some() && far.is_none() {
            far = near;
        } else if far.is_some() && near.is_none() {
            near = far;
        }
        let mut arr = vec![[0.0f32; 4]; 8];
        for idx in 0..4 {
            arr[idx] = far.unwrap();
        }
        for idx in 4..8 {
            arr[idx] = near.unwrap();
        }
        Some(arr)
    } else {
        None
    };
    let indices = index_pattern();
    let shape = create(8, &vertices, 0, &filters, 0, 0, 0, 12, &indices);
    activate(&shape);
    shape
}
