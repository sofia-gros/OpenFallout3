//! B008 ドラフト: アニメーション系 (回転キー補間・変換コントローラ・
//! テキストキー追加データ) の関数群。
//!
//! 各関数は原典の計算トレース (条件評価と順序・代入順・呼び出し順・
//! 定数) をそのまま写す。原典が呼ぶ未モデル化の被呼び出しは、呼び出し
//! 順と引数を保ったまま継ぎ目 (クロージャ引数) として表す。

/// 単位四元数 (x, y, z, w)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuaternionValue {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

/// 時間付き回転キー列に対する補間位置の計算。
///
/// 原典トレース: キーが 1 個だけ、または時刻がキー列先頭の時刻
/// (原典グローバル定数) と一致し、かつキー種別がオイラーキーでない
/// 場合は先頭キーの回転を返す。オイラーキーの場合は種別テーブルの
/// 関数へ (時刻, キー列, 0, 結果) で委譲する。それ以外は前回索引から
/// 線形に区間を探し、補間係数 (時刻差 / 区間長) を種別テーブルへ渡し、
/// 前回索引を下側索引へ更新してから結果を返す。
#[allow(clippy::too_many_arguments)]
pub fn timed_rotation_key_interpolate_position<Dispatch>(
    time: f32,
    keys: &[(f32, QuaternionValue)],
    key_type: usize,
    is_euler_type: bool,
    first_key_time: f32,
    last_index: &mut usize,
    dispatch: Dispatch,
) -> QuaternionValue
where
    Dispatch: Fn(f32, (f32, QuaternionValue), (f32, QuaternionValue), bool) -> QuaternionValue,
{
    if keys.len() == 1 || time == first_key_time {
        if !is_euler_type {
            return keys[0].1;
        }
    }
    if is_euler_type {
        // オイラーキー: (時刻, キー列, 0) 形式の委譲。ここでは先頭キーと
        // 係数としての時刻を渡す形で継ぎ目に表す。
        return dispatch(time, keys[0], keys[0], true);
    }
    let mut lower_index = *last_index;
    let last_key = keys.len() - 1;
    let mut lower_time = keys[lower_index].0;
    if lower_time > time {
        lower_index = 0;
        lower_time = keys[0].0;
    }
    let mut upper_index = lower_index + 1;
    let mut next_time = 0.0f32;
    while upper_index <= last_key {
        next_time = keys[upper_index].0;
        if time <= next_time {
            break;
        }
        lower_time = next_time;
        lower_index += 1;
        upper_index += 1;
    }
    let factor = (time - lower_time) / (next_time - lower_time);
    let result = dispatch(factor, keys[lower_index], keys[upper_index.min(last_key)], false);
    *last_index = lower_index;
    let _ = key_type;
    result
}

/// 累積値の遅延計算。原典トレース: キャッシュ (m_24) が負の間だけ再計算
/// する。要素数 × 4 バイトを確保し、先頭を 0 にし、隣接要素間の差分を
/// 順に累積して書き込み、最後の要素をキャッシュへ戻す。
pub struct AccumulatedValueState {
    /// キャッシュ済み累積値 (オフセット 0x24)。負なら未計算。
    pub cached_value: f32,
    /// 要素数を持つ子オブジェクト (オフセット 0x18) の要素数。無ければ 0。
    pub element_count: usize,
    /// 累積バッファ (オフセット 0x20)。
    pub buffer: Vec<f32>,
}

impl AccumulatedValueState {
    /// 累積値を取得する。隣接差分は継ぎ目 `pair_difference` が返す。
    pub fn accumulated_value<Difference>(&mut self, pair_difference: Difference) -> f32
    where
        Difference: Fn(usize, usize, f32) -> f32,
    {
        if self.cached_value < 0.0 {
            let count = self.element_count;
            self.buffer = vec![0.0; count];
            if count > 0 {
                self.buffer[0] = 0.0;
                let mut index = 0usize;
                let last = count - 1;
                if last != 0 {
                    loop {
                        let step = pair_difference(index, index + 1, 1.0);
                        self.buffer[index + 1] = self.buffer[index] + step;
                        index += 1;
                        if index >= last {
                            break;
                        }
                    }
                }
                self.cached_value = self.buffer[count - 1];
            }
        }
        self.cached_value
    }
}

/// 変換コントローラのリンク処理の状態。
pub struct TransformControllerLinkState {
    /// 補間器へのポインタ相当 (生成されたら true)。
    pub has_interpolator: bool,
}

/// 変換コントローラの LinkObject。原典トレース: 基底のリンクを先に行い、
/// ファイルバージョンが 0x0a010068 未満なら読み込み済み変換データを
/// 取得し、0x48 バイトの補間器を生成して変換データで初期化し、最後に
/// 補間器の Collapse を呼ぶ。
pub fn transform_controller_link_object<Load, Create>(
    file_version: u32,
    link_base: impl FnOnce(),
    load_transform_data: Load,
    create_interpolator: Create,
    collapse: impl FnOnce(),
) -> TransformControllerLinkState
where
    Load: FnOnce() -> usize,
    Create: FnOnce(usize) -> bool,
{
    link_base();
    let mut state = TransformControllerLinkState { has_interpolator: false };
    if file_version < 0x0a01_0068 {
        let data = load_transform_data();
        state.has_interpolator = create_interpolator(data);
        collapse();
    }
    state
}

/// 生成関数が返すオブジェクトの状態 (変換コントローラ生成)。
#[derive(Debug, Default)]
pub struct CreatedTransformController {
    /// 生成済みかどうか。
    pub created: bool,
}

/// オブジェクト生成関数。原典トレース: 新規オブジェクトを生成して返す。
pub fn create_transform_controller() -> CreatedTransformController {
    CreatedTransformController { created: true }
}

/// テキストキー追加データ 1 件 (時刻と文字列)。
#[derive(Debug, Clone, PartialEq)]
pub struct TimedTextKey {
    /// キー時刻。
    pub time: f32,
    /// キー文字列。
    pub text: String,
}

/// テキストキー追加データの複製。原典トレース: 基底の複製を先に行い、
/// キー数を写し、キー数が正で自身の正確な型判定が真ならキー配列を
/// 新規確保して時刻と文字列を 1 件ずつ写す。そうでなければ宛先の
/// キー配列は空 (0) になる。
pub fn text_key_extra_data_copy<ExactKind>(
    source_keys: &[TimedTextKey],
    destination_keys: &mut Vec<TimedTextKey>,
    copy_base: impl FnOnce(),
    is_exact_kind: ExactKind,
) where
    ExactKind: FnOnce() -> bool,
{
    copy_base();
    let count = source_keys.len();
    if count > 0 && is_exact_kind() {
        let mut copied = Vec::with_capacity(count);
        for key in source_keys.iter() {
            copied.push(TimedTextKey { time: key.time, text: key.text.clone() });
        }
        *destination_keys = copied;
    } else {
        destination_keys.clear();
    }
}

/// テキストキー追加データのバイナリ読み込み。原典トレース: 基底の
/// 読み込みを先に行い、ストリームからキー数 (4 バイト) を読み、数が
/// 正ならキー配列を確保して各キーを読み込み、数と配列を保持する。
/// 数が 0 の場合は保持中の値は変わらない。
pub fn text_key_extra_data_load_binary<ReadCount, LoadKey>(
    keys: &mut Vec<TimedTextKey>,
    load_base: impl FnOnce(),
    read_count: ReadCount,
    load_key: LoadKey,
) where
    ReadCount: FnOnce() -> u32,
    LoadKey: Fn(&mut TimedTextKey),
{
    load_base();
    let count = read_count();
    if count > 0 {
        let mut loaded = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let mut key = TimedTextKey { time: 0.0, text: String::new() };
            load_key(&mut key);
            loaded.push(key);
        }
        *keys = loaded;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolate_single_key_returns_it() {
        // 独立リテラル: キー 1 個なら種別によらず (非オイラー) その回転。
        let keys = [(2.0f32, QuaternionValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 })];
        let mut last = 0usize;
        let result = timed_rotation_key_interpolate_position(
            5.0, &keys, 0, false, 2.0, &mut last, |_, a, _, _| a.1,
        );
        assert_eq!(result, QuaternionValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 });
    }

    #[test]
    fn interpolate_factor_is_halfway() {
        // 独立リテラル: 時刻 1.0 は区間 [0,2] の中点なので係数 0.5。
        let keys = [
            (0.0f32, QuaternionValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 }),
            (2.0f32, QuaternionValue { x: 1.0, y: 0.0, z: 0.0, w: 0.0 }),
        ];
        let mut last = 0usize;
        let seen_factor = std::cell::Cell::new(0.0f32);
        let result = timed_rotation_key_interpolate_position(
            1.0, &keys, 0, false, 0.0, &mut last,
            |factor, a, b, _| {
                seen_factor.set(factor);
                QuaternionValue {
                    x: a.1.x + (b.1.x - a.1.x) * factor,
                    y: 0.0, z: 0.0, w: 1.0,
                }
            },
        );
        assert_eq!(seen_factor.get(), 0.5);
        assert_eq!(result.x, 0.5);
        assert_eq!(last, 0);
    }

    #[test]
    fn accumulated_value_sums_steps() {
        // 独立リテラル: 差分が常に 2.5 なら 4 要素の累積末尾は 7.5。
        let mut state = AccumulatedValueState { cached_value: -1.0, element_count: 4, buffer: Vec::new() };
        let value = state.accumulated_value(|_, _, _| 2.5);
        assert_eq!(value, 7.5);
        assert_eq!(state.buffer, vec![0.0, 2.5, 5.0, 7.5]);
        // 2 回目はキャッシュを返す (差分は呼ばれない)。
        let again = state.accumulated_value(|_, _, _| panic!("再計算しない"));
        assert_eq!(again, 7.5);
    }

    #[test]
    fn text_key_copy_requires_exact_kind() {
        let source = vec![TimedTextKey { time: 1.0, text: "a".into() }];
        let mut destination = vec![TimedTextKey { time: 9.0, text: "z".into() }];
        text_key_extra_data_copy(&source, &mut destination, || {}, || false);
        assert!(destination.is_empty());
        text_key_extra_data_copy(&source, &mut destination, || {}, || true);
        assert_eq!(destination.len(), 1);
        assert_eq!(destination[0].text, "a");
    }
}
