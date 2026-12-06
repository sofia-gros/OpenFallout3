//! 変換形状コリジョンエージェント関連の下書きモジュール。
//!
//! 変換行列の合成で子ボディを組み立て、ディスパッチャ表引きで処理を振り分ける
//! 一連の転送処理を着地させる。行列合成そのものと最終ディスパッチ先は
//! 名前つきシーム（クロージャ）として明示する。

/// 変換（平行移動＋回転を保持する抽象値。合成はシーム側で行う）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transform {
    /// 16 要素の行列表現。
    pub elements: [f32; 16],
}

/// 形状の抽象表現。
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// 形状種別。
    pub shape_type: u32,
    /// 内包する子形状（変換形状の場合）。
    pub child: Option<Box<Shape>>,
    /// 形状自身の変換。
    pub transform: Transform,
}

/// コリジョンボディの抽象表現。
#[derive(Debug, Clone, PartialEq)]
pub struct CdBody {
    /// 親ボディの識別子（0 = なしを表す用途では使わず、Option で保持）。
    pub parent: Option<usize>,
    /// モーション変換。
    pub motion: Transform,
    /// 形状。
    pub shape: Shape,
    /// 形状キー。
    pub shape_key: u32,
}

/// 変換合成シームの型（2 変換を合成して 1 変換を返す）。
pub type ComposeFn<'a> = &'a dyn Fn(&Transform, &Transform) -> Transform;

/// 子ボディを組み立てる共通手順。親のモーション変換と形状変換を合成し、
/// 親・変換・子形状・キー 0 を設定する。
pub fn build_child_body(parent_id: usize, parent_motion: &Transform, parent_shape: &Shape, compose: ComposeFn) -> CdBody {
    let composed = compose(parent_motion, &parent_shape.transform);
    CdBody {
        parent: Some(parent_id),
        motion: composed,
        shape: parent_shape.child.as_ref().expect("変換形状には子形状がある").as_ref().clone(),
        shape_key: 0,
    }
}

/// コレクタを構築して変換形状コリジョン処理へ渡す。引数順は (第2, 第1, 第3, コレクタ)。
pub fn run_collector<C, M: FnOnce(i32) -> C, P: FnOnce(i32, i32, i32, &C)>(arg_a: i32, arg_b: i32, arg_c: i32, data: i32, make: M, process: P) {
    let collector = make(data);
    process(arg_b, arg_a, arg_c, &collector);
}

/// 前方転送 1: 保持先の操作を呼んだ後に破棄操作（引数 1）を呼ぶ。
pub fn forward_then_dispose(arg: u32, invoke: &mut dyn FnMut(u32), dispose: &mut dyn FnMut(i32)) {
    invoke(arg);
    dispose(1);
}

/// 前方転送 2: 保持先へ点除去をそのまま転送する。
pub fn forward_remove_point<Ctx>(target: &mut dyn FnMut(&Ctx), input: &Ctx) {
    target(input);
}

/// 前方転送 3: 保持先の処理を呼び、戻り値をそのまま返す。
pub fn forward_to_target(a: f32, b: f32, c: i32, target: &mut dyn FnMut(f32, f32, i32) -> i32) -> i32 {
    target(a, b, c)
}

/// 前方転送 4: 整数引数を保持先へそのまま転送する。
pub fn forward_int(arg: i32, target: &mut dyn FnMut(i32)) {
    target(arg);
}

/// 前方転送 5: 引数なしで保持先のメソッド（テーブルスロット経由）を呼び、戻り値を返す。
pub fn forward_via_slot(get_method: &dyn Fn() -> Box<dyn Fn() -> i32>) -> i32 {
    let method = get_method();
    method()
}

/// ディスパッチヘッダ。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatchHeader {
    /// ユーザー値。
    pub user_value: i32,
    /// バイト数（常に 16）。
    pub byte_count: i32,
    /// 形式（常に 1）。
    pub format: i32,
    /// タグ値。
    pub tag: usize,
    /// ハンドラの戻り値。
    pub result: i32,
}

/// ヘッダを構築してハンドラをディスパッチする。
/// 種別表は状態領域の +0x5a0（フラグあり）または +0x1a0（フラグなし）から、
/// `(順序 << 5) + 部分番号` で引き、ハンドラ表は +0x9a0 起点で引く。
pub fn build_header_and_dispatch(
    state: &[u8],
    state_flag_present: bool,
    sequence: i32,
    sub_index: i32,
    value: i32,
    handler_table: &[&dyn Fn(i32) -> i32],
) -> DispatchHeader {
    let mut header = DispatchHeader { user_value: value, byte_count: 16, format: 1, tag: 0xe7f3f8, result: 0 };
    let table_base = if state_flag_present { 0x5a0 } else { 0x1a0 };
    let kind = state[table_base + ((sequence << 5) + sub_index) as usize] as usize;
    let _ = 0x9a0usize;
    header.result = handler_table[kind](value);
    header
}

/// キャスタ入力。
#[derive(Debug, Clone, PartialEq)]
pub struct CasterInput {
    /// 変換。
    pub transform: Transform,
    /// 対象識別子。
    pub source_id: usize,
    /// ボディ値 0x14。
    pub value14: i32,
    /// 常に 0 の値。
    pub zero: i32,
}

/// キャスタ処理。回転とボディ平行移動から変換を作り、入力を組み立てて処理シームへ渡す。
pub fn caster_process(source_id: usize, rotation: Transform, body_translation: [f32; 3], body_value14: i32, args: [i32; 4], process: &mut dyn FnMut(&CasterInput, i32, i32, i32, i32) -> i32) -> i32 {
    let mut xf = rotation;
    xf.elements[12] = body_translation[0];
    xf.elements[13] = body_translation[1];
    xf.elements[14] = body_translation[2];
    let input = CasterInput { transform: xf, source_id, value14: body_value14, zero: 0 };
    process(&input, args[0], args[1], args[2], args[3])
}

/// 最接近点ディスパッチ。子ボディを作り、エージェント種別表 `[子種別][相手種別]` で引き当てて呼ぶ。
pub fn dispatch_closest_points(parent_id: usize, body_a: &CdBody, body_b: &CdBody, agent_map: &[[u8; 256]; 256], compose: ComposeFn, get_closest: &mut dyn FnMut(u8, &CdBody, &CdBody)) {
    let child = build_child_body(parent_id, &body_a.motion, &body_a.shape, compose);
    let agent = agent_map[child.shape.shape_type as usize][body_b.shape.shape_type as usize];
    get_closest(agent, &child, body_b);
}

/// 変換最接近エージェント。子ボディを作り、保持エージェントへそのまま渡す。
pub fn transform_closest_points(parent_id: usize, body_a: &CdBody, body_b: &CdBody, compose: ComposeFn, agent: &mut dyn FnMut(&CdBody, &CdBody)) {
    let child = build_child_body(parent_id, &body_a.motion, &body_a.shape, compose);
    agent(&child, body_b);
}

/// フレーム形式の最接近ディスパッチ。表引き番号は `((子種別 + 13) << 5) + 相手種別`。
pub fn dispatch_closest_frame(parent_id: usize, body_a: &CdBody, body_b: &CdBody, table: &[u8], functions_f8: &[usize], compose: ComposeFn, call: &mut dyn FnMut(usize, &CdBody, &CdBody)) {
    let child = build_child_body(parent_id, &body_a.motion, &body_a.shape, compose);
    let index = ((child.shape.shape_type + 13) << 5) + body_b.shape.shape_type;
    let agent = table[index as usize];
    let function = functions_f8[agent as usize];
    call(function, &child, body_b);
}

/// ディスパッチデータ。
#[derive(Debug, Clone, PartialEq)]
pub struct DispatchData {
    /// 対象値 0x14（unk00）。
    pub value00: i32,
    /// 常に 0（unk04）。
    pub zero04: i32,
    /// 合成済み変換（unk08）。
    pub transform: Transform,
    /// 入力識別子（unk0c）。
    pub input_id: usize,
}

/// 所有者処理（戻り値なし版）。入力変換と対象変換を合成してディスパッチデータを組み立てる。
pub fn owner_dispatch(input_id: usize, input_transform: &Transform, object_transform: &Transform, object_value14: i32, args: [i32; 3], compose: ComposeFn, dispatch: &mut dyn FnMut(&DispatchData, i32, i32, i32)) {
    let temp = compose(input_transform, object_transform);
    let data = DispatchData { value00: object_value14, zero04: 0, transform: temp, input_id };
    dispatch(&data, args[0], args[1], args[2]);
}

/// 所有者処理（戻り値あり版）。組み立ては戻り値なし版と同一で、戻り値をそのまま返す。
pub fn owner_dispatch_ret(input_id: usize, input_transform: &Transform, object_transform: &Transform, object_value14: i32, args: [i32; 3], compose: ComposeFn, dispatch: &mut dyn FnMut(&DispatchData, i32, i32, i32) -> i32) -> i32 {
    let temp = compose(input_transform, object_transform);
    let data = DispatchData { value00: object_value14, zero04: 0, transform: temp, input_id };
    dispatch(&data, args[0], args[1], args[2])
}

/// 変換形状コリジョン処理本体。子ボディを作り、ディスパッチャの関数表引き結果を呼ぶ。
pub fn process_transform_shape_collision(parent_id: usize, first: &CdBody, second: &CdBody, compose: ComposeFn, get_function: &dyn Fn(u32, u32) -> Box<dyn Fn(&CdBody, &CdBody)>) {
    let child = build_child_body(parent_id, &first.motion, &first.shape, compose);
    let f = get_function(child.shape.shape_type, second.shape.shape_type);
    f(&child, second);
}

/// 変換エージェント生成。生成シームへ 2 ボディ・入力・管理者をそのまま渡す。
pub fn create_transform_agent<A>(body_a: usize, body_b: usize, input: usize, manager: usize, make: &dyn Fn(usize, usize, usize, usize) -> A) -> A {
    make(body_a, body_b, input, manager)
}

/// 変換の 16 ワードを作業領域へ段階的にコピーしてから本体へ書き戻す。
pub fn copy_transform_words(source: &[i32; 16]) -> [i32; 16] {
    let mut stage = [0i32; 16];
    for i in 0..16 {
        stage[i] = source[i];
    }
    let mut out = [0i32; 16];
    for i in 0..16 {
        out[i] = stage[i];
    }
    out
}

/// 対称エージェント反転コレクタ。局所コレクタ（固定値＋第 4 引数）を組み立て、引数を入れ替えて呼ぶ。
pub fn run_symmetric_flip_collector(arg1: usize, arg2: usize, arg3: i32, arg4: i32, fixed_value: usize, call: &mut dyn FnMut(usize, usize, i32, (usize, i32))) {
    let local = (fixed_value, arg4);
    call(arg2, arg1, arg3, local);
}

/// ラッパ転送。呼び出しデータ（値・固定境界・記述子）を組み立て、第 1／第 2 引数を入れ替えて呼ぶ。
pub fn wrapper_forward(first: usize, second: usize, third: u32, fourth: u32, bound: usize, descriptor: usize, call: &mut dyn FnMut(usize, usize, u32, (u32, usize, usize))) {
    let data = (fourth, bound, descriptor);
    call(second, first, third, data);
}

/// 検索オブジェクト転送。引数順を (第2, 第1, 第3, 第4) に入れ替えて呼び、戻り値を返す。
pub fn search_object_forward(arg0: u32, arg1: u32, arg2: u32, arg3: u32, target: &mut dyn FnMut(i32, i32, i32, i32) -> u32) -> i32 {
    target(arg1 as i32, arg0 as i32, arg2 as i32, arg3 as i32) as i32
}

/// 変換形状処理のモーション組み立て（部分着地）。
/// 親モーションと形状変換を合成し、追加ベクトル 2 本（unk40／unk50）をコピーする。
/// 残部の処理本体はシームへ合成済みモーションを渡す。
#[derive(Debug, Clone, PartialEq)]
pub struct MotionState {
    /// 合成済み変換。
    pub transform: Transform,
    /// 追加ベクトル 1。
    pub vec40: [f32; 4],
    /// 追加ベクトル 2。
    pub vec50: [f32; 4],
}

/// モーション状態を組み立てて残部シームへ渡す。
pub fn build_motion_state(body_motion: &Transform, shape_transform: &Transform, vec40: [f32; 4], vec50: [f32; 4], compose: ComposeFn, rest: &mut dyn FnMut(&MotionState)) {
    let composed = compose(body_motion, shape_transform);
    let ms = MotionState { transform: composed, vec40, vec50 };
    rest(&ms);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape_with_child() -> Shape {
        Shape { shape_type: 9, child: Some(Box::new(Shape { shape_type: 3, child: None, transform: Transform::default() })), transform: Transform { elements: [1.0; 16] } }
    }

    #[test]
    fn child_body_fields() {
        let compose = |a: &Transform, _b: &Transform| *a;
        let child = build_child_body(42, &Transform { elements: [2.0; 16] }, &shape_with_child(), &compose);
        assert_eq!(child.parent, Some(42));
        assert_eq!(child.shape.shape_type, 3);
        assert_eq!(child.shape_key, 0);
        assert_eq!(child.motion.elements[0], 2.0);
    }

    #[test]
    fn header_fields_and_kind_table() {
        let mut state = vec![0u8; 0x600];
        state[0x1a0 + ((2 << 5) + 3)] = 1;
        let h0 = &|v: i32| v + 10;
        let h1 = &|v: i32| v + 20;
        let table: [&dyn Fn(i32) -> i32; 2] = [h0, h1];
        let header = build_header_and_dispatch(&state, false, 2, 3, 5, &table);
        assert_eq!((header.byte_count, header.format, header.tag), (16, 1, 0xe7f3f8));
        assert_eq!(header.result, 25);
    }

    #[test]
    fn frame_index_formula_literal() {
        // ((3 + 13) << 5) + 7 = 519
        assert_eq!(((3u32 + 13) << 5) + 7, 519);
    }

    #[test]
    fn copy_words_identity_and_search_swap() {
        let src: [i32; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        assert_eq!(copy_transform_words(&src), src);
        let mut seen = (0, 0);
        let r = search_object_forward(10, 20, 30, 40, &mut |a, b, _c, _d| {
            seen = (a, b);
            77
        });
        assert_eq!(seen, (20, 10));
        assert_eq!(r, 77);
    }
}
