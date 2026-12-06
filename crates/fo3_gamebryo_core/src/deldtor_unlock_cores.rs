//! 中核デストラクタ本体が未実装作業行だった5件の中核モデル。
//!
//! いずれも台帳トレースと逆コンパイル済み本体の両方で要素列を
//! 確認した。呼び先や全域オブジェクトはフック（関数ポインタ）
//! として渡し、要素の順序・条件・代入は本体どおりに固定する。

use std::ptr;

/// メモリマネージャのブロック解放エントリ。ブロックを受ける。
pub type MemoryFreeFn = fn(*mut u8);

/// サイズ付きブロック解放エントリ（ブロックとサイズを受ける）。
pub type SizedBlockFreeFn = fn(*mut u8, u32);

// ----------------------------------------------------------------
// 読み込み済みファイル所有者の中核
// ----------------------------------------------------------------

/// ガード構築時に書かれる表字。
pub const LOADED_FILE_GUARD_FIRST_TABLE_WORD: usize = 0xdb7a30;
/// ガード解体時に書かれる表字。
pub const LOADED_FILE_GUARD_SECOND_TABLE_WORD: usize = 0xdb7764;
/// ログ呼び出しの書式文字列のアドレス。
pub const LOADED_FILE_LOG_FORMAT_ADDRESS: usize = 0xdb7a38;

/// 読み込み済みファイル所有者の中核が使うフック群。
pub struct LoadedFileTeardownHooks {
    /// 書式文字列アドレスと名前を受け取るログエントリ。
    pub log_message: fn(usize, *mut u8),
    /// 全域オブジェクトの第0x14スロット。名前を受ける。
    pub global_interface_word14: fn(*mut u8),
    /// メモリマネージャのブロック解放。名前バッファを受ける。
    pub memory_free: MemoryFreeFn,
    /// 保持インターフェースの第0スロット。対象と値1を受ける。
    pub interface_word00: fn(*mut u8, u32),
    /// 全域カウンタのインターロック減算（ガード解体時）。
    pub counter_decrement: fn(),
}

/// 読み込み済みファイル所有者の状態。
#[repr(C)]
pub struct LoadedFileState {
    /// 表字（オフセット0）。ガードが2値を順に書く。
    pub table: usize,
    /// 未使用ワード（オフセット4）。
    pub word_0x04: u32,
    /// 名前バッファ（オフセット8）。
    pub name_buffer: *mut u8,
    /// 保持インターフェース（オフセット0x0c）。
    pub held_interface: *mut u8,
    /// フラグバイト（オフセット0x10）。
    pub flag_0x10: u8,
    /// フラグバイト（オフセット0x11）。
    pub flag_0x11: u8,
}

/// 読み込み済みファイル所有者の中核本体。要素順序:
/// ガード構築（表字=第1値）→ flag_0x11==0 かつ flag_0x10!=0 の
/// ときログ → flag_0x10!=0 のとき全域スロット呼出 → 名前バッ
/// ファを無条件解放 → held_interface 非null のとき第0スロット
/// を値1で呼出 → ガード解体（表字=第2値、カウンタ減算）。
pub fn destroy_loaded_file(state: &mut LoadedFileState, hooks: &LoadedFileTeardownHooks) {
    state.table = LOADED_FILE_GUARD_FIRST_TABLE_WORD;
    if state.flag_0x11 == 0 && state.flag_0x10 != 0 {
        (hooks.log_message)(LOADED_FILE_LOG_FORMAT_ADDRESS, state.name_buffer);
    }
    if state.flag_0x10 != 0 {
        (hooks.global_interface_word14)(state.name_buffer);
    }
    (hooks.memory_free)(state.name_buffer);
    if !state.held_interface.is_null() {
        (hooks.interface_word00)(state.held_interface, 1);
    }
    state.table = LOADED_FILE_GUARD_SECOND_TABLE_WORD;
    (hooks.counter_decrement)();
}

// ----------------------------------------------------------------
// 条件付き所有ラッパ（書き込み側ストリームバッファ）の中核
// ----------------------------------------------------------------

/// 基底クリーンアップガード構築時に書かれる表字。
pub const CONDITIONAL_OWNER_FIRST_TABLE_WORD: usize = 0xde71c4;
/// 基底クリーンアップガード解体時に書かれる表字。
pub const CONDITIONAL_OWNER_SECOND_TABLE_WORD: usize = 0xdcc494;

/// 条件付き所有ラッパの状態。
#[repr(C)]
pub struct ConditionalOwnerState {
    /// 表字（オフセット0）。
    pub table: usize,
    /// 未使用ワード（オフセット4）。
    pub word_0x04: u32,
    /// 所有対象（オフセット8）。
    pub target: *mut u8,
    /// 所有フラグ（対象の直後）。
    pub owns_target: bool,
}

/// 条件付き所有ラッパの中核本体。要素順序: ガード構築（表字=
/// 第1値）→ 対象が非null かつ所有フラグが立つとき対象の破棄
/// エントリを値1で呼出 → ガード解体（表字=第2値）。
pub fn destroy_conditional_owner(
    state: &mut ConditionalOwnerState,
    target_destroy: fn(*mut u8, u32),
) {
    state.table = CONDITIONAL_OWNER_FIRST_TABLE_WORD;
    if !state.target.is_null() && state.owns_target {
        target_destroy(state.target, 1);
    }
    state.table = CONDITIONAL_OWNER_SECOND_TABLE_WORD;
}

// ----------------------------------------------------------------
// 経路探索 LOS グリッドマップの中核
// ----------------------------------------------------------------

/// グリッドマップの中核が使うフック群。
pub struct GridMapTeardownHooks {
    /// ロック取得エントリ。
    pub lock_acquire: fn(),
    /// ロック解放エントリ。
    pub lock_release: fn(),
    /// マップ要素1件の解体エントリ。
    pub entry_teardown: fn(*mut u8),
    /// メモリマネージャのブロック解放。
    pub memory_free: MemoryFreeFn,
    /// マップ自体のクリアエントリ。
    pub map_clear: fn(),
    /// 基底の全域オブジェクトカウンタ減算。
    pub counter_decrement: fn(),
}

/// 経路探索 LOS グリッドマップの状態。中核が触るのは走査対象
/// の要素列だけなので、バケット走査順の要素ポインタ列で表す。
pub struct PathingLosGridMapState {
    /// バケット走査順の要素ポインタ列（null を含みうる）。
    pub entries_in_scan_order: Vec<*mut u8>,
}

/// グリッドマップの中核本体。要素順序: マップ解体本体の呼出
/// （ロック取得 → 走査順に各要素について、非null のとき要素
/// 解体とブロック解放 → マップクリア → ロック解放）→ 基底の
/// カウンタ減算。
pub fn destroy_pathing_los_grid_map(
    state: &mut PathingLosGridMapState,
    hooks: &GridMapTeardownHooks,
) {
    (hooks.lock_acquire)();
    for entry in state.entries_in_scan_order.iter().copied() {
        if !entry.is_null() {
            (hooks.entry_teardown)(entry);
            (hooks.memory_free)(entry);
        }
    }
    (hooks.map_clear)();
    (hooks.lock_release)();
    (hooks.counter_decrement)();
}

// ----------------------------------------------------------------
// シャドウシーン光源クラスの中核（シェル所有者は未同定）
// ----------------------------------------------------------------

/// 3つの配列メンバの状態（バッファ・ストレージ・サイズ）。
#[derive(Clone, Copy)]
pub struct ShadowArrayState {
    /// バッファポインタ。
    pub buffer: *mut u8,
    /// ストレージ・ワード。
    pub storage: usize,
    /// サイズ・ワード。
    pub size: u32,
}

/// シャドウシーン光源クラスの中核が使うフック群。
pub struct ShadowSceneLightTeardownHooks {
    /// 基底光源の解体エントリ（最初に呼ばれる）。
    pub base_light_teardown: fn(*mut u8),
    /// 描画済みテクスチャの返却エントリ。全域レンダラと
    /// テクスチャを受ける。
    pub release_rendered_texture: fn(*mut u8, *mut u8),
    /// 配列バッファの解放エントリ。配列先頭とバッファを受ける。
    pub array_buffer_free: fn(*mut u8, *mut u8),
}

/// シャドウシーン光源クラスの状態（中核が代入するメンバのみ）。
pub struct ShadowSceneLightState {
    /// シャドウテクスチャ保持ポインタ。
    pub shadow_texture: *mut u8,
    /// メニュー光源ポインタ。
    pub menu_light: *mut u8,
    /// 描画済みテクスチャ保持ポインタ。
    pub light_rendered_texture: *mut u8,
    /// 有効状態ワード（16ビット）。
    pub enabled_state: u16,
    /// シーンオブジェクト保持ポインタ。
    pub scene_object: *mut u8,
    /// カメラポインタ。
    pub camera: *mut u8,
    /// 光源ノードポインタ。
    pub light_node: *mut u8,
    /// シャドウシェーダ蓄積器保持ポインタ。
    pub shadow_shader_accumulator: *mut u8,
    /// シャドウデータポインタ。
    pub shadow_data: *mut u8,
    /// シャドウ形状保持ポインタ。
    pub shadow_geometry: *mut u8,
    /// マルチバウンドノード配列。
    pub multi_bound_nodes: ShadowArrayState,
    /// シャドウ光源データ配列その1。
    pub shadow_light_data_1: ShadowArrayState,
    /// シャドウ光源データ配列その2。
    pub shadow_light_data_2: ShadowArrayState,
    /// 全域レンダラポインタ（返却エントリの引数）。
    pub renderer_global: *mut u8,
}

fn clear_shadow_array(
    array: &mut ShadowArrayState,
    array_head: *mut u8,
    hooks: &ShadowSceneLightTeardownHooks,
) {
    if !array.buffer.is_null() {
        (hooks.array_buffer_free)(array_head, array.buffer);
        array.buffer = ptr::null_mut();
        array.storage = 0;
        array.size = 0;
    }
}

/// シャドウシーン光源クラスの中核本体。要素順序: 基底解体 →
/// シャドウテクスチャ=0 → メニュー光源=0 → 描画済みテクス
/// チャが非null のとき返却エントリ呼出 → 同=0 → 有効状態=0
/// → シーンオブジェクト=0 → カメラ=0 → 光源ノード=0 → 蓄積
/// 器=0 → シャドウデータ=0 → シャドウ形状=0 → 3配列を順に
/// （バッファ非null のとき解放し3ワードを0に）。
pub fn destroy_shadow_scene_light(
    state: &mut ShadowSceneLightState,
    self_ptr: *mut u8,
    hooks: &ShadowSceneLightTeardownHooks,
) {
    (hooks.base_light_teardown)(self_ptr);
    state.shadow_texture = ptr::null_mut();
    state.menu_light = ptr::null_mut();
    if !state.light_rendered_texture.is_null() {
        (hooks.release_rendered_texture)(state.renderer_global, state.light_rendered_texture);
    }
    state.light_rendered_texture = ptr::null_mut();
    state.enabled_state = 0;
    state.scene_object = ptr::null_mut();
    state.camera = ptr::null_mut();
    state.light_node = ptr::null_mut();
    state.shadow_shader_accumulator = ptr::null_mut();
    state.shadow_data = ptr::null_mut();
    state.shadow_geometry = ptr::null_mut();
    let head = self_ptr;
    clear_shadow_array(&mut state.multi_bound_nodes, head, hooks);
    clear_shadow_array(&mut state.shadow_light_data_1, head, hooks);
    clear_shadow_array(&mut state.shadow_light_data_2, head, hooks);
}

// ----------------------------------------------------------------
// デバッグ文字列所有者の中核
// ----------------------------------------------------------------

/// デバッグ文字列所有者の状態。
#[repr(C)]
pub struct DebugTextStringState {
    /// 基底部の未使用ワード列（オフセット0..0x10）。
    pub base_words: [u32; 4],
    /// 文字列データ（オフセット0x10）。
    pub data: *mut u8,
    /// 長さ（16ビット）。
    pub length: u16,
    /// 容量（16ビット）。
    pub capacity: u16,
}

/// デバッグ文字列所有者の中核本体。要素順序: データが非null
/// のときブロック解放 → データ=0 → 容量=0 → 長さ=0。
pub fn destroy_debug_text_string(state: &mut DebugTextStringState, memory_free: MemoryFreeFn) {
    if !state.data.is_null() {
        memory_free(state.data);
    }
    state.data = ptr::null_mut();
    state.capacity = 0;
    state.length = 0;
}
