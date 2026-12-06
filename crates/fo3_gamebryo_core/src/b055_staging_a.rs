//! ステージング領域の前半の計算群。
//!
//! スレッド付き表への挿入手順、集合の複製、リスト処理の選別、
//! 型ファクトリ読み込みの判定、4 成分積、カメラバウンド投影などを
//! 記述する。ロックや確保などの外部作用は名前付きシームに分離する。

/// 4 成分積ベクトル。
pub type ProductVector = [f32; 4];

/// 係数を各成分へ掛ける。
pub fn scale_product_vector(factor: f32, input: ProductVector) -> ProductVector {
    [
        input[0] * factor,
        input[1] * factor,
        input[2] * factor,
        input[3] * factor,
    ]
}

/// 値 8 で初期化される小さな保持体。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueHolder8 {
    /// 保持値。
    pub value: u32,
}

impl Default for ValueHolder8 {
    fn default() -> Self {
        Self { value: 8 }
    }
}

/// 値 0 で初期化される小さな保持体。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ValueHolder0 {
    /// 保持値。
    pub value: u32,
}

/// 初期容量と成長量 1 で配列を初期化する指定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayInit {
    /// 初期容量。
    pub initial: u32,
    /// 成長量。
    pub grow: u32,
}

/// 成長量 1 で配列初期化指定を作る。
pub fn array_init(initial: u32) -> ArrayInit {
    ArrayInit { initial, grow: 1 }
}

/// 基底へ最大値と成長量をそのまま渡す初期化指定。
pub fn base_init(max: u32, grow: u32) -> (u32, u32) {
    (max, grow)
}

/// スレッド付き表への挿入手順の記録。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadedTableInsert {
    /// 保存した旧モード。
    pub previous_mode: u32,
    /// 設定したモード（常に 8）。
    pub mode_during: u32,
    /// 復元後のモード。
    pub restored_mode: u32,
    /// 項目オフセット（添字を 16 倍）。
    pub entry_offset: u32,
    /// 衝突カウンタを増やしたか。
    pub collision_incremented: bool,
    /// 挿入カウンタの増加量。
    pub insert_counter_delta: u32,
}

/// 挿入手順の中核。モードを保存して 8 にし、添字を求め、ロック内
/// （シーム）で占有確認と挿入を行い、カウンタを増やしてモードを戻す。
pub fn threaded_table_insert(
    current_mode: u32,
    index: u32,
    entry_occupied: bool,
) -> ThreadedTableInsert {
    let previous_mode = current_mode;
    let mode_during = 8;
    let entry_offset = index << 4;
    ThreadedTableInsert {
        previous_mode,
        mode_during,
        restored_mode: previous_mode,
        entry_offset,
        collision_incremented: entry_occupied,
        insert_counter_delta: 1,
    }
}

/// 大域ポインタを削除して 0 にする。削除前の値を返す。
pub fn delete_global_pointer<T>(slot: &mut Option<T>) -> Option<T> {
    let old = slot.take();
    old
}

/// 集合複製の選別結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetCloneOutcome {
    /// 個数が 0 のため元をそのまま出力する。
    Passthrough,
    /// 確保して複製した（シーム側で実施）。
    Allocated,
    /// 確保せず元を使う。
    Reused,
}

/// 集合複製の判定。個数 0 なら元をそのまま出力して終わる。
/// それ以外はロック（シーム）後、確保指定で分岐する。
pub fn set_clone_outcome(count: usize, allocate: bool) -> SetCloneOutcome {
    if count == 0 {
        return SetCloneOutcome::Passthrough;
    }
    if allocate {
        SetCloneOutcome::Allocated
    } else {
        SetCloneOutcome::Reused
    }
}

/// 添字が 7 以下ならスロットへ格納する（集合複製の振り分け規則）。
pub fn set_clone_slot_accepts(index: u32) -> bool {
    index <= 7
}

/// リスト処理の 1 項目に対する判定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListItemAction {
    /// 項目が無いため飛ばす。
    SkipNull,
    /// 種別値が 7 以上なら飛ばす。
    SkipType,
    /// 変換後も種別値が 7 以上なら飛ばす。
    SkipConvertedType,
    /// 参照を増やして登録し、減らして 0 なら破棄する対象。
    Register,
}

/// 項目処理の判定順序。空確認、種別確認、変換（シーム側）、再確認の順。
pub fn list_item_action(
    present: bool,
    type_before: u32,
    type_after: u32,
) -> ListItemAction {
    if !present {
        return ListItemAction::SkipNull;
    }
    if type_before >= 7 {
        return ListItemAction::SkipType;
    }
    if type_after >= 7 {
        return ListItemAction::SkipConvertedType;
    }
    ListItemAction::Register
}

/// ノードを大域リスト先頭へ積む手順の記録。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NodePushRecord {
    /// ノードの第 2 フィールドを 0 にしたか。
    pub cleared_second: bool,
    /// 残数カウンタを減らした結果。
    pub remaining_after: i32,
    /// 残数が 0 になったら所有権解放（シーム）が必要。
    pub release_needed: bool,
}

/// ノード積みの手順。フィールドを 0 にし、ロック（シーム）後に
/// もう一方を 0 にしてリスト先頭へ繋ぎ、カウンタを減らす。
pub fn node_push_record(remaining_before: i32) -> NodePushRecord {
    let remaining_after = remaining_before - 1;
    NodePushRecord {
        cleared_second: true,
        remaining_after,
        release_needed: remaining_after == 0,
    }
}

/// 型名読み込み時のエラー種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactoryReadError {
    /// 旧版ファイルにアニメーション管理型が含まれる（エラー 3）。
    OldAnimationData,
    /// 生成関数が見つからない（エラー 5）。
    MissingCreateFunction,
}

/// 旧版で禁止される型名かどうかの判定。
/// 版が `0x14010001` 未満で名前が完全一致する場合のみ禁止。
pub fn factory_name_rejected(version: u32, name: &str) -> Option<FactoryReadError> {
    if version < 0x1401_0001 && name == "NiControllerManager" {
        return Some(FactoryReadError::OldAnimationData);
    }
    None
}

/// オブジェクト添字の解釈。高位ビットが立つ版では空許可として扱い、
/// ビットを落とした値を添字にする。
pub fn parse_object_index(version: u32, raw_index: u16) -> (u16, bool) {
    if version >= 0x1402_0005 && (raw_index & 0x8000) != 0 {
        (raw_index & 0x7fff, true)
    } else {
        (raw_index, false)
    }
}

/// 項目が無ければ新規作成し、あれば既存へ処理（シーム）を委ねる分岐。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GetOrCreate {
    /// 新規作成する。
    CreateNew,
    /// 既存を再利用する。
    ReuseExisting,
}

/// 保持フラグが真なら新規作成、偽なら既存再利用。
pub fn get_or_create(has_factory: bool) -> GetOrCreate {
    if has_factory {
        GetOrCreate::CreateNew
    } else {
        GetOrCreate::ReuseExisting
    }
}

/// 所有者配列の初期化記録。個数、データ確保バイト数、消去バイト数。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnerArrayInit {
    /// 要素数。
    pub count: i32,
    /// 確保バイト数（個数 × 4）。
    pub alloc_bytes: i32,
    /// 消去バイト数（個数 × 4）。
    pub memset_bytes: i32,
    /// 元データがあるか。
    pub has_source: bool,
}

/// 所有者配列初期化の中核計算。
pub fn owner_array_init(count: i32, has_source: bool) -> OwnerArrayInit {
    OwnerArrayInit {
        count,
        alloc_bytes: count * 4,
        memset_bytes: count * 4,
        has_source,
    }
}

/// 範囲をクランプする。最小・最大の順に適用する。
pub fn clamp_range(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// カメラバウンド投影の深さ部分。
/// 中心からカメラ平行移動を引いた差を回転第 1 列と内積し、
/// 近面距離を引いて逆範囲で正規化する。正射影なら両端とも 0。
pub fn camera_bound_depth(
    center: [f32; 3],
    world_translation: [f32; 3],
    rotate_column0: [f32; 3],
    radius: f32,
    near: f32,
    far: f32,
    ortho: bool,
) -> (f32, f32) {
    let scratch = [
        center[0] - world_translation[0],
        center[1] - world_translation[1],
        center[2] - world_translation[2],
    ];
    let inv = 1.0 / (far - near);
    let depth = rotate_column0[0] * scratch[0]
        + rotate_column0[1] * scratch[1]
        + rotate_column0[2] * scratch[2];
    let depth = depth - near;
    if ortho {
        (0.0, 0.0)
    } else {
        ((depth - radius) * inv, (depth + radius) * inv)
    }
}

/// 幾何読み込みの版ゲート群。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GeometryVersionGates {
    /// 追加バッファを読む版か（`0x0a010072` 以上）。
    pub reads_extra_buffer: bool,
    /// 保持・圧縮フラグを読む版か（`0x0a000110` 以上）。
    pub reads_keep_flags: bool,
    /// 頂点ポインタを直接読む旧版か（`0x04010000` 未満）。
    pub reads_vertex_pointer: bool,
    /// 三角点数を読む版か（`0x0a000002` 以上）。
    pub reads_triangle_points: bool,
    /// 汚れフラグを読む版か（`0x0500000a` 以上）。
    pub reads_dirty_flags: bool,
    /// 終端処理を行う版か（`0x0a030007` 以上）。
    pub runs_finalize: bool,
}

/// ファイル版から幾何読み込みのゲートを決める。
pub fn geometry_version_gates(file_version: u32) -> GeometryVersionGates {
    GeometryVersionGates {
        reads_extra_buffer: file_version >= 0x0a01_0072,
        reads_keep_flags: file_version >= 0x0a00_0110,
        reads_vertex_pointer: file_version < 0x0401_0000,
        reads_triangle_points: file_version >= 0x0a00_0002,
        reads_dirty_flags: file_version >= 0x0500_000a,
        runs_finalize: file_version >= 0x0a03_0007,
    }
}
