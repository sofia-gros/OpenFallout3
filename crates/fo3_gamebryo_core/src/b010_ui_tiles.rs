//! B010 ドラフト: メニュー用タイルとキーフレームの行群。
//!
//! 各関数は原典の計算トレース (条件評価順序・代入順序・副作用順序) を
//! モデル化したフィールドとイベント列の上で再現する。外部呼び出しは
//! イベントとして記録し、実体は呼び出し側のシームが担う。

/// タイル初期化で記録されるイベント。
#[derive(Clone, Debug, PartialEq)]
pub enum TileInitEvent {
    /// 親・名前・置換対象を指定する基本初期化。
    BaseInit,
    /// 数値プロパティ設定 (キー, 値, 有効化フラグ)。
    SetValue(u32, f32, bool),
    /// タイル種別の設定。
    SetTileType(i32),
    /// 共有タイマの有効化。
    TimerEnable,
    /// 現在ティックでのタイマ更新。
    TimerUpdate(u32),
}

/// 3D タイルの初期化。基本初期化の後に 6 件のプロパティ設定
/// (0xff5, 0xfb2, 0xfb3, 0xfb4, 0xfa9 は 255.0、0xfa3 は 1.0)、
/// 種別 3 の設定、タイマ有効化と更新をこの順序で行う。
pub fn init_tile_3d(tick_count: u32) -> Vec<TileInitEvent> {
    let mut events = vec![TileInitEvent::BaseInit];
    for key in [0xff5_u32, 0xfb2, 0xfb3, 0xfb4, 0xfa9] {
        events.push(TileInitEvent::SetValue(key, 255.0, true));
    }
    events.push(TileInitEvent::SetValue(0xfa3, 1.0, true));
    events.push(TileInitEvent::SetTileType(3));
    events.push(TileInitEvent::TimerEnable);
    events.push(TileInitEvent::TimerUpdate(tick_count));
    events
}

/// キーフレーム集合の状態。値は外部シーム経由で読み書きする。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyframeSet {
    /// 要素種別。
    pub kind: i32,
    /// 重み。
    pub weight: f32,
    /// 値バッファが確保済みかどうか。
    pub values_allocated: bool,
    /// 要素数。
    pub count: u32,
    /// 各要素の値。
    pub values: Vec<f32>,
}

impl KeyframeSet {
    /// 種別と要素数を指定する構築。値バッファは空で要素数は 0、
    /// その後 (要素数, 真) で確保処理を呼ぶ流れを再現する。
    pub fn new_typed(kind: i32, capacity: u32, allocate: &mut dyn FnMut(u32, bool)) -> Self {
        let mut set = KeyframeSet { kind, ..Default::default() };
        allocate(capacity, true);
        set.values_allocated = true;
        set
    }

    /// 他の集合からのコピー構築。種別と重みを引き継ぎ、要素数 0 の
    /// 状態から相手の要素数で確保し、添字順に値をコピーする。
    pub fn copy_from(other: &KeyframeSet, allocate: &mut dyn FnMut(u32, bool)) -> Self {
        let mut set = KeyframeSet {
            kind: other.kind,
            weight: other.weight,
            ..Default::default()
        };
        allocate(other.count, true);
        set.values_allocated = true;
        set.count = other.count;
        set.values = (0..other.count)
            .map(|i| other.values[i as usize])
            .collect();
        set
    }
}

/// 顔生成キーフレーム種別の内部コード変換。
/// 1 と 2 は 0、3 は 1、5 は 2、4 は 3、6 は 4、7 は 13、それ以外は -1。
pub fn facegen_keyframe_code(kind: i32) -> i32 {
    match kind {
        1 | 2 => 0,
        3 => 1,
        5 => 2,
        4 => 3,
        6 => 4,
        7 => 13,
        _ => -1,
    }
}

/// 単純な参照ターゲットの保持。代入のみを行うセッタ。
#[derive(Clone, Debug, Default)]
pub struct ReferenceHolder<T> {
    /// 現在のターゲット。
    pub target: Option<T>,
}

impl<T> ReferenceHolder<T> {
    /// ターゲットをそのまま差し替える。
    pub fn set_target(&mut self, value: Option<T>) {
        self.target = value;
    }
}

/// 所有者への逆参照を持つ要素。破棄時に所有者から取り除く。
#[derive(Clone, Debug, Default)]
pub struct OwnedReference {
    /// 所有者が存在するかどうか。
    pub has_owner: bool,
}

impl OwnedReference {
    /// 破棄処理。参照先があり、その所有者があれば所有者へ除去を依頼する。
    pub fn destroy(&mut self, remove_from_owner: &mut dyn FnMut()) {
        if self.has_owner {
            remove_from_owner();
        }
    }
}

/// インデックスと参照で初期化される要素。構築は基底初期化への転送のみ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IndexedReference {
    /// 構築時に渡されたインデックス。
    pub index: i32,
    /// 構築時に渡された参照値。
    pub reference: u32,
}

impl IndexedReference {
    /// 基底初期化 (インデックス, 参照) をそのまま保持する。
    pub fn new(index: i32, reference: u32) -> Self {
        IndexedReference { index, reference }
    }
}

/// 空の破棄処理を持つ要素。破棄しても何も起きない。
#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyLifecycle;

impl EmptyLifecycle {
    /// 空の破棄。
    pub fn destroy(&mut self) {}
}

/// メモリ確保シーム経由の確保。確保子が返す識別子をそのまま返す。
pub fn allocate_via_pool(size: u32, allocate: &mut dyn FnMut(u32) -> usize) -> usize {
    allocate(size)
}

/// メニューのタイプ表示状態。
#[derive(Clone, Debug)]
pub struct TypewriterMenu {
    /// 各項目が入力済みかどうか。
    pub typed: Vec<bool>,
    /// 各項目の表示文字列の長さ (開始時点と完了時点を比べる)。
    pub text_lengths: Vec<usize>,
    /// 各項目に引数位置があるかどうか。
    pub has_arg_pos: Vec<bool>,
    /// 各項目のタイル特性 0xfa3 が立っているかどうか。
    pub arg_pos_filled: Vec<bool>,
    /// 各項目の追加フラグ。
    pub flag29: Vec<bool>,
    /// 次に処理してよい時刻 (ミリ秒)。
    pub next_time_ms: u64,
}

/// タイプ表示処理で記録されるイベント。
#[derive(Clone, Debug, PartialEq)]
pub enum TypewriterEvent {
    /// 項目のタイル特性を設定する (項目, 値)。
    SetArgPos(usize, f32),
    /// 項目の文字列を 1 段階進める。
    AdvanceText(usize),
    /// 遅延付き効果音を予約する (遅延ミリ秒)。
    ScheduleSound(u32),
    /// 効果音 4 を鳴らす。
    PlaySound4,
    /// 効果音 3 を鳴らす。
    PlaySound3,
    /// 項目を確定処理へ渡す。
    Commit(usize),
    /// 全項目完了時の後処理。
    FinishAll,
}

/// タイプ表示の 1 回分の更新。13 項目を順に走査し、未入力で引数位置を
/// 持つ最初の項目を処理して走査を止める。全項目が対象外で時刻が
/// 過ぎていれば完了処理を行う。
pub fn update_typewriter(
    menu: &mut TypewriterMenu,
    now_ms: u64,
    type_setting: f64,
    round_delay: &mut dyn FnMut(f32) -> f32,
) -> Vec<TypewriterEvent> {
    let mut events = Vec::new();
    let mut index = 0_usize;
    while index < 13 {
        let entry_typed = menu.typed.get(index).copied().unwrap_or(false);
        if entry_typed {
            index += 1;
            continue;
        }
        // 未入力項目が見つかった時点で、この項目だけを処理する。
        if menu.has_arg_pos.get(index).copied().unwrap_or(false) {
            if !menu.arg_pos_filled.get(index).copied().unwrap_or(false) {
                events.push(TypewriterEvent::SetArgPos(index, 1.0));
                menu.next_time_ms = now_ms + 1000;
            }
            if now_ms > menu.next_time_ms {
                let start = menu.text_lengths.get(index).copied().unwrap_or(0);
                events.push(TypewriterEvent::AdvanceText(index));
                let end = menu
                    .text_lengths
                    .get(index)
                    .copied()
                    .unwrap_or(0);
                let span = end.wrapping_sub(start);
                for j in 0..span {
                    let unit = if type_setting > 1.0 {
                        round_delay((1000.0 / type_setting as f32) as f32)
                    } else {
                        1000.0
                    };
                    let delay = (unit as i32) * (j as i32) / (span as i32);
                    events.push(TypewriterEvent::ScheduleSound(delay as u32));
                }
                if menu.flag29.get(index).copied().unwrap_or(false) {
                    events.push(TypewriterEvent::PlaySound4);
                    menu.next_time_ms = now_ms + 500;
                }
            }
        } else if now_ms > menu.next_time_ms {
            events.push(TypewriterEvent::AdvanceText(index));
            events.push(TypewriterEvent::PlaySound3);
        }
        events.push(TypewriterEvent::Commit(index));
        break;
    }
    if index == 13 && now_ms > menu.next_time_ms {
        events.push(TypewriterEvent::FinishAll);
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_init_order_and_literals() {
        let events = init_tile_3d(42);
        assert_eq!(events.len(), 10);
        assert_eq!(events[1], TileInitEvent::SetValue(0xff5, 255.0, true));
        assert_eq!(events[5], TileInitEvent::SetValue(0xfa9, 255.0, true));
        assert_eq!(events[6], TileInitEvent::SetValue(0xfa3, 1.0, true));
        assert_eq!(events[7], TileInitEvent::SetTileType(3));
        assert_eq!(events[9], TileInitEvent::TimerUpdate(42));
    }

    #[test]
    fn facegen_codes() {
        assert_eq!(facegen_keyframe_code(1), 0);
        assert_eq!(facegen_keyframe_code(2), 0);
        assert_eq!(facegen_keyframe_code(3), 1);
        assert_eq!(facegen_keyframe_code(5), 2);
        assert_eq!(facegen_keyframe_code(4), 3);
        assert_eq!(facegen_keyframe_code(6), 4);
        assert_eq!(facegen_keyframe_code(7), 13);
        assert_eq!(facegen_keyframe_code(0), -1);
        assert_eq!(facegen_keyframe_code(99), -1);
    }

    #[test]
    fn keyframe_copy_preserves_order() {
        let other = KeyframeSet {
            kind: 5,
            weight: 0.5,
            values_allocated: true,
            count: 3,
            values: vec![1.0, 2.0, 3.0],
        };
        let mut calls = Vec::new();
        let copied = KeyframeSet::copy_from(&other, &mut |n, flag| calls.push((n, flag)));
        assert_eq!(calls, vec![(3, true)]);
        assert_eq!(copied.values, vec![1.0, 2.0, 3.0]);
        assert_eq!(copied.kind, 5);
    }
}
