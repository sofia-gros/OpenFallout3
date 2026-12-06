// ---------- 0x005a7860 ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SlotGroup {
    A,
    B,
    Special,
    None,
}

pub fn set_package_subdata(
    kind: u32,
    data_present: &mut bool,
    slot_present: &mut bool,
    value_present: bool,
    events: &mut Vec<String>,
) -> SlotGroup {
    let group = match kind {
        15 | 28 => SlotGroup::A,
        3 | 2 | 9 | 1 | 8 => SlotGroup::B,
        16 => SlotGroup::Special,
        _ => return SlotGroup::None,
    };
    if group != SlotGroup::Special && !*data_present {
        events.push("create_data".into());
        *data_present = true;
    }
    if group == SlotGroup::Special {
        events.push("get_special".into());
    }
    if !value_present {
        if *slot_present {
            events.push("destroy_slot".into());
            events.push("free_slot".into());
        }
        *slot_present = false;
    } else {
        if !*slot_present {
            events.push("create_holder".into());
            *slot_present = true;
        }
        events.push("assign_value:0".into());
    }
    group
}

