//! バッチ9: 登録、対象スロット、読み込みブロック、レベル判定など。

/// VA 00775c60: オブジェクトの登録。無ければ false。
/// 既存エントリに同じものがあり、そのサブフラグに 8 が無ければ false。
/// 先頭へ入れた後、大域確認が立ち自身フラグに 1 があれば通知 (9) を行い、
/// サブが大域のものと一致し第 2 サブがあれば (1) で呼ぶ。
pub fn register_object_guarded(
    entries: &mut Vec<usize>,
    object: Option<usize>,
    object_sub_flags: u8,
    object_flags: u8,
    object_sub: usize,
    object_sub_b: Option<usize>,
    global_sub: usize,
    mut global_check: impl FnMut() -> bool,
    mut notify: impl FnMut(i32),
    mut sub_b_call: impl FnMut(i32),
) -> bool {
    let p = match object {
        None => return false,
        Some(x) => x,
    };
    for &key in entries.iter() {
        if key == p && object_sub_flags & 8 == 0 {
            return false;
        }
    }
    entries.insert(0, p);
    if global_check() && object_flags & 1 != 0 {
        notify(9);
        if object_sub == global_sub {
            if let Some(_b) = object_sub_b {
                sub_b_call(1);
            }
        }
    }
    true
}

/// VA 0076f4c0 の所有者状態。
#[derive(Default)]
pub struct ArgSlotState {
    pub slot: Option<usize>,
    pub target: Option<usize>,
    pub handle_active: bool,
    pub field_after: i32,
}

/// VA 0076f4c0: 引数スロットの更新。
/// 引数がありサブが無ければスロットを空にして戻る。スロットが引数と同じなら戻る。
/// スロットがあり引数が無ければ対象を外す。スロットへ引数を入れ、引数があれば
/// そのサブの対象を設定し、無ければ現在の対象へフラグを立てて外しハンドルを初期化する。
pub fn update_arg_slot(
    state: &mut ArgSlotState,
    arg: Option<(usize, Option<usize>)>, // (引数, サブの対象)
    mut set_target: impl FnMut(Option<usize>),
    mut set_target_flag: impl FnMut(usize, bool),
    mut handle_is_active: impl FnMut() -> bool,
    mut reset_handle: impl FnMut(),
) {
    if let Some((_, sub)) = arg {
        if sub.is_none() {
            state.slot = None;
            return;
        }
    }
    if state.slot.is_some() && state.slot == arg.map(|(t, _)| t) {
        return;
    }
    if state.slot.is_some() && arg.is_none() {
        set_target(None);
    }
    state.slot = arg.map(|(t, _)| t);
    match arg {
        Some((_, sub)) => {
            set_target(sub);
            state.target = sub;
        }
        None => {
            if let Some(target) = state.target.take() {
                set_target_flag(target, true);
                if handle_is_active() {
                    reset_handle();
                    state.handle_active = false;
                    state.field_after = 0;
                }
            }
        }
    }
}

/// VA 00766590: ノードがあれば、そのフラグ第 0 ビットが無いか強制の場合に、
/// 自己確認を通れば管理者へノードを通知する。
pub fn notify_node_if_needed(
    force: bool,
    node: Option<(usize, u8)>,
    mut self_check: impl FnMut() -> bool,
    mut notify: impl FnMut(usize),
) {
    if let Some((token, flags)) = node {
        if flags & 1 == 0 || force {
            if self_check() {
                notify(token);
            }
        }
    }
}

/// VA 00763ec0 が使う読み込みストリームのモデル。
pub struct LoadStream {
    pub bytes: Vec<u8>,
    pub cursor: usize,
    pub active: bool,
    pub version: u32,
    pub current_form: Option<(u32, u8, i32)>, // (識別子, 版, フラグ)
}

impl LoadStream {
    pub fn pos(&self) -> u32 {
        self.cursor as u32
    }
    pub fn read_u32(&mut self) -> u32 {
        let b = &self.bytes[self.cursor..self.cursor + 4];
        self.cursor += 4;
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    pub fn read_u16(&mut self) -> u16 {
        let b = &self.bytes[self.cursor..self.cursor + 2];
        self.cursor += 2;
        u16::from_le_bytes([b[0], b[1]])
    }
    pub fn read_i32(&mut self) -> i32 {
        self.read_u32() as i32
    }
}

/// VA 00763ec0 のログ記録（書式と引数の組）。
#[derive(Debug, PartialEq)]
pub struct LoadLog {
    pub format: &'static str,
    pub args: Vec<String>,
}

const LOAD_FILE: &str = "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\ai\\MiddleLowProcess.cpp";

/// VA 00763ec0: プロセスの読み込み。基底読み込みの後、ブロック印を確認して
/// （不一致ならログ）、ブロックサイズと自身の値を読み、フラグ 0x100000 でサブ読み込みを行い、
/// 最後にブロック範囲の過不足をログへ出す。
pub fn load_process_block(
    stream: &mut LoadStream,
    self_value: &mut i32,
    flags: u32,
    b: i32,
    c: i32,
    mut base_load: impl FnMut(u32, i32, i32),
    mut sub_load: impl FnMut(),
    mut form_name: impl FnMut(u32) -> String,
    mut log: impl FnMut(LoadLog),
) {
    base_load(flags, b, c);
    let mut start_pos: u32 = 0;
    let mut block_size: u16 = 0;
    if stream.active {
        let header = stream.read_u32();
        if header != 0x424c_4f4b {
            if let Some((form_id, version, form_flags)) = stream.current_form {
                let name = form_name(form_id);
                log(LoadLog {
                    format: "SAVELOAD: (LoadGame Buffer error) Block Header is incorrect in file %s on line %i.  Currently loading form is %08X %s with version %i and flags %08X",
                    args: vec![LOAD_FILE.to_string(), "647".to_string(), format!("{:08X}", form_id), name, version.to_string(), format!("{:08X}", form_flags)],
                });
            }
        }
        start_pos = stream.pos();
        block_size = stream.read_u16();
    }
    *self_value = stream.read_i32();
    if flags & 0x0010_0000 != 0 {
        sub_load();
    }
    if stream.active {
        let cur = stream.current_form;
        let pos = stream.pos();
        let end = block_size as u32 + start_pos;
        match cur {
            Some((form_id, version, form_flags)) => {
                let name = form_name(form_id);
                if pos > end {
                    log(LoadLog {
                        format: "SAVELOAD: LoadGame Buffer overrun of %i bytes in file %s on line %i.  Currently loading form is %08X %s with version %i and flags %08X",
                        args: vec![(pos - end).to_string(), LOAD_FILE.to_string(), "656".to_string(), format!("{:08X}", form_id), name, version.to_string(), format!("{:08X}", form_flags)],
                    });
                } else if pos < end {
                    log(LoadLog {
                        format: "SAVELOAD: LoadGame Buffer underrun of %i bytes in file %s on line %i.  Currently loading form is %08X %s with version %i and flags %08X",
                        args: vec![(end - pos).to_string(), LOAD_FILE.to_string(), "656".to_string(), format!("{:08X}", form_id), name, version.to_string(), format!("{:08X}", form_flags)],
                    });
                }
            }
            None => {
                if pos > end {
                    log(LoadLog {
                        format: "SAVELOAD: LoadGame Buffer overrun of %i bytes in file %s on line %i.  Current version is %i",
                        args: vec![(pos - end).to_string(), LOAD_FILE.to_string(), "656".to_string(), stream.version.to_string()],
                    });
                } else if pos < end {
                    log(LoadLog {
                        format: "SAVELOAD: LoadGame Buffer underrun of %i bytes in file %s on line %i.  Current version is %i",
                        args: vec![(end - pos).to_string(), LOAD_FILE.to_string(), "656".to_string(), stream.version.to_string()],
                    });
                }
            }
        }
    }
}

/// VA 00766d80: プロセスレベルの判定。
/// 第 1 管理者が不可でプレイヤー確認が通れば、プロセスがあればその値を、無ければ -1 を返す。
/// 大域フラグの第 1 ビットが無ければノード確認を行い、セル管理者の (セル, 1) で 0、
/// (セル, 0) で 1、末尾判定で 2、それ以外は 3 を返す。
#[allow(clippy::too_many_arguments)]
pub fn query_process_level(
    process_level: Option<i32>,
    cell: Option<usize>,
    global_flag_second: bool,
    node_present: bool,
    mut manager_unavailable: impl FnMut() -> bool,
    mut player_check: impl FnMut() -> bool,
    mut tls_check: impl FnMut() -> bool,
    mut cell_check: impl FnMut(Option<usize>, i32) -> bool,
    mut cell_self_check: impl FnMut(usize) -> bool,
) -> i32 {
    if manager_unavailable() && player_check() {
        match process_level {
            Some(v) => return v,
            None => return -1,
        }
    }
    if !global_flag_second {
        if !node_present && !tls_check() {
            // 末尾判定へ
            if (cell.is_some() && cell_self_check(cell.unwrap())) || cell_check(cell, 0) {
                return 2;
            }
            return 3;
        }
    }
    if cell_check(cell, 1) {
        return 0;
    }
    if cell_check(cell, 0) {
        return 1;
    }
    if (cell.is_some() && cell_self_check(cell.unwrap())) || cell_check(cell, 0) {
        return 2;
    }
    3
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn register_guarded() {
        let mut entries = vec![5usize];
        assert!(!register_object_guarded(&mut entries, Some(5), 0, 0, 0, None, 0, || false, |_| {}, |_| {}));
        assert!(register_object_guarded(&mut entries, Some(5), 8, 0, 0, None, 0, || false, |_| {}, |_| {}));
        assert_eq!(entries, vec![5, 5]);
        assert!(!register_object_guarded(&mut entries, None, 0, 0, 0, None, 0, || false, |_| {}, |_| {}));
    }

    #[test]
    fn arg_slot_paths() {
        let mut st = ArgSlotState::default();
        let log = RefCell::new(Vec::new());
        update_arg_slot(&mut st, Some((7, Some(8))),
            |t| log.borrow_mut().push(('t', t.unwrap_or(0))),
            |_, _| {}, || false, || {});
        assert_eq!(st.slot, Some(7));
        // サブ無しの引数 -> スロットを空にして戻る
        update_arg_slot(&mut st, Some((9, None)), |_| {}, |_, _| {}, || false, || {});
        assert_eq!(st.slot, None);
    }

    #[test]
    fn load_block_logs_underrun() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x424c_4f4bu32.to_le_bytes());
        bytes.extend_from_slice(&100u16.to_le_bytes());
        bytes.extend_from_slice(&42i32.to_le_bytes());
        let mut stream = LoadStream { bytes, cursor: 0, active: true, version: 3, current_form: None };
        let mut value = 0;
        let logs = RefCell::new(Vec::new());
        load_process_block(&mut stream, &mut value, 0, 0, 0, |_, _, _| {}, || {}, |_| String::new(), |l| logs.borrow_mut().push(l));
        assert_eq!(value, 42);
        assert_eq!(logs.borrow().len(), 1);
        assert!(logs.borrow()[0].format.contains("underrun"));
    }

    #[test]
    fn level_query() {
        assert_eq!(query_process_level(Some(4), None, true, true, || true, || true, || false, |_, _| false, |_| false), 4);
        assert_eq!(query_process_level(None, None, true, true, || true, || true, || false, |_, _| false, |_| false), -1);
        assert_eq!(query_process_level(None, Some(1), true, true, || false, || false, || false, |_, a| a == 1, |_| false), 0);
        assert_eq!(query_process_level(None, Some(1), true, true, || false, || false, || false, |_, _| false, |_| true), 2);
        assert_eq!(query_process_level(None, Some(1), true, true, || false, || false, || false, |_, _| false, |_| false), 3);
    }
}
