//! B007 ドラフト (その1): セーブ/ロード再番号付け・モード分類・到達判定など。
//!
//! 各関数は原典の計算トレース (条件評価の順序・代入順・呼び出し順) を
//! モデル化したフィールドの上で再現する。未モデル化の呼び出し先は
//! イベント継ぎ目 (クロージャ引数) として宣言し、本体は捏造しない。

/// フォーム種別に応じた再番号付けの結果イベント。
#[derive(Debug, Clone, PartialEq)]
pub enum RenumberEvent {
    /// 対象フラグ付き仮想呼び出し (引数 1)。
    SetFlagVirtual,
    /// 新しい参照 ID の割り当て (生成器の戻り値)。
    AssignNewId(u32),
    /// 再番号付けの警告ログ (参照 ID・種別・種別名)。
    LogRenumber { ref_id: u32, form_type: i32, type_name: String },
}

/// フォームの再番号付け。
///
/// トレース: フォームが無ければ何もしない。種別 58..=64 と 73 は
/// フラグ付き仮想呼び出しのみ。種別 4, 17, 18, 42, 43, 57, 66, 67 は
/// 新 ID の割り当てのみ。それ以外は警告ログの後に新 ID を割り当てる。
/// 種別名は種別が 0x67 未満のときだけ名前表から引く (範囲外は空文字列)。
pub fn renumber_form(
    form: Option<(i32, u32)>,
    type_names: &[&str],
    mut next_id: impl FnMut(i32) -> u32,
    events: &mut Vec<RenumberEvent>,
) {
    let Some((form_type, ref_id)) = form else { return };
    match form_type {
        58 | 59 | 60 | 61 | 62 | 63 | 64 | 73 => events.push(RenumberEvent::SetFlagVirtual),
        4 | 17 | 18 | 42 | 43 | 57 | 66 | 67 => {
            let id = next_id(1);
            events.push(RenumberEvent::AssignNewId(id));
        }
        _ => {
            let type_name = if form_type < 0x67 {
                type_names.get(form_type as usize).copied().unwrap_or("")
            } else {
                ""
            };
            events.push(RenumberEvent::LogRenumber {
                ref_id,
                form_type,
                type_name: type_name.to_string(),
            });
            let id = next_id(1);
            events.push(RenumberEvent::AssignNewId(id));
        }
    }
}

/// モード値からカテゴリを求める。
///
/// トレース: データが無ければモードは 7。結果の初期値は 0。
/// 0,1,11→3 / 2,3,4→0 / 5,6,7→1 / 8,9,10→2。
pub fn mode_category(data_mode: Option<i8>) -> i32 {
    let mode = data_mode.map_or(7, i32::from);
    match mode {
        0 | 1 | 11 => 3,
        2 | 3 | 4 => 0,
        5 | 6 | 7 => 1,
        8 | 9 | 10 => 2,
        _ => 0,
    }
}

/// 到達可能性の種別ディスパッチに使う状態の継ぎ目。
pub struct ReachState {
    /// 記録の種別 (0..=3 以外は不一致)。
    pub kind: i32,
    /// 種別 0 用の記録 ID。
    pub record_id_a: u32,
    /// 種別 3 用の記録 ID。
    pub record_id_b: u32,
    /// 種別 1 用の引数。
    pub arg_kind1: u32,
    /// 種別 2 用の引数。
    pub arg_kind2: u32,
}

/// 対象への到達判定。
///
/// トレース: 状態が無ければ false。種別 0/3 は記録を取得し (種別 0 は
/// 状態側、種別 3 はアクター側から代替取得)、記録が無ければ false。
/// 記録の追加データと ID で問い合わせる。種別 1 はグループをそのまま、
/// 種別 2 はグループを第 2 引数に渡す。
pub fn check_reach(
    state: Option<&ReachState>,
    record: Option<(u32, u32)>,
    fallback_record: Option<(u32, u32)>,
    group: u32,
    mut query: impl FnMut(u32, u32, u32, u32) -> bool,
) -> bool {
    let Some(state) = state else { return false };
    match state.kind {
        0 | 3 => {
            let rec = match record {
                Some(r) => Some(r),
                None => fallback_record,
            };
            let Some((id, extra)) = rec else { return false };
            query(id, 0, 1, extra)
        }
        1 => query(state.arg_kind1, 0, group, 0),
        2 => query(0, state.arg_kind2, group, 0),
        _ => false,
    }
}

/// 状態遷移ガードの入力継ぎ目。
pub struct GuardInput {
    /// 現在状態 + 1 の値 (スイッチの対象)。
    pub state_plus_one: i32,
    /// 参照先の種別バイト (0xff 判定用)。参照が無ければ None。
    pub ref_kind: Option<u8>,
    /// 追加データの下位オブジェクト種別 (0xa7 / 0xb2 判定用)。
    pub sub_kind: Option<i32>,
    /// 自分が現在の対象かどうか。
    pub is_current: bool,
    /// 現在対象チェック (真なら拒否)。
    pub current_check_fails: bool,
    /// 接続先が有効かどうか (参照がある場合のみ評価)。
    pub connection_active: bool,
}

/// 状態遷移の可否判定。
///
/// トレース: 状態+1 が 3/6 のとき、参照と追加データがあり下位種別が
/// 0xa7 か 0xb2 なら false。それ以外のケース群 (0,4,5,7,8) では
/// 参照があり種別が 0xff でなければ false。既定ケースは false。
/// その後、現在の対象ならチェック失敗で false、そうでなく参照が
/// あれば接続の有効性で false になり得る。最後は true。
pub fn transition_allowed(input: &GuardInput) -> bool {
    match input.state_plus_one {
        3 | 6 => {
            if input.ref_kind.is_some() {
                if let Some(sub) = input.sub_kind {
                    if sub == 0xa7 || sub == 0xb2 {
                        return false;
                    }
                }
            }
        }
        0 | 4 | 5 | 7 | 8 => {
            if let Some(kind) = input.ref_kind {
                if kind != 0xff {
                    return false;
                }
            }
        }
        _ => return false,
    }
    if input.is_current {
        if input.current_check_fails {
            return false;
        }
    } else if input.ref_kind.is_some() && input.connection_active {
        return false;
    }
    true
}

/// アイテム使用可否: 行列の値が 0x35 のときだけ不可。
///
/// トレース: インデックスが -1 でなく、表 [行][列] が 0x35 なら false、
/// それ以外は true。
pub fn item_allowed(index: i32, table_value: u8) -> bool {
    !(index != -1 && table_value == 0x35)
}

/// プロセス種別ごとの尺度計算の継ぎ目入力。
pub struct ScaleInput {
    /// プロセス種別コード。
    pub code: i32,
    /// アイテムが存在するか。
    pub has_item: bool,
    /// カウントが存在するか。
    pub has_count: bool,
    /// フラグ 4 がクリアかどうか (種別 47 の分岐用)。
    pub flag4_clear: bool,
}

/// 尺度値の計算。
///
/// トレース: 既定値は 128.0。プロセスが無ければそのまま返す。
/// コード 0/50: アイテムがあれば計算 A の結果。コード 47: 計算だけ
/// 行い結果には反映しない (フラグ 4 クリアかつアイテムありなら計算 B、
/// そうでなければカウントの値、カウントも無ければ 30.0)。
/// コード 1,2,3,8,14,15 と 6,7,13,30: カウントがあれば計算 C の結果。
pub fn scale_value(
    input: Option<&ScaleInput>,
    mut calc_a: impl FnMut() -> f32,
    mut calc_b: impl FnMut() -> f32,
    mut count_value: impl FnMut() -> f32,
    mut calc_c: impl FnMut() -> f32,
) -> f32 {
    let mut result = 128.0f32;
    let Some(input) = input else { return result };
    match input.code {
        0 | 50 => {
            if input.has_item {
                result = calc_a();
            }
        }
        47 => {
            // 計算結果は破棄される (原典でも未使用変数への代入のみ)。
            let _unused = if input.flag4_clear && input.has_item {
                calc_b()
            } else if input.has_count {
                count_value()
            } else {
                30.0
            };
        }
        1 | 2 | 3 | 8 | 14 | 15 | 6 | 7 | 13 | 30 => {
            if input.has_count {
                result = calc_c();
            }
        }
        _ => {}
    }
    result
}

/// 対象エントリの受理判定。
///
/// トレース: フラグ 0x40 があれば false。種別表の値が 42 なら補助
/// オブジェクトの種別で上書きする。受理種別群では、行が 0 なら
/// アクション実行結果、それ以外は対象の移動中判定が結果になる。
/// それ以外の種別は false。
pub fn entry_accepts(
    flags: u32,
    table_type: i32,
    aux_type: Option<i32>,
    row: i32,
    mut run_action: impl FnMut() -> bool,
    mut target_moving: impl FnMut() -> bool,
) -> bool {
    if flags & 0x40 != 0 {
        return false;
    }
    let mut kind = table_type;
    if kind == 42 {
        if let Some(aux) = aux_type {
            kind = aux;
        }
    }
    match kind {
        0 | 1 | 4 | 5 | 6 | 7 | 27 | 28 | 30 | 34 | 44 | 47 | 49 | 53 => {
            if row == 0 {
                run_action()
            } else {
                target_moving()
            }
        }
        _ => false,
    }
}

/// 2 値の小さい方 (単純比較)。
pub fn min2(x: f32, y: f32) -> f32 {
    if x < y {
        x
    } else {
        y
    }
}

/// 動的配列への追加。
///
/// トレース: インデックスは現在のサイズ。容量以上なら
/// インデックス + 増加量で拡張してから、その位置へ配置する。
pub fn array_add<T: Clone>(
    items: &mut Vec<T>,
    capacity: usize,
    grow_amount: usize,
    value: &T,
    mut grow: impl FnMut(&mut Vec<T>, usize),
    mut place: impl FnMut(&mut Vec<T>, usize, &T),
) {
    let index = items.len();
    if index >= capacity {
        grow(items, index + grow_amount);
    }
    place(items, index, value);
}
