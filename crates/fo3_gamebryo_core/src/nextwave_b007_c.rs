//! B007 ドラフト (その3): UI/シェーダ名登録・ノイズ・記述子表初期化など。

/// ノードを組み立ててディスパッチする。
///
/// トレース: 入力の値フィールドを取り、ノードの 3 フィールドへ
/// a, b, c を書き、フラグで初期化し、更新を適用してから
/// (値, ノード) で最終呼び出しを行い、その結果をそのまま返す。
/// 最終呼び出しは継ぎ目 `dispatch` (引数は入力の値)。
pub fn build_and_dispatch(
    a: i32,
    b: i32,
    c: i32,
    flags: u16,
    input_value: i32,
    events: &mut Vec<String>,
    mut dispatch: impl FnMut(i32) -> bool,
) -> bool {
    events.push(format!("node_fields:{a},{b},{c}"));
    events.push(format!("init_flags:{flags}"));
    events.push("apply_update".to_string());
    events.push(format!("dispatch:{input_value}"));
    dispatch(input_value)
}

/// 色調効果の名前登録。
///
/// トレース: 基底登録の後、固定ハンドルを 1 件、赤/緑/青/アルファの
/// ハンドルを順に追加する。ソーステクスチャへ変換できれば
/// ファイル名ハンドルも追加する。
pub fn register_tint_names(
    names: &mut Vec<u32>,
    base_handle: u32,
    channel_handles: [u32; 4],
    source_file_handle: Option<u32>,
    events: &mut Vec<&'static str>,
) {
    events.push("register_base");
    names.push(base_handle);
    for handle in channel_handles {
        names.push(handle);
    }
    if let Some(handle) = source_file_handle {
        names.push(handle);
    }
}

/// 逆数セルの更新: 保存値は除数の逆数。
pub fn store_reciprocal(divisor: f32) -> f32 {
    1.0f32 / divisor
}

/// ポインタ表の初期化 (4 スロット)。
///
/// トレース: スロット 0 へ第 1 ソース、スロット 1..=3 へ第 2 ソースを
/// 順にコピーする。
pub fn init_pointer_table(slots: &mut [usize; 4], first: usize, rest: usize) {
    slots[0] = first;
    slots[1] = rest;
    slots[2] = rest;
    slots[3] = rest;
}

/// 32 個の浮動小数セルをすべて 0 にする (第 1 群)。
pub fn zero_float_block_a(cells: &mut [f32; 32]) {
    for cell in cells.iter_mut() {
        *cell = 0.0;
    }
}

/// 32 個の浮動小数セルをすべて 0 にする (第 2 群)。
pub fn zero_float_block_b(cells: &mut [f32; 32]) {
    for cell in cells.iter_mut() {
        *cell = 0.0;
    }
}

/// 登録済みハンドルでの単一呼び出し転送。
pub fn forward_registered_call(handle: u32, events: &mut Vec<u32>) {
    events.push(handle);
}

/// フィールド +8 を読んで後段へ転送する。
pub fn forward_field_at_8(record: &[i32; 4], mut next: impl FnMut(i32) -> i32) -> i32 {
    let b = record[2];
    next(b)
}

/// 構築時に固定値 0x13 を書くレコード。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SelectorRecord {
    /// 構築時に書かれる値。
    pub value: i32,
}

impl SelectorRecord {
    /// 構築: 値フィールドへ 0x13 を書く。
    pub fn new() -> Self {
        Self { value: 0x13 }
    }
}

/// セレクタ値ごとのディスパッチ。
///
/// トレース: 0x162 は (4, 5)。0xe2, 0xe3, 0xf4, 0xf5 は (5, 6)。
/// 0xa4, 0xa5, 0xba, 0xbb, 0x10e, 0x10f, 0x124, 0x125 は (6, 7)。
/// 無動作群はそのまま。既定はフォールバックへ転送する。
pub fn dispatch_selector(sel: i32, events: &mut Vec<String>) {
    match sel {
        0x162 => {
            events.push("set:4".to_string());
            events.push("set:5".to_string());
        }
        0xe2 | 0xe3 | 0xf4 | 0xf5 => {
            events.push("set:5".to_string());
            events.push("set:6".to_string());
        }
        0xa4 | 0xa5 | 0xba | 0xbb | 0x10e | 0x10f | 0x124 | 0x125 => {
            events.push("set:6".to_string());
            events.push("set:7".to_string());
        }
        0x99 | 0x9a | 0xaf | 0xb0 | 0xda | 0xec | 0x101 | 0x103 | 0x119 | 0x11a | 0x134
        | 0x140 | 0x153 | 0x15c | 0x168 | 0x16e | 0x174 => {}
        _ => events.push(format!("fallback:{sel}")),
    }
}

/// アクターの移動停止: アクターがあれば停止を呼び出す。
pub fn stop_actor_moving(actor: Option<u32>, events: &mut Vec<u32>) {
    if let Some(actor) = actor {
        events.push(actor);
    }
}

/// ワールド有効化の参照カウント処理。
///
/// トレース: カウンタが正なら減らし、0 になったら解放系を順に呼び、
/// 引数が真なら排出、偽なら消去する。カウンタが 0 で予備カウンタが
/// 正かつ引数が偽なら消去のみ。
pub fn set_world_active(
    counter: &mut u32,
    spare_counter: u32,
    arg: bool,
    events: &mut Vec<&'static str>,
) {
    if *counter > 0 {
        *counter -= 1;
        if *counter == 0 {
            events.push("release_hook");
            events.push("release_bodies");
            events.push("clear_references");
            if arg {
                events.push("flush_entries");
            } else {
                events.push("clear_entries");
            }
        }
    } else if spare_counter > 0 && !arg {
        events.push("clear_entries");
    }
}

/// 作業キューへの転送 (作業関数トークンと引数)。
pub fn forward_to_task_queue(argument: i32, events: &mut Vec<i32>) {
    events.push(argument);
}

/// イベント状態への保留セット。
///
/// トレース: 状態があり有効なら保留フラグへ 1 を書き、通知 (引数 0)
/// を送る。
pub fn set_event_pending(state: Option<(&mut bool, &mut u8)>, events: &mut Vec<i32>) {
    if let Some((enabled, pending)) = state {
        if *enabled {
            *pending = 1;
            events.push(0);
        }
    }
}

/// バッファへの状態書き出し。
///
/// トレース: 書き出し順は 長さ (4 バイト), 値 a (1), 値 b (1),
/// 値 c (1; 状態がある場合は状態値 - 0x1c、無ければ 4),
/// 浮動小数 1 (4), 浮動小数 2 (4), サイズ = 4 (4), テキスト (サイズ分)。
/// テキストバッファは先に 100 バイト分ゼロ初期化される。
pub fn write_state_buffer(
    length: i32,
    value_a: u8,
    value_b: u8,
    state_value: Option<u8>,
    float_1: f32,
    float_2: f32,
    text: &[u8],
    out: &mut Vec<(i32, i32)>,
) {
    let mut scratch = [0u8; 100];
    let copy_len = text.len().min(100);
    scratch[..copy_len].copy_from_slice(&text[..copy_len]);
    let value_c = state_value.map_or(4u8, |v| v.wrapping_sub(0x1c));
    out.push((length, 4));
    out.push((i32::from(value_a), 1));
    out.push((i32::from(value_b), 1));
    out.push((i32::from(value_c), 1));
    out.push((float_1.to_bits() as i32, 4));
    out.push((float_2.to_bits() as i32, 4));
    let size = 4i32;
    out.push((size, 4));
    // 最終書き出しはテキストの先頭 4 バイトすべて (size = 4 バイト分)。
    let text_word = i32::from_le_bytes([scratch[0], scratch[1], scratch[2], scratch[3]]);
    out.push((text_word, size));
}

/// オブジェクト構築ヘルパー: 2 呼び出しの後に自分を返す。
pub fn construct_with_helpers(value: u32, events: &mut Vec<u32>) -> u32 {
    events.push(value);
    events.push(0);
    events.push(u32::MAX);
    value
}

/// 入力状態取得 API の素通し転送。
///
/// トレース: 両引数をそのまま API へ渡し、API の結果をそのまま返す。
/// API 本体は継ぎ目 `get_state`。
pub fn forward_input_state(
    user_index: u32,
    state: u32,
    mut get_state: impl FnMut(u32, u32) -> u32,
) -> u32 {
    get_state(user_index, state)
}

/// 資産パスの構築と内部オブジェクトへの転送。
pub fn build_asset_path_and_forward(field_28: i32, events: &mut Vec<String>) {
    events.push(format!("build_path:{field_28}"));
    events.push("inner_call:0".to_string());
}

/// グローバルポインタ 4 件の後片付け。
///
/// トレース: 先頭から 4 件を順に見て、非空なら解放呼び出しを行う。
pub fn cleanup_global_pointers(slots: &[usize; 4], events: &mut Vec<usize>) {
    for &slot in slots.iter() {
        if slot != 0 {
            events.push(slot);
        }
    }
}

/// レンダー状態の設定ディスパッチ。
///
/// トレース: 特定の状態番号は専用セッターへ、それ以外は管理者の
/// 保存値で汎用セッターを呼ぶ。各ケースはフォールスルーせず戻る。
pub fn set_render_state(state: i32, value: i32, saved_value: i32, events: &mut Vec<String>) {
    let target = match state {
        7 => "s7",
        14 => "s14",
        23 => "s23",
        15 => "s15",
        25 | 24 => "s24",
        27 => "s27",
        19 | 20 => "s19",
        168 => "s168",
        190 => "s190",
        52 => "s52",
        59 => "s59",
        152 => "s152",
        53 | 54 | 55 => "s53",
        56 | 57 | 58 => "s56",
        195 => "s195",
        _ => {
            events.push(format!("generic:{state}:{saved_value}"));
            return;
        }
    };
    events.push(format!("{target}:{value}"));
}

/// ノイズ評価器の状態。
#[derive(Debug, Clone)]
pub struct NoiseState {
    /// 初期化済みかどうか。
    pub initialized: bool,
    /// 順列 (256 件 + 複写 258 件)。
    pub permutation: [i32; 258],
    /// 勾配 (256 件 + 複写 258 件)。
    pub gradients: [f32; 258],
    /// 作業用順列。
    pub work_permutation: [i32; 256],
    /// 作業用勾配。
    pub work_gradients: [f32; 256],
}

impl Default for NoiseState {
    fn default() -> Self {
        Self {
            initialized: false,
            permutation: [0; 258],
            gradients: [0.0; 258],
            work_permutation: [0; 256],
            work_gradients: [0.0; 256],
        }
    }
}

/// ノイズの評価。
///
/// トレース: 未初期化なら順列を 0..256 で初期化し、勾配を
/// (乱数 % 512 - 256) / 除数で作り、順列をシャッフル
/// (末尾から乱数 % 256 と交換) して 258 件へ複写し、初期化済みに
/// する。その後、入力 + 加算定数の小数部で 5 次補間重みを求め、
/// 両隣の勾配との積を結合呼び出しへ渡す。
pub fn evaluate_noise(
    state: &mut NoiseState,
    input: f32,
    addend: f32,
    gradient_divisor: f32,
    mut next_random: impl FnMut() -> i32,
    mut quintic: impl FnMut(f32) -> f32,
    mut combine: impl FnMut(f32, f32, f32) -> f32,
) -> f32 {
    if !state.initialized {
        for i in 0..256 {
            state.work_permutation[i] = i as i32;
            state.work_gradients[i] =
                ((next_random() % 512) - 256) as f32 / gradient_divisor;
        }
        let mut n = 256i32;
        while {
            n -= 1;
            n != 0
        } {
            let saved = state.work_permutation[n as usize];
            let other = (next_random() % 256) as usize;
            state.work_permutation[n as usize] = state.work_permutation[other];
            state.work_permutation[other] = saved;
        }
        for i in 0..258 {
            state.permutation[i] = state.work_permutation[i % 256];
            state.gradients[i] = state.work_gradients[i % 256];
        }
        state.initialized = true;
    }
    let local_value = input + addend;
    let base_index = (local_value as i32) & 255;
    let second = (base_index + 1) & 255;
    let frac = local_value - (local_value as i32) as f32;
    let fraction_minus_one = frac - 1.0;
    let left = quintic(frac);
    let right = frac * state.gradients[state.permutation[base_index as usize] as usize % 258];
    let weight =
        fraction_minus_one * state.gradients[state.permutation[second as usize] as usize % 258];
    combine(left, right, weight)
}

