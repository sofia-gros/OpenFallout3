// Collection spawn and argument forwarding. Evidence: bodies 006fa6d0,
// 006f8a70, 006f8af0, 006f7710, 006f8b40.

/// One collected entry for 0x006fa6d0.
pub struct CollectEntry {
    pub count: u32,
    pub form_present: bool,
    pub form_check_ok: bool,
    pub payload_present: bool,
    pub extra_present: bool,
}

/// 0x006fa6d0: when the record's reference exists: collect with
/// (1, iterator, 0) on self, pass the result to the reference's prepare
/// seam, then walk the collected list while nodes hold entries. For each
/// entry, Y is the form when it exists and its check passes. When Y is set:
/// fetch the payload of the entry form (cast seam); after a barrier, when
/// a payload exists, loop count times creating a record (init 1; when the
/// record's aux is null, bind payload and set its id from the aux query --
/// note the original dereferences the just-tested-null aux result holder
/// only through the seam value, modelled here by `aux_id`), apply the
/// extra when present, and emit (Y, record, 1). When Y is not set: with an
/// extra, create one record with init count, apply extra, emit
/// (Y, record, count); without, emit (Y, none, count). After the walk,
/// when the tail object exists, call its finish seam.
pub fn collect_and_spawn(
    reference_present: bool,
    collect_result: u16,
    entries: &[CollectEntry],
    tail_present: bool,
    aux_id: u32,
    log: &mut Vec<String>,
) {
    if reference_present {
        log.push(format!("prepare:{collect_result}"));
        for e in entries {
            let y = e.form_present && e.form_check_ok;
            if y {
                log.push("payload_fetch".to_string());
                log.push("barrier".to_string());
                if e.payload_present {
                    for _ in 0..e.count {
                        log.push("record_new".to_string());
                        log.push("record_init:1".to_string());
                        log.push(format!("record_bind_payload:id={aux_id}"));
                        if e.extra_present {
                            log.push("extra_apply".to_string());
                        }
                        log.push("emit:y:1".to_string());
                    }
                }
            } else if e.extra_present {
                log.push("record_new".to_string());
                log.push(format!("record_init:{}", e.count));
                log.push("extra_apply".to_string());
                log.push(format!("emit:none:{}", e.count));
            } else {
                log.push(format!("emit:none:{}", e.count));
            }
        }
    }
    if tail_present {
        log.push("tail_finish".to_string());
    }
}

/// 0x006f8a70: resolve the context from the target when not supplied, then
/// forward all five arguments to the core seam.
pub fn forward_with_context(
    context: Option<u32>,
    args: (u32, u32, u32, f32),
    log: &mut Vec<String>,
) -> u32 {
    let ctx = match context {
        Some(c) => c,
        None => {
            log.push("resolve_context".to_string());
            0
        }
    };
    log.push(format!("core_call:{}:{}:{}:{}:{}", args.0, args.1, args.2, args.3, ctx));
    ctx
}

/// 0x006f8af0: resolve the last argument from the parent when null, then
/// forward all six arguments.
pub fn forward_six(last: Option<u32>, log: &mut Vec<String>) {
    let resolved = match last {
        Some(v) => v,
        None => {
            log.push("resolve_last".to_string());
            0
        }
    };
    log.push(format!("target_call:{resolved}"));
}

/// 0x006f7710: fetch the actor's extra entry 0x20, fetch the table value
/// for (actor, player, 0), and return the compare seam's result on
/// (extra, value) in that order.
pub fn compare_extra(extra: u32, table_value: u32, compare: impl Fn(u32, u32) -> i32) -> i32 {
    compare(extra, table_value)
}

/// 0x006f8b40: when the value argument is null/zero, obtain it through the
/// manager's table getter for (manager, self); then forward (a, f, v).
pub fn forward_checked(a: i32, f: f32, v: Option<u32>, obtained: u32, log: &mut Vec<String>) {
    let value = match v {
        Some(x) if x != 0 => x,
        _ => obtained,
    };
    log.push(format!("target_call:{a}:{f}:{value}"));
}
