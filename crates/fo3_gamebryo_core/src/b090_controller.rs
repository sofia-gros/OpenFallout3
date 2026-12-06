//! コントローラの読込・等価比較・破棄、所有者タスク判定の下書き。

/// 所有者のタスク判定に使う管理シーム。
pub struct ManagerView {
    /// 接続可能かどうか。
    pub can_attach: bool,
}

/// 所有者状態。
pub struct OwnerState {
    /// 保持タスクがあるかどうか。
    pub has_task: bool,
    /// 目標値（0 でなければ即 true 側）。
    pub target: i32,
    /// 可視かどうか。
    pub visible: bool,
}

/// タスク判定：管理が無ければタスクを破棄して false。目標があれば
/// タスクを破棄して true。接続不可なら false。全体フラグ・目標・可視が
/// 揃えば接続時処理（記録カウンタ）を行い、最後にタスクを空にして true。
pub fn evaluate_task(
    state: &mut OwnerState,
    manager: Option<&ManagerView>,
    global_flag: bool,
    on_attach_calls: &mut u32,
) -> bool {
    match manager {
        None => {
            if state.has_task {
                state.has_task = false;
            }
            false
        }
        Some(m) => {
            if state.target != 0 {
                if state.has_task {
                    state.has_task = false;
                }
                return true;
            }
            if !m.can_attach {
                return false;
            }
            if global_flag && state.target != 0 && state.visible {
                *on_attach_calls += 1;
            }
            state.has_task = false;
            true
        }
    }
}

/// 描画系プロパティ破棄シームの記録。
#[derive(Default)]
pub struct DestroyLog {
    /// 霧プロパティ破棄回数。
    pub fog_destroyed: u32,
    /// リスト基底破棄回数。
    pub list_destroyed: u32,
    /// 本体メモリ解放回数。
    pub deallocated: u32,
}

/// シェルの破棄手順：旧バッファを解放し、フラグの 0x00080000 ビットを
/// 落とし、バッファを空にし、リスト基底破棄→参照オブジェクト減算→
/// 再度リスト基底破棄→参照オブジェクト減算、の順に進み最後に霧を破棄する。
/// 参照オブジェクトの減算で 0 になれば削除呼出（記録）を行う。
pub struct ShellState {
    /// バッファがあるかどうか。
    pub has_buffer: bool,
    /// フラグ群。
    pub flags: u32,
    /// 参照オブジェクトのカウント（無しは None）。
    pub ref_count: Option<i32>,
}

impl ShellState {
    /// 破棄手順を実行する。削除呼出回数を返す。
    pub fn destroy(&mut self, log: &mut DestroyLog) -> u32 {
        let mut deletes = 0u32;
        if self.has_buffer {
            log.deallocated += 1;
        }
        self.flags &= 0xfff7_ffff;
        self.has_buffer = false;
        log.list_destroyed += 1;
        if let Some(rc) = &mut self.ref_count {
            *rc -= 1;
            if *rc == 0 {
                deletes += 1;
            }
        }
        self.ref_count = None;
        log.list_destroyed += 1;
        // 2 回目は ref_count を空にした後の再読込に相当し、通常は対象無し。
        log.fog_destroyed += 1;
        deletes
    }
}

/// コントローラ読込の分岐：ストリーム側にデータがあれば読み、
/// ファイルバージョン 0x14020004 以上かつ主使用フラグが立てば主側へ
/// 読み込み副側を空にし、そうでなければ副側へ読み込み主側を空にする。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimaryChoice {
    /// 主側へ読込。
    Primary,
    /// 副側へ読込。
    Secondary,
    /// 読込なし。
    None,
}

/// 読込分岐を決める。
pub fn controller_load_choice(has_data: bool, file_version: u32, use_primary: bool) -> PrimaryChoice {
    if !has_data {
        return PrimaryChoice::None;
    }
    if file_version >= 0x1402_0004 && use_primary {
        PrimaryChoice::Primary
    } else {
        PrimaryChoice::Secondary
    }
}

/// 初期化済みフラグが立っている場合だけ、ロック→本体判定→解放の順で
/// 処理を行う本体判定シーム。
pub fn guarded_task_check(initialized: bool, lock_log: &mut Vec<&'static str>, body: impl Fn()) {
    if initialized {
        lock_log.push("lock");
        body();
        lock_log.push("unlock");
    }
}

/// コントローラ等価比較の対象フィールド群。
#[derive(Clone, Debug, PartialEq)]
pub struct ControllerFields {
    /// 基礎比較シームの結果。
    pub base_equal: bool,
    /// 整数フィールド 0x30 相当。
    pub i30: i32,
    /// 参照 A の有無。
    pub has_a: bool,
    /// 参照 A の等価（両方ある場合のみ参照）。
    pub a_equal: bool,
    /// 参照 B の有無。
    pub has_b: bool,
    /// 参照 B の等価。
    pub b_equal: bool,
    /// 整数 3 点セット 1。
    pub i18: i32,
    /// 整数 3 点セット 2。
    pub i20: i32,
    /// 整数 3 点セット 3。
    pub i1c: i32,
    /// 真偽 3 点セット。
    pub flags: (bool, bool, bool),
}

/// 等価比較：基礎→i30→A の有無と等価→B の有無と等価→整数 3 点→
/// 真偽 3 点、の順に短絡評価する。
pub fn controllers_equal(a: &ControllerFields, b: &ControllerFields) -> bool {
    if !a.base_equal {
        return false;
    }
    if a.i30 != b.i30 {
        return false;
    }
    if a.has_a != b.has_a {
        return false;
    }
    if a.has_a && !a.a_equal {
        return false;
    }
    if a.has_b != b.has_b {
        return false;
    }
    if a.has_b && !a.b_equal {
        return false;
    }
    if a.i18 != b.i18 || a.i20 != b.i20 || a.i1c != b.i1c {
        return false;
    }
    if a.flags != b.flags {
        return false;
    }
    true
}

/// ファイル名スロット設定：スロット（+0x30 位置）のハンドルが異なれば
/// 新側を加算し旧側を減算して差し替え、その後パス標準化と正規化名
/// 設定のシームを順に呼ぶ。
pub fn set_filename_slot(
    slot_handle: &mut String,
    slot_is_sentinel: bool,
    new_handle: &str,
    counts: &mut std::collections::HashMap<String, i32>,
    seam_calls: &mut Vec<&'static str>,
) {
    if *slot_handle != new_handle {
        if !is_empty_name(new_handle) {
            *counts.entry(new_handle.to_string()).or_insert(0) += 1;
        }
        if !slot_is_sentinel {
            *counts.entry(slot_handle.clone()).or_insert(0) -= 1;
        }
        *slot_handle = new_handle.to_string();
    }
    seam_calls.push("standardize");
    seam_calls.push("normalize");
}

/// 空文字列センチネル相当かどうかの判定（空文字列をセンチネル扱い）。
fn is_empty_name(s: &str) -> bool {
    s.is_empty()
}

/// 二重参照保持オブジェクトの破棄：参照 A を減算（0 で削除）して空にし、
/// 参照 B も同様にし、再度 A・B を読み直して同様に処理し、文字列 2 本の
/// 参照をセンチネル以外なら減算し、最後に保持オブジェクトの破棄呼出と
/// リスト除去、霧破棄を行う。処理順序をログで返す。
pub fn destroy_double_ref(
    a: &mut Option<i32>,
    b: &mut Option<i32>,
    strings: &[String],
    sentinel: &str,
    counts: &mut std::collections::HashMap<String, i32>,
) -> Vec<&'static str> {
    let mut log = Vec::new();
    for round in 0..2 {
        if let Some(rc) = a.as_mut() {
            *rc -= 1;
            if *rc == 0 {
                log.push("delete_a");
            }
        }
        if round == 0 {
            *a = None;
        }
        if let Some(rc) = b.as_mut() {
            *rc -= 1;
            if *rc == 0 {
                log.push("delete_b");
            }
        }
        if round == 0 {
            *b = None;
        }
    }
    for s in strings {
        if s != sentinel {
            *counts.entry(s.clone()).or_insert(0) -= 1;
        }
    }
    log.push("destroy_held");
    log.push("unlink");
    log.push("destroy_fog");
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> ControllerFields {
        ControllerFields {
            base_equal: true,
            i30: 1,
            has_a: true,
            a_equal: true,
            has_b: false,
            b_equal: false,
            i18: 1,
            i20: 2,
            i1c: 3,
            flags: (true, false, true),
        }
    }

    #[test]
    fn equal_full_and_short_circuit() {
        let a = fields();
        let b = fields();
        assert!(controllers_equal(&a, &b));
        let mut c = fields();
        c.i20 = 99;
        assert!(!controllers_equal(&a, &c));
        let mut d = fields();
        d.has_b = true;
        assert!(!controllers_equal(&a, &d));
    }

    #[test]
    fn load_choice_branches() {
        assert_eq!(controller_load_choice(false, 0x1402_0004, true), PrimaryChoice::None);
        assert_eq!(controller_load_choice(true, 0x1402_0004, true), PrimaryChoice::Primary);
        assert_eq!(controller_load_choice(true, 0x1402_0004, false), PrimaryChoice::Secondary);
        assert_eq!(controller_load_choice(true, 0x1401_0000, true), PrimaryChoice::Secondary);
    }

    #[test]
    fn task_evaluation() {
        let mut log = 0u32;
        let mut s = OwnerState { has_task: true, target: 0, visible: true };
        assert!(!evaluate_task(&mut s, None, true, &mut log));
        assert!(!s.has_task);
        let m = ManagerView { can_attach: true };
        let mut s2 = OwnerState { has_task: true, target: 5, visible: true };
        assert!(evaluate_task(&mut s2, Some(&m), true, &mut log));
        assert!(!s2.has_task);
        let m2 = ManagerView { can_attach: false };
        let mut s3 = OwnerState { has_task: true, target: 0, visible: true };
        assert!(!evaluate_task(&mut s3, Some(&m2), true, &mut log));
        assert!(s3.has_task);
    }

    #[test]
    fn shell_destroy_clears_flag_bit() {
        let mut sh = ShellState { has_buffer: true, flags: 0xffff_ffff, ref_count: Some(1) };
        let mut log = DestroyLog::default();
        let deletes = sh.destroy(&mut log);
        assert_eq!(sh.flags, 0xfff7_ffff);
        assert_eq!(deletes, 1);
        assert_eq!(log.list_destroyed, 2);
        assert_eq!(log.fog_destroyed, 1);
    }
}
