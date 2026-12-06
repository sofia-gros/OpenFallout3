// Script query handlers and console commands (canon file
// src/f3staging/f3blk_00500000_o2.cpp and f3blk_00600000_o2.cpp).
// Console output (canon address 0x006195d0, landed in wave A5) is a
// named seam: events are recorded into `log` instead of printing.
// Format strings whose canon text is an unidentified global are
// identified by descriptive keys.

#[derive(Clone, Debug, PartialEq)]
pub enum PrintEvent {
    Value { key: &'static str, value: f64 },
    IntValue { key: &'static str, value: i32 },
    Message { key: &'static str },
    Toggle { key: &'static str, on: bool },
    DumpHeader,
    DumpItem { name: String, label: String },
    DumpItemPos { x: f32, y: f32, w: f32, h: f32 },
    DumpItemGeo { left: f32, top: f32, gw: f32, gh: f32 },
    DumpFooter,
}

pub struct Echo {
    pub enabled: bool,
    pub log: Vec<PrintEvent>,
}
impl Echo {
    pub fn new(enabled: bool) -> Self { Echo { enabled, log: Vec::new() } }
    fn value(&mut self, key: &'static str, v: f64) {
        if self.enabled { self.log.push(PrintEvent::Value { key, value: v }); }
    }
}

// 0x0050ef00
pub struct OptionalScalar { pub enabled: bool, pub value: f32 }
pub fn optional_scalar_query(data: Option<&OptionalScalar>, fallback: f32, echo: &mut Echo) -> (bool, f64) {
    let result = match data {
        Some(d) if d.enabled && d.value > 0.0 => d.value as f64,
        _ => fallback as f64,
    };
    echo.value("optional_scalar", result);
    (true, result)
}

// 0x0050f530
pub fn zero_query_a(echo: &mut Echo) -> (bool, f64) {
    let result = 0.0;
    echo.value("zero_query_a", result);
    (true, result)
}

// 0x00512b00
pub fn zero_query_b(echo: &mut Echo) -> (bool, f64) {
    let result = 0.0;
    echo.value("zero_query_b", result);
    (true, result)
}

// 0x0050ff10: form byte at form+0x04, form reached via ref+0x1c.
pub fn form_marker_query(form_byte: Option<u8>, echo: &mut Echo) -> (bool, f64) {
    let mut out = 0.0;
    if let Some(b) = form_byte { if b == 0x2b { out = 1.0; } }
    echo.value("form_marker", out);
    (true, out)
}

// 0x00510490: single-entry cache (last ref, last value as f32).
#[derive(Default)]
pub struct ActorCache { pub cached_ref: Option<u64>, pub cached_value: f32 }
pub fn cached_actor_query(cache: &mut ActorCache, ref_id: Option<u64>, form_type: Option<u8>, state_flags: Option<u32>, echo: &mut Echo) -> (bool, f64) {
    let out;
    if cache.cached_ref == ref_id && ref_id.is_some() {
        out = cache.cached_value as f64;
    } else {
        let mut v = 0.0;
        if ref_id.is_some() && form_type == Some(0x2a) {
            if let Some(flags) = state_flags { if flags & 1 != 0 { v = 1.0; } }
        }
        cache.cached_value = v as f32;
        cache.cached_ref = ref_id;
        out = v;
    }
    echo.value("cached_actor", out);
    (true, out)
}

// 0x005105d0 / 0x005105f0 / 0x00510600: replace first arg with the
// player global and forward to the landed inner query (seam).
pub fn forward_player_query(player: u64, a: u64, b: u64, inner: &dyn Fn(u64, u64, u64) -> (bool, f64)) -> (bool, f64) {
    inner(player, a, b)
}

// 0x005106b0: virtual predicate (vtable slot) modelled as Option<bool>.
pub fn predicate_query(predicate: Option<bool>, echo: &mut Echo) -> (bool, f64) {
    let mut out = 0.0;
    if predicate == Some(true) { out = 1.0; }
    echo.value("predicate", out);
    (true, out)
}

// 0x00511990
pub fn global_value_query(manager: Option<Option<f32>>, echo: &mut Echo) -> (bool, f64) {
    let mut result = 0.0;
    if let Some(Some(value)) = manager {
        result = value as f64;
        echo.value("global_value", result);
        return (true, result);
    }
    (false, result)
}

// 0x00511bd0: seam_i32 is the canon callee at 0x0044df30 (named seam).
pub fn input_value_query(input: Option<i32>, seam: &dyn Fn(i32) -> i32, echo: &mut Echo) -> (bool, f64) {
    let mut out = 0.0;
    if let Some(v) = input { out = seam(v) as f64; }
    echo.value("input_value", out);
    (true, out)
}

// 0x00511d40
pub fn player_active_query(active: bool, echo: &mut Echo) -> (bool, f64) {
    let value: f32 = if active { 1.0 } else { 0.0 };
    let result = value as f64;
    echo.value("player_active", result);
    (true, result)
}

// 0x00511f00: i32 field at player+0x638.
pub fn player_field_query(field: i32, echo: &mut Echo) -> (bool, f64) {
    let result = field as f64;
    echo.value("player_field", result);
    (true, result)
}

// 0x00512110: destroyed = bit 23 of flags at ref+0x08.
pub fn destroyed_query(flags: Option<u32>, echo: &mut Echo) -> (bool, f64) {
    let mut result = 0.0;
    if let Some(f) = flags { if ((f >> 23) & 1) != 0 { result = 1.0; } }
    echo.value("destroyed", result);
    (true, result)
}

// 0x005122d0
pub fn vats_mode_query(global: i32, echo: &mut Echo) -> (i8, f64) {
    let result = global as f64;
    echo.value("vats_mode", result);
    (1, result)
}

// 0x00513650: print argument is (int)result in canon (truncation).
pub fn player_count_query(count: u32, echo: &mut Echo) -> (bool, f64) {
    let out = count as f64;
    if echo.enabled { echo.log.push(PrintEvent::IntValue { key: "player_count", value: out as i32 }); }
    (true, out)
}

// 0x00513df0: validity checks are seams, evaluated in canon order
// with canon short-circuiting.
pub fn target_owner_query(
    object_valid: Option<&dyn Fn() -> bool>,
    target_valid: Option<&dyn Fn() -> bool>,
    owner_is_player: bool,
    echo: &mut Echo,
) -> (bool, f64) {
    let mut out = 0.0;
    if let (Some(ov), Some(tv)) = (object_valid, target_valid) {
        if ov() && tv() && owner_is_player { out = 1.0; }
    }
    echo.value("target_owner", out);
    (true, out)
}

// 0x005143b0
pub fn byte_equals_one_query(byte: u8, echo: &mut Echo) -> (bool, f64) {
    let mut out = 0.0;
    if byte == 1 { out = 1.0; }
    echo.value("byte_equals_one", out);
    (true, out)
}

// 0x0051e970 / 0x0051ea30 / 0x0051ea70: print-only commands.
pub fn removed_command_notice(log: &mut Vec<PrintEvent>) -> bool {
    log.push(PrintEvent::Message { key: "command_removed_use_tdt" });
    true
}
pub fn message_command_a(log: &mut Vec<PrintEvent>) -> bool {
    log.push(PrintEvent::Message { key: "message_a" });
    true
}
pub fn message_command_b(log: &mut Vec<PrintEvent>) -> bool {
    log.push(PrintEvent::Message { key: "message_b" });
    true
}

// Toggle commands: flip the state byte/bool FIRST, then print the
// word for the NEW state. 0x0051ea40, 0x0051f450, 0x0051f4b0 (bool).
pub fn toggle_command_bool(state: &mut bool, key: &'static str, log: &mut Vec<PrintEvent>) -> bool {
    *state = !*state;
    log.push(PrintEvent::Toggle { key, on: *state });
    true
}
// 0x0051ed90 / 0x0051ef60: byte toggles; new value = (old == 0).
// 0x0051ef60 returns char 1, the others bool true.
pub fn toggle_command_byte(state: &mut u8, key: &'static str, log: &mut Vec<PrintEvent>) -> bool {
    let new = *state == 0;
    *state = new as u8;
    log.push(PrintEvent::Toggle { key, on: new });
    true
}
pub fn toggle_command_byte_char(state: &mut u8, key: &'static str, log: &mut Vec<PrintEvent>) -> i8 {
    let new = *state == 0;
    *state = new as u8;
    log.push(PrintEvent::Toggle { key, on: new });
    1
}

// 0x0051e9d0: parse seam is the landed 0x00517950. Canon argument
// order to the callee is (a, b, h, c, d, e, f, &value).
pub fn parse_flag_command(
    args: (i32, i32, i32, i32, i32, i32, i32),
    parse: &dyn Fn(i32, i32, i32, i32, i32, i32, i32) -> Option<i32>,
    flag: &mut bool,
) -> bool {
    let (a, b, c, d, e, f, h) = args;
    match parse(a, b, h, c, d, e, f) {
        None => false,
        Some(value) => { *flag = value != 0; true }
    }
}

// 0x0051ed70: manager seam is the landed 0x006cfef0, called (0, 0).
pub fn manager_flush_command(seam: &dyn Fn(u32, u32)) -> bool { seam(0, 0); true }
// 0x0051f4e0 / 0x0051f6e0: manager seams are landed 0x004338f0 / 0x00433910.
pub fn manager_call_command(seam: &dyn Fn()) -> bool { seam(); true }
// 0x0051f4f0: busy flag set true, seam called, flag set false.
pub fn manager_call_command_busy(busy: &mut bool, seam: &dyn Fn()) -> bool {
    *busy = true;
    seam();
    *busy = false;
    true
}

// 0x00617a80: dump owner entries to the console seam, in index order.
pub struct DumpItem {
    pub name: String, pub label: String,
    pub x: f32, pub y: f32, pub w: f32, pub h: f32,
    pub left: f32, pub top: f32, pub gw: f32, pub gh: f32,
}
pub fn dump_entries(items: &[DumpItem], log: &mut Vec<PrintEvent>) {
    log.push(PrintEvent::DumpHeader);
    for item in items {
        log.push(PrintEvent::DumpItem { name: item.name.clone(), label: item.label.clone() });
        log.push(PrintEvent::DumpItemPos { x: item.x, y: item.y, w: item.w, h: item.h });
        log.push(PrintEvent::DumpItemGeo { left: item.left, top: item.top, gw: item.gw, gh: item.gh });
    }
    log.push(PrintEvent::DumpFooter);
}

// 0x00619db0: seam is the landed 0x00683780, called (1, 1) only when
// the manager state exists and its enabled byte is set.
pub fn gated_call(state_enabled: Option<bool>, seam: &dyn Fn(i32, i32)) {
    if state_enabled == Some(true) { seam(1, 1); }
}
