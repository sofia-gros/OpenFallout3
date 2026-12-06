//! B026 ドラフト: 大域初期化・設定表・小規模ディスパッチの関数群
//! (ステージング単位と双子単位)。
//!
//! 大域変数そのものはモジュール状態として持たず、読み書きは引数と
//! 名前つきシームで表す。計算値・代入順序は台帳トレース通り写す。

/// 設定エントリ (種別・名前・値)。
#[derive(Debug, Clone, PartialEq)]
pub struct SettingEntry {
    /// 種別。
    pub kind: i32,
    /// 設定名。
    pub name: String,
    /// 設定値。
    pub value: String,
}

/// 設定表を構築する: 5 組の (名前, 値) からエントリを作り、各エントリ
/// 生成時に登録シームを (名前, 値) で呼ぶ。
pub fn build_settings_table(
    pairs: [(&str, &str); 5],
    mut register: impl FnMut(&str, &str),
) -> Vec<SettingEntry> {
    let mut entries = Vec::new();
    for (name, value) in pairs {
        register(name, value);
        entries.push(SettingEntry {
            kind: 0,
            name: name.to_string(),
            value: value.to_string(),
        });
    }
    entries
}

/// インデックス初期化: 0..5 の 5 値を問い合わせシームで順に取得し、
/// 6 番目へ 0x65 を書く。
pub fn initialize_index_values(mut query: impl FnMut(i32) -> i32) -> [i32; 6] {
    let mut values = [0i32; 6];
    for i in 0..5 {
        values[i as usize] = query(i);
    }
    values[5] = 0x65;
    values
}

/// 大域オブジェクトの初期化: 初期化シームの戻り (引数 0x32) を
/// フィールド 0x04 へ書き、フィールド 0x0c へ 0x32 を書き、最後に
/// コールバック登録シームを呼ぶ。
pub fn initialize_global_object(
    field_04: &mut i32,
    field_0c: &mut i32,
    mut initialize: impl FnMut(i32) -> i32,
    mut register_callback: impl FnMut(),
) {
    *field_04 = initialize(0x32);
    *field_0c = 0x32;
    register_callback();
}

/// 平方根定数: sqrt(0.9590659737586975) を取り、1.000311017036438 を
/// それで割った値を返す。
pub fn compute_sqrt_constant() -> f32 {
    let root = 0.9590659737586975f64.sqrt();
    (1.000311017036438f64 / root) as f32
}

/// 関数ポインタスロットへ値を代入する。
pub fn assign_function_slot(slot: &mut usize, function_value: usize) {
    *slot = function_value;
}

/// オブジェクト初期化と終了時コールバック登録: 初期化シームを
/// (0, 8) で呼び、続いて atexit 相当の登録シームを呼ぶ。
pub fn initialize_object_with_atexit(
    mut initialize: impl FnMut(i32, i32),
    mut register_atexit: impl FnMut(),
) {
    initialize(0, 8);
    register_atexit();
}

/// 大域オブジェクトの初期化メソッドシームを呼ぶだけの関数。
pub fn run_global_initializer(mut initialize: impl FnMut()) {
    initialize();
}

/// 子保持体 (オフセット 0x10 の子へのディスパッチ用)。
#[derive(Debug, Clone, Copy, Default)]
pub struct ChildHolder {
    /// 子オブジェクト識別子 (あれば)。
    pub child: Option<u64>,
    /// 子のフィールド値。
    pub child_field: u32,
}

/// 子があれば、子の仮想関数スロット (オフセット 160) シームを呼ぶ。
pub fn notify_child_virtual(holder: &ChildHolder, mut call_slot_160: impl FnMut(u64)) {
    if let Some(child) = holder.child {
        call_slot_160(child);
    }
}

/// 第 1 引数の子 (オフセット 0x10) があれば、そのメソッドシームを
/// 第 2 引数のフィールド (0xc0) で呼ぶ。
pub fn forward_to_child(
    first: &ChildHolder,
    second_field: u32,
    mut call_child: impl FnMut(u64, u32),
) {
    if let Some(child) = first.child {
        call_child(child, second_field);
    }
}

/// テーブル引きディスパッチ: 引数のフィールド (オフセット 8) で
/// 大域テーブルを引、値が 0 でなければディスパッチシームを呼ぶ。
pub fn dispatch_via_table(
    table: &[u64],
    index: usize,
    first_arg: i32,
    mut dispatch: impl FnMut(i32, u64),
) {
    let handle = table.get(index).copied().unwrap_or(0);
    if handle != 0 {
        dispatch(first_arg, handle);
    }
}

/// フラグ更新: 準備シーム→対象があればフラグを (f & 0xffffffef) | 6 に
/// 更新→取得シームの結果で後続シームを呼ぶ、の順に行う。
pub fn update_flags_and_continue(
    target_flags: Option<&mut u32>,
    mut prepare: impl FnMut(),
    mut next_arg: impl FnMut() -> u32,
    mut continue_with: impl FnMut(u32),
) {
    prepare();
    if let Some(flags) = target_flags {
        *flags = (*flags & 0xffffff_ef) | 6;
    }
    let arg = next_arg();
    continue_with(arg);
}

/// エントリ配列の i 番目の先頭要素へ浮動小数を書く。
pub fn set_entry_value(entries: &mut [[f32; 1]], index: usize, value: f32) {
    entries[index][0] = value;
}

/// バイト列の (i * 3 + 27) * 16 オフセットへ 32 ビット整数を書く。
pub fn set_int_at_computed_offset(buffer: &mut [u8], index: usize, value: i32) {
    let offset = (index * 3 + 27) * 16;
    buffer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

/// 37 件の 4 成分レコードを末尾 (i = 36) から先頭まで順に全て 0 にする。
pub fn clear_records_reverse(records: &mut [[f32; 4]]) {
    let mut i = 36i32;
    while i >= 0 {
        records[i as usize] = [0.0; 4];
        i -= 1;
    }
}

/// 41 個の浮動小数大域値を順に全て 0.0 にする。
pub fn clear_float_values(values: &mut [f32; 41]) {
    for v in values.iter_mut() {
        *v = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_values_end_with_0x65() {
        let values = initialize_index_values(|i| i * 10);
        assert_eq!(values, [0, 10, 20, 30, 40, 0x65]);
    }

    #[test]
    fn sqrt_constant_matches_literal_expression() {
        let v = compute_sqrt_constant();
        let expected = (1.000311017036438f64 / 0.9590659737586975f64.sqrt()) as f32;
        assert_eq!(v, expected);
        assert!((v - 1.0213).abs() < 0.001);
    }

    #[test]
    fn global_object_init_writes_both_fields() {
        let (mut f04, mut f0c) = (0, 0);
        let mut registered = false;
        initialize_global_object(&mut f04, &mut f0c, |arg| {
            assert_eq!(arg, 0x32);
            77
        }, || registered = true);
        assert_eq!(f04, 77);
        assert_eq!(f0c, 0x32);
        assert!(registered);
    }

    #[test]
    fn flags_update_masks_and_sets() {
        let mut flags = 0xffff_ffffu32;
        update_flags_and_continue(Some(&mut flags), || {}, || 5, |_| {});
        assert_eq!(flags, 0xffff_ffef);
    }

    #[test]
    fn computed_offset_write() {
        let mut buffer = vec![0u8; 1024];
        set_int_at_computed_offset(&mut buffer, 1, 0x11223344);
        // (1*3+27)*16 = 480
        assert_eq!(&buffer[480..484], &0x11223344i32.to_le_bytes());
    }

    #[test]
    fn clear_records_reverse_zeroes_all() {
        let mut records = [[1.0, 2.0, 3.0, 4.0]; 37];
        clear_records_reverse(&mut records);
        assert!(records.iter().all(|r| *r == [0.0; 4]));
    }

    #[test]
    fn dispatch_via_table_skips_zero() {
        let mut calls = 0;
        dispatch_via_table(&[0, 9], 0, 1, |_, _| calls += 1);
        assert_eq!(calls, 0);
        dispatch_via_table(&[0, 9], 1, 1, |_, h| {
            calls += 1;
            assert_eq!(h, 9);
        });
        assert_eq!(calls, 1);
    }
}
