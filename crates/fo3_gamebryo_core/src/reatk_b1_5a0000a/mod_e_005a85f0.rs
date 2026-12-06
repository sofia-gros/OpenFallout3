// ---------- 0x005a85f0 ----------
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PackageState {
    pub kind: i8,
    pub data: Option<u8>, // data-class tag: 9,2,15,1,8,16,13,3
    pub has_location: bool,
    pub has_target: bool,
    pub flags: u32,
    pub unk24: i16,
}

pub fn set_package_type(
    st: &mut PackageState,
    mut new_type: i32,
    target_check: bool,
    subdata_location_present: bool,
    events: &mut Vec<String>,
) {
    if new_type == 17 {
        new_type = 0;
    }
    if new_type == st.kind as i32 {
        return;
    }
    if st.data.is_some() {
        events.push("drop_data".into());
    }
    st.data = None;
    match new_type {
        4 | 5 | 6 | 13 => events.push("clear_target".into()),
        12 => {
            events.push("clear_a".into());
            events.push("set_subdata:none".into());
        }
        0 | 1 | 2 | 8 | 9 | 10 | 11 | 14 | 16 => events.push("set_subdata:none".into()),
        7 => events.push("clear_b".into()),
        _ => {}
    }
    let mut ensure_location = |st: &mut PackageState, events: &mut Vec<String>| {
        if !st.has_location {
            st.has_location = true;
            events.push("create_location".into());
        }
    };
    let mut ensure_target = |st: &mut PackageState, events: &mut Vec<String>| {
        if !st.has_target {
            st.has_target = true;
            events.push("create_target".into());
        }
    };
    match new_type {
        9 => {
            ensure_location(st, events);
            st.data = Some(9);
        }
        2 => {
            ensure_target(st, events);
            ensure_location(st, events);
            st.data = Some(2);
        }
        15 | 28 => {
            ensure_target(st, events);
            st.data = Some(15);
        }
        1 => {
            st.data = Some(1);
            ensure_target(st, events);
        }
        0 | 7 | 14 | 17 => {
            ensure_target(st, events);
        }
        8 => {
            st.data = Some(8);
            ensure_location(st, events);
            ensure_target(st, events);
        }
        16 => {
            st.flags |= 0x800000;
            ensure_target(st, events);
            st.data = Some(16);
        }
        13 => {
            st.data = Some(13);
        }
        3 => {
            ensure_target(st, events);
            if !target_check {
                events.push("target_set_mode:2".into());
            }
            st.data = Some(3);
            ensure_location(st, events); // fallthrough into 4/5/6/12
        }
        4 | 5 | 6 | 12 => {
            ensure_location(st, events);
        }
        _ => {}
    }
    st.unk24 = 0;
    if new_type == 12 {
        st.unk24 = 0;
    }
    st.kind = new_type as i8;
    if new_type == 9 && !subdata_location_present {
        events.push("create_temp_location".into());
        events.push("set_subdata:temp_location".into());
        events.push("drop_temp_location".into());
    }
}
