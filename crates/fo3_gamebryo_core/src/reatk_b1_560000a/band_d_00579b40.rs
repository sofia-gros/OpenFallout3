// 0x00579b40: replace the current preview model.
pub fn replace_preview_model(
    has_current: bool,
    path: Option<&str>,
    model_present: bool,
    snow_marker: &str,
    child_properties: &[bool],
    child_shapes: &[bool],
    events: &mut Vec<String>,
    rate: &mut f32,
) {
    if has_current {
        events.push("remove_current".into());
        events.push("attach_previous".into());
        events.push("clear_current".into());
    }
    if let Some(path) = path {
        if !path.is_empty() && model_present {
            let snow = path == snow_marker;
            events.push(format!("update_model:snow={}", snow));
            events.push("create_current".into());
            *rate = 0.0;
            for (i, &has_prop) in child_properties.iter().enumerate() {
                if !has_prop {
                    continue;
                }
                if child_shapes.get(i).copied().unwrap_or(false) {
                    events.push(format!("attach_shape:{}", i));
                }
            }
            events.push("attach_current".into());
            events.push("finalize_current".into());
        }
    }
}
