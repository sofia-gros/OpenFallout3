//! 球・箱／球・カプセル／多球・三角形／高さ場エージェントの転送と判定の下書き。
//!
//! 共通方針: 呼び先が未移植のものは名前つきシーム（クロージャ）として受け取り、
//! 本モジュール側では引数の入れ替え・構造体の組み立て・条件判定の順序だけを担う。

/// インデックス付きコールバックを持つ所有者（値が無効番のときは何もしない）。
pub struct IndexedSlotOwner<'a> {
    /// スロット番号（無効番は 0xFFFF）。
    pub slot_index: u16,
    /// 番号と引数を受け取るシーム。
    pub invoke: &'a mut dyn FnMut(u16, i32),
    /// 終了時に引数 1 で呼ばれるシーム。
    pub finish: &'a mut dyn FnMut(i32),
}

/// スロットが有効なら呼び出し、続けて終了シームを呼ぶ。
pub fn dispatch_indexed_slot(owner: &mut IndexedSlotOwner<'_>, arg: i32) {
    if owner.slot_index != 0xFFFF {
        (owner.invoke)(owner.slot_index, arg);
    }
    (owner.finish)(1);
}

/// CPU 呼び出し用に組み立てるデータ。
#[derive(Debug, PartialEq)]
pub struct CpuCallData<Bound, Descriptor> {
    /// 第 4 引数の値。
    pub value: u32,
    /// 呼び出し側が与える束縛値（シーム）。
    pub bound: Bound,
    /// 呼び出し側が与える記述子（シーム）。
    pub descriptor: Descriptor,
}

/// 引数を入れ替えて転送し、値・束縛値・記述子を詰めたデータを渡す。
pub fn forward_with_cpu_call_data<A, B, Bound, Descriptor>(
    first: A,
    second: B,
    third: u32,
    fourth: u32,
    bound: Bound,
    descriptor: Descriptor,
    forward: &mut dyn FnMut(B, A, u32, &CpuCallData<Bound, Descriptor>),
) {
    let data = CpuCallData { value: fourth, bound, descriptor };
    forward(second, first, third, &data);
}

/// 対称ディスパッチ用のコレクタ。
#[derive(Debug, PartialEq)]
pub struct FlipCollector<Bound> {
    /// 呼び出し側が与える束縛値（シーム）。
    pub bound: Bound,
    /// 第 4 引数。
    pub value: i32,
}

/// 引数を入れ替えて転送し、束縛値と第 4 引数を詰めたコレクタを渡す。
pub fn flip_and_dispatch<A, B, Bound>(
    arg1: A,
    arg2: B,
    arg3: i32,
    arg4: i32,
    bound: Bound,
    forward: &mut dyn FnMut(B, A, i32, &FlipCollector<Bound>),
) {
    let collector = FlipCollector { bound, value: arg4 };
    forward(arg2, arg1, arg3, &collector);
}

/// フィルタ付きコレクタで引数を入れ替えて転送する。
pub fn collect_filtered_events<A, B, Input>(
    a: A,
    b: B,
    input: Input,
    filter: i32,
    forward: &mut dyn FnMut(B, A, Input, i32),
) {
    forward(b, a, input, filter);
}

/// タグ付きディスパッチ記述子。
#[derive(Debug, PartialEq)]
pub struct DispatchDescriptor<Table> {
    /// 値。
    pub value: u32,
    /// 反転フラグ（この経路では常に false）。
    pub flipped: bool,
    /// テーブル（シーム）。
    pub table: Table,
}

/// 球・カプセル用の転送: 値を詰め、フラグ 0、文字列参照（シーム）を添えて転送する。
pub fn dispatch_sphere_capsule_tagged<A, B, Table>(
    a0: A,
    a1: B,
    a2: u32,
    value: u32,
    table: Table,
    forward: &mut dyn FnMut(B, A, u32, &DispatchDescriptor<Table>),
) {
    let d = DispatchDescriptor { value, flipped: false, table };
    forward(a1, a0, a2, &d);
}

/// 何もしないインライン呼び出し（引数を評価するだけ）。
pub fn noop_inline_call(value: i32) {
    let _ = value;
}

/// 球・カプセル衝突判定の入力。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphereCapsuleInput {
    /// 球の中心。
    pub sphere_center: [f32; 3],
    /// カプセルの両端（変換済み）。
    pub capsule_ends: [[f32; 3]; 2],
    /// 球の半径。
    pub sphere_radius: f32,
    /// カプセルの半径。
    pub capsule_radius: f32,
}

/// 線分上の最近点を求めるシームを使って球・カプセルの重なりを判定する。
/// 半径和の二乗より距離二乗が小さいときだけペア追加シームを呼ぶ。
pub fn sphere_capsule_collide(
    input: &SphereCapsuleInput,
    closest_point_on_segment: &dyn Fn([f32; 3], [f32; 3], [f32; 3]) -> [f32; 3],
    add_pair: &mut dyn FnMut(),
) {
    let point = closest_point_on_segment(input.sphere_center, input.capsule_ends[0], input.capsule_ends[1]);
    let diff = [
        point[0] - input.sphere_center[0],
        point[1] - input.sphere_center[1],
        point[2] - input.sphere_center[2],
    ];
    let dist_sq = diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2];
    let radius_sum = input.sphere_radius + input.capsule_radius;
    if dist_sq < radius_sum * radius_sum {
        add_pair();
    }
}

/// ディスパッチャ転送用の記述子（タグ・反転なし・テーブル）。
#[derive(Debug, PartialEq)]
pub struct BodyPairDescriptor<Table> {
    /// タグ。
    pub tag: u32,
    /// 反転フラグ。
    pub flipped: bool,
    /// テーブル（シーム）。
    pub table: Table,
}

/// 本体ペアを入れ替えて転送する。
pub fn dispatch_body_pair<A, B, Input, Table>(
    body_a: A,
    body_b: B,
    input: Input,
    tag: u32,
    table: Table,
    forward: &mut dyn FnMut(B, A, Input, &BodyPairDescriptor<Table>),
) {
    let d = BodyPairDescriptor { tag, flipped: false, table };
    forward(body_b, body_a, input, &d);
}

/// 8 個のスロットを持つ多球所有者。
pub struct MultiSphereOwner<'a> {
    /// スロット番号列（長さ 8）。
    pub slots: [u16; 8],
    /// 番号と引数を受け取るシーム。
    pub invoke: &'a mut dyn FnMut(u16, i32),
    /// 自身を破棄するシーム（引数 1）。
    pub destroy: &'a mut dyn FnMut(i32),
    /// 自身が有効かどうか。
    pub present: bool,
}

/// スロットを順に走査して有効なものを呼び、最後に破棄シームを呼ぶ。
pub fn notify_multi_sphere_slots(owner: &mut MultiSphereOwner<'_>, arg: i32) {
    for slot in owner.slots {
        if slot != 0xFFFF {
            (owner.invoke)(slot, arg);
        }
    }
    if owner.present {
        (owner.destroy)(1);
    }
}

/// コールバック状態。
#[derive(Debug, PartialEq)]
pub struct CallbackState<Context, Table> {
    /// 文脈。
    pub context: Context,
    /// 完了フラグ（初期値は false）。
    pub completed: bool,
    /// テーブル（シーム）。
    pub table: Table,
}

/// 文脈を詰めたコールバック状態で引数を入れ替えて転送する。
pub fn forward_with_callback_state<A, B, Context, Table>(
    first: A,
    second: B,
    third: u32,
    context: Context,
    table: Table,
    forward: &mut dyn FnMut(B, A, u32, &CallbackState<Context, Table>),
) {
    let state = CallbackState { context, completed: false, table };
    forward(second, first, third, &state);
}

/// 反転コレクタ（テーブル・束縛値・値の 3 フィールド版）。
#[derive(Debug, PartialEq)]
pub struct FlipCollectorWithTable<Table, Bound> {
    /// テーブル（シーム）。
    pub table: Table,
    /// 束縛値（シーム）。
    pub bound: Bound,
    /// 値。
    pub value: i32,
}

/// 3 フィールド版の反転転送。
pub fn flip_and_dispatch_with_table<A, B, Table, Bound>(
    a1: A,
    a2: B,
    a3: i32,
    a4: i32,
    table: Table,
    bound: Bound,
    forward: &mut dyn FnMut(B, A, i32, &FlipCollectorWithTable<Table, Bound>),
) {
    let local = FlipCollectorWithTable { table, bound, value: a4 };
    forward(a2, a1, a3, &local);
}

/// 高さ場の所有者: コールバックがあれば有効スロットを順に通知し、最後に消去する。
pub struct HeightfieldOwner<'a> {
    /// コールバックがあるかどうか。
    pub has_callback: bool,
    /// インデックス列。
    pub indices: Vec<u16>,
    /// 通知シーム。
    pub invoke: &'a mut dyn FnMut(u16, i32),
    /// 消去シーム（引数 1）。
    pub clear: &'a mut dyn FnMut(i32),
}

/// 通知して消去する。
pub fn notify_and_clear(owner: &mut HeightfieldOwner<'_>, value: i32) {
    if owner.has_callback {
        for item in owner.indices.clone() {
            if item != 0xFFFF {
                (owner.invoke)(item, value);
            }
        }
    }
    (owner.clear)(1);
}

/// 5 引数をそのまま転送する。
pub fn forward_five<A, B, C, D, E>(
    a: A,
    b: B,
    c: C,
    d: D,
    e: E,
    forward: &mut dyn FnMut(A, B, C, D, E),
) {
    forward(a, b, c, d, e);
}

/// 高さ場用コレクタ（フラグ 0・値・テーブル）。
#[derive(Debug, PartialEq)]
pub struct HeightfieldCollector<Table> {
    /// フラグ（初期値は false）。
    pub flag: bool,
    /// 値。
    pub value: i32,
    /// テーブル（シーム）。
    pub table: Table,
}

/// 高さ場コレクタで引数を入れ替えて転送する。
pub fn forward_heightfield_collector<A, B, Table>(
    a1: A,
    a2: B,
    a3: i32,
    a4: i32,
    table: Table,
    forward: &mut dyn FnMut(B, A, i32, &HeightfieldCollector<Table>),
) {
    let local = HeightfieldCollector { flag: false, value: a4, table };
    forward(a2, a1, a3, &local);
}

/// データ値を保持するコレクタで引数を入れ替えて転送する。
pub fn forward_heightfield_data_collector<A, B>(
    a1: A,
    a2: B,
    a3: i32,
    data: i32,
    forward: &mut dyn FnMut(B, A, i32, i32),
) {
    forward(a2, a1, a3, data);
}
