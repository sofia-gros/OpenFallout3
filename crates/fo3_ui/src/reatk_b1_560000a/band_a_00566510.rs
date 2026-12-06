// 0x00566510: build the diagnostic description strings for a form.
// Returns the argument tuple handed to the final format seam, in order:
// (type_name, id, quest, topic, text); the empty-string marker is constant.
pub fn describe_form(
    form_type: usize,
    flags: u32,
    id: u32,
    type_name_of: &dyn Fn(usize) -> String,
    related: Option<(String, u32, Option<(String, u32)>)>,
    first_node_text: Option<String>,
    format_into: &mut dyn FnMut(&str, u32, &str, &str, &str),
) {
    let mut topic = String::new();
    let mut quest = String::new();
    if let Some((topic_name, topic_id, parent)) = &related {
        topic = format!("{} {:08X}", topic_name, topic_id);
        if (flags >> 3) & 1 != 0 {
            if let Some((quest_name, quest_id)) = parent {
                quest = format!("{} {:08X}", quest_name, quest_id);
            }
        }
    }
    let text = first_node_text.unwrap_or_default();
    format_into(&type_name_of(form_type), id, &quest, &topic, &text);
}
