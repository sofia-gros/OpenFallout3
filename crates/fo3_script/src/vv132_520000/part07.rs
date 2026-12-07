//! 第7群: 生成 (倍率付き)・状態書込み・分岐適用コマンド群。

use crate::vv132_520000::part01::Slots;

/// 4 つの符号なし値 (初期値 0, 1, 0, 0) と float 倍率 (初期値
/// 1.0f) を抽出し、生成 worker へ (所有者, 第1, 第2, 第3, 第4,
/// 倍率) を渡し、生成物があればその ID を評価 worker へ渡して
/// 出力へ書く。出力は先に 0 へ初期化される。
pub fn create_form_with_scale_and_evaluate_id(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32, &mut f32, &mut u32, &mut u32, &mut u32) -> bool,
    owner: usize,
    create: &mut dyn FnMut(usize, u32, u32, u32, u32, f32) -> Option<u32>,
    evaluate: &mut dyn FnMut(&mut u32, &mut f64),
    output: &mut f64,
) -> bool {
    *output = 0.0;
    let mut first: u32 = 0;
    let mut scale: f32 = 1.0;
    let mut second: u32 = 1;
    let mut third: u32 = 0;
    let mut made: u32 = 0;
    if !extract(args, &mut first, &mut scale, &mut second, &mut third, &mut made) {
        return false;
    }
    if let Some(mut id) = create(owner, first, second, third, made, scale) {
        evaluate(&mut id, output);
    }
    true
}

/// 対象と値を抽出し、対象が有効なら量計算 worker で量を求め、
/// 提供者があり多忙でなければ提供者のアクションを (対象, 位置
/// を値コピー, 量) で呼ぶ。対象が無効ならコンテキストがある
/// 場合にその名前で警告する。抽出失敗時は false。
/// 量計算へ渡す位置ポインタは対象があればその位置、無ければ空。
pub fn apply_amount_via_provider(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut usize) -> bool,
    actor_valid: bool,
    compute_amount: &mut dyn FnMut(Option<[f32; 3]>, usize) -> f32,
    actor_position: [f32; 3],
    provider: Option<(bool, usize)>, // (busy, provider)
    apply: &mut dyn FnMut(usize, usize, [f32; 3], f32),
    source_position: [f32; 3],
    context_name: Option<String>,
    warn: &mut dyn FnMut(&str),
) -> bool {
    let mut actor: Option<usize> = None;
    let mut value: usize = 0;
    if !extract(args, &mut actor, &mut value) {
        return false;
    }
    if actor_valid {
        let selected = actor;
        let amount = compute_amount(selected.map(|_| actor_position), value);
        if let Some((busy, provider)) = provider {
            if !busy {
                if let Some(selected) = selected {
                    apply(provider, selected, source_position, amount);
                }
            }
        }
    } else if let Some(name) = context_name {
        warn(&name);
    }
    true
}

/// 項目を抽出し、参照があれば種別 0x28 への変換を試み、成功
/// したら大域フラグで管理 worker か項目自身の worker かを選び、
/// 失敗したらスクリプト名で警告する。参照が無ければ何もしない。
pub fn use_typed_item_or_warn(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>) -> bool,
    reference: Option<usize>,
    as_type28: &mut dyn FnMut(usize) -> Option<usize>,
    global_flag: &mut dyn FnMut() -> bool,
    manager_apply: &mut dyn FnMut(usize, usize),
    item_apply: &mut dyn FnMut(usize, usize),
    script_name: &str,
    warn: &mut dyn FnMut(&str),
) -> bool {
    let mut item: Option<usize> = None;
    if !extract(args, &mut item) {
        return false;
    }
    if let Some(reference) = reference {
        match item.and_then(|item| as_type28(item)) {
            Some(target) => {
                if global_flag() {
                    manager_apply(target, reference);
                } else {
                    item_apply(target, reference);
                }
            }
            None => warn(script_name),
        }
    }
    true
}

/// int を抽出し、大域 int へ代入し、無条件でその値をログ出力
/// する。抽出失敗時は false。
pub fn store_extracted_int_globally_and_log(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    global: &mut i32,
    log: &mut dyn FnMut(i32),
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    *global = value;
    log(value);
    true
}

/// int を抽出し、対象があれば値の真偽で対象の bool worker を
/// 呼ぶ。抽出失敗時は false。
pub fn set_object_bool_from_extracted_int(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    this_object: Option<usize>,
    set_bool: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut destroyed: i32 = 0;
    if !extract(args, &mut destroyed) {
        return false;
    }
    if let Some(object) = this_object {
        set_bool(object, destroyed != 0);
    }
    true
}

/// プレイヤーがあれば、そのデータ経由でランク worker へ
/// (現在値取得 worker の結果 + 1) を u16 で渡し、最後に更新
/// worker を呼ぶ。常時 true。
pub fn increment_rank_and_refresh(
    player: Option<()>,
    current: &mut dyn FnMut() -> u16,
    set_rank: &mut dyn FnMut(u16),
    refresh: &mut dyn FnMut(),
) -> bool {
    if player.is_some() {
        let next = current() + 1;
        set_rank(next);
        refresh();
    }
    true
}

/// 所有者・キー・未使用を抽出し、所有者があれば記録取得を試み、
/// 記録があればそのフラグビット 0 で結果を決め、デバッグ
/// フラグ時は結果をログ出力する。
pub fn result_from_record_flag_bit(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut u32, &mut u32) -> bool,
    record_flags: &mut dyn FnMut(usize, u32) -> Option<u32>,
    result: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    let mut owner: Option<usize> = None;
    let mut index: u32 = 0;
    let mut unused: u32 = 0;
    if !extract(args, &mut owner, &mut index, &mut unused) {
        return false;
    }
    if let Some(owner) = owner {
        if let Some(flags) = record_flags(owner, index) {
            *result = if flags & 1 != 0 { 1.0 } else { 0.0 };
            if tls_debug {
                log(*result);
            }
        }
    }
    true
}

/// デカル描画フラグを読み、立っていれば「Off」を出力して 0 を
/// 書き、そうでなければ「On」を出力して 1 を書く。常時 true。
pub fn toggle_decal_rendering(
    flag: &mut u8,
    log: &mut dyn FnMut(bool),
) -> bool {
    if *flag != 0 {
        log(false);
        *flag = 0;
        return true;
    }
    log(true);
    *flag = 1;
    true
}

/// bool を抽出し、対象へ (対象, 値, 0, 結果) で格納 worker を
/// 呼び、その結果をそのまま返す。
pub fn store_extracted_bool_on_object(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut bool) -> bool,
    this_object: usize,
    store: &mut dyn FnMut(usize, bool, i32, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    let mut value: bool = false;
    if !extract(args, &mut value) {
        return false;
    }
    store(this_object, value, 0, result)
}

/// 対象を解決し、無ければ 1 を返す。管理 worker の戻りを u8 化
/// して double 化し出力へ書き、TLS フラグ時はその値が 0.0 か
/// 否かで名前付きログを選ぶ。戻り値は常に 1 (u8)。
pub fn query_object_state_as_byte(
    resolved: Option<(usize, String)>,
    query: &mut dyn FnMut(usize) -> i32,
    out: &mut f64,
    tls_flag: bool,
    log: &mut dyn FnMut(bool, &str),
) -> u8 {
    let (value, name) = match resolved {
        None => return 1,
        Some(pair) => pair,
    };
    let result = query(value);
    let d = (result as u8) as f64;
    *out = d;
    if tls_flag {
        log(d != 0.0, &name);
    }
    1
}

/// int を抽出し、対象があれば解決し、解決先があれば値が
/// 非ゼロなら有効化と更新を順に呼んで true、ゼロなら無効化
/// のみで後段へ進む。常時 true (抽出失敗時は false)。
pub fn set_actor_state_from_extracted_int(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    this_object: Option<usize>,
    actor: Option<usize>,
    set_state: &mut dyn FnMut(usize, bool),
    refresh: &mut dyn FnMut(usize),
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    if this_object.is_some() {
        if let Some(actor) = actor {
            if value != 0 {
                set_state(actor, true);
                refresh(actor);
                return true;
            }
            set_state(actor, false);
        }
    }
    true
}

/// フォーム ID を抽出し、対象と ID の両方があれば評価 worker
/// の結果を返し、そうでなければ true。
pub fn evaluate_when_object_and_form_present(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32) -> bool,
    this_object: Option<usize>,
    evaluate: &mut dyn FnMut(usize, usize, usize, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    let mut form_id: u32 = 0;
    if !extract(args, &mut form_id) {
        return false;
    }
    if let Some(object) = this_object {
        if form_id != 0 {
            return evaluate(object, form_id as usize, 0, result);
        }
    }
    true
}

/// プレイヤーのバイトフラグを 1 にし、管理取得が成功すれば
/// 取得を再評価して子を取り、子があればさらに取得を再評価
/// して子を取り直し、その子へ実行 worker を呼ぶ。常時 true。
pub fn flag_player_and_run_nested(
    player_flag: &mut u8,
    acquire: &mut dyn FnMut() -> Option<usize>,
    child_of: &mut dyn FnMut(usize) -> Option<usize>,
    run: &mut dyn FnMut(usize),
) -> bool {
    *player_flag = 1;
    if let Some(first) = acquire() {
        if let Some(_child) = child_of(first) {
            if let Some(second) = acquire() {
                if let Some(child) = child_of(second) {
                    run(child);
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decal_toggle_order() {
        let mut flag = 1u8;
        let mut logs = Vec::new();
        toggle_decal_rendering(&mut flag, &mut |on| logs.push(on));
        assert_eq!(flag, 0);
        toggle_decal_rendering(&mut flag, &mut |on| logs.push(on));
        assert_eq!(flag, 1);
        assert_eq!(logs, vec![false, true]);
    }
}
