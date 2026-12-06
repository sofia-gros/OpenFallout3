//! m02: 0x0047ee00, 0x004788d0, 0x00469ae0, 0x0047acf0, 0x00460660.
//! Unidentified callees/constants are named seams; no invented values.

use std::rc::Rc;

// ---- 0x0047ee00: inventory total weight ----

/// Form stub for weight computation.
pub struct FormW {
    /// Identity token.
    pub id: usize,
    /// Quest-item seam result.
    pub is_quest: bool,
    /// Type byte at +0x04 (0x18 marks armor).
    pub type04: u8,
}

/// Container entry (count + form).
pub struct CEntryW {
    /// Entry count.
    pub count: i32,
    /// Entry form.
    pub form: Rc<FormW>,
}

/// Container list node.
pub struct CNodeW {
    /// Item; the trailing empty node ends iteration.
    pub item: Option<CEntryW>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Container: membership seam modeled as an identity scan of its entries.
pub struct ContainerW {
    /// Nodes.
    pub nodes: Vec<CNodeW>,
    /// Head node index (the embedded list head).
    pub head: usize,
}

impl ContainerW {
    /// Membership check (canon container lookup seam).
    pub fn contains(&self, form_id: usize) -> bool {
        let mut pos = Some(self.head);
        while let Some(idx) = pos {
            let node = &self.nodes[idx];
            if node.next.is_none() && node.item.is_none() {
                break;
            }
            if let Some(item) = &node.item {
                if item.form.id == form_id {
                    return true;
                }
            }
            pos = node.next;
        }
        false
    }
}

/// Inventory change entry.
pub struct InvEntryW {
    /// Count delta.
    pub count_delta: i32,
    /// Entry form.
    pub form: Rc<FormW>,
    /// Worn-check seam result (canon entry method called with false).
    pub worn: bool,
}

/// Inventory list node.
pub struct INodeW {
    /// Item; a null item ends the second pass.
    pub item: Option<InvEntryW>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Reference stub: actor check plus container seam.
pub struct RefW {
    /// Whether the reference is an actor.
    pub is_actor: bool,
    /// Container returned by the container seam, if any.
    pub container: Option<ContainerW>,
}

/// Inventory changes owner.
pub struct InvChanges {
    /// Entry nodes.
    pub entries: Vec<INodeW>,
    /// Entry head index.
    pub entry_head: Option<usize>,
    /// Owning reference.
    pub ref_obj: RefW,
    /// Cached total weight (-1.0 means uncomputed).
    pub total_weight: f32,
    /// Armor weight field, passed to the actor-value seam.
    pub armor_weight: f32,
    /// Recorded actor-value seam calls: (index, armor_weight, rest, unk).
    pub av_calls: Vec<(i32, f32, f32, i32)>,
}

impl InvChanges {
    /// Entry search with canon semantics (stop at first form match).
    fn find(&self, form_id: usize) -> Option<&InvEntryW> {
        let mut pos = self.entry_head;
        while let Some(idx) = pos {
            let node = &self.entries[idx];
            match &node.item {
                Some(e) if e.form.id == form_id => return Some(e),
                _ => pos = node.next,
            }
        }
        None
    }

    /// 0x0047ee00: if the cached total is not -1.0, return it unchanged.
    /// Otherwise sum container entries (skipping quest items; a -1.0 form
    /// weight becomes 0.0; deltas from matching change entries combine),
    /// then sum change entries not present in the container (armor worn by
    /// an actor counts one piece at single weight first). Cache the total
    /// and, for an actor, call the actor-value seam with index 0x2e.
    /// A null container in canon is dereferenced (undefined behavior, out
    /// of scope); the draft treats it as an empty container.
    pub fn total_weight(&mut self, weight_of: &mut dyn FnMut(&FormW) -> f32) -> f32 {
        let is_actor = self.ref_obj.is_actor;
        if self.total_weight == -1.0 {
            let mut total = 0.0f32;
            if let Some(container) = &self.ref_obj.container {
                let mut pos = Some(container.head);
                while let Some(idx) = pos {
                    let node = &container.nodes[idx];
                    if node.next.is_none() && node.item.is_none() {
                        break;
                    }
                    let item = node.item.as_ref().expect("canon dereferences item here");
                    let form = &item.form;
                    if !form.is_quest {
                        let mut weight = weight_of(form);
                        if weight == -1.0 {
                            weight = 0.0;
                        }
                        match self.find(form.id) {
                            None => total += item.count as f32 * weight,
                            Some(e) => {
                                if e.count_delta + item.count != 0 {
                                    total += (e.count_delta + item.count) as f32 * weight;
                                }
                            }
                        }
                    }
                    pos = node.next;
                }
            }
            let mut pos = self.entry_head;
            while let Some(idx) = pos {
                let node = &self.entries[idx];
                let e = match &node.item {
                    Some(e) => e,
                    None => break,
                };
                let form = &e.form;
                let in_container = self
                    .ref_obj
                    .container
                    .as_ref()
                    .map(|c| c.contains(form.id))
                    .unwrap_or(false);
                if !in_container && !form.is_quest {
                    let weight = weight_of(form);
                    if weight > 0.0 {
                        let armor = form.type04 == 0x18;
                        let mut count = e.count_delta;
                        if is_actor && armor && e.worn {
                            let worn = weight;
                            if count > 0 {
                                total += worn;
                                count -= 1;
                            }
                        }
                        if count > 0 {
                            total += count as f32 * weight;
                        }
                    }
                }
                pos = node.next;
            }
            self.total_weight = total;
            if is_actor {
                self.av_calls.push((0x2e, self.armor_weight, total - self.armor_weight, 0));
            }
        }
        self.total_weight
    }
}

// ---- 0x004788d0: recursive property reset ----

/// RTTI token of the property class (global at 0x0116fd98).
pub const PROP_RTTI: usize = 0x0116fd98;

/// Property object: RTTI chain plus recorded value-set seam calls.
pub struct PropObj {
    /// RTTI chain (walked for the kind check).
    pub rtti_chain: Vec<usize>,
    /// Recorded set seam calls.
    pub set_calls: Vec<i32>,
}

/// Scene object: optional kind-3 property and optional node children.
pub struct AvObj {
    /// Property returned by the kind-3 lookup seam.
    pub prop3: Option<PropObj>,
    /// Children if this object is a node; None if not a node.
    pub children: Option<Vec<AvObj>>,
}

/// 0x004788d0: if the kind-3 property exists and its RTTI chain contains
/// the property token, call its set seam with 0. Then recurse into every
/// non-null child if this object is a node.
pub fn clear_property_recursive(obj: &mut AvObj) {
    if let Some(prop) = &mut obj.prop3 {
        if prop.rtti_chain.contains(&PROP_RTTI) {
            prop.set_calls.push(0);
        }
    }
    if let Some(children) = &mut obj.children {
        for child in children.iter_mut() {
            clear_property_recursive(child);
        }
    }
}

// ---- 0x00469ae0: render query cleanup under a critical section ----

/// Render query: the +0x1c link points at the inner query object.
pub struct RenderQuery {
    /// Identity token.
    pub id: usize,
    /// Inner query (+0x1c).
    pub inner: Option<Box<RenderQuery>>,
    /// Recorded value-query seam calls (flag argument).
    pub value_calls: Vec<i32>,
    /// Recorded release seam calls.
    pub release_count: u32,
}

/// List node holding one query slot.
pub struct QueryNode {
    /// Query slot (+0x08).
    pub query: Option<RenderQuery>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Owner of the query list.
pub struct QueryOwner {
    /// Nodes.
    pub nodes: Vec<QueryNode>,
    /// Head node index.
    pub head: Option<usize>,
    /// Pending count (+0x10); cleanup runs only when positive.
    pub pending: u32,
}

impl QueryOwner {
    /// 0x00469ae0: when pending > 0, enter the manager critical section
    /// (seam, recorded), walk the list (advancing before processing each
    /// node), and for each present query with a present inner object:
    /// query the inner value (flag 1), re-read the inner pointer, release
    /// and deallocate it (seams, recorded), and clear the slot. Leave the
    /// critical section at the end.
    pub fn process_queries(&mut self, crit_log: &mut Vec<&'static str>, dealloc_log: &mut Vec<usize>) {
        if self.pending == 0 {
            return;
        }
        crit_log.push("enter");
        let mut pos = self.head;
        while let Some(idx) = pos {
            pos = self.nodes[idx].next;
            if let Some(query) = &mut self.nodes[idx].query {
                if let Some(inner) = &mut query.inner {
                    inner.value_calls.push(1);
                }
                if query.inner.is_some() {
                    let mut inner = query.inner.take().unwrap();
                    dealloc_log.push(inner.id);
                    inner.release_count += 1;
                    drop(inner);
                }
            }
        }
        crit_log.push("leave");
    }
}

// ---- 0x0047acf0: recursive property creation ----

/// Traversal object: geometry flag, kind-3 property, children.
pub struct TravObj {
    /// Whether the geometry cast succeeds.
    pub is_geometry: bool,
    /// Kind-3 property token from the lookup seam.
    pub prop3: Option<usize>,
    /// Recorded apply seam calls (allocated block tokens).
    pub apply_log: Vec<usize>,
    /// Children if this object is a node.
    pub children: Option<Vec<TravObj>>,
}

/// 0x0047acf0: if the object is geometry and has no kind-3 property,
/// allocate a fresh data block (seam) and apply it (seam, recorded).
/// Then recurse into every non-null child if this object is a node.
pub fn ensure_property(obj: &mut TravObj, alloc: &mut dyn FnMut() -> usize) {
    if obj.is_geometry && obj.prop3.is_none() {
        let block = alloc();
        obj.apply_log.push(block);
    }
    if let Some(children) = &mut obj.children {
        for child in children.iter_mut() {
            ensure_property(child, alloc);
        }
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p02::*;
