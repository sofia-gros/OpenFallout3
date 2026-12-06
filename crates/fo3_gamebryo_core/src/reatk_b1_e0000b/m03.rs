//! 参照ヘルパ・ベクトル・保存系の下書き群 (0x004e7axx-0x004e96xx)。
use super::Log;

/// 0x004e7a00: フォームがあり、そのスロットが真ならリスト判定の結果を返す。
pub fn form_list_result(form_present: bool, slot_true: bool, list_result: bool) -> bool {
    let mut result = false;
    if form_present && slot_true {
        result = list_result;
    }
    result
}

/// 0x004e7a30: ホルダのスロットが真のときだけ分岐する。
/// 両引数が非 null なら直接 0x40000 を適用、そうでなければ仮想経由で適用。
/// どちらの分岐でも最後に対ペアの追加呼び出しを行う。
pub fn pair_dispatch(holder_true: bool, first_present: bool, second_present: bool, log: &mut Log) {
    if holder_true {
        if first_present && second_present {
            log.push("direct40000");
        } else {
            log.push("virtual40000");
        }
        log.push("extra_pair");
    }
}

/// 0x004e7e60: 角度に自身の角度を加え正規化 (seam) し、(0,1,0) を
/// Z 回転 (seam) して正規化済みの方向として返す。
pub fn direction_from_angle(
    own_angle: f32,
    angle: f32,
    normalize_angle: &dyn Fn(f32) -> f32,
    rot_z: &dyn Fn((f32, f32, f32)) -> (f32, f32, f32),
) -> (f32, f32, f32) {
    let a = normalize_angle(own_angle + angle);
    let _ = a;
    rot_z((0.0, 1.0, 0.0))
}

/// 0x004e80c0: 値が 4 のときだけ、大域チェックと追加データ有無の組合せで
/// 0x800000 を立てる/落とす。その後つねに値を格納する。
pub fn set_value_flag(value: i32, global_check: bool, extra_has8: bool, log: &mut Log) {
    if value == 4 {
        let set = if global_check { !extra_has8 } else { extra_has8 };
        if set {
            log.push("set800000");
        } else {
            log.push("clear800000");
        }
    }
    log.push("store");
}

/// 0x004e82e0: base の type からコンテナ位置を決める (0x1b→在り、0x2a..=0x2b→在り、
/// それ以外は無し)。コンテナがあればリスト取得→事前呼び出し→リスト呼び出しで true。
/// オフセット値そのものはレイアウト seam。
pub fn container_call(base_type: Option<u8>, _a1: i32, _a2: i32, _a3: i32, _a4: i32, log: &mut Log) -> bool {
    let mut result = false;
    let has_container = match base_type {
        None => false,
        Some(0x1b) => true,
        Some(t) => (0x2a..=0x2b).contains(&t),
    };
    if has_container {
        log.push("get_list");
        log.push("pre_call");
        log.push("list_call");
        result = true;
    }
    result
}

/// 0x004e84e0: コンテナ要素があればリストを取得し、アイテム照会の結果を返す。
pub fn has_item(has_container: bool, query_result: bool, log: &mut Log) -> bool {
    let mut result = false;
    if has_container {
        log.push("get_list");
        log.push("query");
        if query_result {
            result = true;
        }
    }
    result
}

/// 0x004e86c0: 位置を代入し、スロットが真なら z を正規化 (seam 解決済み値) する。
/// その後スロットへ 2 を渡す (呼び出しは戻り値の normed とは別に常時発生)。
pub fn set_position(p: (f32, f32, f32), slot_true: bool, normalized_z: f32) -> ((f32, f32, f32), bool) {
    let mut pos = p;
    let mut normed = false;
    if slot_true {
        pos.2 = normalized_z;
        normed = true;
    }
    (pos, normed)
}

/// 0x004e8750: 値を格納し、スロットが真なら正規化 (seam 解決済み値) で上書き。
/// その後つねにスロットへ 2 を渡す。
pub fn set_scalar(value: f32, slot_true: bool, normalized: f32) -> (f32, bool) {
    let mut v = value;
    if slot_true {
        v = normalized;
    }
    (v, true)
}

/// 0x004e88b0: 0x32 の追加データがあればそれを返し、なければ作成・追加・マーク。
pub fn get_or_create_caster(existing: bool, log: &mut Log) -> bool {
    if !existing {
        log.push("create");
        log.push("add");
        log.push("mark");
        return true;
    }
    false
}

#[derive(Debug, PartialEq)]
pub enum TargetOut {
    None,
    Existing,
    Created,
}

/// 0x004e8980: フォームが対象型のときだけ 0x33 の追加データを探し、
/// なければ作成・追加・マークして返す。それ以外は無し。
pub fn get_or_create_target(form_is_target: bool, existing: bool, log: &mut Log) -> TargetOut {
    if form_is_target {
        if existing {
            return TargetOut::Existing;
        }
        log.push("create");
        log.push("add");
        log.push("mark");
        return TargetOut::Created;
    }
    TargetOut::None
}

/// 0x004e8eb0: ID から引いた対象のスロットが真で、追加結果があれば有効化する。
pub fn activate_by_id(found: bool, slot_true: bool, extra_present: bool, log: &mut Log) {
    log.push("lookup");
    if found && slot_true && extra_present {
        log.push("get_extra");
        log.push("activate");
    }
}

/// 0x004e92b0: 全子要素の親リンクを切り、配列を消去する。戻りは走査した個数。
pub fn unlink_children(children: &mut [bool]) -> usize {
    let count = children.len();
    for c in children.iter_mut() {
        if *c {
            *c = false;
        }
    }
    count
}

/// 0x004e93a0: 入力の各成分に 0.1428767293691635 を掛け (倍精度経由)、
/// 自身と所有者があればロック→再表示→適用→ロック。
pub fn scaled_apply(
    input: (f32, f32, f32),
    self_present: bool,
    owner_present: bool,
    log: &mut Log,
) -> (f32, f32, f32) {
    const K: f64 = 0.1428767293691635;
    let out = (
        (input.0 as f64 * K) as f32,
        (input.1 as f64 * K) as f32,
        (input.2 as f64 * K) as f32,
    );
    if self_present && owner_present {
        log.push("lock");
        log.push("refresh");
        log.push("apply");
        log.push("lock");
    }
    out
}

/// 0x004e9410: ベクトルをローカルへ写し、自身と対象があれば
/// ロック→本体呼び出し→サブ呼び出し→ロック。
pub fn forward_vec(self_present: bool, obj_present: bool, _v: (f32, f32, f32), log: &mut Log) {
    if self_present && obj_present {
        log.push("lock");
        log.push("method");
        log.push("subcall");
        log.push("lock");
    }
}

/// 0x004e9520: 球形状の生成。生成カウンタを 1 増やし、
/// scale なら半径に 0.1428767293691635 を掛け、cinfo (0, 半径) を設定する。
pub fn sphere_shape_new(radius: f32, scale: bool, count: i32, log: &mut Log) -> (i32, f32) {
    let count = count + 1;
    let scaled = if scale {
        (radius as f64 * 0.1428767293691635) as f32
    } else {
        radius
    };
    log.push("set_cinfo");
    (count, scaled)
}

/// 0x004e9610: 保存開始→(bit5 がなければ) 名前記録・追加出力・
/// (scale!=1 なら) スケール記録・(追加8 があれば) 記録・データ記録
/// (byteorder フラグ時は前後で swap) →保存終了。
pub fn save_reference(
    flags: u32,
    _base_id: u32,
    scale: f32,
    extra8: bool,
    swap_flag: bool,
    log: &mut Log,
) {
    log.push("begin");
    if ((flags >> 5) as u8) & 1 == 0 {
        log.push("name_rec");
        log.push("extras_out");
        if scale != 1.0 {
            log.push("scale_rec");
        }
        if extra8 {
            log.push("mana_rec");
        }
        if swap_flag {
            log.push("swap");
        }
        log.push("data_rec");
        if swap_flag {
            log.push("swap");
        }
    }
    log.push("end");
}
