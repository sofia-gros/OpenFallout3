//! p04: split from m04 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x004781c0: named child removal (recursive) ----

/// Scene object: name plus optional node view.
pub struct SceneObjN {
    /// Object name.
    pub name: Option<String>,
    /// Node view (cast seam result).
    pub node: Option<Box<SceneNodeN>>,
}

/// Scene node: children plus recorded removals.
pub struct SceneNodeN {
    /// Children.
    pub children: Vec<SceneObjN>,
    /// Recorded remove-child seam calls (indices).
    pub remove_log: Vec<usize>,
}

impl SceneNodeN {
    /// Remove-child seam: records and removes.
    pub fn remove_child(&mut self, index: usize) {
        self.remove_log.push(index);
        if index < self.children.len() {
            self.children.remove(index);
        }
    }
}

/// strncmp equality with canon semantics over raw bytes.
fn strncmp_eq(name: &str, pat: &str, n: usize) -> bool {
    let a = name.as_bytes();
    let b = pat.as_bytes();
    for k in 0..n {
        let av = if k < a.len() { a[k] } else { 0 };
        let bv = if k < b.len() { b[k] } else { 0 };
        if av != bv {
            return false;
        }
        if av == 0 {
            return true;
        }
    }
    true
}

/// 0x004781c0: scan children in order; a child whose name equals
/// `full_name` (strcmp seam, modeled by string equality) is removed and
/// the call returns true; a child whose name matches `prefix` over 9
/// bytes (strncmp seam) recurses into its node view and returns that
/// result immediately. Otherwise false.
pub fn remove_named(node: &mut SceneNodeN, full_name: &str, prefix: &str) -> bool {
    let count = node.children.len();
    for i in 0..count {
        let name = node.children[i].name.clone();
        if let Some(name) = name {
            if name == full_name {
                node.remove_child(i);
                return true;
            }
            if strncmp_eq(&name, prefix, 9) {
                return match &mut node.children[i].node {
                    Some(sub) => remove_named(sub, full_name, prefix),
                    None => false,
                };
            }
        }
    }
    false
}

// ---- 0x0047f050: inventory total value ----

/// Form stub for value computation.
pub struct FormV {
    /// Identity token.
    pub id: usize,
    /// Quest-item seam result.
    pub is_quest: bool,
    /// Reference id (15 is the caps form).
    pub ref_id: u32,
}

/// Container entry.
pub struct CEntryV {
    /// Count.
    pub count: i32,
    /// Form.
    pub form: Rc<FormV>,
}

/// Container node.
pub struct CNodeV {
    /// Item; the trailing empty node ends iteration.
    pub item: Option<CEntryV>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Container with membership seam (identity scan).
pub struct ContainerV {
    /// Nodes.
    pub nodes: Vec<CNodeV>,
    /// Head node index.
    pub head: usize,
}

impl ContainerV {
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

/// Change entry.
pub struct InvEntryV {
    /// Count delta.
    pub count_delta: i32,
    /// Form.
    pub form: Option<Rc<FormV>>,
}

/// Change node.
pub struct INodeV {
    /// Item; a null item ends the second pass.
    pub item: Option<InvEntryV>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Owner: change entries plus the base container (from the base-form seam).
pub struct OwnerV {
    /// Change nodes.
    pub entries: Vec<INodeV>,
    /// Change head index.
    pub entry_head: Option<usize>,
    /// Base container.
    pub base: Option<ContainerV>,
}

impl OwnerV {
    /// Change search with canon semantics.
    fn find(&self, form_id: usize) -> Option<&InvEntryV> {
        let mut pos = self.entry_head;
        while let Some(idx) = pos {
            let node = &self.entries[idx];
            match &node.item {
                Some(e) if e.form.as_ref().map(|f| f.id) == Some(form_id) => return Some(e),
                _ => pos = node.next,
            }
        }
        None
    }

    /// 0x0047f050: sum container entries (skipping quest items unless
    /// included, skipping the caps form ref-id 15 unless included, and
    /// skipping values -1 and 0), combining matching change deltas; then
    /// sum change entries not in the container under the same filters.
    /// A null container in canon is dereferenced (undefined behavior,
    /// out of scope); the draft treats it as empty.
    pub fn total_value(
        &self,
        include_quest: bool,
        include_caps: bool,
        value_of: &mut dyn FnMut(&FormV) -> i32,
    ) -> i32 {
        let mut total = 0i32;
        if let Some(container) = &self.base {
            let mut pos = Some(container.head);
            while let Some(idx) = pos {
                let node = &container.nodes[idx];
                if node.next.is_none() && node.item.is_none() {
                    break;
                }
                let item = node.item.as_ref().expect("canon dereferences item here");
                let form = &item.form;
                pos = node.next;
                if !include_quest && form.is_quest {
                    continue;
                }
                if !include_caps && form.ref_id == 15 {
                    continue;
                }
                let value = value_of(form);
                if value == -1 || value == 0 {
                    continue;
                }
                match self.find(form.id) {
                    None => total += item.count * value,
                    Some(e) => {
                        if e.count_delta + item.count != 0 {
                            total += (e.count_delta + item.count) * value;
                        }
                    }
                }
            }
        }
        let mut pos = self.entry_head;
        while let Some(idx) = pos {
            let node = &self.entries[idx];
            let entry = match &node.item {
                Some(e) => e,
                None => break,
            };
            pos = node.next;
            let form = match &entry.form {
                Some(f) => f,
                None => continue,
            };
            if let Some(container) = &self.base {
                if container.contains(form.id) {
                    continue;
                }
            }
            if !include_quest && form.is_quest {
                continue;
            }
            if !include_caps && form.ref_id == 15 {
                continue;
            }
            let value = value_of(form);
            if value == -1 || value == 0 {
                continue;
            }
            if entry.count_delta != 0 {
                total += entry.count_delta * value;
            }
        }
        total
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::q04::*;
