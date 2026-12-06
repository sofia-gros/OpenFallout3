//! p05: split from m05 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x0047dd50: save block writer ----

/// Record stub at the buffer's +0x88 slot.
pub struct RecS {
    /// Form id at +0x00.
    pub id: i32,
    /// Value read from the 4 bytes at +0x05.
    pub tail: i32,
}

/// Save buffer stub: byte data with two write seams (append variants
/// are modeled identically; the distinction is kept in the call order),
/// patch-back writes, the open check, and the record slot.
pub struct SaveBuf {
    /// Written bytes; the cursor is the length.
    pub data: Vec<u8>,
    /// Open-check seam result.
    pub open: bool,
    /// Record slot.
    pub rec: Option<RecS>,
}

impl SaveBuf {
    /// Current cursor position.
    pub fn cursor(&self) -> usize {
        self.data.len()
    }
    /// First write seam (append).
    pub fn write_a(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
    }
    /// Second write seam (append).
    pub fn write_b(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
    }
    /// Patch an i32 at a saved position.
    pub fn patch_i32(&mut self, pos: usize, v: i32) {
        self.data[pos..pos + 4].copy_from_slice(&v.to_le_bytes());
    }
    /// Patch an i16 at a saved position.
    pub fn patch_i16(&mut self, pos: usize, v: i16) {
        self.data[pos..pos + 2].copy_from_slice(&v.to_le_bytes());
    }
}

/// Item stub with a recorded write seam.
pub struct ItemS {
    /// Recorded write seam calls: (a, b).
    pub write_log: Vec<(i32, i32)>,
}

/// List node.
pub struct SNode {
    /// Item index.
    pub item: Option<usize>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Form name stub for the debug log seam.
pub struct FormName {
    /// Name string.
    pub name: String,
}

/// Debug log line: (offset, form id, name, tail value, constant 0x54f).
pub type LogLine = (usize, i32, String, i32, i32);

/// Block writer owner.
pub struct SelfW {
    /// Nodes.
    pub nodes: Vec<SNode>,
    /// Head node index.
    pub head: Option<usize>,
    /// Field at +0x04, written into the block.
    pub field_4: i32,
    /// Owner id at +0x0c of the owner record, written into the block.
    pub owner_id: i32,
    /// Items.
    pub items: Vec<ItemS>,
}

impl SelfW {
    /// 0x0047dd50: when the buffer is open (seam), write the block tag
    /// 0x424c4f4b (4 bytes, first seam), remember the size position and
    /// write a zero i16 size placeholder. Write the owner id (second
    /// seam), the field_4 (first seam), remember the count position and
    /// write a zero count. Walk nodes while a node has a next or an
    /// item: write each item (seam 0,0) and count it; patch the count
    /// back. When the debug flag is set and a record exists, emit the
    /// log line (seam) with the bytes written so far. When open, patch
    /// the size as (cursor - size position) truncated to i16.
    pub fn write_block(
        &mut self,
        buf: &mut SaveBuf,
        debug_flag: bool,
        lookup: &mut dyn FnMut(i32) -> FormName,
        log: &mut Vec<LogLine>,
    ) {
        let mut size: i16 = 0;
        let start = buf.cursor();
        let mut size_pos: Option<usize> = None;
        if buf.open {
            let tag: i32 = 0x424c4f4b;
            buf.write_a(&tag.to_le_bytes());
            size_pos = Some(buf.cursor());
            buf.write_a(&size.to_le_bytes());
        }
        let id = self.owner_id;
        buf.write_b(&id.to_le_bytes());
        buf.write_a(&self.field_4.to_le_bytes());
        let mut count: i32 = 0;
        let count_pos = buf.cursor();
        buf.write_a(&count.to_le_bytes());
        let mut pos = self.head;
        while let Some(idx) = pos {
            let node = &self.nodes[idx];
            if node.next.is_none() && node.item.is_none() {
                break;
            }
            if let Some(item_idx) = node.item {
                self.items[item_idx].write_log.push((0, 0));
            }
            count += 1;
            pos = node.next;
        }
        buf.patch_i32(count_pos, count);
        if debug_flag {
            if let Some(rec) = &buf.rec {
                let cur = buf.cursor();
                let form = lookup(rec.id);
                log.push((cur - start, rec.id, form.name, rec.tail, 0x54f));
            }
        }
        if buf.open {
            let pos = size_pos.unwrap();
            size = (buf.cursor() - pos) as i16;
            buf.patch_i16(pos, size);
        }
    }
}

// ---- 0x0047f350: note processing for type-0x34 forms ----

/// Extra stub: health as f64 from the f32 field.
pub struct ExtraF {
    /// Health field.
    pub health: f32,
}

/// Form stub.
pub struct FormF2 {
    /// Type byte (0x34 gates processing).
    pub type_id: u8,
}

/// Inventory item.
pub struct ItemF {
    /// Count (absolute value is used).
    pub count: i32,
    /// Form.
    pub form: Option<FormF2>,
    /// Extra.
    pub extra: Option<ExtraF>,
}

/// Inventory node.
pub struct INodeF {
    /// Item; the trailing empty node ends iteration.
    pub item: Option<ItemF>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Inventory list.
pub struct InvF {
    /// Nodes.
    pub nodes: Vec<INodeF>,
    /// Head node index.
    pub head: usize,
}

/// Reference stub: special check and level seams.
pub struct RefF {
    /// Whether the reference is special.
    pub is_special: bool,
    /// Special level seam result.
    pub special_level: u16,
    /// Default level seam result (called with 1).
    pub level: u32,
}

/// Owner: reference, inventory, and the shared seam log. Log lines:
/// "temp_new", "build:{level}:{abs_count}:0", "scale:{value}",
/// "commit:{index}", "temp_drop".
pub struct OwnerF {
    /// Reference.
    pub reference: RefF,
    /// Inventory.
    pub inventory: InvF,
    /// Shared log.
    pub log: Rc<RefCell<Vec<String>>>,
}

impl OwnerF {
    /// Empty owner.
    pub fn new() -> Self {
        Self {
            reference: RefF { is_special: false, special_level: 0, level: 0 },
            inventory: InvF { nodes: Vec::new(), head: 0 },
            log: Rc::new(RefCell::new(Vec::new())),
        }
    }

    /// 0x0047f350: level comes from the special seam (special reference)
    /// or the level seam with 1. Walk inventory entries (trailing empty
    /// node ends the walk); for type-0x34 forms, when the check seam
    /// (index) is false: build a temporary via the details seam
    /// (level, |count|, temp, 0); when an extra exists and its health
    /// as f32 differs from 1.0, apply the health as scale (seam);
    /// commit the temporary (seam, index). The index counts only
    /// type-0x34 entries. |count| of i32::MIN is undefined in canon
    /// (out of scope); the draft uses wrapping_abs.
    pub fn process(&mut self, check: &mut dyn FnMut(u32) -> bool) {
        let level: u32 = if self.reference.is_special {
            self.reference.special_level as u32
        } else {
            self.reference.level
        };
        let mut index: u32 = 0;
        let mut pos = Some(self.inventory.head);
        while let Some(idx) = pos {
            let node = &self.inventory.nodes[idx];
            if node.next.is_none() && node.item.is_none() {
                break;
            }
            pos = node.next;
            let item = node.item.as_ref().expect("canon dereferences item here");
            let form = match &item.form {
                Some(f) => f,
                None => continue,
            };
            if form.type_id == 0x34 {
                if !check(index) {
                    self.log.borrow_mut().push("temp_new".to_string());
                    self.log
                        .borrow_mut()
                        .push(format!("build:{level}:{}:0", item.count.wrapping_abs()));
                    if let Some(extra) = &item.extra {
                        let health = extra.health as f64;
                        let amount = health as f32;
                        if amount != 1.0 {
                            let scale = extra.health as f64;
                            self.log.borrow_mut().push(format!("scale:{}", scale as f32));
                        }
                    }
                    self.log.borrow_mut().push(format!("commit:{index}"));
                    self.log.borrow_mut().push("temp_drop".to_string());
                }
                index += 1;
            }
        }
    }
}

impl Default for OwnerF {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x00478350: recursive hide with cached globals ----

/// Extra key token (global at 0x0116d6e0).
pub const EXTRA_KEY: usize = 0x0116d6e0;
/// Data RTTI token (global at 0x01091f04).
pub const DATA_RTTI: usize = 0x01091f04;
/// Hidden-name tokens (globals at 0x0106e810/14/18/1c), in call order.
pub const HIDDEN_NAMES: [usize; 4] = [0x0106e810, 0x0106e814, 0x0106e818, 0x0106e81c];

/// Controller stub: recorded set-hidden seam calls.
pub struct CtrlS {
    /// Recorded (name token, value) calls.
    pub hidden_log: Vec<(usize, i32)>,
}

/// Parent stub: recorded update seam calls (child ids).
pub struct ParentS {
    /// Recorded updates.
    pub update_log: Vec<usize>,
}

/// Search node.
pub struct SearchNode {
    /// Identity token.
    pub id: usize,
    /// Name.
    pub name: Option<String>,
    /// Extra flags from the extra lookup seam (None: no extra).
    pub extra_flags: Option<u32>,
    /// Controller from the data lookup seam.
    pub data_controller: Option<CtrlS>,
    /// Parent.
    pub parent: Option<ParentS>,
    /// Children.
    pub children: Vec<SearchChild>,
}

/// Child: optional node view.
pub struct SearchChild {
    /// Node view (cast seam result).
    pub node: Option<Box<SearchNode>>,
}

/// Global cache state.
pub struct SearchGlobals {
    /// Cached node id.
    pub cached: Option<usize>,
    /// Cached controller.
    pub controller: Option<CtrlS>,
}

/// 0x00478350: a null node (modeled by the caller) returns false. When
/// no node is cached: look up the extra (seam field); if it exists and
/// bit 5 of its flags is set, cache this node and take the controller
/// from the data lookup (seam field). Still uncached -> false. If the
/// node name equals the target (strcmp seam, modeled by equality): hide
/// the four names on the cached controller (value 0, in order), update
/// the parent (seam), clear the cache if it names this node, return
/// true. Otherwise recurse into node children; a true result clears
/// the cache if it names this node and propagates. After the loop,
/// clear the cache if it names this node and return the result.
pub fn find_and_hide(node: &mut SearchNode, globals: &mut SearchGlobals, target_name: &str) -> bool {
    let mut result = false;
    if globals.cached.is_none() {
        if let Some(flags) = node.extra_flags {
            if (flags >> 5) & 1 != 0 {
                globals.cached = Some(node.id);
                if let Some(ctrl) = node.data_controller.take() {
                    globals.controller = Some(ctrl);
                }
            }
        }
        if globals.cached.is_none() {
            return false;
        }
    }
    if node.name.as_deref() == Some(target_name) {
        if let Some(ctrl) = &mut globals.controller {
            for name in HIDDEN_NAMES {
                ctrl.hidden_log.push((name, 0));
            }
        }
        if let Some(parent) = &mut node.parent {
            parent.update_log.push(node.id);
        }
        if globals.cached == Some(node.id) {
            globals.cached = None;
            globals.controller = None;
        }
        return true;
    }
    for child in node.children.iter_mut() {
        if let Some(sub) = &mut child.node {
            result = find_and_hide(sub, globals, target_name);
            if result {
                if globals.cached == Some(node.id) {
                    globals.cached = None;
                    globals.controller = None;
                }
                return result;
            }
        }
    }
    if globals.cached == Some(node.id) {
        globals.cached = None;
        globals.controller = None;
    }
    result
}
