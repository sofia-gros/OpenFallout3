//! Group g1c: trait-change flag router, value action interpreter.

// ---- 00bf00f0: route a trait change to changed-flag bits ----
/// Seam inputs for the router.
pub struct Router<'a> {
    pub tile_type: i32,
    pub float_of: &'a dyn Fn(i32) -> f32,
    pub string_of: &'a dyn Fn(i32) -> bool, // trait string present
    pub children: &'a [i32],                // child ids for the 0xfae fan-out
    pub depth_controller: bool,
}

/// Returns (returns_self, flag_bits_set, events).
pub fn route_trait_change(
    r: &Router,
    trait_id: i32,
    value: f32,
    events: &mut Vec<String>,
) -> (bool, u32) {
    let mut flags = 0u32;
    let mut set = |events: &mut Vec<String>, bit: u32| {
        flags |= bit;
        events.push(format!("flag:{bit:x}"));
    };
    if trait_id == 0xfa1 || trait_id == 0xfa2 || trait_id == 0xfad {
        if trait_id == 0xfad {
            // Canon walks parents accumulating; modelled via seam event with the value.
            events.push(format!("depth-accum:{value}"));
            if r.depth_controller {
                events.push("depth-maybe-raise".to_string());
            }
        }
        if (r.float_of)(0xfa6) != 0.0 {
            set(events, 0x80);
        }
        set(events, 1);
        return (true, flags);
    }
    if r.tile_type == 0x387
        && matches!(trait_id, 0xfba | 0xfbb | 0xfbc | 0xff7 | 0xfbd | 0xfbe | 0xfb9 | 0xfb7)
    {
        set(events, 2);
        return (true, flags);
    }
    if matches!(trait_id, 0xfb1 | 0xfb0 | 0xfc0 | 0xfbf) && r.tile_type == 0x386 {
        if (r.float_of)(0xfa6) != 0.0 {
            set(events, 0x80);
        }
        set(events, 0x10);
        return (true, flags);
    }
    if trait_id == 0xfa6 && (r.tile_type == 0x386 || r.tile_type == 0x385) {
        set(events, 0x80);
        return (true, flags);
    }
    if trait_id == 0xfae && (r.tile_type == 0x386 || r.tile_type == 0x387) {
        set(events, 0x100);
        let child_value = (r.float_of)(0xfae);
        for child in r.children {
            events.push(format!("child-set:{child}:{child_value}"));
        }
        return (true, flags);
    }
    if trait_id == 0xfa3 {
        set(events, 4);
        return (true, flags);
    }
    if matches!(trait_id, 0xfa9 | 0xfb2 | 0xfb3 | 0xfb4 | 0xff4 | 0xff5) {
        if r.tile_type == 0x386 || r.tile_type == 0x387 {
            set(events, 8);
        }
        return (true, flags);
    }
    if trait_id == 0xfcc && r.tile_type == 0x386 && (r.string_of)(0xfcc) {
        set(events, 0x20);
        return (true, flags);
    }
    if trait_id == 0xfcc && r.tile_type == 0x388 && (r.string_of)(0xfcc) {
        set(events, 0x40);
        return (true, flags);
    }
    if trait_id == 0xfa8 {
        set(events, 0x200);
        return (true, flags);
    }
    if trait_id == 0xfaa {
        if r.depth_controller {
            events.push(format!("depth-set:{}", value as i32));
        }
        // canon falls through
    }
    if matches!(trait_id, 0xffa | 0xffb | 0xffc) {
        set(events, 1);
        return (true, flags);
    }
    (false, flags)
}

// ---- 00bf0720: trait value action interpreter ----
#[derive(Clone, PartialEq, Debug)]
pub struct Action {
    pub operation: i32,
    pub operand: f32,
    pub ref_trait: Option<i32>,
    pub ref_text: Option<String>,
    pub lookup: Option<u32>,          // seam lookup result for ref_trait >= 10000
    pub resolved: Option<(f32, String)>, // seam resolved ref when lookup == u32::MAX
}

#[derive(Clone, PartialEq, Debug)]
pub struct ValueState {
    pub id: i32,
    pub value: f32,
    pub text: Option<String>,
    pub tile_flags: u32,
    pub has_tile: bool,
    pub tile_flag14: bool,
    pub tile_flag13: bool,
    pub stack: Vec<f32>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum ValueEvent {
    Notify,
    ChangeValue(i32),
    TraitChange(i32),
}

fn float_to_int(v: f32) -> i32 {
    v as i32 // canon helper converts float to int (truncation)
}

pub fn run_actions(
    st: &mut ValueState,
    actions: &[Action],
    update: bool,
    round_seam: &dyn Fn(f32) -> f32,
    pow_seam: &dyn Fn(f32, f32) -> f32,
    events: &mut Vec<ValueEvent>,
) {
    if st.tile_flags & 0x10000 != 0 && st.id != 4004 {
        return;
    }
    if !st.has_tile || st.tile_flag14 {
        return;
    }
    let old_value = st.value;
    let mut changed = false;
    for action in actions {
        let mut operand = action.operand;
        let mut text: Option<&str> = None;
        if let Some(rt) = action.ref_trait {
            text = action.ref_text.as_deref();
            if rt >= 10000 {
                if let Some(lookup) = action.lookup {
                    if lookup == u32::MAX {
                        if let Some((rv, rt2)) = &action.resolved {
                            operand = *rv;
                            text = Some(rt2.as_str());
                        }
                    }
                }
            }
        }
        let mut op = action.operation;
        if op == 2024 {
            st.stack.push(st.value);
            st.value = 0.0;
        } else if op == 2025 {
            // Canon reads stack[size-1]; empty stack is UB there (recorded).
            let saved = st.stack[st.stack.len() - 1];
            op = float_to_int(action.operand);
            operand = st.value;
            st.value = saved;
            st.stack.pop();
        }
        match op {
            2000 => {
                if let Some(t) = text {
                    changed = st.text.as_deref() != Some(t);
                    st.text = Some(t.to_string());
                } else {
                    st.value = operand;
                }
            }
            2001 => st.value += operand,
            2002 => st.value -= operand,
            2003 => st.value *= operand,
            2004 => {
                if operand != 0.0 {
                    st.value /= operand;
                }
            }
            2005 => st.value = st.value.min(operand),
            2006 => st.value = st.value.max(operand),
            2007 => {
                if operand != 0.0 {
                    st.value = (float_to_int(st.value) % float_to_int(operand)) as f32;
                }
            }
            2008 => st.value = (st.value + operand).floor(),
            2009 => st.value = round_seam(st.value + operand),
            2010 => st.value = (st.value + operand).abs(),
            2011 => st.value = pow_seam(st.value, operand),
            2012 => st.value = if st.value > operand { 1.0 } else { 0.0 },
            2013 => st.value = if st.value >= operand { 1.0 } else { 0.0 },
            2014 => st.value = if st.value == operand { 1.0 } else { 0.0 },
            2015 => st.value = if st.value != operand { 1.0 } else { 0.0 },
            2016 => st.value = if st.value < operand { 1.0 } else { 0.0 },
            2017 => st.value = if st.value <= operand { 1.0 } else { 0.0 },
            2018 => {
                st.value = if text.is_some() {
                    if st.value != 0.0 { 1.0 } else { 0.0 }
                } else if st.value != 0.0 && operand != 0.0 { 1.0 } else { 0.0 };
            }
            2019 => {
                st.value = if text.is_some() {
                    1.0 // canon: (value != 0) || text-pointer, and the pointer is non-null here
                } else if st.value != 0.0 || operand != 0.0 { 1.0 } else { 0.0 };
            }
            2020 => {
                st.value = if text.is_some() {
                    0.0
                } else if operand == 0.0 { 1.0 } else { 0.0 };
            }
            2021 => {
                if operand == 0.0 && text.is_none() {
                    st.value = 0.0;
                }
            }
            2022 => {
                if operand != 0.0 || text.is_some() {
                    st.value = 0.0;
                }
            }
            _ => {}
        }
    }
    if st.text.is_none() {
        changed = old_value != st.value;
    }
    if old_value != st.value && st.id == 4036 {
        let number = float_to_int(st.value);
        let mut digits = if number == 0 { 1 } else { 0 };
        let mut rest = number;
        while rest != 0 {
            rest /= 10;
            digits += 1;
        }
        if number < 0 {
            digits += 1;
        }
        let formatted = format!("{}", number);
        debug_assert_eq!(formatted.len() as i32, digits);
        st.text = Some(formatted);
        changed = true;
    }
    if changed || update {
        events.push(ValueEvent::Notify);
        if st.has_tile && !st.tile_flag13 {
            events.push(ValueEvent::ChangeValue(st.id));
            // Canon: if change_value returns false, the trait-change router runs.
            // Modelled by the caller through the returned events order.
            events.push(ValueEvent::TraitChange(st.id));
        }
    }
}
