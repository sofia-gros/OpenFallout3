//! m04: ダメージ適用（0x006fd240）とエントリ対象更新（0x006fd3d0）。

/// 0x006fd240 の seam 群。
pub struct DamageFx<'a> {
    /// 自身の状態チェック（真で即帰る）。
    pub self_blocked: &'a mut dyn FnMut() -> bool,
    /// 大域所有者の対象フィールド。
    pub player_field: &'a mut dyn FnMut() -> usize,
    /// (対象, 種別, 自身の真偽チェック結果) からアクタ値を取得する。
    /// 第3引数は識別子ではなく、bool を返す自身のチェック結果である
    /// (VV-143)。このチェックは値取得時とプロセス適用条件とで別々に
    /// 2回呼ばれる。
    pub actor_value: &'a mut dyn FnMut(usize, i32, bool) -> f32,
    /// 自身の真偽チェック。
    pub flag_check: &'a mut dyn FnMut() -> bool,
    /// 攻撃者のチェック（原典では条件と本体で2回呼ばれる）。
    pub attacker_check: &'a mut dyn FnMut(usize) -> bool,
    pub self_check: &'a mut dyn FnMut() -> bool,
    /// (攻撃者, 量) で通知オブジェクトを作る。
    pub process_notify: &'a mut dyn FnMut(Option<usize>, f32) -> usize,
    pub notify_trigger: &'a mut dyn FnMut(usize),
    pub has_process: &'a mut dyn FnMut() -> bool,
    pub extra_check: &'a mut dyn FnMut() -> bool,
    pub process_apply: &'a mut dyn FnMut(Option<usize>, f32),
    /// (種別, 量, 攻撃者) を自身へ適用する。
    pub apply_value: &'a mut dyn FnMut(i32, f32, Option<usize>),
    pub report_damage: &'a mut dyn FnMut(f32, i32),
    /// 自身の種別値取得。
    pub self_value: &'a mut dyn FnMut(i32) -> f32,
    /// 終了チェック。戻り値がそのまま関数の戻り値になる。
    pub finish_check: &'a mut dyn FnMut(i32) -> bool,
}

/// 0x006fd240: 状態チェックが真なら false。
/// d = -(dmg * アクタ値(所有者フィールド, 0x10, 自身の真偽チェック)) を計算し符号反転する。
/// d > 0 なら: 攻撃者がいてチェックが真なら攻撃者チェックをもう1回呼び、
/// 自身チェックが真なら通知を作って発火し、真偽チェックが偽でプロセスがあり
/// 追加チェックが偽ならプロセスへ適用し、種別 0x10 へ -d を適用して
/// ダメージを報告する。other > 0 なら種別 0x16 の現在値が閾値以上で
/// 種別 0x16 へ -other を適用する。最後に終了チェック(0) を返す。
pub fn apply_actor_damage(
    dmg: f32,
    other: f32,
    attacker: Option<usize>,
    fatigue_threshold: f32,
    fx: &mut DamageFx,
) -> bool {
    if (fx.self_blocked)() {
        return false;
    }
    let field = (fx.player_field)();
    let mut d = -dmg * (fx.actor_value)(field, 0x10, (fx.flag_check)());
    d = -d;
    if d > 0.0 {
        if let Some(a) = attacker {
            if (fx.attacker_check)(a) {
                (fx.attacker_check)(a);
            }
        }
        if (fx.self_check)() {
            let note = (fx.process_notify)(attacker, d);
            (fx.notify_trigger)(note);
        }
        if !(fx.flag_check)() && (fx.has_process)() && !(fx.extra_check)() {
            (fx.process_apply)(attacker, d);
        }
        (fx.apply_value)(0x10, -d, attacker);
        (fx.report_damage)(dmg, 0);
    }
    if other > 0.0 {
        let v = (fx.self_value)(0x16);
        if v >= fatigue_threshold {
            (fx.apply_value)(0x16, -other, attacker);
        }
    }
    (fx.finish_check)(0)
}

/// エントリ情報（0x006fd3d0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryInfo {
    pub id: usize,
    pub ref_id: usize,
    pub ref_flags: u32,
    pub inner: usize,
}

/// 0x006fd3d0 の seam 群。
pub struct EntryFx<'a> {
    pub get_entry: &'a mut dyn FnMut() -> Option<EntryInfo>,
    pub get_target: &'a mut dyn FnMut() -> Option<usize>,
    pub process_present: &'a mut dyn FnMut() -> bool,
    pub process_ready: &'a mut dyn FnMut() -> bool,
    /// ホルダ内部のチェック。
    pub holder_ready: &'a mut dyn FnMut(usize) -> bool,
    pub is_form: &'a mut dyn FnMut(usize) -> bool,
    pub self_key: &'a mut dyn FnMut() -> usize,
    /// (キー) からノード (位置, 回転) を引く。
    pub get_node: &'a mut dyn FnMut(usize) -> Option<([f32; 3], [f32; 3])>,
    /// (参照, 内部, フラグ, 位置, 回転) から結果を作る。
    pub build_result: &'a mut dyn FnMut(usize, usize, i32, [f32; 3], [f32; 3]) -> usize,
    pub notify_result: &'a mut dyn FnMut(usize),
    pub process_flag_set: &'a mut dyn FnMut(i32, i32, i32),
    pub self_check: &'a mut dyn FnMut() -> bool,
    pub process_handle: &'a mut dyn FnMut(i32) -> usize,
    pub handle_trigger: &'a mut dyn FnMut(usize),
}

/// 0x006fd3d0: エントリと対象を取得し、エントリなし／参照フラグ
/// 0x28 のいずれか／プロセスなし／プロセス未準備なら帰る
/// （原典ではプロセス取得後にプロセスを参照するため、取得順は
/// エントリ→対象→判定の順を保つ）。
/// ホルダ内部が未準備で参照が対象と異なれば: フォーム判定でフラグを立て、
/// ノードがあれば位置と回転から結果を作って通知し、フラグが立っていれば
/// プロセスへ (1,0,0) を送る。最後に自身チェックが真なら
/// プロセスハンドル(0) を発火する。
pub fn update_entry_target(fx: &mut EntryFx) {
    let entry = (fx.get_entry)();
    let target = (fx.get_target)();
    let entry = match entry {
        Some(e) => e,
        None => return,
    };
    if (entry.ref_flags & 0x28) != 0 {
        return;
    }
    if !(fx.process_present)() {
        return;
    }
    if !(fx.process_ready)() {
        return;
    }
    if !(fx.holder_ready)(entry.id) && Some(entry.ref_id) != target {
        let mut flag = false;
        if (fx.is_form)(entry.ref_id) {
            flag = true;
        }
        let key = (fx.self_key)();
        if let Some((pos, rot)) = (fx.get_node)(key) {
            let result = (fx.build_result)(entry.ref_id, entry.inner, 1, pos, rot);
            (fx.notify_result)(result);
            if flag {
                (fx.process_flag_set)(1, 0, 0);
            }
        }
        if (fx.self_check)() {
            let handle = (fx.process_handle)(0);
            (fx.handle_trigger)(handle);
        }
    }
}