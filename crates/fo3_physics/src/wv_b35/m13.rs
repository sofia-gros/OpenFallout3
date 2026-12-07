//! Thirteenth group: the member writer (00a4bd40) — the large
//! type switch of the XML packfile writer, modelled with seam
//! events in canon order.

/// The member descriptor for 00a4bd40.
#[derive(Default)]
pub struct MemberDesc {
    pub flags: i32,
    pub member_type: i32,
    pub subtype: i32,
    pub value_is_null: bool,
    pub count: i32,
    pub stride_total: i32,
    pub name: String,
    pub array_size: i32,
    pub enum_number: i32,
    pub enum_name: Option<String>,
    pub flag_names: Vec<String>,
    pub unknown_bits: i32,
    pub pointers: Vec<Option<usize>>,
    pub bytes: Vec<i8>,
}

/// 00a4bd40: writes one member: ignored members and null string
/// pointers short-circuit; the header prints (with the array size
/// for container types); then the per-type body; then the close.
#[allow(clippy::too_many_arguments)]
pub fn member_write(
    member: &MemberDesc,
    events: &mut Vec<(&'static str, String)>,
) {
    let push = |events: &mut Vec<(&'static str, String)>, kind: &'static str, text: String| {
        events.push((kind, text));
    };
    if member.flags & 0x400 != 0 {
        push(events, "ignored", member.name.clone());
        return;
    }
    if member.member_type == 20 && member.subtype == 2 && member.value_is_null {
        push(events, "null_member", member.name.clone());
        return;
    }
    push(events, "open", member.name.clone());
    match member.member_type {
        22 | 23 | 26 | 27 => push(events, "size_attr", member.array_size.to_string()),
        _ => {}
    }
    push(events, "bracket", String::new());
    match member.member_type {
        1..=18 | 30 => {
            let count = member.count;
            let stride = if count != 0 { member.stride_total / count } else { 0 };
            let mut cursor = 0i32;
            for i in 0..count {
                if member.member_type == 2 {
                    let byte = member.bytes.get(cursor as usize).copied().unwrap_or(0);
                    push(events, "byte_value", byte.to_string());
                } else {
                    if i != 0 {
                        push(events, if (i as u32) % 50 == 0 { "newline_sep" } else { "space_sep" }, String::new());
                    }
                    push(events, "value", i.to_string());
                }
                cursor += stride;
            }
        }
        19 => push(events, "type_name", member.name.clone()),
        29 => push(events, "escape_strings", member.count.to_string()),
        20 => {
            if member.subtype == 2 {
                push(events, "escape_strings", member.count.to_string());
            } else {
                let count = member.count;
                for i in 0..count {
                    match member.pointers.get(i as usize).copied().flatten() {
                        Some(_) => push(events, "pointer_name", i.to_string()),
                        None => push(events, "null_name", String::new()),
                    }
                    if i < count - 1 {
                        push(events, "space_sep", String::new());
                    }
                }
            }
        }
        21 => {
            for _ in 0..member.count {
                push(events, "null_name", String::new());
            }
        }
        22 | 23 | 26 => push(events, "array_values", String::new()),
        24 => match &member.enum_name {
            Some(name) => push(events, "enum_name", name.clone()),
            None => push(events, "enum_number", member.enum_number.to_string()),
        },
        25 => {
            push(events, "indent_in", String::new());
            for i in 0..member.count {
                push(events, "object", i.to_string());
            }
            push(events, "indent_out", String::new());
            push(events, "newline_indent", String::new());
        }
        27 => {
            push(events, "indent_in", String::new());
            push(events, "open_object_line", String::new());
            push(events, "tag_open", String::new());
            push(events, "class_members", String::new());
            push(events, "tag_close", String::new());
            push(events, "close_object_line", String::new());
            for i in 0..member.array_size {
                push(events, "object", i.to_string());
            }
            push(events, "indent_out", String::new());
        }
        28 => {
            let count = member.count;
            for i in 0..count {
                if member.pointers.get(i as usize).copied().flatten().is_some() {
                    push(events, "variant_pair", if i + 1 < count { "sep".to_string() } else { "end".to_string() });
                }
            }
        }
        31 => {
            for (i, name) in member.flag_names.iter().enumerate() {
                push(events, "flag_name", format!("{}{}", if i == 0 { "" } else { "|" }, name));
            }
            if member.unknown_bits != 0 {
                push(events, "unknown_bits", member.unknown_bits.to_string());
            } else if member.flag_names.is_empty() {
                push(events, "empty_flags", String::new());
            }
            push(events, "names_release", String::new());
        }
        _ => {
            push(events, "error_report", "777".to_string());
        }
    }
    push(events, "close", String::new());
}
