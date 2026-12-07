//! Eighth group: the tracked-object build and the full load with
//! old-version conversion.

/// A fixup section view for 00a47470 / 00a476e0: base token, word
/// buffer, and the three fixup offsets.
pub struct FixupSection<'a> {
    pub base: usize,
    pub words: &'a [i32],
    pub global_offset: i32,
    pub virtual_offset: i32,
    pub exports_offset: i32,
}

fn triples<'a>(section: &FixupSection<'a>, offset: i32, end: i32) -> Vec<(i32, i32, i32)> {
    let start = (offset / 4) as usize;
    let count = ((end - offset) / 4) as usize;
    let mut out = Vec::new();
    let mut i = 0;
    while i < count {
        out.push((section.words[start + i], section.words[start + i + 1], section.words[start + i + 2]));
        i += 3;
    }
    out
}

/// 00a47470: builds the tracked object once: for every section,
/// global fixups become references (skipped for version 1 files)
/// and virtual fixups become added objects; the top-level object
/// is set; version 1 files then run the graph collection through
/// a fresh registry.
pub fn tracked_build(
    tracked: &mut bool,
    file_version: i32,
    sections: &[Option<FixupSection>],
    resolve: &dyn Fn(i32, i32) -> usize,
    events: &mut Vec<(&'static str, usize)>,
) {
    if *tracked {
        return;
    }
    events.push(("create_tracked", 0));
    let is_old = file_version == 1;
    for (index, section) in sections.iter().enumerate() {
        if let Some(section) = section {
            if !is_old {
                for (source, dest_section, dest_offset) in triples(section, section.global_offset, section.virtual_offset) {
                    if source != -1 {
                        let target = resolve(dest_section, dest_offset);
                        events.push(("add_reference", target));
                    }
                }
            }
            for (source, dest_section, dest_offset) in triples(section, section.virtual_offset, section.exports_offset) {
                if source != -1 {
                    let object = resolve(index as i32, source);
                    let _class_name = resolve(dest_section, dest_offset);
                    events.push(("add_object", object));
                }
            }
        }
    }
    events.push(("set_top_level", 0));
    if is_old {
        events.push(("build_registry", 0));
        events.push(("collect_graph", 0));
        events.push(("release_registry", 0));
    }
    *tracked = true;
}

/// 00a476e0: the full load: the global-fixup pass writes each
/// resolved class pointer; old files (version < 5) convert their
/// collected objects through the tracker, append a new section
/// holding the converted output, and rewrite the fixups that
/// resolve to converted objects. Always returns 0.
#[allow(clippy::too_many_arguments)]
pub fn full_load(
    file_version: i32,
    sections: &[Option<FixupSection>],
    get_class: &dyn Fn(i32, i32) -> usize,
    collected: &[usize],
    tracker_output: usize,
    tracker_bytes: i32,
    converted_objects: &[usize],
    init_state: &mut u32,
    events: &mut Vec<(&'static str, i32)>,
    writes: &mut Vec<(usize, usize)>,
) -> i32 {
    for section in sections.iter().flatten() {
        for (source, dest_section, dest_offset) in triples(section, section.global_offset, section.virtual_offset) {
            if source != -1 {
                let value = get_class(dest_section, dest_offset);
                writes.push(((section.base as i64 + source as i64) as usize, value));
            }
        }
    }
    if file_version < 5 {
        events.push(("collect_objects", collected.len() as i32));
        if !collected.is_empty() {
            events.push(("convert_objects", collected.len() as i32));
            if *init_state & 1 == 0 {
                *init_state |= 1;
                events.push(("init_type_descriptor", 0));
            }
            events.push(("select_version", file_version));
            if *init_state & 2 == 0 {
                *init_state |= 2;
                events.push(("init_version_descriptor", 0));
            }
            events.push(("run_conversion", tracker_bytes));
            let num_sections = sections.len() as i32;
            events.push(("alloc_sections", num_sections + 1));
            events.push(("copy_sections", num_sections));
            events.push(("extra_section", tracker_bytes));
            let new_section_index = sections.len() as i32;
            events.push(("push_section_data", new_section_index));
            // The lookup is keyed by the collected objects but
            // searched by class pointer (canon as written).
            for section in sections.iter().flatten() {
                for (source, dest_section, dest_offset) in triples(section, section.global_offset, section.virtual_offset) {
                    if source != -1 {
                        let class = get_class(dest_section, dest_offset);
                        let found = collected.iter().position(|object| *object == class);
                        if let Some(found) = found {
                            events.push(("rewrite_fixup", new_section_index));
                            writes.push((
                                (section.base as i64 + source as i64) as usize,
                                converted_objects[found],
                            ));
                            let _ = converted_objects[found] as i64 - tracker_output as i64;
                        }
                    }
                }
            }
            events.push(("release_tracker", 0));
        }
        events.push(("release_objects", 0));
    }
    0
}
