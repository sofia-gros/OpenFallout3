// Layout proof tests: slot counts and target membership, derived from the
// binary scan (RTTI -> COL -> vtable). Byte offset of slot i is i * 4
// (element size 4 bytes).

use crate::process_vtable_layout::*;

#[test]
fn slot_counts_match_binary_scan() {
    assert_eq!(BASE_PROCESS.slots.len(), 487);
    assert_eq!(HIGH_PROCESS.slots.len(), 535);
    assert_eq!(LOW_PROCESS.slots.len(), 513);
    assert_eq!(MIDDLE_HIGH_PROCESS.slots.len(), 534);
    assert_eq!(MIDDLE_LOW_PROCESS.slots.len(), 514);
}

#[test]
fn all_target_vas_are_slot_targets() {
    const TARGETS: &[usize] = &[0x00727120, 0x00727130, 0x00727140, 0x00727220, 0x00727410, 0x00727450, 0x007274f0, 0x007275e0, 0x007277e0, 0x00727800, 0x00727870, 0x00727880, 0x007278d0, 0x00727920, 0x00727960, 0x007279b0, 0x0072b390, 0x0072b540, 0x0072b5a0, 0x0072b610, 0x0072b630, 0x0072b6f0, 0x0072b710, 0x0072b790, 0x0072bb90, 0x0072bcb0, 0x0072c020, 0x0072c520, 0x0072c840, 0x0072dac0, 0x0072e650, 0x0072e6e0, 0x0072f370, 0x0072fff0, 0x00730190, 0x007302c0, 0x00730390, 0x00730440, 0x007304f0, 0x007305a0, 0x00730650, 0x007309e0, 0x00730a80, 0x00730c30, 0x00730e30, 0x00730ef0, 0x00731250, 0x00731320, 0x007313b0, 0x00731440, 0x00731510, 0x00731540, 0x00731590, 0x00731640, 0x00731760, 0x00731980, 0x007319a0, 0x00731c20, 0x00731cd0, 0x00732110, 0x00732bf0, 0x007337d0, 0x00734b00, 0x00735f80, 0x007362e0, 0x00736c60, 0x00736e00, 0x00737140, 0x00737320, 0x00737460, 0x007382e0, 0x00738430, 0x00738b20, 0x007395b0, 0x007396c0, 0x00739730, 0x00739770, 0x007397b0, 0x007397f0, 0x00739830, 0x00739870, 0x007398b0, 0x00739900, 0x00739940, 0x00739980, 0x007399d0, 0x00739a10, 0x0073a340, 0x0073bd80, 0x0073bf50, 0x0073bf90, 0x0073c230, 0x0073c620, 0x0073ce10, 0x0073cf20, 0x0073d7f0, 0x0073dd10, 0x0073ded0, 0x0073e740, 0x0073f310, 0x0073f410, 0x0073f7f0, 0x0073f910];
    let layouts = [BASE_PROCESS, HIGH_PROCESS, LOW_PROCESS, MIDDLE_HIGH_PROCESS, MIDDLE_LOW_PROCESS];
    for t in TARGETS {
        assert!(layouts.iter().any(|l| l.slots.contains(t)), "target {t:#x} not a slot target");
    }
}

#[test]
fn byte_offset_conversion() {
    // slot 142 = byte offset 0x238
    assert_eq!(BASE_PROCESS.byte_offset_target(0x238), BASE_PROCESS.slot_target(142));
    // non-multiple-of-4 offsets have no target
    assert_eq!(BASE_PROCESS.byte_offset_target(0x239), None);
    // out-of-range slot
    assert_eq!(BASE_PROCESS.slot_target(487), None);
    assert!(BASE_PROCESS.slot_target(486).is_some());
}
