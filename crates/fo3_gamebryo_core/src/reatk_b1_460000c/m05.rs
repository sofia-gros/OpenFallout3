//! m05: 0x0046d800, 0x0047fa70, 0x0047dd50, 0x0047f350, 0x00478350.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x0046d800: scaled shape vertex rebuild ----

/// Geometry data: vertices, bound, and the mark-changed seam log.
pub struct GeomDataS {
    /// Vertex array (canon writes 112 entries).
    pub vertices: Vec<[f32; 3]>,
    /// Bound center.
    pub bound_center: [f32; 3],
    /// Bound radius.
    pub bound_radius: f32,
    /// Recorded mark seam calls.
    pub mark_log: Vec<bool>,
}

/// Geometry: data plus the refresh seam counter.
pub struct GeomS {
    /// Data.
    pub data: Option<Box<GeomDataS>>,
    /// Recorded refresh seam calls.
    pub refresh_count: u32,
}

/// Update data record (default: time 0, all flags false).
#[derive(Clone, Copy)]
pub struct UpdateData {
    /// Time field.
    pub time: f32,
    /// Five flag fields.
    pub flags: [bool; 5],
}

/// Node: propagate and update seam logs.
pub struct NodeS {
    /// Recorded propagate seam calls.
    pub propagate_log: Vec<UpdateData>,
    /// Recorded update seam calls.
    pub update_count: u32,
}

/// Scaled shape: three scale fields, geometry, node.
pub struct ScaledShape {
    /// Scale fields at +0x18/+0x1c/+0x20.
    pub scale_fields: [f32; 3],
    /// Geometry at +0x24.
    pub geom: Option<GeomS>,
    /// Node at +0x2c.
    pub node: Option<NodeS>,
}

impl ScaledShape {
    /// 0x0046d800: scale = |scale|. With a geometry: copy the 112-row
    /// table (seam input, f64 values cast to f32) into the vertices,
    /// multiply each by scale, then mark the data changed (true). Store
    /// the scale into all three scale fields. With a node: reset the
    /// bound (center zero, radius scale), propagate a default update
    /// record (seam), refresh the geometry (seam), and update the node
    /// (seam). A node without a geometry dereferences null in canon
    /// (undefined behavior, out of scope); the draft then only calls
    /// propagate and update.
    pub fn set_scale(&mut self, scale: f32, table: &[[f64; 3]; 112]) {
        let scale = scale.abs();
        if let Some(geom) = &mut self.geom {
            if let Some(data) = &mut geom.data {
                for i in 0..112 {
                    if i < data.vertices.len() {
                        let mut v = [
                            table[i][0] as f32,
                            table[i][1] as f32,
                            table[i][2] as f32,
                        ];
                        v[0] *= scale;
                        v[1] *= scale;
                        v[2] *= scale;
                        data.vertices[i] = v;
                    }
                }
                data.mark_log.push(true);
            }
        }
        self.scale_fields = [scale, scale, scale];
        if self.node.is_some() {
            if let Some(geom) = &mut self.geom {
                if let Some(data) = &mut geom.data {
                    data.bound_center = [0.0, 0.0, 0.0];
                    data.bound_radius = scale;
                }
            }
            let ud = UpdateData { time: 0.0, flags: [false; 5] };
            if let Some(node) = &mut self.node {
                node.propagate_log.push(ud);
            }
            if let Some(geom) = &mut self.geom {
                geom.refresh_count += 1;
            }
            if let Some(node) = &mut self.node {
                node.update_count += 1;
            }
        }
    }
}

// ---- 0x0047fa70: two-pass inventory iterator ----

/// Form stub for iteration.
pub struct FormI {
    /// Identity token.
    pub id: usize,
    /// Quest check seam result (the +0x94 virtual).
    pub is_quest: bool,
    /// Type byte.
    pub type_id: u8,
    /// Flags byte at +0x100.
    pub flags100: u8,
    /// Extra seam: Some(valid) when an extra exists, None when absent.
    pub extra: Option<bool>,
}

/// Container entry.
#[derive(Clone, Copy)]
pub struct CEntryI {
    /// Count.
    pub count: i32,
    /// Form id.
    pub form: usize,
}

/// Container node.
pub struct CNodeI {
    /// Item.
    pub item: Option<CEntryI>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Container: nodes plus the count-lookup seam table.
pub struct ContainerI {
    /// Nodes.
    pub nodes: Vec<CNodeI>,
    /// Head node index (the embedded list head).
    pub head: usize,
    /// Count seam table: (form id, count).
    pub counts: Vec<(usize, i32)>,
}

impl ContainerI {
    /// Count lookup seam.
    pub fn count_of(&self, form_id: usize) -> i32 {
        self.counts.iter().find(|(id, _)| *id == form_id).map(|(_, c)| *c).unwrap_or(0)
    }
}

/// Change entry.
#[derive(Clone, Copy)]
pub struct EEntryI {
    /// Field at +0x00.
    pub field_00: i32,
    /// Count.
    pub count: i32,
    /// Form id.
    pub form: usize,
}

/// Change node.
pub struct ENodeI {
    /// Item.
    pub item: Option<EEntryI>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Iterator state (the canon iterator record).
#[derive(Default)]
pub struct IterState {
    /// Field at +0x00.
    pub field_00: i32,
    /// Current count.
    pub count: i32,
    /// Current form id.
    pub form: Option<usize>,
    /// Container cursor (node index).
    pub cur: Option<usize>,
    /// Entry cursor (node index).
    pub other: Option<usize>,
    /// Done flag.
    pub done: bool,
}

/// Iterator owner.
pub struct OwnerI {
    /// Forms by id (index = id in tests; looked up by id field).
    pub forms: Vec<FormI>,
    /// Change nodes.
    pub entry_nodes: Vec<ENodeI>,
    /// Change head index.
    pub entry_head: Option<usize>,
    /// Container (from the source seam).
    pub container: Option<ContainerI>,
}

impl OwnerI {
    /// Empty owner.
    pub fn new() -> Self {
        Self { forms: Vec::new(), entry_nodes: Vec::new(), entry_head: None, container: None }
    }

    fn form(&self, id: usize) -> Option<&FormI> {
        self.forms.iter().find(|f| f.id == id)
    }

    /// Filter shared by both passes (flags bit 0): skip quest forms,
    /// skip forms whose extra exists but is invalid, skip type 0x28
    /// forms with flags100 bit 0x20.
    fn filtered_out(&self, form_id: usize, flags: u32) -> bool {
        if flags & 1 == 0 {
            return false;
        }
        let form = match self.form(form_id) {
            Some(f) => f,
            None => return false,
        };
        if form.is_quest {
            return true;
        }
        if let Some(valid) = form.extra {
            if !valid {
                return true;
            }
        }
        if form.type_id == 0x28 && form.flags100 & 0x20 != 0 {
            return true;
        }
        false
    }

    /// Whether the change list contains an entry for the form.
    fn has_entry(&self, form_id: usize) -> bool {
        let mut pos = self.entry_head;
        while let Some(idx) = pos {
            let node = &self.entry_nodes[idx];
            if let Some(e) = &node.item {
                if e.form == form_id {
                    return true;
                }
            }
            pos = node.next;
        }
        false
    }

    /// 0x0047fa70: advance the iterator. A done iterator yields nothing.
    /// The container cursor is seeded from the container head on first
    /// use. Container pass: yield entries not shadowed by a change entry,
    /// applying the flag filter; exhausting the container moves to the
    /// change list (or marks done). Entry pass: yield entries whose
    /// count plus the container count seam is positive, with the state
    /// taking (entry field_00, total, form). Returns the yielded
    /// (field_00, count, form) triple.
    pub fn next_entry(&mut self, s: &mut IterState, flags: u32) -> Option<(i32, i32, usize)> {
        if s.done {
            return None;
        }
        if s.cur.is_none() && s.other.is_none() {
            if let Some(c) = &self.container {
                s.cur = Some(c.head);
            }
        }
        if s.cur.is_some() {
            loop {
                let idx = s.cur?;
                let (item, next) = {
                    let c = self.container.as_ref().unwrap();
                    let node = &c.nodes[idx];
                    (node.item, node.next)
                };
                s.cur = next;
                if s.cur.is_none() {
                    if self.entry_head.is_some() {
                        s.other = self.entry_head;
                    } else {
                        s.done = true;
                    }
                }
                let item = match item {
                    Some(i) => i,
                    None => {
                        if s.cur.is_none() {
                            break;
                        }
                        continue;
                    }
                };
                if self.has_entry(item.form) {
                    if s.cur.is_none() {
                        break;
                    }
                    continue;
                }
                if self.filtered_out(item.form, flags) {
                    if s.cur.is_none() {
                        break;
                    }
                    continue;
                }
                s.field_00 = 0;
                s.count = item.count;
                s.form = Some(item.form);
                return Some((s.field_00, s.count, item.form));
            }
        }
        if s.other.is_some() {
            loop {
                let idx = s.other?;
                let (entry, next) = {
                    let node = &self.entry_nodes[idx];
                    (node.item, node.next)
                };
                s.other = next;
                if s.other.is_none() {
                    s.done = true;
                }
                let entry = match entry {
                    Some(e) => e,
                    None => {
                        if s.other.is_none() {
                            break;
                        }
                        continue;
                    }
                };
                if self.filtered_out(entry.form, flags) {
                    if s.other.is_none() {
                        break;
                    }
                    continue;
                }
                let container_count = self
                    .container
                    .as_ref()
                    .map(|c| c.count_of(entry.form))
                    .unwrap_or(0);
                let total = entry.count + container_count;
                if total > 0 {
                    s.field_00 = entry.field_00;
                    s.form = Some(entry.form);
                    s.count = total;
                    return Some((s.field_00, s.count, entry.form));
                }
                if s.other.is_none() {
                    break;
                }
            }
        }
        None
    }
}

impl Default for OwnerI {
    fn default() -> Self {
        Self::new()
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p05::*;
