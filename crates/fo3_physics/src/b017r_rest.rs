//! ストレージ形状の仕上げ、鎖インスタンス、広域フェーズ、MOPP の部分下書き。
//! 呼び先や確保が未移植の箇所は名前つきシームとし、中核の代入順序だけを担う。

/// 仕上げ対象のサブパート（ポインタ相当を添字で表す）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FinishSubpart {
    /// 素材インデックス基点。
    pub material_index_base: usize,
    /// 素材データ基点。
    pub material_data_base: usize,
    /// 頂点基点。
    pub vertex_base: usize,
    /// インデックス基点。
    pub index_base: usize,
}

/// ストレージ側の開始位置群。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StorageBegins {
    /// 頂点開始。
    pub vertices: usize,
    /// 16 ビットインデックス開始。
    pub indices16: usize,
    /// 32 ビットインデックス開始。
    pub indices32: usize,
    /// 8 ビット素材インデックス開始。
    pub material_indices8: usize,
    /// 16 ビット素材インデックス開始。
    pub material_indices16: usize,
    /// 素材開始。
    pub materials: usize,
}

/// 仕上げフラグが立っているときだけ、各サブパートの基点をストレージ開始位置へ差し替える。
/// 差し替え順序はトレース通り: 素材インデックス、素材データ、頂点、インデックスの順。
pub fn finish_storage_subparts(
    finishing: bool,
    parts: &mut [FinishSubpart],
    storages: &[StorageBegins],
    index_striding_type: &[u8],
    material_index_type: &[i32],
) {
    if finishing {
        for (i, part) in parts.iter_mut().enumerate() {
            let storage = &storages[i];
            part.material_index_base = storage.vertices;
            if index_striding_type[i] == 1 {
                part.material_data_base = storage.indices16;
            } else {
                part.material_data_base = storage.indices32;
            }
            if material_index_type[i] == 1 {
                part.vertex_base = storage.material_indices8;
            } else {
                part.vertex_base = storage.material_indices16;
            }
            part.index_base = storage.materials;
        }
    }
}

/// エントリ解放の所有者。
pub struct ReleaseEntriesOwner<'a> {
    /// マネージャがあるかどうか。
    pub has_manager: bool,
    /// エントリ列（6 個）。
    pub entries: [u64; 6],
    /// マネージャ解放シーム。
    pub release_with_manager: &'a mut dyn FnMut([u64; 6], i32),
    /// エントリごとの 2 段解放シーム。
    pub release_entry: &'a mut dyn FnMut(u64),
    /// コレクション除去シーム。
    pub remove_collection: &'a mut dyn FnMut(),
}

/// マネージャがあれば 6 エントリを順に解放し、コレクションを除去する。
pub fn release_entries(owner: &mut ReleaseEntriesOwner<'_>) {
    if owner.has_manager {
        (owner.release_with_manager)(owner.entries, 6);
        for i in 0..6 {
            let entry = owner.entries[i];
            (owner.release_entry)(entry);
            (owner.release_entry)(entry);
            owner.entries[i] = 0;
        }
        (owner.remove_collection)();
        owner.has_manager = false;
    }
}

/// 遅延エンティティのフラッシュ分岐（部分実装: 判定とフラグ操作、実フラッシュはシーム）。
pub fn flush_deferred_entities(
    dispatch_nonzero: bool,
    count: usize,
    flags: &mut u32,
    flush: &mut dyn FnMut(),
    finish_and_release: &mut dyn FnMut(usize),
    reset_workspace: &mut dyn FnMut(),
) -> usize {
    if dispatch_nonzero {
        *flags |= 1;
        flush();
        if count == 0 {
            *flags &= !1;
        }
        count
    } else {
        for i in 0..count {
            finish_and_release(i);
        }
        *flags &= !1;
        reset_workspace();
        0
    }
}

/// クイックソート風の分割交換（比較シームを使う）。
pub fn partition_sort<T: Copy>(items: &mut [T], mut low: i32, high: i32, less: &dyn Fn(&T, &T) -> bool) {
    // 反復版: 再帰側は左区間、右区間はループで進める。
    loop {
        let mut right = high;
        let mut i = low;
        let pivot = items[((low + high) >> 1) as usize];
        while less(&items[i as usize], &pivot) {
            i += 1;
        }
        while less(&pivot, &items[right as usize]) {
            right -= 1;
        }
        if i <= right {
            if right != i {
                items.swap(right as usize, i as usize);
            }
            right -= 1;
            i += 1;
        }
        while i <= right {
            while less(&items[i as usize], &pivot) {
                i += 1;
            }
            while less(&pivot, &items[right as usize]) {
                right -= 1;
            }
            if i <= right {
                if right != i {
                    items.swap(right as usize, i as usize);
                }
                right -= 1;
                i += 1;
            }
        }
        if low < right {
            partition_sort(items, low, right, less);
        }
        if i < high {
            low = i;
            continue;
        }
        break;
    }
}

/// 鎖インスタンス生成時の代入（データ保持・参照追加・エントリ初期化・作用生成はシーム）。
#[derive(Debug, PartialEq, Default)]
pub struct ChainInstanceFields<T> {
    /// データ。
    pub data: Option<T>,
    /// アクタエントリ。
    pub actor_entries: [u64; 2],
    /// 作用があるかどうか。
    pub has_action: bool,
}

/// 鎖インスタンスの初期化順序。
pub fn init_chain_instance<T>(data: T, retain: &mut dyn FnMut(&T)) -> ChainInstanceFields<T> {
    retain(&data);
    ChainInstanceFields { data: Some(data), actor_entries: [0, 0], has_action: true }
}

/// AABB 変換の部分実装: 先頭要素をゼロ初期化し、各要素で差分を作って再変換する。
/// 行列適用そのものはシーム。
pub fn transform_aabb_differences(
    count: usize,
    sources: &[[f32; 8]],
    apply_first: &dyn Fn(usize, &mut [f32; 8]),
    apply_second: &dyn Fn(usize, &[f32; 8], &mut [f32; 8]),
    out: &mut Vec<[f32; 8]>,
) {
    out.clear();
    out.push([0.0; 8]);
    for index in 0..count {
        let mut scratch = [0.0f32; 8];
        let mut prev = out[index];
        apply_first(index, &mut scratch);
        // scratch は一時結果置き場として使い、差分は prev 側へ作る流れを避け scratch に格納する。
        let mut diff = [0.0f32; 8];
        for k in 0..8 {
            diff[k] = sources[index][k] - scratch[k];
        }
        let mut result = [0.0f32; 8];
        apply_second(index, &diff, &mut result);
        let _ = &mut prev;
        out.push(result);
    }
}

/// MOPP 書き込みの分岐判定（値の大きさで命令種別を選ぶ部分のみ）。
#[derive(Debug, PartialEq)]
pub enum MoppWriteKind {
    /// 0x20 未満: 1 バイト (値 + 0x30)。
    SingleByte(u8),
    /// 0x100 未満: 0x50 ペア。
    Pair50,
    /// 0x10000 未満: 0x51。
    Op51,
    /// 0x1000000 未満: 0x52。
    Op52,
    /// それ以上: 0x53。
    Op53,
}

/// 値から書き込み種別を選ぶ。
pub fn mopp_write_kind(value: u32) -> MoppWriteKind {
    if value < 0x20 {
        MoppWriteKind::SingleByte((value + 0x30) as u8)
    } else if value < 0x100 {
        MoppWriteKind::Pair50
    } else if value < 0x10000 {
        MoppWriteKind::Op51
    } else if value < 0x1_000_000 {
        MoppWriteKind::Op52
    } else {
        MoppWriteKind::Op53
    }
}
