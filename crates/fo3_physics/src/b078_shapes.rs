//! 形状・オブジェクトの生成／破棄まわりの下書き。
//!
//! 割り当てと仮想テーブル差し替えは名前つきシーム（記録用フィールド／クロージャ）
//! として表し、代入の順序と定数そのものは本モジュールで担う。

use crate::b078_core::Vec4;

/// 半径つき二点形状レコード。
#[derive(Debug, PartialEq)]
pub struct TwoPointShape {
    /// 参照数（初期化で 1）。
    pub refs: u16,
    /// 予備値（初期化で 0）。
    pub zero: i32,
    /// 種別（初期化で 6）。
    pub kind: i32,
    /// 半径（引数の値。後で両端点の第 4 成分もこの値になる）。
    pub radius: f32,
    /// 第 1 端点。
    pub first: Vec4,
    /// 第 2 端点。
    pub second: Vec4,
    /// テーブル差し替え済みか（シーム観測用）。
    pub table_set: bool,
}

/// 二点形状を初期化する: 半径→参照数→予備値→種別→テーブルの順に設定し、
/// 両端点をコピーした後に両端点の第 4 成分を半径の値で上書きする。
pub fn init_two_point_shape(a: Vec4, b: Vec4, value: f32) -> TwoPointShape {
    let mut shape = TwoPointShape { refs: 0, zero: 0, kind: 0, radius: 0.0, first: [0.0; 4], second: [0.0; 4], table_set: false };
    shape.radius = value;
    shape.refs = 1;
    shape.zero = 0;
    shape.kind = 6;
    shape.table_set = true;
    shape.first = a;
    shape.second = b;
    shape.first[3] = value;
    shape.second[3] = value;
    shape
}

/// ベクトル対とスカラーを持つ形状レコード。
#[derive(Debug, PartialEq)]
pub struct PairShapeRecord {
    /// 基底初期化へ渡したフラグ（常に 8）。
    pub base_flags: i32,
    /// 第 1 ベクトル。
    pub first_vec: Vec4,
    /// 第 2 ベクトル。
    pub second_vec: Vec4,
    /// スカラー。
    pub scalar: f32,
    /// 整数その 1。
    pub value_d: i32,
    /// 整数その 2。
    pub value_e: i32,
    /// テーブル差し替え済みか。
    pub table_set: bool,
}

/// 形状レコードを初期化する: 基底へ 8 を渡し、第 1 整数→テーブル→第 2 整数→
/// 両ベクトル→スカラーの順に設定する。
pub fn init_pair_shape(a: Vec4, b: Vec4, c: f32, d: i32, e: i32) -> PairShapeRecord {
    PairShapeRecord { base_flags: 8, first_vec: a, second_vec: b, scalar: c, value_d: d, value_e: e, table_set: true }
}

/// 参照つきコールバックレコード。
#[derive(Debug, PartialEq)]
pub struct CallbackRecord {
    /// 値。
    pub value: f32,
    /// テーブルその 1 が設定されたか。
    pub table_a_set: bool,
    /// テーブルその 2 が設定されたか。
    pub table_b_set: bool,
    /// 参照先を保持したか。
    pub has_target: bool,
}

/// 参照カウンタつき引数。
#[derive(Debug, PartialEq)]
pub struct RefCountedArg {
    /// 有効フラグ（0 でなければ参照を増やす）。
    pub flag: u16,
    /// 参照カウンタ。
    pub refs: u16,
}

/// コールバックレコードを初期化する: 基底へ 8 を渡し、値→テーブル 2 つ→参照先の順に設定し、
/// 参照先のフラグが立っていればそのカウンタを 1 増やす。
pub fn init_callback_record(arg: &mut RefCountedArg, val: f32, base_init: &mut dyn FnMut(i32)) -> CallbackRecord {
    base_init(8);
    let record = CallbackRecord { value: val, table_a_set: true, table_b_set: true, has_target: true };
    if arg.flag != 0 {
        arg.refs += 1;
    }
    record
}

/// 高さ場の境界計算の委譲先シームが受け取る値。
#[derive(Debug, PartialEq)]
pub struct BoundsRequest {
    /// 半径に余分を加えた拡大値。
    pub expanded: f32,
}

/// 半径と余分から拡大値を計算し、境界計算シームへ委譲する。
pub fn expand_and_compute_bounds(radius: f32, extra: f32, compute: &mut dyn FnMut(BoundsRequest)) {
    let expanded = radius + extra;
    compute(BoundsRequest { expanded });
}

/// 子形状と真偽値を持つ三角形サンプル高さ場ツリー形状。
#[derive(Debug, PartialEq)]
pub struct SampledHeightFieldTree<Child> {
    /// 子形状（生成時に参照が増える想定のシーム対象）。
    pub child: Child,
    /// 真偽値。
    pub flag: bool,
    /// 種別（基底形状の既定値 9 を表すシーム観測用）。
    pub kind: i32,
}

/// 子形状と真偽値で生成する。生成の過程で、子形状コンテナの構築が
/// 子の参照加算シームを呼び、その後に真偽値を設定する。
pub fn new_sampled_height_field_tree<Child>(child: Child, value: bool, add_reference: &mut dyn FnMut()) -> SampledHeightFieldTree<Child> {
    add_reference();
    SampledHeightFieldTree { child, flag: value, kind: 9 }
}

/// 破棄時の副作用を記録するシーム束。
pub struct DestroySeams<'a> {
    /// 内部クリーンアップ。
    pub cleanup: &'a mut dyn FnMut(),
    /// 参照の解放。
    pub remove_reference: &'a mut dyn FnMut(),
    /// バッファの解放。
    pub free_buffer: &'a mut dyn FnMut(),
    /// 配列要素の解放。
    pub free_items: &'a mut dyn FnMut(),
    /// 自分自身のメモリ解放（サイズとタグを受け取る）。
    pub free_self: &'a mut dyn FnMut(u16, i32),
}

/// 保持オブジェクトの破棄手順の状態。
#[derive(Debug, PartialEq)]
pub struct GuardedHolder {
    /// テーブル識別（0 = 未設定、1 = 専用、2 = 汎用）。
    pub table: u8,
    /// 参照を持つか。
    pub has_ref: bool,
    /// バッファを所有するか。
    pub owns_buffer: bool,
}

/// 保持オブジェクトを破棄する: テーブルを専用へ→クリーンアップ→参照があれば解放→
/// バッファを所有すれば解放→テーブルを汎用へ戻す。
pub fn destroy_guarded_holder(holder: &mut GuardedHolder, seams: &mut DestroySeams<'_>) {
    holder.table = 1;
    (seams.cleanup)();
    if holder.has_ref {
        (seams.remove_reference)();
    }
    if holder.owns_buffer {
        (seams.free_buffer)();
    }
    holder.table = 2;
}

/// 配列保持オブジェクトの破棄／解放手順の状態。
#[derive(Debug, PartialEq)]
pub struct ArrayHolder {
    /// テーブル識別（0 = 未設定、2 = 汎用）。
    pub table: u8,
    /// メモリサイズとフラグ。
    pub mem_size_and_flags: u16,
}

/// 配列を解放し、テーブルを汎用へ戻し、フラグの第 1 ビットが立っていれば
/// タグ 0x3d で自分自身を解放する。
pub fn destroy_array_holder(holder: &mut ArrayHolder, flags: u32, seams: &mut DestroySeams<'_>) {
    (seams.free_items)();
    holder.table = 2;
    if flags & 1 != 0 {
        (seams.free_self)(holder.mem_size_and_flags, 0x3d);
    }
}

/// 複数球形状レコード。
#[derive(Debug, PartialEq)]
pub struct MultiSphereShape {
    /// 参照数（初期化で 1）。
    pub refs: u16,
    /// ユーザーデータ（初期化で 0）。
    pub user_data: u32,
    /// 種別（初期化で 0x14）。
    pub kind: u32,
    /// 球の列。
    pub spheres: Vec<Vec4>,
    /// 球の個数。
    pub count: i32,
    /// テーブル差し替え済みか。
    pub table_set: bool,
}

/// 球列を順にコピーして複数球形状を生成する（個数は最後に設定する）。
pub fn new_multi_sphere(source: &[Vec4], count: i32) -> MultiSphereShape {
    let mut spheres = Vec::new();
    for i in 0..count {
        spheres.push(source[i as usize]);
    }
    MultiSphereShape { refs: 1, user_data: 0, kind: 0x14, spheres, count, table_set: true }
}

/// ベクトル列のコピー: 個数分だけ順にコピーして出力列を返す。
pub fn copy_vector_array(data: &[Vec4]) -> Vec<Vec4> {
    let mut out = Vec::with_capacity(data.len());
    for v in data {
        out.push(*v);
    }
    out
}

/// 基底アクションつきエンティティアクション。
#[derive(Debug, PartialEq)]
pub struct EntityActionRecord<'a> {
    /// ユーザーデータ（基底へ渡した値）。
    pub user_data: Option<usize>,
    /// エンティティ参照。
    pub entity: Option<&'a mut RefAction>,
    /// テーブル差し替え済みか。
    pub table_set: bool,
}

/// 参照アクション（生成時に呼ばれる加算シームの観測用）。
#[derive(Debug, PartialEq)]
pub struct RefAction {
    /// 加算シームが呼ばれた回数。
    pub add_calls: i32,
}

/// エンティティアクションを生成する: 基底へユーザーデータを渡し、テーブルを設定し、
/// エンティティを保持し、エンティティがあればその加算シームを呼ぶ。
pub fn new_entity_action<'a>(entity: Option<&'a mut RefAction>, user_data: Option<usize>) -> EntityActionRecord<'a> {
    let mut record = EntityActionRecord { user_data, entity: None, table_set: true };
    if let Some(e) = entity {
        e.add_calls += 1;
        record.entity = Some(e);
    }
    record
}

/// ハンドル対（2 つのハンドルと予備値）。
#[derive(Debug, PartialEq)]
pub struct HandlePair {
    /// ハンドルその 1。
    pub first: usize,
    /// ハンドルその 2。
    pub second: usize,
    /// 予備値。
    pub spare: u32,
}

/// ハンドル対を解放する: 第 1 ハンドルが 0 でなければ両ハンドルを順に解放シームへ渡し、
/// 最後に 3 フィールド全てを 0 にする。
pub fn release_handle_pair(pair: &mut HandlePair, release: &mut dyn FnMut(usize)) {
    if pair.first != 0 {
        release(pair.first);
        release(pair.second);
    }
    pair.first = 0;
    pair.second = 0;
    pair.spare = 0;
}

/// 基底へ 2 整数を渡して生成するレコード（基底初期化の観測用）。
#[derive(Debug, PartialEq)]
pub struct BasePairRecord {
    /// 基底へ渡した第 1 値。
    pub base_a: i32,
    /// 基底へ渡した第 2 値。
    pub base_b: i32,
    /// 自分のベクトル（ゼロ初期化）。
    pub vec: Vec4,
}

/// 2 整数を基底へそのまま渡して生成する。
pub fn new_base_pair_record(a: i32, b: i32) -> BasePairRecord {
    BasePairRecord { base_a: a, base_b: b, vec: [0.0; 4] }
}

/// 既定値へ戻す対象レコード。
#[derive(Debug, PartialEq)]
pub struct ResettableRecord {
    /// 16 ビット値（リセットで 0）。
    pub short_value: u16,
    /// 整数その 1（リセットで 0）。
    pub value_b: i32,
    /// 整数その 2（リセットで 1）。
    pub value_a: i32,
    /// 整数その 3（リセットで 0）。
    pub value_c: i32,
}

/// レコードを既定値へ戻す: 短い値→整数その 1→整数その 2（=1）→整数その 3 の順。
pub fn reset_record(record: &mut ResettableRecord) {
    record.short_value = 0;
    record.value_b = 0;
    record.value_a = 1;
    record.value_c = 0;
}

/// ノード保持者: ノードがあれば、種別が 10 のときと 8 のときに内側の第 2 仮想処理を呼ぶ。
pub fn invoke_typed_node(node_type: Option<i32>, invoke_second: &mut dyn FnMut()) {
    if let Some(t) = node_type {
        if t == 10 {
            invoke_second();
        }
        if t == 8 {
            invoke_second();
        }
    }
}

/// 小さな固定オブジェクトの生成記録。
#[derive(Debug, PartialEq)]
pub struct SmallObjectRecord {
    /// 確保サイズ（常に 20）。
    pub size: u16,
    /// 参照数（常に 1）。
    pub refs: u16,
    /// テーブル差し替え済みか。
    pub table_set: bool,
    /// メンバ初期化が呼ばれたか。
    pub member_initialized: bool,
}

/// 20 バイト・タグ 21 で確保するシームを使い、小さなオブジェクトを生成する。
pub fn create_small_object(alloc: &mut dyn FnMut(u32, u32) -> (), init_member: &mut dyn FnMut()) -> SmallObjectRecord {
    alloc(20, 21);
    let mut record = SmallObjectRecord { size: 20, refs: 1, table_set: true, member_initialized: false };
    init_member();
    record.member_initialized = true;
    record
}

/// 基底エンティティアクションを継ぐレコード（基底部分はシーム）。
#[derive(Debug, PartialEq)]
pub struct DerivedActionRecord {
    /// 基底へ渡した第 1 値。
    pub base_a: i32,
    /// 基底へ渡したフラグ。
    pub base_flag: i32,
    /// 第 1 スカラー。
    pub scalar_a: f32,
    /// 第 2 スカラー。
    pub scalar_b: f32,
    /// フラグバイト（初期化で 0）。
    pub flag: u8,
    /// 第 1 ベクトル。
    pub first_vec: Vec4,
    /// 第 2 ベクトル。
    pub second_vec: Vec4,
    /// 第 3 ベクトル（ゼロ初期化）。
    pub third_vec: Vec4,
    /// テーブル差し替え済みか。
    pub table_set: bool,
}

/// アクションを生成する: 基底を (a, f) で初期化し、第 1 スカラー→テーブル→
/// 第 2 スカラー→フラグ 0 の順に設定し、両ベクトルをコピーし、第 3 ベクトルを 0 にする。
pub fn init_derived_action(a: i32, b: Vec4, c: Vec4, d: f32, e: f32, f: i32) -> DerivedActionRecord {
    DerivedActionRecord { base_a: a, base_flag: f, scalar_a: d, scalar_b: e, flag: 0, first_vec: b, second_vec: c, third_vec: [0.0; 4], table_set: true }
}

/// 有効数つきヘッダを持つ所有者レコード。
#[derive(Debug, PartialEq)]
pub struct CountedOwner {
    /// ヘッダのフラグ値（引数の有効値がそのまま入る）。
    pub header_flags: u32,
    /// ヘッダの参照数（初期化で 1）。
    pub header_refs: u16,
    /// 配列の要素数。
    pub array_len: usize,
    /// 配列がリサイズされたか。
    pub resized: bool,
}

/// 所有者を生成する: ヘッダへ有効値を渡し、有効値が 0 でなければ
/// ソースの個数分だけ配列をリサイズする（リサイズはシーム）。
pub fn init_counted_owner(enabled: u32, source_count: &mut dyn FnMut() -> i32, resize: &mut dyn FnMut(i32)) -> CountedOwner {
    let mut owner = CountedOwner { header_flags: enabled, header_refs: 1, array_len: 0, resized: false };
    if enabled != 0 {
        let n = source_count();
        resize(n);
        owner.array_len = n as usize;
        owner.resized = true;
    }
    owner
}
