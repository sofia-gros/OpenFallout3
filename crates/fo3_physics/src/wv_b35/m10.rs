//! Tenth group: the XML object reader main loop (00a48970),
//! modelled as a scripted node stream with seam events in canon
//! order.

/// One scripted parser node for 00a48970.
#[derive(Clone, Default)]
pub struct ScriptNode {
    /// 1 = element, 2 = end, 3 = text, 0 = other.
    pub kind: i32,
    pub name: String,
    pub attr_type: Option<String>,
    pub attr_name: Option<String>,
    pub attr_exported: Option<String>,
    pub attr_section: Option<String>,
    pub text_count: i32,
    pub has_text: bool,
}

/// Mutable reader state carried across the loop.
#[derive(Default)]
pub struct ReaderLoopState {
    pub depth: i32,
    pub version: i32,
    pub section_index: i32,
    pub flag24: bool,
    pub flag28: i32,
    pub has_root: bool,
    pub strings_len: i32,
}

/// 00a48970: the XML object reader: setup registers two classes
/// and the local-names sentinel; the parse loop dispatches
/// element nodes by name (object / section / version), processes
/// text nodes, and returns 1 on a read failure, an unknown
/// element, or an over-long text; afterwards the future map's
/// '@' entries are resolved into imports. Returns 0 at the end.
#[allow(clippy::too_many_arguments)]
pub fn xml_object_read(
    nodes: &[ScriptNode],
    out_present: bool,
    type_is_prefixed: bool,
    create_object: &dyn Fn(&str, &mut Vec<(&'static str, String)>) -> (usize, String),
    read_data: &dyn Fn(&mut Vec<(&'static str, String)>) -> i32,
    declared_create: &dyn Fn(&str, &mut Vec<(&'static str, String)>) -> Option<(usize, String)>,
    version_parse: &dyn Fn(&ScriptNode, &mut ReaderLoopState, &mut Vec<(&'static str, String)>),
    section_known: &dyn Fn(&str) -> Option<i32>,
    future_entries: &[(String, i32)],
    root_entries: &[(usize, i32)],
    events: &mut Vec<(&'static str, String)>,
) -> i32 {
    let mut state = ReaderLoopState { version: 1, ..Default::default() };
    events.push(("add_class", "root_a".to_string()));
    events.push(("add_class", "root_b".to_string()));
    events.push(("local_names_init", String::new()));
    let magic = "magic_class_name";
    for node in nodes {
        if node.kind == 1 {
            if node.name == "object_tag" {
                let type_name = node.attr_type.clone().unwrap_or_default();
                let (value, value_class) = create_object(&type_name, events);
                let object_name = node.attr_name.clone().unwrap_or_default();
                events.push(("alloc_name", object_name.clone()));
                let exported = node.attr_exported.clone();
                if let Some(exported) = &exported {
                    events.push(("intern_export", exported.clone()));
                    events.push(("append_string", exported.clone()));
                }
                if state.depth > 0 {
                    state.depth -= 1;
                }
                events.push(("advance", String::new()));
                events.push(("clear_buffer", String::new()));
                if read_data(events) != 0 {
                    return 1;
                }
                let mut current: Option<(usize, String)> = None;
                if value_class == magic {
                    events.push(("use_buffer_refs", String::new()));
                    if let Some(declared) = declared_create(&value_class, events) {
                        current = Some(declared);
                        events.push(("clear_refs", String::new()));
                    }
                }
                let (current, current_class) = match current {
                    Some(pair) => pair,
                    None => {
                        events.push(("alloc_copy", String::new()));
                        events.push(("use_refs", String::new()));
                        events.push(("append_string", String::new()));
                        (value, value_class.clone())
                    }
                };
                if let Some(exported) = &exported {
                    events.push(("register_export", exported.clone()));
                }
                events.push(("local_name_insert", object_name));
                events.push(("apply_fixups", current_class.clone()));
                if value_class == magic {
                    events.push(("class_map_insert", current_class));
                } else if value_class != "hkClass"
                    && value_class != "hkClassMember"
                    && value_class != "hkClassEnum"
                    && value_class != "hkClassEnumItem"
                {
                    events.push(("push_fixup", value_class.clone()));
                    if state.section_index == 0 && !state.has_root {
                        events.push(("set_root", value_class));
                        state.has_root = true;
                    }
                }
                events.push(("clear_refs", String::new()));
            } else if node.name == "section_tag" {
                let section = node.attr_section.clone().unwrap_or_else(|| "default_section".to_string());
                if type_is_prefixed {
                    state.flag24 = section == "types_section";
                    state.flag28 += if state.flag24 { -1 } else { 1 };
                }
                if let Some(found) = section_known(&section) {
                    state.section_index = found;
                } else {
                    let idx = state.strings_len;
                    state.section_index = idx;
                    events.push(("intern_section", section));
                    state.strings_len += 1;
                }
            } else if node.name == "version_tag" {
                version_parse(node, &mut state, events);
                events.push(("set_version", state.version.to_string()));
                if state.version >= 5 {
                    events.push(("add_class", "ver_a".to_string()));
                    events.push(("add_class", "ver_b".to_string()));
                } else if state.version >= 2 {
                    events.push(("add_class", "ver_c".to_string()));
                }
                if !out_present {
                    events.push(("set_output_root", String::new()));
                }
            } else {
                return 1;
            }
        } else if node.kind != 2 {
            if node.has_text {
                events.push(("process_text", String::new()));
                if node.text_count - 1 > 0 {
                    return 1;
                }
            } else {
                events.push(("report_error", String::new()));
            }
        }
        events.push(("delete_node", String::new()));
    }
    for (text, first_entry) in future_entries {
        if !text.starts_with('#') && text.starts_with('@') {
            let copy = text[1..].to_string();
            events.push(("intern_future", copy.clone()));
            let mut entry = *first_entry;
            while entry != -1 {
                let (object, next) = root_entries[entry as usize];
                events.push(("register_import", object.to_string()));
                entry = next;
            }
        }
    }
    0
}
