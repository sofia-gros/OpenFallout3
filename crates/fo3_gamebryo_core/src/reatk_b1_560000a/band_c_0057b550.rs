// 0x0057b550: teardown ordering model; returns the event log.
pub fn teardown_order(
    holder_object: Option<bool>, // Some(field18_nonnull)
    node_payloads: &[bool],
    events: &mut Vec<String>,
) {
    for name in ["del_20", "del_24", "del_2c", "del_28", "del_30", "del_34", "del_38"] {
        events.push(name.into());
    }
    events.push("clear_list_a".into());
    if let Some(field18) = holder_object {
        if field18 {
            events.push("notify_holder".into());
        }
    }
    events.push("clear_holder".into());
    for &payload in node_payloads {
        if !payload {
            break;
        }
        events.push("free_payload".into());
    }
    events.push("clear_list_b".into());
    events.push("free_list_b".into());
}
