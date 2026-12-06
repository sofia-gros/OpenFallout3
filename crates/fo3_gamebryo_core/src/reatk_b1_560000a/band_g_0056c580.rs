// Band G models: final seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x0056c580: write the high half of a packed component value.
pub fn write_packed(old: u32, input: u32, stored: &mut u32, events: &mut Vec<String>) -> u32 {
    let packed = (old & 0xffff) | (input << 16);
    *stored = input;
    events.push(format!("write_packed:{}", packed));
    events.push("update".into());
    packed
}
