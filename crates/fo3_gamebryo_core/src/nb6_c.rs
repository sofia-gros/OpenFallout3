//! NB6 segment B drafts, core side: the effect item hostility
//! check.

/// Whether the effect item is hostile: the byte at +0xe5 selects
/// a sub-object through the virtual lookup, whose predicate gives
/// the result; the byte is then cleared.
pub fn effect_item_is_hostile(
    flag_byte: &mut u8,
    lookup: &mut dyn FnMut(i32) -> i32,
    predicate: &mut dyn FnMut(i32) -> bool,
) -> bool {
    let value = *flag_byte as i32;
    let target = lookup(value);
    let result = predicate(target);
    *flag_byte = 0;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostile_clears() {
        let mut byte = 7u8;
        let r = effect_item_is_hostile(&mut byte, &mut |v| v * 2, &mut |t| t == 14);
        assert!(r);
        assert_eq!(byte, 0);
    }
}
