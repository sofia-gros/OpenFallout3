// ---------- 0x005ae9d0 ----------
#[derive(Clone, Copy)]
pub struct ConditionItem {
    pub flags: u8,
    pub value: u32,
    pub function: u16,
    pub reference: Option<u32>,
}

pub struct OwnerInfo {
    pub id: u32,
    pub kind: u8,
    pub name: String,
}

pub fn init_condition_item(
    cond: &mut ConditionItem,
    owner: Option<&OwnerInfo>,
    function_allowed: impl Fn(u16) -> bool,
    remap: impl Fn(u32) -> u32,
    resolve_ref: impl Fn(u32) -> Option<u32>,
    resolve_global: impl Fn(u32) -> Option<u32>,
    describe: impl Fn(&OwnerInfo) -> String,
    reports: &mut Vec<String>,
    events: &mut Vec<String>,
) {
    events.push(format!("param_init:{}", cond.function));
    if let Some(reference_id) = cond.reference {
        if reference_id != 0 {
            let reference_id = remap(reference_id);
            let resolved = resolve_ref(reference_id);
            cond.reference = resolved;
            if resolved.is_none() {
                match owner {
                    Some(o) => reports.push(format!(
                        "ref_missing_owner:{reference_id:08X}:{}:{}:{:08X}",
                        o.kind, o.name, o.id
                    )),
                    None => reports.push(format!("ref_missing_unknown:{reference_id:08X}")),
                }
            }
        }
    }
    // Canon dereferences owner unconditionally below this point (UB if absent);
    // the draft stops here for a missing owner, divergence confined to that UB case.
    let owner = match owner {
        None => return,
        Some(o) => o,
    };
    if !function_allowed(cond.function) {
        let description = describe(owner);
        reports.push(format!("bad_function:{description}:{}", cond.function));
    }
    if (cond.flags & 4) != 0 && cond.value != 0 {
        let value_id = remap(cond.value);
        let resolved = resolve_global(value_id);
        match resolved {
            Some(v) => cond.value = v,
            None => {
                let description = describe(owner);
                reports.push(format!("global_missing:{value_id:08X}:{description}"));
                // canon leaves value unchanged on failure (cast of null stored? it
                // assigns the cast result only via value=... in the success-less
                // path it still assigns null) -- see note: canon assigns the
                // dynamic_cast result (null) to value. Keep faithful:
                cond.value = 0;
            }
        }
    }
}
