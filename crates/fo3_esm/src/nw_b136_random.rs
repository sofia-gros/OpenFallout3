//! 乱数・確率・正規化・条件フィルタ（B136 下書き）。
//! 生成器や大域定数は名前付きシーム（引数）として分離する。
//! 評価順序と短絡はトレースどおりに保つ。

/// 確率判定: chance を保持し、生成シーム値の剰余と比較する。
/// 正典は符号なし演算: (unsigned)next % 100 < (unsigned)(chance * 100.0)。
/// 生成値は u32 として受け取り、剰余も u32 で取る。
pub fn chance_roll(chance: f32, next_value: u32) -> bool {
    let result = (next_value % 100) < ((chance as f64 * 100.0) as u32);
    result
}

/// ランダムな要素: 件数 0 なら None、そうでなければ
/// 生成シーム値 % 件数 の要素を返す。
pub fn random_item<T: Copy>(items: &[T], next_value: i32) -> Option<T> {
    let n = items.len();
    if n == 0 {
        return None;
    }
    let idx = (next_value as u32 as usize) % n;
    Some(items[idx])
}

/// スケール計算: モード 0x40000/0x80000 なら 0、対象が無ければ 5、
/// あれば (int)value * mult * 3 を計算し、モード 0x20000 以外で
/// 上限以上なら上限に丸める。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScaleTarget {
    pub value: f32,
    pub mult: i32,
    pub cap: i32,
}

pub fn scaled_result(flags: u32, target: Option<&ScaleTarget>) -> i32 {
    let mode = flags & 0xf0000;
    let mut result = 5;
    if mode == 0x40000 || mode == 0x80000 {
        return 0;
    }
    if let Some(t) = target {
        result = (t.value as i32) * t.mult * 3;
        if mode != 0x20000 && result >= t.cap {
            result = t.cap;
        }
    }
    result
}

/// 水面の親たどり: 保持値がありフラグが真で、親があれば親を返す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterNode {
    pub flag: bool,
    pub parent: Option<usize>,
}

pub fn water_parent(nodes: &[WaterNode], start: Option<usize>) -> Option<usize> {
    let mut result = start;
    if let Some(idx) = result {
        if nodes[idx].flag {
            if let Some(parent) = nodes[idx].parent {
                result = Some(parent);
            }
        }
    }
    result
}

/// 代替名: シーム結果が無ければフォールバックを返す。
pub fn alternate_or_fallback<'a, T>(alternate: Option<&'a T>, fallback: &'a T) -> &'a T {
    match alternate {
        None => fallback,
        Some(v) => v,
    }
}

/// 保有者のデータフィールド: 保有者があればその値を、無ければ 0。
pub fn holder_data_or_zero(holder: Option<i32>) -> i32 {
    if let Some(v) = holder {
        return v;
    }
    0
}

/// 件数チェック: 件数が 0 なら false、そうでなければ
/// オブジェクト側シーム値が件数未満かを返す。
pub fn count_gate(count: u32, object_value: u32) -> bool {
    if count == 0 {
        return false;
    }
    object_value < count
}

/// 本体シームへの単純転送。
pub fn body_forward<T>(value: T, mut body: impl FnMut(T) -> i8) -> i8 {
    body(value)
}

/// scalar-deleting destructor 相当: デストラクタシームを呼び、
/// flags & 1 なら解放シームを呼んで、自身を返す。
pub fn scalar_deleting_destroy<T: Copy>(
    this: T,
    flags: u32,
    destroy_body: impl FnOnce(),
    release: impl FnOnce(T),
) -> T {
    destroy_body();
    if flags & 1 != 0 {
        release(this);
    }
    this
}

/// 振動子: 振幅が正なら sin(定数シーム * time * frequency) * 振幅、
/// そうでなければ 1.0f を返す。
pub fn oscillator(time: f32, amplitude: f32, frequency: f32, phase_constant: f32) -> f32 {
    if amplitude > 0.0 {
        let s = (phase_constant * time * frequency).sin();
        return s * amplitude;
    }
    1.0
}

/// 範囲チェック（NOR 構造）: first が正で上限シーム（倍精度比較）
/// 以下、または second が正で 350.0f 以下のどちらかが真なら false、
/// 両方とも偽なら true。
pub fn range_within(first: f32, second: f32, first_limit: f64) -> bool {
    if first > 0.0 && (first as f64) <= first_limit {
        return false;
    }
    if second > 0.0 && second <= 350.0 {
        return false;
    }
    true
}

/// ビルボードパスの組み立て: 固定接頭辞をコピーし、モデル名を
/// '.' か終端までコピーし、'.' で止まった場合は ".dds" を書き足し、
/// 最後に終端 0 を常時書く（拡張子なしの場合も終端 0 は書く）。
pub fn build_billboard_path(out: &mut Vec<u8>, model_name: &str) {
    let prefix = b"Textures\\Trees\\Billboards";
    out.extend_from_slice(prefix);
    let bytes = model_name.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = bytes[i];
        if ch == b'.' || ch == 0 {
            break;
        }
        out.push(ch);
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'.' {
        out.push(b'.');
        out.push(b'd');
        out.push(b'd');
        out.push(b's');
    }
    out.push(0);
}

/// 3次元点（float）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// 平方根テーブルシームを使った正規化:
/// value = x*x + y*y + z*z のビットを操作して近似根を作り、
/// scale = 1/value を各成分へ掛ける。ビットが 0 なら scale は 0。
/// テーブル添字は (bits >> 16) で、bits への 0x800000 の OR の後に
/// 最大 0xFF = 255 に達するため、テーブルは 256 要素必要。
pub fn normalize_point(point: &mut Point3f, sqrt_table: &[u32; 256]) {
    let mut value = point.x * point.x + point.y * point.y + point.z * point.z;
    let scale: f32;
    if value.to_bits() == 0 {
        scale = 0.0;
    } else {
        let mut bits = value.to_bits();
        let mut exponent: i16 = ((bits >> 23) - 127) as i16;
        bits &= 0x7f_ffff;
        if exponent & 1 != 0 {
            bits |= 0x80_0000;
        }
        exponent >>= 1;
        bits = sqrt_table[(bits >> 16) as usize] | (((exponent + 127) as u32) << 23);
        value = f32::from_bits(bits);
        scale = 1.0 / value;
    }
    point.x *= scale;
    point.y *= scale;
    point.z *= scale;
}

/// 除外側のシーム: 存在チェックと比較の2つの呼び先。
pub struct ExcludeSeams<'a> {
    pub has_any: &'a mut dyn FnMut() -> bool,
    pub contains: &'a mut dyn FnMut(Option<&ConditionForm>) -> bool,
}

/// 条件フィルタ: カウンタ／包含／除外／関係／種別の順に ELIF で評価する。
/// 包含分岐に入った場合は、除外判定が偽でも関係分岐へは進まない。
pub fn condition_filter(
    target: Option<&ConditionTarget>,
    flag: bool,
    counter: Option<i32>,
    include_contains: Option<&mut dyn FnMut(Option<&ConditionForm>) -> bool>,
    exclude: Option<&mut ExcludeSeams>,
    relation: &mut dyn FnMut(&ConditionTarget, bool) -> bool,
) -> bool {
    let mut result = false;
    if let Some(t) = target {
        if counter.is_none() || (counter == Some(0) && flag) {
            result = true;
        } else if let Some(contains) = include_contains {
            if contains(t.form.as_ref()) {
                match exclude {
                    None => result = true,
                    Some(ex) => {
                        if !(ex.has_any)() || (ex.contains)(t.form.as_ref()) {
                            result = true;
                        }
                    }
                }
            } else if relation(t, true) {
                result = true;
            } else if let Some(form) = &t.form {
                if form.form_type == 0x2a && form.extra_check && t.field_08 {
                    result = true;
                }
            }
        } else if relation(t, true) {
            result = true;
        } else if let Some(form) = &t.form {
            if form.form_type == 0x2a && form.extra_check && t.field_08 {
                result = true;
            }
        }
    }
    result
}

/// 条件フィルタの対象フォーム。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConditionForm {
    pub form_type: u8,
    pub extra_check: bool,
}

/// 条件フィルタの対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConditionTarget {
    pub form: Option<ConditionForm>,
    pub field_08: bool,
}
