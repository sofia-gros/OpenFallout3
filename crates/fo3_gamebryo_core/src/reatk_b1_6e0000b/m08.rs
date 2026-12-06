//! その8: カテゴリ・条件判定・転送・サンプル取得。

/// 0x006f6cc0: メソッド判定が真なら0。自分が大域アクターなら12。プロセスレベル<=1 なら
/// 情報のカテゴリで表引き、情報が無ければ1。それ以外は0。
pub fn actor_category(method_hit: bool, is_global: bool, process_level: u32, info_category: Option<usize>, table: &[u32]) -> u32 {
    if !method_hit {
        if is_global {
            return 12;
        }
        if process_level <= 1 {
            if let Some(cat) = info_category {
                return table[cat];
            }
            return 1;
        }
    }
    0
}

/// 0x006f7390: 記録の種別が3で、表の [row][index] が5なら真。
pub fn record_match(record: Option<(u8, usize)>, index: usize, table: &[Vec<u32>]) -> bool {
    let mut result = false;
    if let Some((ty, row)) = record {
        if ty == 3 && table[row][index] == 5 {
            result = true;
        }
    }
    result
}

/// 0x006f75e0: 有効判定が真で、種別0x5fの項目があればその active を返す。
pub fn enabled_item_active(enabled: bool, item_active: Option<bool>) -> bool {
    if enabled {
        if let Some(a) = item_active {
            return a;
        }
    }
    false
}

/// 0x006f7820: 自分が大域アクターなら真。相手の flags bit1、または反転フラグ＆権限でも真。
pub fn actor_permission(is_global_self: bool, target_flags: Option<u32>, inverted: u32, permission: bool) -> bool {
    if is_global_self {
        return true;
    }
    if let Some(f) = target_flags {
        if (f >> 1) & 1 != 0 {
            return true;
        }
        if inverted & 1 != 0 && permission {
            return true;
        }
    }
    false
}

/// 0x006f8ca0: 対象のテーブル経由ディスパッチをそのまま呼ぶ。
pub fn dispatch_target(dispatch: &mut dyn FnMut() -> i32) -> i32 {
    dispatch()
}

/// 0x006f8cd0: 対象へ値を仮想転送する。
pub fn forward_value(target: &mut dyn FnMut(i32), value: i32) {
    target(value);
}

/// 0x006f8d10: time<=0 なら保持サンプル、それ以外はサンプラ seam の結果。
pub fn sample_point(time: f32, cached: [f32; 3], sampler: impl Fn(f32) -> [f32; 3]) -> [f32; 3] {
    if time <= 0.0 {
        return cached;
    }
    sampler(time)
}

/// 0x006f8f30: プロセスがあればその取得値、無ければ0。
pub fn process_value(process: Option<i32>) -> i32 {
    if let Some(v) = process {
        return v;
    }
    0
}
