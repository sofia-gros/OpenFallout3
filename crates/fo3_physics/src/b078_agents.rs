//! 衝突エージェント登録・生成ファクトリの下書き。
//!
//! 登録先と割り当ては名前つきシームとして表し、登録する関数集合・型番号対・
//! フラグの順序と、生成時の分岐（引数の入れ替えを含む）は本モジュールで担う。

/// エージェント関数集合（各要素は未移植関数の名前つきシーム識別子）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgentFunctionSet {
    /// 生成関数シーム。
    pub create: &'static str,
    /// 侵入取得関数シーム。
    pub penetrations: &'static str,
    /// 最近接点関数シーム。
    pub closest_points: &'static str,
    /// 線形キャスト関数シーム。
    pub linear_cast: &'static str,
    /// 反転フラグ。
    pub flipped: bool,
    /// 予測フラグ。
    pub predictive: bool,
}

/// 変換エントリ（変換・生成・複写・破棄と有効／対応フラグ）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConversionEntry {
    /// 変換関数シーム。
    pub convert: &'static str,
    /// 生成関数シーム。
    pub create: &'static str,
    /// 複写関数シーム。
    pub copy: &'static str,
    /// 破棄関数シーム。
    pub destroy: &'static str,
    /// 有効フラグ。
    pub enabled: bool,
    /// 対応フラグ。
    pub supported: bool,
}

/// 登録シームへ関数集合を 1 件渡すための記録型。
pub type RegisterAgent<'a> = &'a mut dyn FnMut(AgentFunctionSet, i32, i32);
/// 変換登録シーム。
pub type RegisterConversion<'a> = &'a mut dyn FnMut(ConversionEntry, i32, i32);

/// 登録その 1: 3 組を順に登録する（11×1 反転あり、1×11 反転なし、11×11 反転なし）。
pub fn register_agents_set_a(register: RegisterAgent<'_>) {
    let mut f = AgentFunctionSet { create: "create_bv_tree_stream_symmetric", penetrations: "pen_bv_tree_stream", closest_points: "closest_bv_tree_stream", linear_cast: "cast_bv_tree_stream_early", flipped: true, predictive: true };
    register(f, 11, 1);
    f.create = "create_alloc64_forward";
    f.penetrations = "pen_shared_a";
    f.closest_points = "closest_shared_a";
    f.linear_cast = "cast_shared_a";
    f.flipped = false;
    f.predictive = true;
    register(f, 1, 11);
    f.create = "create_priority_factory";
    register(f, 11, 11);
}

/// 登録その 2: 2 組を順に登録する（9×1 反転あり、1×9 反転なし）。
pub fn register_agents_set_b(register: RegisterAgent<'_>) {
    let mut f = AgentFunctionSet { create: "create_bv_tree_stream_symmetric", penetrations: "pen_bv_tree_stream", closest_points: "closest_bv_tree_stream", linear_cast: "cast_bv_tree_stream_late", flipped: true, predictive: true };
    register(f, 9, 1);
    f.create = "create_alloc64_forward";
    f.penetrations = "pen_shared_a";
    f.closest_points = "closest_shared_a";
    f.linear_cast = "cast_shared_b";
    f.flipped = false;
    f.predictive = true;
    register(f, 1, 9);
}

/// 登録その 3: レジストリへ 2 組を登録する（9×23 反転あり、23×9 反転なし）。
pub fn register_agents_set_c(register: RegisterAgent<'_>) {
    let mut f = AgentFunctionSet { create: "create_bv_tree_stream_symmetric", penetrations: "pen_bv_tree_stream", closest_points: "closest_bv_tree_stream", linear_cast: "cast_bv_tree_stream_late", flipped: true, predictive: true };
    register(f, 9, 23);
    f.create = "create_alloc64_forward";
    f.penetrations = "pen_shared_a";
    f.closest_points = "closest_shared_a";
    f.linear_cast = "cast_shared_b";
    f.flipped = false;
    f.predictive = true;
    register(f, 23, 9);
}

/// 登録その 4: 変換エントリを 2 組登録する（9×21 有効、21×9 無効、共に対応あり）。
pub fn register_conversions_set_a(register: RegisterConversion<'_>) {
    let mut e = ConversionEntry { convert: "convert_forward_a", create: "pen_bv_tree_stream", copy: "closest_bv_tree_stream", destroy: "cast_bv_tree_stream_late", enabled: true, supported: true };
    register(e, 9, 21);
    e.convert = "convert_backward_a";
    e.create = "pen_shared_a";
    e.copy = "closest_shared_a";
    e.destroy = "cast_shared_b";
    e.enabled = false;
    e.supported = true;
    register(e, 21, 9);
}

/// 登録その 5: 変換エントリを 2 組登録する（24×25 有効、25×24 無効、共に対応あり）。
pub fn register_conversions_set_b(register: RegisterConversion<'_>) {
    let mut e = ConversionEntry { convert: "create_symmetric_heightfield", create: "create_heightfield_child_a", copy: "copy_heightfield_child_a", destroy: "destroy_heightfield_child_a", enabled: true, supported: true };
    register(e, 24, 25);
    e.convert = "create_alloc24_heightfield_owner";
    e.create = "create_heightfield_child_b";
    e.copy = "copy_heightfield_child_b";
    e.destroy = "destroy_heightfield_child_b";
    e.enabled = false;
    e.supported = true;
    register(e, 25, 24);
}

/// 登録その 6: 3 組を順に登録する（21×1 反転あり、1×21 反転なし、21×21 反転なし）。
pub fn register_agents_set_d(register: RegisterAgent<'_>) {
    let mut f = AgentFunctionSet { create: "create_box_box", penetrations: "pen_box_box_a", closest_points: "closest_box_box", linear_cast: "cast_box_box", flipped: true, predictive: true };
    register(f, 21, 1);
    f.create = "create_classified_box";
    f.penetrations = "pen_box_shared";
    f.closest_points = "closest_box_shared";
    f.linear_cast = "cast_box_shared";
    f.flipped = false;
    f.predictive = true;
    register(f, 1, 21);
    f.create = "create_classified_box_node";
    register(f, 21, 21);
}

/// 確保して初期化する共通手順の記録。
#[derive(Debug, PartialEq)]
pub struct AllocInitRecord {
    /// 確保サイズ。
    pub size: i32,
    /// 確保タグ（常に 0x1f）。
    pub tag: i32,
    /// 記録されたサイズ値。
    pub recorded_size: i32,
    /// 初期化へ渡した引数列。
    pub init_args: Vec<i32>,
    /// 追加のテーブル差し替えが行われたか。
    pub table_overridden: bool,
}

/// 確保シームと初期化シームを使って 64 バイト級オブジェクトを作る（第 4 引数だけを初期化へ渡す型）。
pub fn create_alloc64_init_last(alloc: &mut dyn FnMut(i32, i32), init: &mut dyn FnMut(i32), d: i32) -> AllocInitRecord {
    alloc(0x40, 0x1f);
    init(d);
    AllocInitRecord { size: 0x40, tag: 0x1f, recorded_size: 0x40, init_args: vec![d], table_overridden: false }
}

/// 64 バイト確保→サイズ記録→第 4 引数で初期化→テーブル上書き、の順で作る。
pub fn create_alloc64_with_table(alloc: &mut dyn FnMut(i32, i32), init: &mut dyn FnMut(i32), d: i32) -> AllocInitRecord {
    alloc(0x40, 0x1f);
    init(d);
    AllocInitRecord { size: 0x40, tag: 0x1f, recorded_size: 0x40, init_args: vec![d], table_overridden: true }
}

/// 64 バイト確保→サイズ記録→4 引数で初期化し、その戻りをそのまま返す型。
/// サイズ記録は、確保した先頭領域へサイズ値を書き込むシームとして表す。
pub fn create_alloc64_forward4(alloc: &mut dyn FnMut(i32, i32), record_size: &mut dyn FnMut(i32), init: &mut dyn FnMut(i32, i32, i32, i32) -> i32, args: [i32; 4]) -> i32 {
    alloc(0x40, 0x1f);
    record_size(0x40);
    init(args[0], args[1], args[2], args[3])
}

/// 24 バイト確保→サイズ記録→4 引数で初期化し、その戻りをそのまま返す型。
pub fn create_alloc24_forward4(alloc: &mut dyn FnMut(i32, i32), record_size: &mut dyn FnMut(i32), init: &mut dyn FnMut(i32, i32, i32, i32) -> i32, args: [i32; 4]) -> i32 {
    alloc(0x18, 0x1f);
    record_size(0x18);
    init(args[0], args[1], args[2], args[3])
}

/// 28 バイト確保→サイズ記録→4 引数で初期化し、その戻りをそのまま返す型。
pub fn create_alloc28_forward4(alloc: &mut dyn FnMut(i32, i32), record_size: &mut dyn FnMut(i32), init: &mut dyn FnMut(i32, i32, i32, i32) -> i32, args: [i32; 4]) -> i32 {
    alloc(0x1c, 0x1f);
    record_size(0x1c);
    init(args[0], args[1], args[2], args[3])
}

/// 64 バイト確保→サイズ記録→第 4 引数で初期化する（戻り値なし型）。
pub fn create_alloc64_init_last_only(alloc: &mut dyn FnMut(i32, i32), record_size: &mut dyn FnMut(i32), init: &mut dyn FnMut(i32), d: i32) {
    alloc(0x40, 0x1f);
    record_size(0x40);
    init(d);
}

/// 対称エージェント生成: 2 つのボディを入れ替えて内側エージェントへ渡す。
pub fn create_symmetric_agent<A: Copy>(body_a: A, body_b: A, forward: &mut dyn FnMut(A, A)) {
    forward(body_b, body_a);
}

/// 対称高さ場エージェント生成: サイズ 24・タグ 31 で確保し、確保先へ
/// サイズ値 24 を書き込んでから、2 つのボディを入れ替えたうえで入力と
/// マネージャも添えて内側エージェントを構築し、構築したものを返す。
pub fn create_symmetric_heightfield_agent<A: Copy, I: Copy, M: Copy, R>(body_a: A, body_b: A, input: I, manager: M, allocate: &mut dyn FnMut(i32, i32), store_size: &mut dyn FnMut(i32), forward: &mut dyn FnMut(A, A, I, M) -> R) -> R {
    allocate(24, 31);
    store_size(24);
    forward(body_b, body_a, input, manager)
}

/// 優先度比較ファクトリの結果種別。
#[derive(Debug, PartialEq)]
pub enum PriorityFactoryResult {
    /// 基底型（先行側の優先度が小さい場合）。
    Base,
    /// 派生型（それ以外）。
    Derived,
}

/// 先行エントリの優先度が後続より小さければ基底、そうでなければ派生を選ぶ。
pub fn choose_by_priority(priority_a: i32, priority_b: i32) -> PriorityFactoryResult {
    if priority_a < priority_b {
        return PriorityFactoryResult::Base;
    }
    PriorityFactoryResult::Derived
}

/// 浮動小数比較ファクトリの結果種別。
#[derive(Debug, PartialEq)]
pub enum FloatFactoryResult {
    /// 基底型（第 1 側の値が小さい場合）。
    Base,
    /// 派生型（それ以外）。
    Derived,
}

/// 第 1 所有者の内部値が第 2 所有者より小さければ基底、そうでなければ派生を選ぶ。
pub fn choose_by_float_value(value_a: f32, value_b: f32) -> FloatFactoryResult {
    if value_a < value_b {
        return FloatFactoryResult::Base;
    }
    FloatFactoryResult::Derived
}

/// 引数を入れ替えて派生型を作るファクトリ（(b, a, c, d) の順で渡す）。
pub fn create_derived_swapped(args: [i32; 4], create: &mut dyn FnMut(i32, i32, i32, i32)) {
    create(args[1], args[0], args[2], args[3]);
}

/// 子形状リスト処理: 有効な子だけを集めたヒット列（末尾は 0xffffffff）を作り、
/// 処理シームへ渡し、エージェントデータ先頭から 0x10 進んだ位置を返す。
pub fn process_child_hit_list(child_enabled: &[bool], process: &mut dyn FnMut(&[u32])) -> usize {
    let size = child_enabled.len();
    let mut hit_list: Vec<u32> = Vec::with_capacity(size + 1);
    for (i, &enabled) in child_enabled.iter().enumerate() {
        if enabled {
            hit_list.push(i as u32);
        }
    }
    hit_list.push(0xffff_ffff);
    process(&hit_list);
    0x10
}

/// 分類ファクトリ（その 1）の結果。
#[derive(Debug, PartialEq)]
pub enum ClassifiedCreate {
    /// 0x90 サイズ、第 1 形 (a1, a2, holder, a4)。
    Obj90([i32; 4]),
    /// 0x38 サイズ、引数を入れ替えた形 (a2, a1, holder, a4)。
    Der38Swapped([i32; 4]),
    /// 0x80 サイズ、(a1, a2, a4) の形。
    Der80([i32; 3]),
    /// 0x38 サイズ、末尾 0 の形 (a2, a1, holder, 0)。
    Der38Default([i32; 4]),
    /// 生成なし。
    None,
}

/// 分類ファクトリその 1: 第 4 引数が 0 なら既定生成、そうでなければ
/// 分類シーム（引数を入れ替えて呼ぶ）の結果で分岐する。
pub fn create_classified_a(a1: i32, a2: i32, holder: i32, a4: i32, classify: &mut dyn FnMut(i32, i32, i32) -> i32) -> ClassifiedCreate {
    if a4 != 0 {
        match classify(a2, a1, holder) {
            0 => return ClassifiedCreate::Obj90([a1, a2, holder, a4]),
            1 => return ClassifiedCreate::Der38Swapped([a2, a1, holder, a4]),
            2 => return ClassifiedCreate::Der80([a1, a2, a4]),
            _ => return ClassifiedCreate::None,
        }
    }
    ClassifiedCreate::Der38Default([a2, a1, holder, 0])
}

/// 分類ファクトリ（その 2）の結果。
#[derive(Debug, PartialEq)]
pub enum ClassifiedCreateNode {
    /// 0x90 サイズ、入れ替え形 (a2, a1, holder, a4)、仮想差し替えあり。
    Obj90Swapped { args: [i32; 4], vtable_set: bool },
    /// 0x38 サイズ、そのまま形 (a1, a2, holder, a4)。
    Obj38 { args: [i32; 4], vtable_set: bool },
    /// 0x90 サイズ、そのまま形 (a1, a2, holder, a4)。
    Obj90 { args: [i32; 4], vtable_set: bool },
    /// 0x38 サイズ、入れ替え形 (a2, a1, holder, a4)、仮想差し替えあり。
    Obj38Swapped { args: [i32; 4], vtable_set: bool },
    /// 0x80 サイズ、(a1, a2, a4) の形、仮想差し替えあり。
    Obj80 { args: [i32; 3], vtable_set: bool },
    /// 0x38 サイズ、末尾 0 の形 (a1, a2, holder, 0)。
    Obj38Default([i32; 4]),
    /// 生成なし。
    None,
}

/// 分類ファクトリその 2: 第 4 引数が 0 なら既定生成、そうでなければ分類し、
/// 結果 2 の場合は引数を戻して再分類してから分岐する。
pub fn create_classified_b(a1: i32, a2: i32, holder: i32, a4: i32, classify: &mut dyn FnMut(i32, i32, i32) -> i32) -> ClassifiedCreateNode {
    if a4 != 0 {
        match classify(a1, a2, holder) {
            0 => return ClassifiedCreateNode::Obj90Swapped { args: [a2, a1, holder, a4], vtable_set: true },
            1 => return ClassifiedCreateNode::Obj38 { args: [a1, a2, holder, a4], vtable_set: false },
            2 => match classify(a2, a1, holder) {
                0 => return ClassifiedCreateNode::Obj90 { args: [a1, a2, holder, a4], vtable_set: false },
                1 => return ClassifiedCreateNode::Obj38Swapped { args: [a2, a1, holder, a4], vtable_set: true },
                2 => return ClassifiedCreateNode::Obj80 { args: [a1, a2, a4], vtable_set: true },
                _ => return ClassifiedCreateNode::None,
            },
            _ => return ClassifiedCreateNode::None,
        }
    }
    ClassifiedCreateNode::Obj38Default([a1, a2, holder, 0])
}

/// 生成器の入力（形状と種別を持つ）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreatorInput {
    /// 種別。
    pub kind: i32,
    /// 形状の内側識別子。
    pub inner: i32,
}

/// 生成器が作るレコード。
#[derive(Debug, PartialEq)]
pub struct CreatedFromCreator {
    /// 子（第 1 入力の形状の内側）。
    pub child: i32,
    /// ユーザー値（生成器の保持値）。
    pub user: i32,
    /// 生成器からコピーする 4 浮動小数。
    pub floats: [f32; 4],
}

/// 生成器による生成: 第 1 入力の種別が 2 でなければ生成なし、
/// 第 2 入力の種別が 0 でなければ生成なし。そうでなければ
/// 子とユーザー値で作り、生成器の 4 浮動小数を順にコピーする。
pub fn create_from_creator(a: CreatorInput, b: CreatorInput, creator_user: i32, creator_floats: [f32; 4]) -> Option<CreatedFromCreator> {
    if a.kind != 2 {
        return None;
    }
    let kind_b = b.kind;
    if kind_b != 0 {
        return None;
    }
    Some(CreatedFromCreator { child: a.inner, user: creator_user, floats: creator_floats })
}
