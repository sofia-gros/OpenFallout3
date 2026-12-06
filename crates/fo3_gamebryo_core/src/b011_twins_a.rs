//! B011 ドラフト: 小規模ファイル群 (f3twins) の要素処理その1。
//!
//! 根拠はステップ1監査台帳の要素トレース。所有者クラスは原典では
//! スタンドイン名のため、状態構造体としてモデル化し、未モデル化の
//! 呼び出し先はクロージャとして受ける。仮想テーブルポインタの代入は
//! RTTI 基盤 (現代化層に近い基盤) として、世代番号フィールドで表す。

/// 構築カウンタ群 (台帳 G041:132 / G042:28 / G042:134 で共有される基底連鎖)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConstructionCounters {
    /// 基底Aの構築数
    pub count_a: u32,
    /// 基底Bの構築数
    pub count_b: u32,
    /// 基底Cの構築数
    pub count_c: u32,
    /// 派生の構築数
    pub count_derived: u32,
}

/// 4段基底連鎖を持つオブジェクトの状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainedObjectState {
    /// 基底Aのフィールド0x0c
    pub base_a_field0c: u32,
    /// 基底Aのフィールド0x10
    pub base_a_field10: u32,
    /// 基底Cのフィールド0x14
    pub base_c_field14: u32,
    /// 派生のフィールド0x14
    pub derived_field14: u32,
    /// 追加フィールド (構築引数で初期化される基底部分)
    pub extra_field: u32,
}

/// 4段連鎖の構築 (台帳 G041:132)。
/// 基底初期化を呼び、各段でカウンタを増やし、フィールド0x14 を 0 にする。
pub fn construct_chained_object(
    counters: &mut ConstructionCounters,
    base_init: &mut dyn FnMut(),
) -> ChainedObjectState {
    base_init();
    counters.count_a += 1;
    counters.count_b += 1;
    counters.count_c += 1;
    let mut state = ChainedObjectState {
        base_a_field0c: 0,
        base_a_field10: 0,
        base_c_field14: 0,
        derived_field14: 0,
        extra_field: 0,
    };
    counters.count_derived += 1;
    state.derived_field14 = 0;
    state
}

/// 引数付き構築 (台帳 G042:28)。引数は基底部分の初期化へ渡る。
pub fn construct_chained_object_with_arg(
    counters: &mut ConstructionCounters,
    arg: u32,
    base_init: &mut dyn FnMut(u32),
) -> ChainedObjectState {
    let mut state = ChainedObjectState {
        base_a_field0c: 0,
        base_a_field10: 0,
        base_c_field14: 0,
        derived_field14: 0,
        extra_field: 0,
    };
    counters.count_a += 1;
    counters.count_b += 1;
    counters.count_c += 1;
    base_init(arg);
    counters.count_derived += 1;
    state.derived_field14 = 0;
    state
}

/// 別系統の引数付き構築 (台帳 G042:134)。カウンタは専用の1つだけが増える。
pub fn construct_single_counter_object(
    derived_counter: &mut u32,
    arg: u32,
    base_init: &mut dyn FnMut(u32),
) -> ChainedObjectState {
    base_init(arg);
    *derived_counter += 1;
    ChainedObjectState {
        base_a_field0c: 0,
        base_a_field10: 0,
        base_c_field14: 0,
        derived_field14: 0,
        extra_field: 0,
    }
}

/// 参照の切断 (台帳 G041:135)。
/// 引数が null でなければ、その保持先を辿り、辿った先の参照を 0 にする。
pub fn detach_reference(
    target: Option<&mut Option<&mut u32>>,
) {
    if let Some(slot) = target {
        if let Some(inner) = slot {
            **inner = 0;
        }
    }
}

/// ローカル記述子を組み立ててディスパッチする処理 (台帳 G041:163/165/168)。
/// ローカルはバイトフラグ 0 で初期化し、第4引数をフィールドへ入れ、
/// 引数の順序を (第2, 第1, 第3, ローカル) に並べ替えて呼び出す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DispatchDescriptor {
    /// バイトフラグ
    pub byte_flag: u8,
    /// フィールド (第4引数が入る)
    pub field: i32,
}

/// ディスパッチ。`dispatch` の引数順は原典通り (a2, a1, a3, 記述子)。
pub fn dispatch_with_descriptor<D: FnMut(i32, i32, i32, &DispatchDescriptor) + ?Sized>(
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    dispatch: &mut D,
) {
    let descriptor = DispatchDescriptor { byte_flag: 0, field: a4 };
    dispatch(a2, a1, a3, &descriptor);
}

/// 静的初期化スロット (台帳 G041:340/349/350)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaticInitSlot {
    /// スロット値
    pub slot_value: u32,
    /// センチネル値 (原典の定数グローバルから複写される)
    pub sentinel_value: u32,
}

/// 静的初期化。スロットへセンチネル値を代入し、初期化関数を登録する。
pub fn run_static_init<R: FnMut(u32) + ?Sized>(slot: &mut StaticInitSlot, init_fn_id: u32, register: &mut R) {
    slot.slot_value = slot.sentinel_value;
    register(init_fn_id);
}

/// バイトフラグの初期化 (台帳 G041:368)。比較結果 (== 1) をそのまま代入する。
pub fn init_flag_from_compare(source_value: u32) -> bool {
    source_value == 1
}

/// 色の生成 (台帳 G041:370/371)。生成関数へ (r, g, b, a) の順で渡す。
pub fn make_color<M: FnMut(u32, u32, u32, u32) -> u32 + ?Sized>(
    maker: &mut M,
    r: u32,
    g: u32,
    b: u32,
    a: u32,
) -> u32 {
    maker(r, g, b, a)
}

/// エンディアン変換付き書き出し (台帳 G042:7)。
/// 変換フラグが立てば 64ビット値をバイトスワップして書き、書き込み後に再度スワップして戻す。
pub struct EndianWriteState {
    /// フィールド (書き出し対象の8バイト)
    pub field: u64,
    /// エンディアン変換が必要か
    pub needs_swap: bool,
}

impl EndianWriteState {
    /// 書き出し。`stream_token` は対象ストリームの取得、`write` は8バイト書き込み。
    pub fn write_swapped<S: FnMut() -> u32 + ?Sized, W: FnMut(u32, &u64, u32) + ?Sized>(
        &mut self,
        stream_token: &mut S,
        write: &mut W,
    ) {
        if self.needs_swap {
            self.field = self.field.swap_bytes();
        }
        let token = stream_token();
        write(token, &self.field, 8);
        if self.needs_swap {
            self.field = self.field.swap_bytes();
        }
    }
}

/// オブジェクト取得その1 (台帳 G042:11)。
/// 無効フラグが立てば直接フォールバックを返す。そうでなければ
/// グローバル経由で候補を取得し、雛形 (各成分 1.0) で生成を試みる。
pub fn acquire_object_a<FB: FnMut(i32) -> u32 + ?Sized, GQ: FnMut() -> u32 + ?Sized, GT: FnMut(u32) -> Option<u32> + ?Sized, CR: FnMut(u32, [f32; 3]) -> u32 + ?Sized>(
    disabled: bool,
    arg_a: u32,
    arg_b: i32,
    fallback: &mut FB,
    get_source: &mut GQ,
    get_candidate: &mut GT,
    create_from_template: &mut CR,
) -> u32 {
    if !disabled {
        return fallback(arg_b);
    }
    let source = get_source();
    let candidate = get_candidate(source);
    let template = [1.0f32; 3];
    let mut result = 0u32;
    if let Some(t) = candidate {
        result = create_from_template(t, template);
    }
    let _ = arg_a;
    result
}

/// 参照リストからの除去 (台帳 G042:45)。
/// キー種別が対象 (0x0c/0x16/0x18) の場合だけ、線形探索で一致ノードを
/// 取り外し、内部を破棄して解放する。
pub fn list_remove(
    head: &mut Vec<(u32, u32)>,
    key_flags: u32,
    key: u32,
    removed: &mut Vec<u32>,
) {
    let kind = key_flags & 0x7f;
    if !(kind == 0x0c || kind == 0x16 || kind == 0x18) {
        return;
    }
    if head.is_empty() {
        return;
    }
    if let Some(pos) = head.iter().position(|&(_, data)| data == key) {
        let (node_id, _) = head.remove(pos);
        removed.push(node_id);
    }
}

/// 三角形同士の最接近距離 (台帳 G042:56)。
/// 6本の辺について辺-三角形距離を評価し、最小を保つ。
/// 辺の組み立てと距離関数はクロージャで受ける。
#[allow(clippy::too_many_arguments)]
pub struct TrianglePair {
    /// 三角形Aの原点
    pub origin_a: [f32; 3],
    /// 三角形Aの辺0
    pub edge_a0: [f32; 3],
    /// 三角形Aの辺1
    pub edge_a1: [f32; 3],
    /// 三角形Bの原点
    pub origin_b: [f32; 3],
    /// 三角形Bの辺0
    pub edge_b0: [f32; 3],
    /// 三角形Bの辺1
    pub edge_b1: [f32; 3],
}

fn vec_add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn vec_sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// 最接近距離の計算本体。戻り値は最小距離で、出力は重心座標4つ。
/// 距離関数は (辺原点, 辺方向, 対象三角形の原点, u, v, w) を受け距離を返す形でモデル化する。
pub fn triangle_triangle_distance<D: FnMut([f32; 3], [f32; 3], u8, &mut f32, &mut f32, &mut f32) -> f32 + ?Sized>(
    tri: &TrianglePair,
    dist_fn: &mut D,
) -> (f32, f32, f32, f32, f32) {
    let mut out = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    // 辺A0
    let mut best = dist_fn(tri.origin_a, tri.edge_a0, 0, &mut out.0, &mut out.2, &mut out.3);
    out.1 = 0.0;
    // 辺A1
    let (mut av, mut bu, mut bv) = (0.0f32, 0.0f32, 0.0f32);
    let candidate = dist_fn(tri.origin_a, tri.edge_a1, 0, &mut av, &mut bu, &mut bv);
    let au = 0.0f32;
    if candidate < best {
        best = candidate;
        out = (au, av, bu, bv);
    }
    // 辺A0の終端から辺1方向へ
    let origin3 = vec_add(tri.origin_a, tri.edge_a0);
    let dir3 = vec_sub(tri.edge_a1, tri.edge_a0);
    let (mut av3, mut bu3, mut bv3) = (0.0f32, 0.0f32, 0.0f32);
    let candidate = dist_fn(origin3, dir3, 0, &mut av3, &mut bu3, &mut bv3);
    let au3 = 1.0 - av3;
    if candidate < best {
        best = candidate;
        out = (au3, av3, bu3, bv3);
    }
    // B側の辺 (対象はA)
    let (mut bu4, mut au4, mut av4) = (0.0f32, 0.0f32, 0.0f32);
    let candidate = dist_fn(tri.origin_b, tri.edge_b0, 1, &mut bu4, &mut au4, &mut av4);
    let bv4 = 0.0f32;
    if candidate < best {
        best = candidate;
        out = (au4, av4, bu4, bv4);
    }
    let (mut bv5, mut au5, mut av5) = (0.0f32, 0.0f32, 0.0f32);
    let candidate = dist_fn(tri.origin_b, tri.edge_b1, 1, &mut bv5, &mut au5, &mut av5);
    let bu5 = 0.0f32;
    if candidate < best {
        best = candidate;
        out = (au5, av5, bu5, bv5);
    }
    let origin6 = vec_add(tri.origin_b, tri.edge_b1);
    let (mut bu6, mut au6, mut av6) = (0.0f32, 0.0f32, 0.0f32);
    let candidate = dist_fn(origin6, tri.edge_b0, 1, &mut bu6, &mut au6, &mut av6);
    let bv6 = 1.0f32;
    if candidate < best {
        best = candidate;
        out = (au6, av6, bu6, bv6);
    }
    let origin7 = vec_add(tri.origin_b, tri.edge_b0);
    let (mut bv7, mut au7, mut av7) = (0.0f32, 0.0f32, 0.0f32);
    let candidate = dist_fn(origin7, tri.edge_b1, 1, &mut bv7, &mut au7, &mut av7);
    if candidate < best {
        out = (au7, av7, 1.0, bv7);
    }
    (best, out.0, out.1, out.2, out.3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chained_ctor_increments_each_counter_once() {
        let mut counters = ConstructionCounters::default();
        let state = construct_chained_object(&mut counters, &mut || {});
        assert_eq!(counters.count_a, 1);
        assert_eq!(counters.count_b, 1);
        assert_eq!(counters.count_c, 1);
        assert_eq!(counters.count_derived, 1);
        assert_eq!(state.derived_field14, 0);
    }

    #[test]
    fn static_init_copies_sentinel_and_registers() {
        let mut slot = StaticInitSlot { slot_value: 0, sentinel_value: 0xABCD };
        let mut registered = 0u32;
        run_static_init(&mut slot, 42, &mut |id| registered = id);
        assert_eq!(slot.slot_value, 0xABCD);
        assert_eq!(registered, 42);
    }

    #[test]
    fn flag_from_compare_is_equality_with_one() {
        assert!(init_flag_from_compare(1));
        assert!(!init_flag_from_compare(2));
        assert!(!init_flag_from_compare(0));
    }

    #[test]
    fn endian_write_swaps_back_after_write() {
        let mut state = EndianWriteState { field: 0x0102_0304_0506_0708, needs_swap: true };
        let mut written = 0u64;
        state.write_swapped(&mut || 7, &mut |_, v, _| written = *v);
        assert_eq!(written, 0x0807_0605_0403_0201);
        assert_eq!(state.field, 0x0102_0304_0506_0708);
    }

    #[test]
    fn list_remove_only_for_target_kinds() {
        let mut head = vec![(1u32, 100u32), (2, 200)];
        let mut removed = Vec::new();
        list_remove(&mut head, 0x0c, 200, &mut removed);
        assert_eq!(removed, [2]);
        assert_eq!(head.len(), 1);
        let mut head2 = vec![(1u32, 100u32)];
        list_remove(&mut head2, 0x05, 100, &mut removed);
        assert_eq!(head2.len(), 1);
    }

    #[test]
    fn dispatch_descriptor_reorders_arguments() {
        let mut seen = (0, 0, 0, 0);
        dispatch_with_descriptor(1, 2, 3, 4, &mut |a, b, c, d| {
            seen = (a, b, c, d.field);
        });
        assert_eq!(seen, (2, 1, 3, 4));
    }
}
