//! Bounded slot setters: each stores a value into a fixed slot array
//! only when the index is within the stated bound.

/// A handler sub-object with ten leading integer fields followed
/// by a fourteen-slot integer array.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandlerSlots {
    pub leading: [i32; 10],
    pub slots: [i32; 14],
}

impl HandlerSlots {
    /// Stores the value into a slot when the index is at most
    /// thirteen; out-of-range indices change nothing.
    pub fn set_slot(&mut self, index: u32, value: i32) {
        if index <= 0xd {
            self.slots[index as usize] = value;
        }
    }
}

/// An object whose slot array begins after twelve integer fields:
/// nine slots are addressable from the array base.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OffsetSlots {
    pub leading: [i32; 11],
    pub slots: [i32; 9],
}

impl OffsetSlots {
    /// Stores the value into a slot when the index is at most eight;
    /// out-of-range indices change nothing.
    pub fn set_slot(&mut self, index: u32, value: i32) {
        if index <= 8 {
            self.slots[index as usize] = value;
        }
    }
}

/// A menu object with eleven leading integer fields followed by
/// sixteen pointer slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuEntries {
    pub leading: [i32; 11],
    pub entries: [usize; 16],
}

impl MenuEntries {
    /// Stores the pointer into an entry when the index is at most
    /// fifteen; out-of-range indices change nothing.
    pub fn set_entry(&mut self, index: u32, value: usize) {
        if index <= 15 {
            self.entries[index as usize] = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handler_slots_bounds() {
        let mut handler = HandlerSlots::default();
        handler.set_slot(0, 11);
        handler.set_slot(13, 22);
        handler.set_slot(14, 33);
        handler.set_slot(u32::MAX, 44);
        assert_eq!(handler.slots[0], 11);
        assert_eq!(handler.slots[13], 22);
        assert!(handler.slots[1..13].iter().all(|&v| v == 0));
        assert_eq!(handler.leading, [0; 10]);
    }

    #[test]
    fn offset_slots_bounds() {
        let mut slots = OffsetSlots::default();
        slots.set_slot(8, 55);
        slots.set_slot(9, 66);
        assert_eq!(slots.slots[8], 55);
        assert!(slots.slots[..8].iter().all(|&v| v == 0));
    }

    #[test]
    fn menu_entries_bounds() {
        let mut menu = MenuEntries::default();
        menu.set_entry(15, 0x1234);
        menu.set_entry(16, 0x5678);
        assert_eq!(menu.entries[15], 0x1234);
        assert!(menu.entries[..15].iter().all(|&v| v == 0));
    }
}
