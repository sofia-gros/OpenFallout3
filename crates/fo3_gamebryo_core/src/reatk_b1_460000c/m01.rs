//! m01: 0x0046c490, 0x00478ce0, 0x0046c9b0, 0x0047ed10, 0x0046e750.
//! Unidentified callees/constants are named seams; no invented values.

use std::rc::Rc;

// ---- 0x0046c490: derived constructor ----

/// 0x0046c490: fields set by the derived constructor body, in body order.
pub struct Derived46c490 {
    /// byte at +0xe4, set to 1.
    pub flag_e4: u8,
    /// byte at +0xe5, set to 1.
    pub flag_e5: u8,
    /// field at +0x40, set to 0.
    pub field_40: i32,
    /// field at +0xfc, set to 0.
    pub field_fc: i32,
    /// field at +0x100, set to 0.
    pub field_100: i32,
    /// smart pointer at +0x104, assigned null.
    pub ptr_104: Option<usize>,
}

impl Derived46c490 {
    /// Base construction (seam) runs first with (a, b, c), then the body
    /// assignments run in canon order: e4=1, e5=1, 40=0, 100=0, fc=0, 104=null.
    pub fn new(a: i32, b: i32, c: i32, base_init: &mut dyn FnMut(i32, i32, i32)) -> Self {
        base_init(a, b, c);
        Self { flag_e4: 1, flag_e5: 1, field_40: 0, field_100: 0, field_fc: 0, ptr_104: None }
    }
}

// ---- 0x00478ce0: recursive value spread ----

/// Linked node: `next` is the +0x30 chain walked by the main loop,
/// `alt_next` is the +0x04 chain scanned for the sentinel in children.
pub struct ChainNode {
    /// Identity token (canon compares node pointers).
    pub id: usize,
    /// float at +0x10, overwritten with the spread value.
    pub value_slot: f32,
    /// +0x30 link.
    pub next: Option<Box<ChainNode>>,
    /// +0x04 link.
    pub alt_next: Option<Box<ChainNode>>,
}

/// Object with a node chain (+0x0c) and a child array (+0xa0, count +0xa6).
pub struct SpreadObj {
    /// Head of the +0x30 chain.
    pub head: Option<Box<ChainNode>>,
    /// Child objects; empty slots are null children.
    pub children: Vec<Option<SpreadObj>>,
    /// Whether this object's +0x04 scan reaches the sentinel node.
    /// (Model of the pointer scan: see `sentinel_present` computation below.)
    pub sentinel_present: bool,
}

/// 0x00478ce0: set `value` on every node of the object's +0x30 chain, then
/// for each child: scan the child's +0x04 chain; if the sentinel node
/// (global at 0x0108f200) is found, recurse into that child and stop
/// scanning that child. The sentinel scan itself is represented by
/// `sentinel_present`, precomputed from the +0x04 chain by the caller model:
/// a node whose `alt_next` chain contains `sentinel_id`.
pub fn spread_value(obj: &mut SpreadObj, value: f32, sentinel_id: usize) {
    let mut node = &mut obj.head;
    while let Some(n) = node {
        n.value_slot = value;
        node = &mut n.next;
    }
    let count = obj.children.len();
    for i in 0..count {
        if let Some(child) = &mut obj.children[i] {
            // Canon scan: current = child head (via its get-chain seam);
            // walk +0x04 until null or the sentinel.
            let mut found = false;
            let mut cur = &child.head;
            while let Some(n) = cur {
                if n.id == sentinel_id {
                    found = true;
                    break;
                }
                cur = &n.alt_next;
            }
            if found {
                spread_value(child, value, sentinel_id);
            }
        }
    }
}

// ---- 0x0046c9b0: debug color assignment ----

/// RGBA color (canon Color record).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Color4 {
    /// red
    pub r: f32,
    /// green
    pub g: f32,
    /// blue
    pub b: f32,
    /// alpha
    pub a: f32,
}

/// Geometry data holding the color array; the notify seam records calls.
pub struct GeomC {
    /// Color slots (canon writes indices 7 down to 0).
    pub colors: Vec<Color4>,
    /// Recorded notify seam calls (canon passes 4).
    pub notify_log: Vec<u32>,
}

/// Mesh holding geometry data.
pub struct MeshC {
    /// Geometry data.
    pub data: Option<GeomC>,
}

/// Flags record; bit 0 is the app-culled flag.
pub struct FlagsC {
    /// Raw flags word.
    pub flags: u32,
}

impl FlagsC {
    /// Set or clear bit 0.
    pub fn set_app_culled(&mut self, culled: bool) {
        if culled {
            self.flags |= 1;
        } else {
            self.flags &= !1;
        }
    }
}

/// Owner of the color, the primary mesh and the secondary flags.
pub struct OwnerC {
    /// Stored color.
    pub color: Color4,
    /// Primary mesh.
    pub primary: Option<MeshC>,
    /// Secondary flags record.
    pub secondary: Option<FlagsC>,
}

impl OwnerC {
    /// 0x0046c9b0: store the color; if a mesh exists, write the color into
    /// slots 7,6,5,4,3,2,1 (in that order), copy slot 1 into slot 0, then
    /// call the notify seam with 4. Then, if secondary flags exist, set the
    /// culled bit from (alpha < 0.001). A null geometry/colors pointer in
    /// canon is a null dereference (undefined behavior, out of scope); the
    /// draft skips the fill in that case.
    pub fn set_color(&mut self, value: Color4) {
        self.color = value;
        if let Some(mesh) = &mut self.primary {
            if let Some(data) = &mut mesh.data {
                for idx in (1..=7usize).rev() {
                    if idx < data.colors.len() {
                        data.colors[idx] = value;
                    }
                }
                if data.colors.len() > 1 {
                    let c1 = data.colors[1];
                    data.colors[0] = c1;
                }
                data.notify_log.push(4);
            }
        }
        if let Some(flags) = &mut self.secondary {
            flags.set_app_culled(value.a < 0.001);
        }
    }
}

// ---- 0x0047ed10: relevance scan over base entries and changes ----

/// Form stub: identity plus the relevance seam result.
#[derive(Clone)]
pub struct FormT {
    /// Identity token.
    pub id: usize,
    /// Relevance seam result.
    pub relevant: bool,
}

/// Base entry (count + form).
#[derive(Clone)]
pub struct BaseEntry {
    /// Entry count.
    pub count: i32,
    /// Entry form.
    pub form: Rc<FormT>,
}

/// Base list node.
#[derive(Clone)]
pub struct BaseNode {
    /// Item (a null item ends the first pass).
    pub item: Option<Rc<BaseEntry>>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Change entry (count + form).
#[derive(Clone)]
pub struct ChangeEntry {
    /// Entry count.
    pub count: i32,
    /// Entry form.
    pub form: Rc<FormT>,
}

/// Change list node.
#[derive(Clone)]
pub struct ChangeNode {
    /// Item.
    pub item: Option<Rc<ChangeEntry>>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Owner: base list (from the source seam) plus the change list.
pub struct OwnerEd {
    /// Base data: (nodes, head index). None models a null source result;
    /// canon dereferences the head of a null base (undefined behavior,
    /// out of scope), so the draft treats it as an empty first pass.
    pub base: Option<(Vec<BaseNode>, usize)>,
    /// Change list nodes.
    pub change_nodes: Vec<ChangeNode>,
    /// Change list head index.
    pub change_head: Option<usize>,
}

impl OwnerEd {
    /// Change-list search with canon search semantics: walk nodes; stop at
    /// the first node whose item exists and matches the form identity.
    fn find_change(&self, form_id: usize) -> Option<Rc<ChangeEntry>> {
        let mut pos = self.change_head;
        while let Some(idx) = pos {
            let node = &self.change_nodes[idx];
            match &node.item {
                Some(entry) if entry.form.id == form_id => return Some(entry.clone()),
                _ => pos = node.next,
            }
        }
        None
    }

    /// 0x0047ed10: first pass over base entries: a relevant form sets
    /// found, unless a matching change cancels it (counts sum to zero).
    /// If not found, a second pass over changes looks for a relevant form
    /// with a positive count; an empty change node ends that pass.
    pub fn has_relevant_changes(&self) -> bool {
        let mut found = false;
        if let Some((nodes, head)) = &self.base {
            let mut pos = Some(*head);
            while let Some(idx) = pos {
                let node = &nodes[idx];
                let entry = match &node.item {
                    Some(e) => e,
                    None => break,
                };
                if found {
                    break;
                }
                if entry.form.relevant {
                    found = true;
                    if let Some(change) = self.find_change(entry.form.id) {
                        if change.count + entry.count == 0 {
                            found = false;
                        }
                    }
                }
                pos = node.next;
            }
        }
        if !found {
            let mut pos = self.change_head;
            while let Some(idx) = pos {
                let node = &self.change_nodes[idx];
                if node.next.is_none() && node.item.is_none() {
                    break;
                }
                if found {
                    break;
                }
                if let Some(change) = &node.item {
                    if change.form.relevant && change.count > 0 {
                        found = true;
                    }
                }
                pos = node.next;
            }
        }
        found
    }
}

// ---- 0x0046e750: recursive kind count ----

/// Tile tree node: kind plus indexed children (list seam modeled as a Vec;
/// a null child breaks the scan, matching the canon GetAt null break).
pub struct TileNode {
    /// Node kind.
    pub kind: i32,
    /// Children by index.
    pub children: Vec<Option<Box<TileNode>>>,
}

/// 0x0046e750: null node -> 0; kind 4 -> 1; kinds 11/10/21/22 -> sum of
/// the recursive counts over children (a null child breaks the scan);
/// any other kind -> 10.
pub fn count_kind4(node: Option<&TileNode>) -> i32 {
    let node = match node {
        Some(n) => n,
        None => return 0,
    };
    match node.kind {
        4 => 1,
        11 | 10 | 21 | 22 => {
            let mut count = 0i32;
            for child in &node.children {
                match child {
                    Some(c) => count += count_kind4(Some(c)),
                    None => break,
                }
            }
            count
        }
        _ => 10,
    }
}
