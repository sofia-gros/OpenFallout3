//! デバッグ出力・保存/読込・シーケンス再生系の下書き群 (0x004f49xx-0x004f75xx)。
use super::Log;

pub struct DebugOut {
    pub cell_text: String,
    pub ref_id: u32,
}

/// 0x004f4970: base と親ワールドの接尾辞 (seam で整形済み) を組み立て、
/// セル説明を取り、出力呼び出しへ渡す。
pub fn debug_output(
    base_suffix: Option<&str>,
    world_suffix: Option<&str>,
    cell_text: &str,
    _ref_type: &str,
    ref_id: u32,
    log: &mut Log,
) -> DebugOut {
    if base_suffix.is_some() {
        log.push("fmt_base");
    }
    if world_suffix.is_some() {
        log.push("fmt_world");
    }
    log.push("get_desc");
    log.push("output");
    DebugOut { cell_text: cell_text.to_string(), ref_id }
}

pub struct SaveIn {
    pub flags: u32,
    pub marker: bool,
    pub version: u32,
    pub debug: bool,
    pub is_actor: bool,
    pub v1: u16,
    pub v2: u16,
    pub start: i64,
    pub size_pos: i64,
    pub end: i64,
}

/// 0x004f4c30: 参照の保存。マーカー領域にサイズを書き戻す (戻りはそのサイズ)。
pub fn save_ref(i: &SaveIn, log: &mut Log) -> Option<i64> {
    log.push("header");
    if i.marker {
        log.push("write_marker");
        log.push("write_size0");
    }
    if i.flags & 0x20 != 0 {
        log.push("extra20");
    }
    if i.is_actor {
        log.push("actor_save");
    }
    if i.flags & 0x10000000 != 0 && !i.is_actor {
        log.push("value1_write");
        if i.v1 != 0 {
            log.push("value1_call");
        }
    }
    if i.flags & 4 != 0 {
        log.push("data_call");
        log.push("value2_write");
        if i.v2 != 0 {
            log.push("value2_call");
        }
    }
    if i.version >= 0x43 && i.flags & 0x10 != 0 {
        log.push("write_unk38");
    }
    if i.debug {
        log.push("debug_line");
    }
    if i.marker {
        if i.end > i.size_pos + 0xffff {
            log.push("error_size");
        }
        log.push("write_size");
        return Some(i.end - i.size_pos);
    }
    None
}

/// 0x004f4e30: 参照の読込。戻りはホルダ経由で早期に戻ったかどうか。
pub fn load_ref(flags: u32, is_actor: bool, holder_p: bool, getobj_none: bool, log: &mut Log) -> bool {
    log.push("header");
    if (flags >> 4) & 1 != 0 {
        log.push("read_unk38");
    }
    let mask: u32 = if is_actor { 0xa4061840 } else { 0xa4021c40 };
    if flags & mask != 0 {
        log.push("comp_load");
    }
    if flags & 0x8000020 != 0 {
        log.push("inv_load");
    }
    if (flags >> 28) & 1 != 0 && !is_actor {
        if getobj_none && holder_p {
            log.push("holder_load");
            return true;
        }
        log.push("counted_load");
    }
    false
}

pub struct SeqS {
    pub name: String,
    pub f44: bool,
    pub f2c: f32,
    pub f30: f32,
}

/// 0x004f5280: 名前でシーケンスを探して再生する。
/// 戻りは (成功, (開始, 終了, 設定された f48))。
pub fn play_named(
    rec_present: bool,
    mgr: Option<&[Option<SeqS>]>,
    name: &str,
    f: f32,
    global_end: f32,
    log: &mut Log,
) -> (bool, Option<(f32, f32, f32)>) {
    let seqs = match (rec_present, mgr) {
        (true, Some(s)) => s,
        _ => return (false, None),
    };
    let mut found: Option<&SeqS> = None;
    for s in seqs.iter().flatten() {
        if s.name == name {
            found = Some(s);
            break;
        }
    }
    let seq = match found {
        None => return (false, None),
        Some(s) => s,
    };
    log.push("mgr_zero");
    log.push("flag8_set");
    if !seq.f44 {
        log.push("activate");
    }
    let (mut start, mut end) = (f, f);
    if seq.f2c > f {
        start = seq.f2c;
        end = global_end;
    } else if seq.f30 < f {
        start = seq.f30;
        end = seq.f30;
    }
    let f48 = end;
    log.push("rec_flag");
    log.push("rec_update");
    log.push("after_call");
    log.push("deactivate");
    log.push("flag8_clear");
    (true, Some((start, f48, {
        let _ = &mut end;
        f48
    })))
}

/// 0x004f5ac0: 対象があれば新規データを作って取り付ける。
/// bit 0x10000 がなければ unk38 を 0 にし、その後ビットを立てる。
/// 戻りは (unk24, unk38) の最終値。
pub fn attach_new(object_present: bool, unk24: u32, unk38: i32) -> Option<(u32, i32)> {
    if !object_present {
        return None;
    }
    let mut u38 = unk38;
    if unk24 & 0x10000 == 0 {
        u38 = 0;
    }
    Some((unk24 | 0x10000, u38))
}

/// 0x004f6460: ホルダの 2 つの子を参照カウントで解放し、
/// ホルダ自体を片付けて大域へ返し、自身への参照を消す。
/// 入力は各子の減算後カウント (None は子なし)。
pub fn release_holder(holder: Option<(Option<i32>, Option<i32>)>, log: &mut Log) {
    let (s1, s2) = match holder {
        None => return,
        Some(v) => v,
    };
    if let Some(after) = s1 {
        log.push("dec1");
        if after == 0 {
            log.push("cleanup1");
        }
        log.push("clear1");
    }
    if let Some(after) = s2 {
        log.push("dec2");
        if after == 0 {
            log.push("cleanup2");
        }
        log.push("clear2");
    }
    log.push("clean_owner");
    log.push("free_global");
    log.push("clear_self");
}

pub struct InitObj {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: u8,
    pub unk0c: i32,
    pub unk10: i32,
    pub unk14: i32,
    pub floats: [f32; 16],
}

/// 0x004f64e0: 0x60 バイト物体の初期化。float 群は原典どおり
/// 二重書き込みを経て最終的に回転部が単位行列状 (対角 1) になる。
pub fn init_object() -> InitObj {
    let mut floats = [0.0f32; 16];
    floats[0] = 1.0;
    floats[5] = 1.0;
    floats[10] = 1.0;
    InitObj {
        unk00: 0,
        unk04: 0,
        unk08: 2,
        unk0c: 0,
        unk10: 0,
        unk14: i32::MIN,
        floats,
    }
}

/// 0x004f7570: 名前を読み、Open/Close を入れ替えて (seam の大域値で)
/// 名前付き再生を試み、最後に必ずパッケージ読込を行う。
/// 戻りは (最終名, 再生に渡した f)。
pub fn toggle_sequence(
    _obj: Option<u32>,
    name: &str,
    check_ok: bool,
    global_a: f32,
    global_default: f32,
    log: &mut Log,
) -> (String, Option<f32>) {
    let mut buf = name.to_string();
    let mut f_out = None;
    if !buf.is_empty() {
        log.push("add_name");
        let f = if check_ok {
            if buf.eq_ignore_ascii_case("Open") {
                buf = "Close".to_string();
                global_a
            } else if buf.eq_ignore_ascii_case("Close") {
                buf = "Open".to_string();
                global_a
            } else {
                global_default
            }
        } else {
            global_default
        };
        log.push("play_named");
        f_out = Some(f);
    }
    log.push("load_pkgs");
    (buf, f_out)
}
