// Collection spawn and argument forwarding. Evidence: bodies 006fa6d0,
// 006f8a70, 006f8af0, 006f7710, 006f8b40.

/// One collected entry for 0x006fa6d0.
pub struct CollectEntry {
    pub count: u32,
    pub form_present: bool,
    pub form_check_ok: bool,
    pub payload_present: bool,
    pub extra_present: bool,
    /// Per-entry value computed from the entry's form, handed to the extra
    /// application (VV-143: it is derived per entry, not a single input).
    pub extra_key: u32,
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
#[allow(clippy::too_many_arguments)]
pub fn collect_and_spawn(
    reference_present: bool,
    collect_result: u16,
    entries: &[CollectEntry],
    tail_present: bool,
    aux_query: &mut dyn FnMut() -> Option<u32>,
    aux_value: &mut dyn FnMut(u32) -> u32,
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
                        // The binds run only when the record's aux query
                        // returns null; the value bind re-queries the aux
                        // and reads the value from the fresh result (VV-143).
                        if aux_query().is_none() {
                            log.push("record_bind_payload".to_string());
                            let value = match aux_query() {
                                Some(a) => aux_value(a),
                                None => 0,
                            };
                            log.push(format!("record_bind_value:{value}"));
                        }
                        if e.extra_present {
                            log.push(format!("extra_apply:{}", e.extra_key));
                        }
                        log.push("emit:y:1".to_string());
                    }
                }
            } else if e.extra_present {
                log.push("record_new".to_string());
                log.push(format!("record_init:{}", e.count));
                log.push(format!("extra_apply:{}", e.extra_key));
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

/// 0x006f8a70: when the context is not supplied, resolve it from the target
/// and capture the resolved value; the core seam receives all five
/// arguments including that resolved context (VV-143: the resolved value
/// is passed on, never replaced by a constant).
pub fn forward_with_context(
    context: Option<u32>,
    args: (u32, u32, u32, f32),
    resolve: &mut dyn FnMut() -> u32,
    core: &mut dyn FnMut(u32, u32, u32, f32, u32),
    log: &mut Vec<String>,
) {
    let ctx = match context {
        Some(c) => c,
        None => {
            let resolved = resolve();
            log.push(format!("resolve_context->{resolved}"));
            resolved
        }
    };
    core(args.0, args.1, args.2, args.3, ctx);
    log.push(format!("core_call:{}:{}:{}:{}:{}", args.0, args.1, args.2, args.3, ctx));
}

/// 0x006f8af0: when the last argument is null, resolve it from the parent
/// and capture the resolved value; the target seam receives all six
/// arguments including that resolved value (VV-143).
#[allow(clippy::too_many_arguments)]
pub fn forward_six(
    a: u32,
    b: u32,
    c: u32,
    d: f32,
    e: f32,
    last: Option<u32>,
    resolve: &mut dyn FnMut() -> u32,
    target: &mut dyn FnMut(u32, u32, u32, f32, f32, u32),
    log: &mut Vec<String>,
) {
    let resolved = match last {
        Some(v) => v,
        None => {
            let r = resolve();
            log.push(format!("resolve_last->{r}"));
            r
        }
    };
    target(a, b, c, d, e, resolved);
    log.push(format!("target_call:{a}:{b}:{c}:{d}:{e}:{resolved}"));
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