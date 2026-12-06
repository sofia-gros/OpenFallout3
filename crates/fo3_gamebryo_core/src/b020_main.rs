//! B020: ソート調整ノード、汎用配列、三角形シェイプ動的データの下書き。
//!
//! いずれも台帳要素トレースの計算順序（条件評価・代入・呼び出し順）を
//! そのまま写したもので、未モデル化の相手先呼び出しはクロージャの
//! シームとして受け取る。

use crate::b020_shared::StringArrayModel;

// ---------------------------------------------------------------------------
// ソート調整ノード
// ---------------------------------------------------------------------------

/// ソート対象項目（オブジェクトフラグのみをモデル化）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SortItem {
    /// オブジェクトフラグ。
    pub object_flags: u32,
}

/// 項目リスト（件数と項目列）。
#[derive(Debug, Clone, Default)]
pub struct SortItemList {
    /// 項目列。長さがそのまま件数になる。
    pub items: Vec<SortItem>,
}

/// ソート調整ノードの状態。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SortAdjustNode {
    /// 調整モード値（読み込み時に 2 以上は 0 へ丸められる）。
    pub sort_adjust: i32,
    /// コピー元から受け継ぐ調整コード。
    pub adjust_code: u32,
}

/// 項目フラグの一括更新。
///
/// 隠すかどうかは調整コードが 1 でないことで決まる。処理対象リストを
/// 差し替えるシーム呼び出しの前後で件数を記録し、開始件数から終了件数
/// までの項目について、隠す場合はフラグ 0x40 を落とし、そうでなければ
/// 立てる。
pub fn update_item_flags(
    node: &SortAdjustNode,
    list: &mut SortItemList,
    process_entries: &dyn Fn(&mut SortItemList),
) {
    let hide = node.adjust_code != 1;
    let start = list.items.len();
    process_entries(list);
    let end = list.items.len();
    let mut index = start;
    while index < end {
        if !hide {
            list.items[index].object_flags |= 0x40;
        } else {
            list.items[index].object_flags &= 0xffffffbf;
        }
        index += 1;
    }
}

/// ノードの複製生成。
///
/// 確保シームが成功した場合のみ、メンバコピーのシーム、調整コードの
/// コピーの順で組み立てて返す。確保失敗時は空を返す。
pub fn clone_sort_node(
    source: &SortAdjustNode,
    allocate: &dyn Fn() -> Option<SortAdjustNode>,
    copy_member_data: &dyn Fn(&mut SortAdjustNode, &SortAdjustNode),
) -> Option<SortAdjustNode> {
    let mut created = allocate()?;
    copy_member_data(&mut created, source);
    created.adjust_code = source.adjust_code;
    Some(created)
}

/// 子リストのストリーム読み込み。
///
/// 子リスト読み込みのシームを呼んだ後、ストリーム版数が
/// 0x14000004 未満なら読み込み済みオブジェクト取得のシームを呼ぶ。
pub fn load_child_list(nif_version: u32, read_child_list: &dyn Fn(), get_loaded_object: &dyn Fn()) {
    read_child_list();
    if nif_version < 0x14000004 {
        get_loaded_object();
    }
}

/// ソート調整ノードのバイナリ読み込み。
///
/// 基底読み込みのシーム、4 バイトのモード読み取り、2 以上なら 0 への
/// 丸め、旧版数での旧式後処理シーム、の順に進む。
pub fn load_sort_adjust_node(
    node: &mut SortAdjustNode,
    nif_version: u32,
    base_load: &dyn Fn(&mut SortAdjustNode),
    read_mode: &dyn Fn() -> i32,
    legacy_fixup: &dyn Fn(),
) {
    base_load(node);
    let mode = read_mode();
    node.sort_adjust = mode;
    if node.sort_adjust >= 2 {
        node.sort_adjust = 0;
    }
    if nif_version < 0x14000004 {
        legacy_fixup();
    }
}

/// ノードのストリーム書き出し。
///
/// 基底書き出しのシームの後に、調整コード書き出しのシームを呼ぶ。
pub fn write_node_to_stream(
    node: &SortAdjustNode,
    base_write: &dyn Fn(&SortAdjustNode),
    write_adjust_code: &dyn Fn(u32),
) {
    base_write(node);
    write_adjust_code(node.adjust_code);
}

// ---------------------------------------------------------------------------
// 汎用配列
// ---------------------------------------------------------------------------

/// 文字ポインタ配列のモデル（空きスロット再利用型）。
#[derive(Debug, Clone, Default)]
pub struct CharPtrArray<T> {
    /// スロット列。`None` が空き。
    pub slots: Vec<Option<T>>,
    /// 確保済み最大件数。
    pub max_size: u32,
    /// 成長量。
    pub grow_by: u32,
    /// 副カウンタ（空きスロット再利用時に増える）。
    pub reuse_counter: u32,
}

/// 文字ポインタ配列への追加。
///
/// 空値なら -1 を返す。空きスロットがあればそこへ置いて副カウンタを
/// 増やし、その添字を返す。なければ末尾へ追加し、最大件数に達して
/// いれば成長量分だけ容量を広げてから置き、旧件数を返す。
pub fn char_ptr_array_add<T: Clone>(array: &mut CharPtrArray<T>, value: Option<T>) -> i32 {
    let value = match value {
        None => return -1,
        Some(v) => v,
    };
    for i in 0..array.slots.len() {
        if array.slots[i].is_none() {
            array.slots[i] = Some(value);
            array.reuse_counter += 1;
            return i as i32;
        }
    }
    let count = array.slots.len() as u32;
    if count >= array.max_size {
        array.max_size = array.grow_by + count;
    }
    array.slots.push(Some(value));
    count as i32
}

/// 2 件の名前付き登録を行う登録関数。
///
/// 第 1 エントリ生成シームの結果を追加し、配列件数を数え、その件数を
/// 使って第 2 エントリ生成シームの結果を追加し、件数を返す。
/// 生成シームへ渡す名前トークンはトレース由来のアドレス値である。
pub fn register_two_named_entries<T>(
    entries: &mut Vec<T>,
    make_first: &dyn Fn(u32) -> T,
    make_second: &dyn Fn(u32, u32) -> T,
) -> u32 {
    entries.push(make_first(0x00dc3b84));
    let count = entries.len() as u32;
    entries.push(make_second(0x00dc3b70, count));
    count
}

/// 制約ビューア文字列の追加。
///
/// オブジェクトがある場合のみ種別文字列を先に追加し、続いて 2 つの
/// エンティティ識別子を 16 進書式で、最後に優先度を追加する。
/// 文字列生成はシームとして受け取る。
pub fn append_constraint_viewer_strings(
    out: &mut Vec<String>,
    has_object: bool,
    object_type_name: &dyn Fn() -> String,
    entity_a: u32,
    entity_b: u32,
    priority: i32,
    make_named: &dyn Fn(&str, String) -> String,
    make_int: &dyn Fn(&str, i32) -> String,
) {
    if has_object {
        let text = make_named("Type", object_type_name());
        out.push(text);
    }
    let text = make_named("hkpEntityA", format!("0x{:8X}", entity_a));
    out.push(text);
    let text = make_named("hkpEntityB", format!("0x{:8X}", entity_b));
    out.push(text);
    out.push(make_int("ePriority", priority));
}

/// 作業データ付き制約のビューア文字列追加。
///
/// 基底追加シームの後、作業データがある場合はその閾値（無ければ 0.0）と
/// 破損フラグ（無ければ false）を成長付き配置で追加し、内側オブジェクトが
/// あればそのシェル取得シーム経由で通知・保存・破棄（引数 1）を順に行う。
#[allow(clippy::too_many_arguments)]
pub fn append_work_data_constraint_strings(
    out: &mut StringArrayModel,
    base_append: &dyn Fn(&mut StringArrayModel),
    user_data: Option<(f32, bool, Option<u32>)>,
    make_float: &dyn Fn(f32) -> String,
    make_bool: &dyn Fn(bool) -> String,
    shell_for: &dyn Fn(u32) -> Option<u32>,
    shell_notify: &dyn Fn(u32, u32),
    shell_save: &dyn Fn(u32, &mut StringArrayModel),
    shell_destroy: &dyn Fn(u32, u32),
) {
    base_append(out);
    let threshold = user_data.map(|d| d.0).unwrap_or(0.0);
    let value = make_float(threshold);
    let index = out.size;
    out.set_at(index, value);
    out.size += 1;
    let broken = user_data.map(|d| d.1).unwrap_or(false);
    let value = make_bool(broken);
    let index = out.size;
    out.set_at(index, value);
    out.size += 1;
    if let Some((_, _, Some(inner))) = user_data {
        if let Some(shell) = shell_for(inner) {
            shell_notify(shell, inner);
            shell_save(shell, out);
            shell_destroy(shell, 1);
        }
    }
}

/// 角度制約のビューア文字列追加。
///
/// 基底追加シームの後、データがある場合のみ、バイト列の所定オフセット
/// （0xa0, 0xb0, 0xb4, 0x88, 0x8c）にある単精度値を 5 件、名前付きで
/// 成長付き配置する。配置ごとに件数と容量を読み直し、容量不足なら
/// 件数＋成長量まで広げる。
pub fn append_angle_constraint_strings(
    out: &mut StringArrayModel,
    base_append: &dyn Fn(&mut StringArrayModel),
    data: Option<&[u8]>,
    make_float: &dyn Fn(&str, f32) -> String,
) {
    base_append(out);
    let data = match data {
        None => return,
        Some(d) => d,
    };
    let read_f32 = |offset: usize| -> f32 {
        f32::from_le_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]])
    };
    let fields: [(&str, usize); 5] = [
        ("ConeMinAngle", 0xa0),
        ("PlaneMinAngle", 0xb0),
        ("PlaneMaxAngle", 0xb4),
        ("TwistMinAngle", 0x88),
        ("TwistMaxAngle", 0x8c),
    ];
    for (name, offset) in fields {
        let value = make_float(name, read_f32(offset));
        let index = out.size;
        if index >= out.alloc {
            out.set_size(index + out.grow_by);
        }
        out.set_at(index, value);
        out.size += 1;
    }
}

// ---------------------------------------------------------------------------
// 三角形シェイプ動的データ
// ---------------------------------------------------------------------------

/// 三角形シェイプ動的データのモデル。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TriShapeDynamicData {
    /// 三角形リストへの参照トークン（オフセット 0x48）。
    pub tri_list_token: u32,
    /// 有効頂点数（オフセット 0x58）。
    pub active_vertices: u16,
    /// ストリップ数／有効三角形数（オフセット 0x5a）。
    pub strip_count: u16,
}

/// ストリップ情報の取得。
///
/// ストリップ数、ストリップ長配列（常に空）、三角形リスト参照、
/// ストリップ長合計（ストリップ数×3）を返す。
pub fn get_strip_info(data: &TriShapeDynamicData) -> (u16, Option<u32>, u32, u32) {
    let strips = data.strip_count;
    let strip_lengths: Option<u32> = None;
    let tri_list = data.tri_list_token;
    let sum = data.strip_count as u32 * 3;
    (strips, strip_lengths, tri_list, sum)
}

/// 動的データ同士の等価判定。
///
/// 基底等価シームが真で、かつ 0x58 と 0x5a の各値が一致すれば真。
pub fn tri_shape_dynamic_equals(
    a: &TriShapeDynamicData,
    b: &TriShapeDynamicData,
    base_equals: &dyn Fn(&TriShapeDynamicData, &TriShapeDynamicData) -> bool,
) -> bool {
    base_equals(a, b) && a.active_vertices == b.active_vertices && a.strip_count == b.strip_count
}

/// 動的データのバイナリ読み込み。
///
/// 基底読み込みシームの後、有効頂点数（2 バイト）、有効三角形数
/// （2 バイト）の順に読み取る。有効三角形数はストリップ数フィールド
/// （0x5a）へ入る。
pub fn load_tri_shape_dynamic(
    data: &mut TriShapeDynamicData,
    base_load: &dyn Fn(&mut TriShapeDynamicData),
    read_u16: &mut dyn FnMut() -> u16,
) {
    base_load(data);
    data.active_vertices = read_u16();
    data.strip_count = read_u16();
}

/// 相手側ストリームからの有効件数コピー。
///
/// 基底コピーシームの後、相手側読み取りシームから 0x58、0x5a の順に
/// 2 バイトずつ読み取る。
pub fn copy_active_counts(
    data: &mut TriShapeDynamicData,
    other_token: u32,
    base_copy: &dyn Fn(&mut TriShapeDynamicData, u32),
    read_from_other: &mut dyn FnMut() -> u16,
) {
    base_copy(data, other_token);
    data.active_vertices = read_from_other();
    data.strip_count = read_from_other();
}

/// 有効件数のビューア文字列追加。
///
/// 三角形リスト情報追加シーム、名前エントリ追加シームの後、
/// 有効頂点数と有効三角形数を名前付きで追加する。
pub fn append_active_counts(
    data: &TriShapeDynamicData,
    out: &mut Vec<String>,
    append_tri_list_info: &dyn Fn(&mut Vec<String>),
    make_name_entry: &dyn Fn() -> String,
    make_u16: &dyn Fn(&str, u16) -> String,
) {
    append_tri_list_info(out);
    out.push(make_name_entry());
    out.push(make_u16("m_usActiveVertices", data.active_vertices));
    out.push(make_u16("m_usActiveTriangles", data.strip_count));
}
