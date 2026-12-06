//! m06: 0x00478620, 0x004610b0, 0x00472ce0, 0x0046d230, 0x00471020.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

// ---- 0x00478620: recursive material application ----

/// Property RTTI token (global at 0x0116fd98, shared with m02's class).
pub const PROP_RTTI_M: usize = 0x0116fd98;

/// Material: refcount plus the four colors and mode fields.
pub struct Material {
    /// Identity token.
    pub id: usize,
    /// Reference count (smart-pointer seam semantics, tracked manually).
    pub refs: i32,
    /// Colors at +0x0c/+0x1c/+0x2c/+0x3c.
    pub colors: [[f32; 4]; 4],
    /// Field at +0x5c.
    pub f5c: i32,
    /// Field at +0x60.
    pub f60: i32,
    /// Field at +0x64.
    pub f64: i32,
    /// Field at +0x68.
    pub f68: i32,
    /// Whether the delete seam fired (refcount reached zero).
    pub deleted: bool,
}

impl Material {
    /// Default material (canon constructor body is outside this body;
    /// fields not set by this function start zeroed in the draft).
    pub fn new(id: usize) -> Self {
        Self { id, refs: 0, colors: [[0.0; 4]; 4], f5c: 0, f60: 0, f64: 0, f68: 0, deleted: false }
    }
    /// Increment seam.
    pub fn inc_ref(&mut self) {
        self.refs += 1;
    }
    /// Decrement seam: delete at zero (recorded).
    pub fn dec_ref(&mut self) {
        self.refs -= 1;
        if self.refs == 0 {
            self.deleted = true;
        }
    }
}

/// Property stub: RTTI chain plus recorded material-set seam calls.
pub struct PropM {
    /// RTTI chain.
    pub rtti_chain: Vec<usize>,
    /// Recorded set seam calls (material ids).
    pub set_log: Vec<usize>,
}

/// Scene object: kind-3 property plus optional node children.
pub struct AvObjM {
    /// Property from the kind-3 lookup seam.
    pub prop3: Option<PropM>,
    /// Children if this object is a node.
    pub children: Option<Vec<AvObjM>>,
}

/// 0x00478620: the material argument is held by a smart pointer for the
/// call (refcount +1, released at exit). When null, a new material is
/// created and configured: colors at +0x2c, +0x3c, +0x0c, +0x1c (in that
/// order) become (r, g, b, 0.5), then fields 0x5c=9, 0x60=10, 0x64=1,
/// 0x68=4. The kind-3 property, when its RTTI chain matches, receives
/// the material (seam). Children recurse with the same material.
pub fn apply_material(
    obj: &mut AvObjM,
    color: &[f32; 3],
    material: &mut Option<Rc<RefCell<Material>>>,
    next_id: &mut usize,
) {
    if material.is_none() {
        let m = Rc::new(RefCell::new(Material::new(*next_id)));
        *next_id += 1;
        {
            let mut mm = m.borrow_mut();
            let c = [color[0], color[1], color[2], 0.5];
            mm.colors[2] = c;
            mm.colors[3] = c;
            mm.colors[0] = c;
            mm.colors[1] = c;
            mm.f5c = 9;
            mm.f60 = 10;
            mm.f64 = 1;
            mm.f68 = 4;
        }
        *material = Some(m);
    }
    let held = material.as_ref().unwrap().clone();
    held.borrow_mut().inc_ref();
    if let Some(prop) = &mut obj.prop3 {
        if prop.rtti_chain.contains(&PROP_RTTI_M) {
            prop.set_log.push(held.borrow().id);
        }
    }
    if let Some(children) = &mut obj.children {
        for child in children.iter_mut() {
            let mut local = Some(held.clone());
            apply_material(child, color, &mut local, next_id);
        }
    }
    held.borrow_mut().dec_ref();
}

// ---- 0x004610b0: graph processing with pending queue ----

/// Target RTTI token (global at 0x01070040).
pub const TARGET_RTTI_G: usize = 0x01070040;

/// Graph object: RTTI chain plus recorded activate seam calls.
pub struct GraphObj {
    /// RTTI chain (the cast walks it for the target token).
    pub rtti_chain: Vec<usize>,
    /// Recorded activate seam calls.
    pub activate_count: u32,
}

/// Graph: entries plus size.
pub struct Graph {
    /// Entries.
    pub entries: Vec<Option<GraphObj>>,
    /// Size (u16 in canon; the loop count).
    pub size: u16,
}

/// Pending item: recorded process seam calls.
pub struct PendingItem {
    /// Process call count (canon calls the seam twice per item).
    pub process_count: u32,
}

/// Pending list: the head item plus the chain, modeled as a queue whose
/// front is the head item. Canon's remove-head adopts the next node's
/// item and deletes that node; the observable item sequence is the
/// same as popping the front.
pub struct PendingList {
    /// Items in order.
    pub items: VecDeque<Rc<RefCell<PendingItem>>>,
}

/// Owner: graph plus pending list.
pub struct OwnerG {
    /// Graph.
    pub graph: Option<Graph>,
    /// Pending list.
    pub pending: PendingList,
}

impl OwnerG {
    /// Empty owner.
    pub fn new() -> Self {
        Self { graph: None, pending: PendingList { items: VecDeque::new() } }
    }

    /// 0x004610b0: with a graph: for each of `size` entries, cast to the
    /// target type (RTTI chain contains the target token) and activate
    /// matches (seam). Then, while the has-pending seam holds: take the
    /// head item, process it twice (seam), and remove the head.
    pub fn process_graph(&mut self, has_pending: &mut dyn FnMut(&PendingList) -> bool) {
        if let Some(graph) = &mut self.graph {
            let count = graph.size as usize;
            for i in 0..count {
                if let Some(Some(obj)) = graph.entries.get_mut(i) {
                    if obj.rtti_chain.contains(&TARGET_RTTI_G) {
                        obj.activate_count += 1;
                    }
                }
            }
            while has_pending(&self.pending) {
                let item = match self.pending.items.front() {
                    Some(it) => it.clone(),
                    None => break,
                };
                item.borrow_mut().process_count += 1;
                item.borrow_mut().process_count += 1;
                self.pending.items.pop_front();
            }
        }
    }
}

impl Default for OwnerG {
    fn default() -> Self {
        Self::new()
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p06::*;
