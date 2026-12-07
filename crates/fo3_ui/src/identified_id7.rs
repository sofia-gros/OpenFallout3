//! Script-command handlers identified in the binary
//! through the script-function table. Each handler body
//! consists of exactly two elements, in this order:
//!
//! 1. One call to the command's worker function.
//! 2. Return `true`.
//!
//! The handlers take no parameters and read nothing. The
//! worker functions are separate functions with their own
//! bodies, so each call is a seam hook here; the notes on
//! each handler record what the binary's worker does, for
//! the lane that implements that worker.
//!
//! Table facts, read from the binary's script-function
//! table (entry stride 0x28, name pointer at entry + 8,
//! opcode at entry + 0x10, handler pointer at entry + 0x20,
//! shared execute function at entry + 0x28):
//! - "DumpMenuPackingInfo": entry at 0x00f54120, opcode 0x18b.
//! - "ClearScreenBlood": entry at 0x00f54698, opcode 0x1ae.
//! - "CloseAllMenus": entry at 0x00f54760, opcode 0x1b3.

/// Opcode of the DumpMenuPackingInfo command in the
/// script-function table.
pub const DUMP_MENU_PACKING_INFO_OPCODE: u32 = 0x18b;

/// Opcode of the ClearScreenBlood command in the
/// script-function table.
pub const CLEAR_SCREEN_BLOOD_OPCODE: u32 = 0x1ae;

/// Opcode of the CloseAllMenus command in the
/// script-function table.
pub const CLOSE_ALL_MENUS_OPCODE: u32 = 0x1b3;

/// Handler for the DumpMenuPackingInfo command: calls its
/// worker once and returns `true`.
///
/// The worker (original address 0x00619ed0) loads the menu
/// manager from its global slot; when the slot is empty or
/// the manager's first byte is 0 it returns without effect,
/// otherwise it tail-jumps to the packing-dump routine,
/// which runs on the manager's sub-object at offset 0x17c.
pub fn dump_menu_packing_info(worker: &mut dyn FnMut()) -> bool {
    worker();
    true
}

/// Handler for the ClearScreenBlood command: calls its
/// worker once and returns `true`.
///
/// The worker (original address 0x00491eb0) acts only when
/// its active byte (original address 0x0106fcf4) is
/// non-zero: it then calls the clear routine on the
/// sub-object at offset 0x9c of the object held in its
/// global slot, and afterwards stores 0 into its counter
/// word (original address 0x0106fce8). When the byte is 0
/// the worker does nothing at all, counter included.
pub fn clear_screen_blood(worker: &mut dyn FnMut()) -> bool {
    worker();
    true
}

/// Handler for the CloseAllMenus command: calls its worker
/// once and returns `true`.
///
/// The worker (original address 0x006194f0) loads the menu
/// manager from its global slot; when the slot is empty or
/// the manager's first byte is 0 it returns without effect,
/// otherwise it tail-jumps to the close-all-menus routine
/// on the manager.
pub fn close_all_menus(worker: &mut dyn FnMut()) -> bool {
    worker();
    true
}

#[cfg(test)]
mod identified_id7_tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn dump_menu_packing_info_calls_worker_once_and_returns_true() {
        let calls = Cell::new(0u32);
        let result = dump_menu_packing_info(&mut || calls.set(calls.get() + 1));
        assert!(result);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn clear_screen_blood_calls_worker_once_and_returns_true() {
        let calls = Cell::new(0u32);
        let result = clear_screen_blood(&mut || calls.set(calls.get() + 1));
        assert!(result);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn close_all_menus_calls_worker_once_and_returns_true() {
        let calls = Cell::new(0u32);
        let result = close_all_menus(&mut || calls.set(calls.get() + 1));
        assert!(result);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn script_function_table_opcodes() {
        // Independent literals read from the three table
        // entries in the binary.
        assert_eq!(DUMP_MENU_PACKING_INFO_OPCODE, 395);
        assert_eq!(CLEAR_SCREEN_BLOOD_OPCODE, 430);
        assert_eq!(CLOSE_ALL_MENUS_OPCODE, 435);
    }
}
