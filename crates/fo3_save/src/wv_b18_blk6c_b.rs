//! Linked-list walks and the remaining guarded forwards
//! from the 0x6c0000 staging block. Lists are modelled as an
//! index arena: each node carries an optional payload token
//! and an optional next index, so iteration order, advance
//! steps and the break conditions match the original pointer
//! walks element for element.

/// One node of an index-arena list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ListNode {
    pub data: Option<usize>,
    pub next: Option<usize>,
}

/// Cursor advance over a data list: the cursor moves to the
/// next node first; the result is 1 when the new node exists
/// and carries data, otherwise 0.
pub fn advance_data_cursor(nodes: &[ListNode], cursor: &mut Option<usize>) -> i32 {
    if let Some(current) = *cursor {
        *cursor = nodes[current].next;
    }
    if let Some(current) = *cursor {
        if nodes[current].data.is_some() {
            return 1;
        }
    }
    0
}

/// Iterator advance over a value list: the current node moves
/// to the next first; the result is true when the new node
/// exists and carries a value.
pub fn advance_value_iterator(nodes: &[ListNode], current: &mut Option<usize>) -> bool {
    if let Some(index) = *current {
        *current = nodes[index].next;
        if let Some(new_index) = *current {
            if nodes[new_index].data.is_some() {
                return true;
            }
        }
    }
    false
}

/// Queue advance: the current node moves to the next when one
/// is set; the result is the new node's item as a truth value
/// (nonzero item on an existing node).
pub fn advance_queue(nodes: &[ListNode], current: &mut Option<usize>) -> bool {
    if let Some(index) = *current {
        *current = nodes[index].next;
    }
    match *current {
        Some(index) => nodes[index].data.map(|item| item != 0).unwrap_or(false),
        None => false,
    }
}

/// Calls the item step on every node's item in list order,
/// starting at the head index.
pub fn for_each_list_item(
    nodes: &[ListNode],
    head: Option<usize>,
    value: i32,
    step: &mut dyn FnMut(usize, i32),
) {
    let mut node = head;
    while let Some(index) = node {
        if let Some(item) = nodes[index].data {
            step(item, value);
        }
        node = nodes[index].next;
    }
}

/// Calls the item step on each node until the list ends; a
/// node with no next and no value stops the walk before its
/// step would run.
pub fn for_each_list_item_until_empty_tail(
    nodes: &[ListNode],
    head: Option<usize>,
    step: &mut dyn FnMut(usize),
) {
    let mut node = head;
    while let Some(index) = node {
        if nodes[index].next.is_none() && nodes[index].data.is_none() {
            break;
        }
        if let Some(item) = nodes[index].data {
            step(item);
        }
        node = nodes[index].next;
    }
}

/// Indexed data lookup: nodes are counted from zero, skipping
/// none; a node counts only while it has a next or a payload.
/// The payload of the node whose count equals the index is
/// returned, or 0 when the walk ends first.
pub fn list_data_at_index(nodes: &[ListNode], head: Option<usize>, index: u16) -> usize {
    let mut current: u16 = 0;
    let mut node = head;
    while let Some(node_index) = node {
        let entry = &nodes[node_index];
        if entry.next.is_none() && entry.data.is_none() {
            break;
        }
        if current == index {
            return entry.data.unwrap_or(0);
        }
        current += 1;
        node = entry.next;
    }
    0
}

/// Pops the head node of a list: the head moves to the popped
/// node's next; the result reports whether a head remains.
pub fn pop_list_head(nodes: &[ListNode], head: &mut Option<usize>) -> bool {
    let node = *head;
    if let Some(index) = node {
        *head = nodes[index].next;
    }
    head.is_some()
}

/// Destroys an object through its table when the object is
/// present, with the constant flag 1.
pub fn destroy_object_if_present(present: bool, destroy: &mut dyn FnMut(u32)) {
    if present {
        destroy(1);
    }
}

/// Guarded manager update: without a stored value the call
/// fails at once; with one, the worker seam is called with
/// the value, its argument and the constants 0 and 1.
pub fn guarded_manager_update(
    value: u32,
    argument: u32,
    worker: &mut dyn FnMut(u32, u32, i32, i32) -> bool,
) -> bool {
    if value == 0 {
        return false;
    }
    worker(value, argument, 0, 1)
}

/// Reports an object's identifier and value to the manager
/// seam with two zero constants.
pub fn report_object_to_manager(id: i32, value: i32, manager_call: &mut dyn FnMut(i32, i32, i32, i32)) {
    manager_call(id, value, 0, 0);
}

/// Child query forward: the item is handed to the child seam
/// together with a reference to the item slot, and the
/// child's result is returned.
pub fn forward_child_query(item: usize, child_query: &mut dyn FnMut(usize, usize) -> bool) -> bool {
    let item_slot = item;
    child_query(item, item_slot)
}

/// Builds a path from a name through the builder seam into a
/// scratch buffer, then hands the buffer to the load seam.
/// The buffer is modelled by the string the builder writes.
pub fn build_path_and_load(
    name: &str,
    build_path: &mut dyn FnMut(&str, &mut String, i32),
    load: &mut dyn FnMut(&str),
) {
    let mut path = String::new();
    build_path(name, &mut path, 0);
    load(&path);
}

/// Log forward: when a logger is present, the format string
/// and the argument list token are handed to it; without one
/// nothing happens.
pub fn forward_to_logger(
    logger_present: bool,
    format: &str,
    args_token: usize,
    log: &mut dyn FnMut(&str, usize),
) {
    if logger_present {
        log(format, args_token);
    }
}

/// Variadic format forward: the format and argument list
/// token are handed to the formatting seam and its result is
/// returned.
pub fn forward_variadic_format(
    format: &str,
    args_token: usize,
    format_call: &mut dyn FnMut(&str, usize) -> i32,
) -> i32 {
    format_call(format, args_token)
}

/// Printer forward: the printer seam receives the format and
/// argument list token and its result is returned.
pub fn forward_to_printer(
    format: &str,
    args_token: usize,
    print_call: &mut dyn FnMut(&str, usize) -> i32,
) -> i32 {
    print_call(format, args_token)
}

/// Prefix test with the 9-byte stored prefix: a null text
/// fails; otherwise the compare seam's zero result means the
/// prefix matches.
pub fn text_has_stored_prefix_9(
    text: Option<&str>,
    compare: &mut dyn FnMut(&str, u32) -> i32,
) -> bool {
    if let Some(text) = text {
        if compare(text, 9) == 0 {
            return true;
        }
    }
    false
}

/// Prefix test with the 8-byte stored prefix, same shape as
/// the 9-byte variant.
pub fn text_has_stored_prefix_8(
    text: Option<&str>,
    compare: &mut dyn FnMut(&str, u32) -> i32,
) -> bool {
    if let Some(text) = text {
        if compare(text, 8) != 0 {
            return false;
        }
        return true;
    }
    false
}

/// Converts an integer argument to a scaled double stored in
/// the shared state: negative values are first offset by the
/// state's addend constant, then the value is divided by the
/// state's divisor constant. The argument itself is returned.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScaleState {
    pub addend: f64,
    pub divisor: f64,
    pub stored: f64,
}

pub fn store_scaled_value(state: &mut ScaleState, value: i32) -> i32 {
    let mut scaled = value as f64;
    if value < 0 {
        scaled += state.addend;
    }
    state.stored = scaled / state.divisor;
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_nodes() -> Vec<ListNode> {
        vec![
            ListNode { data: Some(10), next: Some(1) },
            ListNode { data: None, next: Some(2) },
            ListNode { data: Some(30), next: None },
        ]
    }

    #[test]
    fn cursor_advances_match() {
        let nodes = sample_nodes();
        let mut cursor = Some(0);
        assert_eq!(advance_data_cursor(&nodes, &mut cursor), 0);
        assert_eq!(cursor, Some(1));
        assert_eq!(advance_data_cursor(&nodes, &mut cursor), 1);
        let mut current = Some(0);
        assert!(!advance_value_iterator(&nodes, &mut current));
        assert!(advance_value_iterator(&nodes, &mut current));
    }

    #[test]
    fn list_walks_match() {
        let nodes = sample_nodes();
        assert_eq!(list_data_at_index(&nodes, Some(0), 0), 10);
        assert_eq!(list_data_at_index(&nodes, Some(0), 2), 30);
        assert_eq!(list_data_at_index(&nodes, Some(0), 5), 0);
        let mut seen = Vec::new();
        for_each_list_item(&nodes, Some(0), 7, &mut |item, v| seen.push((item, v)));
        assert_eq!(seen, vec![(10, 7), (30, 7)]);
        let mut head = Some(0);
        assert!(pop_list_head(&nodes, &mut head));
        assert_eq!(head, Some(1));
    }

    #[test]
    fn forwards_match() {
        assert!(!guarded_manager_update(0, 1, &mut |_, _, _, _| true));
        assert!(guarded_manager_update(3, 1, &mut |v, a, z, o| v == 3 && a == 1 && z == 0 && o == 1));
        assert!(text_has_stored_prefix_9(Some("x"), &mut |_, len| {
            assert_eq!(len, 9);
            0
        }));
        assert!(!text_has_stored_prefix_9(None, &mut |_, _| 0));
        let mut state = ScaleState { addend: 4294967296.0, divisor: 2.0, stored: 0.0 };
        assert_eq!(store_scaled_value(&mut state, -1), -1);
        assert_eq!(state.stored, 4294967295.0 / 2.0);
        assert_eq!(store_scaled_value(&mut state, 4), 4);
        assert_eq!(state.stored, 2.0);
    }
}
