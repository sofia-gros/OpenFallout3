// 0x00563730: skill record chunk loading dispatch.
pub fn load_skill_chunks(
    file_type: u32,
    chunks: &[u32],
    swapped: bool,
    advance: &[bool],
    events: &mut Vec<String>,
) -> bool {
    if file_type != 0x0f {
        return false;
    }
    events.push("base_load".into());
    for (i, &chunk) in chunks.iter().enumerate() {
        if chunk == 0 {
            break;
        }
        let name = match chunk {
            0x44494445 => "editor_id",
            0x444e424f => "bound_data",
            0x43534544 => "description",
            0x4e4f4349 => "icon",
            0x41544144 => "data",
            0x4d414e41 => "apprentice",
            0x4d414e4a => "journeyman",
            0x4d414e45 => "expert",
            0x4d414e4d => "master",
            _ => "unknown",
        };
        events.push(format!("chunk:{}", name));
        if chunk == 0x41544144 && swapped {
            events.push("swap_data_endian".into());
        }
        if !advance.get(i).copied().unwrap_or(true) {
            break;
        }
    }
    true
}
