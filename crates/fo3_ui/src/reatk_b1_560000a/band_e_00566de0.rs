// Band E models: next seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x00566de0: purge non-topic entries from two link lists.
pub fn purge_link_list(
    list: &mut Vec<u32>,
    convert: &dyn Fn(u32) -> u32,
    lookup: &dyn Fn(u32) -> Option<u32>, // Some(resolved) when the form is a topic
    report: &mut dyn FnMut(u32),
) {
    let mut i = 0;
    while i < list.len() {
        let value = convert(list[i]);
        match lookup(value) {
            Some(resolved) => {
                list[i] = resolved;
                i += 1;
            }
            None => {
                list.remove(i);
                report(value);
            }
        }
    }
}
