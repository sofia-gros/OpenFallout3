//! 保留されていたスカラ削除デストラクタのシェル群。
//!
//! 全シェルの機械部は同一形: 中核を呼ぶ → フラグの最下位
//! ビットを検査する → 立っているときだけ決まった方法で
//! オブジェクトブロックを解放する → オブジェクトポインタ
//! を返す。中核本体まで実装済みの4件は具体関数として書き、
//! 中核が現代化層分類で移植モデルを持たない28件は、中核を
//! 名前つきシーム（関数ポインタ引数）として明示する部分
//! 実装として台帳に並べる。所有者が同定できない2件は本
//! ファイルに含めない（状態ファイルに証拠つきで記録）。

use crate::deldtor_unlock_cores::{
    destroy_conditional_owner, destroy_debug_text_string, destroy_loaded_file,
    destroy_pathing_los_grid_map, ConditionalOwnerState, DebugTextStringState,
    GridMapTeardownHooks, LoadedFileState, LoadedFileTeardownHooks, MemoryFreeFn,
    PathingLosGridMapState, SizedBlockFreeFn,
};

/// 中核本体のシーム。中核本体が移植モデルを持たない行では、
/// この関数ポインタが中核の差し込み口であることを明示する。
pub type UnmodelledCoreDestroyFn = fn(*mut u8);

/// アロケータ照会エントリ。スレッド局所のアロケータを返す。
pub type AllocatorQueryFn = fn() -> *mut u8;

/// アロケータのブロック解放エントリ（アロケータ・ブロック・
/// サイズクラス・カテゴリを受ける）。
pub type AllocatorBlockFreeFn = fn(*mut u8, *mut u8, u32, u32);

/// メモリマネージャのブロック解放エントリ。
pub type MemoryManagerFreeFn = fn(*mut u8);

// ----------------------------------------------------------------
// 中核実装済みの完全シェル（4件）
// ----------------------------------------------------------------

/// 読み込み済みファイル所有者のブロックサイズ。
pub const LOADED_FILE_BLOCK_SIZE: u32 = 0x14;

/// 読み込み済みファイル所有者のスカラ削除デストラクタ。
/// 中核を実行し、フラグの最下位ビットが立つときだけサイズ
/// 付き解放をブロックサイズ 0x14 で呼ぶ。
pub fn scalar_deleting_destroy_loaded_file(
    state: &mut LoadedFileState,
    flags: u32,
    hooks: &LoadedFileTeardownHooks,
    sized_free: SizedBlockFreeFn,
) -> *mut u8 {
    let object = state as *mut LoadedFileState as *mut u8;
    destroy_loaded_file(state, hooks);
    if flags & 1 != 0 {
        sized_free(object, LOADED_FILE_BLOCK_SIZE);
    }
    object
}

/// 書き込み側ストリームバッファのカテゴリ値。
pub const STREAMBUF_WRITER_BLOCK_CATEGORY: u32 = 0x1a;

/// 書き込み側ストリームバッファのスカラ削除デストラクタ。
/// 中核を実行し、フラグの最下位ビットが立つときだけ、オブ
/// ジェクトのオフセット4にある16ビットのサイズクラスと
/// カテゴリ 0x1a でアロケータ解放を呼ぶ。
pub fn scalar_deleting_destroy_streambuf_writer(
    state: &mut ConditionalOwnerState,
    size_class_word: u16,
    flags: u32,
    target_destroy: fn(*mut u8, u32),
    allocator_query: AllocatorQueryFn,
    allocator_free: AllocatorBlockFreeFn,
) -> *mut u8 {
    let object = state as *mut ConditionalOwnerState as *mut u8;
    destroy_conditional_owner(state, target_destroy);
    if flags & 1 != 0 {
        let allocator = allocator_query();
        allocator_free(allocator, object, size_class_word as u32, STREAMBUF_WRITER_BLOCK_CATEGORY);
    }
    object
}

/// 経路探索 LOS グリッドマップのブロックサイズ。
pub const PATHING_LOS_GRID_MAP_BLOCK_SIZE: u32 = 0x54;

/// 経路探索 LOS グリッドマップのスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_pathing_los_grid_map(
    state: &mut PathingLosGridMapState,
    flags: u32,
    hooks: &GridMapTeardownHooks,
    sized_free: SizedBlockFreeFn,
) -> *mut u8 {
    let object = state as *mut PathingLosGridMapState as *mut u8;
    destroy_pathing_los_grid_map(state, hooks);
    if flags & 1 != 0 {
        sized_free(object, PATHING_LOS_GRID_MAP_BLOCK_SIZE);
    }
    object
}

/// デバッグ文字列所有者のブロックサイズ。
pub const DEBUG_TEXT_STRING_BLOCK_SIZE: u32 = 0x20;

/// デバッグ文字列所有者（デバッグテキスト付加データの中核）
/// のスカラ削除デストラクタ。
pub fn scalar_deleting_destroy_debug_text_string(
    state: &mut DebugTextStringState,
    flags: u32,
    memory_free: MemoryFreeFn,
    sized_free: SizedBlockFreeFn,
) -> *mut u8 {
    let object = state as *mut DebugTextStringState as *mut u8;
    destroy_debug_text_string(state, memory_free);
    if flags & 1 != 0 {
        sized_free(object, DEBUG_TEXT_STRING_BLOCK_SIZE);
    }
    object
}

// ----------------------------------------------------------------
// 中核シームつき部分シェル（28件）
// ----------------------------------------------------------------

/// 解放方式の種別。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeamShellFreeKind {
    /// サイズ付きブロック解放（値はブロックサイズ）。
    SizedBlock(u32),
    /// メモリマネージャ解放（サイズなし）。
    MemoryManager,
    /// アロケータ解放（値はカテゴリ、サイズクラスはオブ
    /// ジェクトのオフセット4の16ビット）。
    AllocatorCategory(u32),
}

/// 中核シームつき部分シェル1件の記述。
pub struct SeamShellDescriptor {
    /// 所有者の記述名。
    pub owner_description: &'static str,
    /// 中核シームの記述名（未実装の中核本体の差し込み口）。
    pub core_seam_description: &'static str,
    /// 解放方式。
    pub free_kind: SeamShellFreeKind,
}

/// シームつきシェルの実行部（サイズ付き解放方式）。中核
/// シームを呼び、フラグの最下位ビットが立つときだけサイズ
/// 付き解放を呼ぶ。オブジェクトポインタを返す。
pub fn run_seam_shell_sized_block(
    object: *mut u8,
    flags: u32,
    core: UnmodelledCoreDestroyFn,
    sized_free: SizedBlockFreeFn,
    block_size: u32,
) -> *mut u8 {
    core(object);
    if flags & 1 != 0 {
        sized_free(object, block_size);
    }
    object
}

/// シームつきシェルの実行部（メモリマネージャ解放方式）。
pub fn run_seam_shell_memory_manager(
    object: *mut u8,
    flags: u32,
    core: UnmodelledCoreDestroyFn,
    memory_free: MemoryManagerFreeFn,
) -> *mut u8 {
    core(object);
    if flags & 1 != 0 {
        memory_free(object);
    }
    object
}

/// シームつきシェルの実行部（アロケータ解放方式）。サイズ
/// クラスはオブジェクトのオフセット4の16ビットを読む。
pub fn run_seam_shell_allocator(
    object: *mut u8,
    size_class_word: u16,
    flags: u32,
    core: UnmodelledCoreDestroyFn,
    allocator_query: AllocatorQueryFn,
    allocator_free: AllocatorBlockFreeFn,
    category: u32,
) -> *mut u8 {
    core(object);
    if flags & 1 != 0 {
        let allocator = allocator_query();
        allocator_free(allocator, object, size_class_word as u32, category);
    }
    object
}

/// 中核シームつき部分シェルの台帳（28件）。各行の解放方式と
/// サイズ／カテゴリはシェル本体の即値そのものである。中核
/// 欄は全行とも「現代化層分類・移植モデルなし」のシーム。
pub const SEAM_SHELLS: &[SeamShellDescriptor] = &[
    SeamShellDescriptor { owner_description: "設定ポインタを値とする文字列キー・マップ", core_seam_description: "マップ中核（バケット走査と値の解放）", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "ゲーム設定コレクションのマップ", core_seam_description: "コレクション・マップ中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "リンク参照子要素の付加データ", core_seam_description: "子要素リスト中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "有効化参照子要素の付加データ", core_seam_description: "子要素中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "アドオンノード音声ハンドル付加データ", core_seam_description: "付加データ中核", free_kind: SeamShellFreeKind::SizedBlock(0x18) },
    SeamShellDescriptor { owner_description: "テクスチャ集合", core_seam_description: "参照カウント基底中核", free_kind: SeamShellFreeKind::SizedBlock(8) },
    SeamShellDescriptor { owner_description: "色データ", core_seam_description: "色データ中核（キー配列の解放つき）", free_kind: SeamShellFreeKind::SizedBlock(0x18) },
    SeamShellDescriptor { owner_description: "追加ジオメトリデータ", core_seam_description: "追加ジオメトリデータ中核", free_kind: SeamShellFreeKind::SizedBlock(0x2c) },
    SeamShellDescriptor { owner_description: "マルチバウンド内包検査タスク", core_seam_description: "参照保持タスク中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "ゲーム側テクスチャ集合", core_seam_description: "テクスチャ集合中核", free_kind: SeamShellFreeKind::SizedBlock(0xa0) },
    SeamShellDescriptor { owner_description: "ノート・フォーム", core_seam_description: "文字列基底を含むフォーム中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "Havok ファイルストリームバッファ読み込み側", core_seam_description: "Havok ストリーム中核（現代化層裁定）", free_kind: SeamShellFreeKind::AllocatorCategory(0x1a) },
    SeamShellDescriptor { owner_description: "Havok エラー", core_seam_description: "Havok エラー中核（現代化層裁定）", free_kind: SeamShellFreeKind::AllocatorCategory(0x15) },
    SeamShellDescriptor { owner_description: "剛体ポインタをキーとする16ビット値マップ", core_seam_description: "マップ中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "経路探索 LOS マップ", core_seam_description: "LOS マップ中核（配列解体つき）", free_kind: SeamShellFreeKind::SizedBlock(0x50) },
    SeamShellDescriptor { owner_description: "経路探索の近接点リクエスト", core_seam_description: "経路リクエスト中核（共有）", free_kind: SeamShellFreeKind::SizedBlock(0xb8) },
    SeamShellDescriptor { owner_description: "経路探索の遮蔽移動リクエスト", core_seam_description: "経路リクエスト中核", free_kind: SeamShellFreeKind::SizedBlock(0x10c) },
    SeamShellDescriptor { owner_description: "経路探索の安全直線リクエスト", core_seam_description: "経路リクエスト中核（共有）", free_kind: SeamShellFreeKind::SizedBlock(0xbc) },
    SeamShellDescriptor { owner_description: "経路探索ソリューション", core_seam_description: "ソリューション中核", free_kind: SeamShellFreeKind::SizedBlock(0x44) },
    SeamShellDescriptor { owner_description: "低優先度プロセス", core_seam_description: "プロセス中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "32ビットキーのマップ", core_seam_description: "マップ中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "予約済み遮蔽位置ポインタのマップ", core_seam_description: "マップ中核", free_kind: SeamShellFreeKind::MemoryManager },
    SeamShellDescriptor { owner_description: "スポットライト", core_seam_description: "動的効果中核", free_kind: SeamShellFreeKind::SizedBlock(0x114) },
    SeamShellDescriptor { owner_description: "ラグドール・インスタンス", core_seam_description: "Havok ラグドール中核（現代化層裁定）", free_kind: SeamShellFreeKind::AllocatorCategory(0x0e) },
    SeamShellDescriptor { owner_description: "シミュレーション", core_seam_description: "Havok シミュレーション中核（現代化層裁定）", free_kind: SeamShellFreeKind::AllocatorCategory(0x15) },
    SeamShellDescriptor { owner_description: "マルチバウンドノード", core_seam_description: "ノード中核（スマート参照のクリア）", free_kind: SeamShellFreeKind::SizedBlock(0xb4) },
    SeamShellDescriptor { owner_description: "マスターパーティクルシステム", core_seam_description: "パーティクルシステム中核", free_kind: SeamShellFreeKind::SizedBlock(0xe0) },
    SeamShellDescriptor { owner_description: "パーティクルシステム体積エミッタ", core_seam_description: "エミッタ中核", free_kind: SeamShellFreeKind::SizedBlock(0x58) },
];
