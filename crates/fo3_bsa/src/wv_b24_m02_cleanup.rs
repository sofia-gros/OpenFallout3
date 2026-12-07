//! Module m02: cleanup and reset bodies — a three-pointer free with
//! string tidy, a token-driven text read loop, a string-range tidy,
//! and a string reset ending in a tail call.

use crate::{ev, Events};

// ---------------------------------------------------------------------
// Shared model of the game-allocator string used by several bodies in
// this file: a small-buffer string whose heap block is freed through
// the allocator seam when the reserved capacity reaches 16.

/// Free through the shared allocator (event seam; the allocator itself
/// is the file-scope global covered by the data row in m08).
pub fn heap_free(id: u32, events: &mut Events) {
    ev(events, &format!("heap_free:{id}"));
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameString {
    /// Heap block id when the string is heap-backed, else None.
    pub heap: Option<u32>,
    pub size: u32,
    /// Reserved capacity; 15 means the inline buffer.
    pub reserved: u32,
    /// First byte of the text (the tidy writes 0 here).
    pub first_byte: u8,
}

impl GameString {
    /// The tidy shared by the string bodies: free the heap block when
    /// reserved >= 16, then reserved = 15 and the text becomes empty
    /// (size 0, first byte 0).
    pub fn tidy(&mut self, events: &mut Events) {
        if self.reserved >= 16 {
            heap_free(self.heap.unwrap_or(0), events);
        }
        self.reserved = 15;
        self.size = 0;
        self.first_byte = 0;
    }
}

// 0x00ba2fb0: release a data record: free the three pointers in field
// order (each store of null follows its own free), then tidy the name
// string.
#[derive(Default)]
pub struct ReleaseData {
    pub first: Option<u32>,
    pub second: Option<u32>,
    pub third: Option<u32>,
    pub name: GameString,
}

pub fn release_data(data: &mut ReleaseData, events: &mut Events) {
    heap_free(data.first.unwrap_or(0), events);
    data.first = None;
    heap_free(data.second.unwrap_or(0), events);
    data.second = None;
    heap_free(data.third.unwrap_or(0), events);
    data.third = None;
    data.name.tidy(events);
}

// 0x00ba31d0: read tokens until the end token 0x4a39. The first token
// is read before the loop; the loop body runs at least once. On token
// 0x4a3a the element's text is replaced by a duplicate of the reader's
// current token text: the text callee returns a temporary string, the
// duplicate allocates length+1 through the allocator and copies
// (including the terminator), and the temporary is destroyed after
// the call (its heap block is freed when it was heap-backed).
pub struct TokenReadInput {
    /// Successive next-token results, in call order.
    pub tokens: Vec<i32>,
    /// Successive token-text results (text, heap-backed flag).
    pub texts: Vec<(String, bool)>,
}

pub fn read_text_element(
    text_slot: &mut Option<String>,
    input: &TokenReadInput,
    events: &mut Events,
) {
    let mut tokens = input.tokens.iter();
    let mut texts = input.texts.iter();
    let mut next = |events: &mut Events| -> i32 {
        let t = tokens.next().copied().unwrap_or(0);
        ev(events, &format!("next_token:{t}"));
        t
    };
    let mut token = next(events);
    loop {
        if token == 0x4a3a {
            let (s, heap) = texts.next().cloned().unwrap_or_default();
            ev(events, &format!("token_text:{s}"));
            let dup = s.clone();
            ev(events, &format!("duplicate:{}", s.len() + 1));
            *text_slot = Some(dup);
            if heap {
                ev(events, "temp_string_free");
            } else {
                ev(events, "temp_string_drop");
            }
        }
        token = next(events);
        if token == 0x4a39 {
            break;
        }
    }
}

// 0x00bb5cd0: tidy every string in a range. An empty range returns at
// once; the loop is a do-while over the remaining elements. Each
// element: free the heap block when capacity >= 16, capacity = 15,
// size = 0, first byte = 0.
#[derive(Clone, Debug, Default)]
pub struct StringElem {
    pub heap: Option<u32>,
    pub size: i32,
    pub capacity: u32,
    pub first_byte: u8,
}

pub fn tidy_string_range(elems: &mut [StringElem], events: &mut Events) {
    for elem in elems.iter_mut() {
        if elem.capacity >= 16 {
            heap_free(elem.heap.unwrap_or(0), events);
        }
        elem.capacity = 15;
        elem.size = 0;
        elem.first_byte = 0;
    }
}

// 0x00bbd770: reset a string-like record: the slot at offset 0 is set
// to the fixed global storage address (supplied as an input id), the
// heap block is freed when capacity >= 0x10, capacity becomes 0xf,
// the field at 0x20 becomes 0, the flag byte sharing the pointer's
// storage becomes 0, and the body ends in a tail call to the member
// reset (cross-file seam).
#[derive(Default)]
pub struct ResetString {
    pub slot0: u32,
    pub alloc: Option<u32>,
    pub flag: u8,
    pub field_20: u32,
    pub capacity: u32,
}

pub fn reset_string(rec: &mut ResetString, storage_id: u32, events: &mut Events) {
    rec.slot0 = storage_id;
    ev(events, "set_slot0");
    if rec.capacity >= 0x10 {
        heap_free(rec.alloc.unwrap_or(0), events);
    }
    rec.capacity = 0xf;
    rec.field_20 = 0;
    rec.flag = 0;
    ev(events, "tail_reset");
}
