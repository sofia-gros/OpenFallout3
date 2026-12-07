//! Twelfth group: the XML writer family — indent adjustment,
//! object and tag writing, and array value writing.

/// The indent buffer of 00a4b800: a run of tab bytes with a
/// capacity.
#[derive(Default)]
pub struct Indent {
    pub tabs: Vec<u8>,
    pub capacity: u32,
}

/// 00a4b800: adjusts the indent: the target size is size + count;
/// growth doubles the capacity (at least the target) through the
/// seam event and the new span is tab-filled; the terminator is
/// written and the size settles one below the span end.
pub fn indent_adjust(indent: &mut Indent, count: i32, events: &mut Vec<i32>) {
    let old_size = indent.tabs.len() as i32;
    let s = old_size + count + 1;
    if s > old_size {
        let mut cap = indent.capacity & 0x3fff_ffff;
        if (cap as i32) < s {
            cap += cap;
            if s >= cap as i32 {
                cap = s as u32;
            }
            indent.capacity = cap;
            events.push(cap as i32);
        }
        for _ in old_size..s {
            indent.tabs.push(b'\t');
        }
    }
    // The terminator write lands at s - 1 and the size becomes
    // s - 1: shrinking just truncates.
    indent.tabs.truncate((s - 1) as usize);
}

/// 00a4b900: the writer's indent adjustment (the same adjustment
/// applied to the writer's own buffer).
pub fn writer_indent_adjust(indent: &mut Indent, count: i32, events: &mut Vec<i32>) {
    indent_adjust(indent, count, events);
}

/// 00a4b880: writes an object: the open line with the current
/// indent, indent in, every member through the member writer,
/// indent out, the close line. Returns 0.
pub fn object_write_xml(
    indent: &mut Indent,
    member_count: i32,
    write_member: &dyn Fn(i32, &mut Vec<&'static str>),
    events: &mut Vec<&'static str>,
) -> i32 {
    events.push("open_line");
    let mut grow = Vec::new();
    indent_adjust(indent, 1, &mut grow);
    for i in 0..member_count {
        write_member(i, events);
    }
    indent_adjust(indent, -1, &mut grow);
    events.push("close_line");
    0
}

/// 00a4b980: writes an opening tag: newline + indent when asked,
/// the tag name, each attribute pair, the bracket, then the
/// writer indent rises.
pub fn tag_open(
    indent: &mut Indent,
    newline: bool,
    name: &str,
    attributes: &[(&str, &str)],
    out: &mut String,
    events: &mut Vec<i32>,
) {
    if newline {
        out.push('\n');
        for _ in &indent.tabs {
            out.push('\t');
        }
    }
    out.push('<');
    out.push_str(name);
    for (key, value) in attributes {
        out.push_str(&format!(" {}=\"{}\"", key, value));
    }
    out.push('>');
    writer_indent_adjust(indent, 1, events);
}

/// 00a4ba40: writes a closing tag: the writer indent falls first,
/// then newline + indent when asked, then the tag.
pub fn tag_close(
    indent: &mut Indent,
    newline: bool,
    name: &str,
    out: &mut String,
    events: &mut Vec<i32>,
) {
    writer_indent_adjust(indent, -1, events);
    if newline {
        out.push('\n');
        for _ in &indent.tabs {
            out.push('\t');
        }
    }
    out.push_str("</");
    out.push_str(name);
    out.push('>');
}

/// 00a4bac0: writes array values: an empty array returns before
/// any indent change; otherwise the indent rises and the kind
/// selects the layout — scalar kinds write values separated per
/// the step rule, kind 19 writes the type name, kind 25 writes
/// each element as an object, kind 28 writes converted pairs;
/// the indent falls and the indent line prints at the end.
pub fn array_values_write(
    indent: &mut Indent,
    kind: i32,
    count: i32,
    events: &mut Vec<(&'static str, i32)>,
) {
    if count == 0 {
        return;
    }
    let mut grow = Vec::new();
    indent_adjust(indent, 1, &mut grow);
    match kind {
        1..=18 | 20 | 29 | 30 => {
            let step = if ((kind - 12) as u32) > 6 { 16 } else { 1 };
            for i in 0..count {
                if i % step != 0 && kind != 29 {
                    events.push(("space", i));
                } else {
                    events.push(("indent_line", i));
                }
                events.push(("value", i));
            }
        }
        19 => {
            events.push(("type_name", 0));
        }
        25 => {
            for i in 0..count {
                events.push(("object", i));
            }
        }
        28 => {
            for i in 0..count {
                events.push(("pair", i));
                events.push(("pair_sep", (i < count - 1) as i32));
            }
        }
        _ => {}
    }
    indent_adjust(indent, -1, &mut grow);
    events.push(("indent_line", -1));
}
