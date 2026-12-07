//! 第10群: 追加データ・書式化・対象走査・色設定コマンド群。

use crate::vv132_520000::part01::Slots;

/// 結果へ先に 0.0 を書き、参照・データ・キーを抽出し、参照と
/// データの両方があれば参照のリストへ (参照, キー, 1, データ,
/// 0) で挿入する。抽出失敗時は false。
pub fn insert_extra_data(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut Option<usize>, &mut u32) -> bool,
    insert: &mut dyn FnMut(usize, u32, i32, usize, i32),
) -> bool {
    *result = 0.0;
    let mut reference: Option<usize> = None;
    let mut data: Option<usize> = None;
    let mut key: u32 = 0;
    if !extract(args, &mut reference, &mut data, &mut key) {
        return false;
    }
    if let (Some(reference), Some(data)) = (reference, data) {
        insert(reference, key, 1, data, 0);
    }
    true
}

/// データ先頭の i16 件数を読み、オフセットを 2 進め、値配列
/// (10 件) をゼロ消去し、件数分だけ評価 worker で順に値を
/// 読み (失敗したら即 false)、最後に書式 worker へ 10 件全て
/// を渡す。件数が負ならループは回らない。
pub fn format_values_from_data(
    count: i16,
    offset: &mut u32,
    evaluate: &mut dyn FnMut(&mut f64, &mut u32) -> bool,
    format: &mut dyn FnMut(&[f64; 10]),
) -> bool {
    *offset += 2;
    let mut values = [0.0f64; 10];
    let mut i: i16 = 0;
    while i < count {
        values[i as usize] = 0.0;
        if !evaluate(&mut values[i as usize], offset) {
            return false;
        }
        i += 1;
    }
    format(&values);
    true
}

/// 3 つの任意パスについて順に: パスがあれば基礎パスと結合
/// して対象オブジェクト (3 件目は別取得) の開く処理へ渡す。
/// 最後に固定文字列をログ出力する。常時 true。
pub fn open_three_paths(
    base: &str,
    parts: [Option<&str>; 3],
    open_with: &mut dyn FnMut(usize, &str),
    acquire_a: &mut dyn FnMut() -> usize,
    acquire_b: &mut dyn FnMut() -> usize,
    log: &mut dyn FnMut(),
) -> bool {
    for (index, part) in parts.iter().enumerate() {
        if let Some(part) = part {
            let mut buffer = String::from(base);
            buffer.push_str(part);
            let holder = if index == 2 { acquire_b() } else { acquire_a() };
            open_with(holder, &buffer);
        }
    }
    log();
    true
}

/// int を抽出し、対象があれば参照へ解決し、参照と値の両方が
/// あれば対象へ再解決し、対象があれば (値) と (0) の 2 つの
/// worker を順に呼ぶ。
pub fn set_target_values_from_extracted_int(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    this_object: Option<usize>,
    resolve_ref: &mut dyn FnMut(usize) -> Option<usize>,
    resolve_target: &mut dyn FnMut(usize) -> Option<usize>,
    set_first: &mut dyn FnMut(usize, i32),
    set_second: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut value: i32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    if let Some(object) = this_object {
        if let Some(reference) = resolve_ref(object) {
            if value != 0 {
                if let Some(target) = resolve_target(reference) {
                    set_first(target, value);
                    set_second(target, 0);
                }
            }
        }
    }
    true
}

/// 大域フラグがあればログ出力して対象 worker (1, 0) の結果を
/// 返し、無ければ別ログを出力して対象の無引数 worker の
/// 結果を返す。
pub fn branch_on_global_flag(
    global_flag: bool,
    log: &mut dyn FnMut(bool),
    with_args: &mut dyn FnMut(i32, i32) -> bool,
    without_args: &mut dyn FnMut() -> bool,
) -> bool {
    if global_flag {
        log(true);
        return with_args(1, 0);
    }
    log(false);
    without_args()
}

/// 符号なし値を抽出 (戻り値は捨てる) し、対象があり、その
/// 基礎種別が 0x16 なら値で worker を呼ぶ。常時 true。
pub fn call_when_base_type_is_16(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32),
    base_type: Option<u8>,
    call: &mut dyn FnMut(u32),
) -> bool {
    let mut value: u32 = 0;
    extract(args, &mut value);
    if let Some(0x16) = base_type {
        call(value);
    }
    true
}

/// インデックス (初期値 1) を抽出し、プレイヤーにアクティブ
/// 対象があれば対象リストを走査する: ノードが無ければ
/// 「対象なし」をログ出力し、各ノードで項目が無いか
/// i >= インデックスなら止まり、そうでなければ次へ進み
/// 項目の取得 worker (1) で found を更新し i を増やす。
/// found が無ければ true、あれば移動 worker を
/// (プレイヤー, found, 0.0f, 0.0f, 0.0f) で呼んで true。
/// アクティブ対象が無ければ「アクティブなし」をログ出力する。
pub fn move_to_indexed_target(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    has_active: bool,
    nodes: &[(bool, Option<usize>)], // (has item, found value if item processed)
    log_none: &mut dyn FnMut(),
    log_inactive: &mut dyn FnMut(),
    move_to: &mut dyn FnMut(usize, f32, f32, f32),
) -> bool {
    let mut index: i32 = 1;
    if !extract(args, &mut index) {
        return false;
    }
    let mut found: Option<usize> = None;
    if has_active {
        if nodes.is_empty() {
            log_none();
        }
        let mut i: i32 = 0;
        for &(has_item, value) in nodes {
            if !has_item || i >= index {
                break;
            }
            found = value;
            i += 1;
        }
        match found {
            None => return true,
            Some(found) => {
                move_to(found, 0.0, 0.0, 0.0);
                return true;
            }
        }
    }
    log_inactive();
    true
}

/// RGB の 3 int を抽出し、参照があればその 3D の子メッシュ
/// から種別 3 の対象を取得する (対象取得は範囲検査より前)。
/// 全成分が [0, 255] なら色を (成分 / 255.0) の double 除算で
/// 構成し alpha 1.0f、対象があれば対象へ、無ければ大域へ書く。
pub fn set_color_from_int_triple(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut i32, &mut i32) -> bool,
    target: Option<&mut [f32; 4]>,
    global_color: &mut [f32; 4],
) -> bool {
    let mut r: i32 = 0;
    let mut g: i32 = 0;
    let mut b: i32 = 0;
    if !extract(args, &mut r, &mut g, &mut b) {
        return false;
    }
    if (0..=255).contains(&r) && (0..=255).contains(&g) && (0..=255).contains(&b) {
        let color = [
            (r as f64 / 255.0) as f32,
            (g as f64 / 255.0) as f32,
            (b as f64 / 255.0) as f32,
            1.0,
        ];
        match target {
            Some(target) => *target = color,
            None => *global_color = color,
        }
    }
    true
}

/// 結果へ先に 0.0 を書き、レベルと 2 参照を抽出し、管理
/// worker へ (第2参照, 第1参照, 解決した対象, レベル, 0, -1)
/// を渡し真なら結果を 1.0 にする。抽出失敗時は false。
pub fn evaluate_friendship(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut u32, &mut Option<usize>, &mut Option<usize>) -> bool,
    resolved: usize,
    evaluate: &mut dyn FnMut(usize, usize, usize, u32, i32, i32) -> bool,
) -> bool {
    *result = 0.0;
    let mut level: u32 = 0;
    let mut ref_a: Option<usize> = None;
    let mut ref_b: Option<usize> = None;
    if !extract(args, &mut level, &mut ref_a, &mut ref_b) {
        return false;
    }
    if evaluate(
        ref_b.unwrap_or(0),
        ref_a.unwrap_or(0),
        resolved,
        level,
        0,
        -1,
    ) {
        *result = 1.0;
    }
    true
}

/// オブジェクトがあれば解決し、解決先があればその構成要素
/// worker を引数 0 で呼ぶ。常時 true。
pub fn call_component_on_resolved_object(
    object: Option<usize>,
    resolve: &mut dyn FnMut(usize) -> Option<usize>,
    call: &mut dyn FnMut(usize, i32),
) -> bool {
    if let Some(object) = object {
        if let Some(value) = resolve(object) {
            call(value, 0);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_range_gate() {
        let mut global = [9.0f32; 4];
        assert!(set_color_from_int_triple(
            &[0; 8],
            &mut |_, r, g, b| {
                *r = 255;
                *g = 0;
                *b = 128;
                true
            },
            None,
            &mut global,
        ));
        assert_eq!(global[0], 1.0);
        assert_eq!(global[2], (128f64 / 255.0) as f32);
        let mut global2 = [9.0f32; 4];
        set_color_from_int_triple(
            &[0; 8],
            &mut |_, r, g, b| {
                *r = 256;
                *g = 0;
                *b = 0;
                true
            },
            None,
            &mut global2,
        );
        assert_eq!(global2, [9.0; 4]);
    }
}
