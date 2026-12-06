//! B021 ドラフト: BV ツリー型エージェントとコレクション対コレクション
//! エージェントの登録・転送・ソート。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シーム（トレイト／関数ポインタ）として受け取り、意味を発明しない。

/// BV ツリーエージェントのビュー（台帳 G190:2）。
/// 登録手順が触る操作だけを並べる。
pub trait BvTreeAgentView {
    /// 型名を設定する。
    fn set_type_name(&mut self, name: &str);
    /// 2 つのキーでエージェント登録本体へ進む。
    fn register_body(&mut self, key_a: i32, key_b: i32);
    /// 5 番の仮想呼び出し。
    fn virtual5(&mut self);
}

/// BV ツリーエージェントの登録（台帳 G190:2）。
/// 型名の設定、登録本体、5 番仮想呼び出しの順。
pub fn register_bv_tree_agent(agent: &mut dyn BvTreeAgentView, key_a: i32, key_b: i32) {
    agent.set_type_name("hkBvTreeAgent3");
    agent.register_body(key_a, key_b);
    agent.virtual5();
}

/// 変換適用の呼び先シーム（台帳 G190:3 / G191:3 で共有される転送先）。
pub type TransformApply = fn(target: usize, first: f32, second: f32, tail: usize);

/// エージェント変換の単純転送（台帳 G190:3）。
/// 対象・2 つの実数・フラグをそのまま呼び先へ渡す。
pub fn forward_agent_transform(
    apply: TransformApply,
    target: usize,
    first: f32,
    second: f32,
    flags: i32,
) {
    apply(target, first, second, flags as usize);
}

/// エージェント変換の単純転送、ポインタ尾部版（台帳 G191:3）。
pub fn forward_agent_transform_ptr(
    apply: TransformApply,
    target: usize,
    first: f32,
    second: f32,
    tail: usize,
) {
    apply(target, first, second, tail);
}

/// 値ソース（台帳 G190:4）。現在値の取得だけが要る。
pub trait ValueSource {
    /// 現在値を取得する。
    fn get_value(&mut self) -> i32;
}

/// 値ソース付き呼び出しの受け渡しバッファ（台帳 G190:4）。
/// 書き込み順は引数0、ソース、引数1、引数2、取得結果、引数3。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ValueCallBuffer {
    /// オフセット 0x00: 引数0
    pub arg0: i32,
    /// オフセット 0x04: ソースへのポインタ（トークン）
    pub source: usize,
    /// オフセット 0x0c: ソースから取得した結果
    pub result: i32,
    /// オフセット 0x10: 引数1
    pub arg1: i32,
    /// オフセット 0x14: 引数2
    pub arg2: i32,
    /// オフセット 0x18: 引数3
    pub arg3: i32,
}

/// 値ソース付き呼び出し（台帳 G190:4）。
/// 先にソースから値を取得し、バッファへトレース順に詰めてから対象を呼ぶ。
pub fn call_with_value_source(
    target: usize,
    arg0: i32,
    source: &mut dyn ValueSource,
    source_token: usize,
    arg1: i32,
    arg2: i32,
    arg3: i32,
    call: fn(usize, &ValueCallBuffer),
) {
    let result = source.get_value();
    let mut buffer = ValueCallBuffer::default();
    buffer.arg0 = arg0;
    buffer.source = source_token;
    buffer.arg1 = arg1;
    buffer.arg2 = arg2;
    buffer.result = result;
    buffer.arg3 = arg3;
    call(target, &buffer);
}

/// u32 配列の区間クイックソート（台帳 G190:6）。
/// 中央要素をピボットに取り、左右を詰めてから小さい側へ再帰し、
/// 大きい側はループで続ける（末尾呼び出しの goto 相当）。
pub fn quick_sort_range_u32(
    array: &mut [u32],
    mut low: i32,
    high: i32,
    less: fn(u32, u32) -> bool,
) {
    let right_bound = high;
    'restart: loop {
        let mut i_right = right_bound;
        let mut i_left = low;
        let pivot = array[((low + right_bound) >> 1) as usize];
        loop {
            while less(array[i_left as usize], pivot) {
                i_left += 1;
            }
            while less(pivot, array[i_right as usize]) {
                i_right -= 1;
            }
            if i_right >= i_left {
                if i_right != i_left {
                    let t = array[i_right as usize];
                    array[i_right as usize] = array[i_left as usize];
                    array[i_left as usize] = t;
                }
                i_right -= 1;
                i_left += 1;
            }
            if i_left > i_right {
                break;
            }
        }
        if low < i_right {
            quick_sort_range_u32(array, low, i_right, less);
        }
        if i_left < right_bound {
            low = i_left;
            continue 'restart;
        }
        break;
    }
}


/// プロファイル記録の名前トークン（台帳 G190:5）。
/// 記録先バッファに書かれる名前文字列の識別だけを表す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileName {
    /// 子形状クエリ開始
    ChildQueryBegin,
    /// 子形状クエリ開始記録の付随タグ
    ChildQueryTag,
    /// 子形状クエリ中段
    ChildQueryMiddle,
    /// 終了
    End,
}

/// プロファイル記録（台帳 G190:5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileRecord {
    /// 名前
    pub name: ProfileName,
    /// 付随タグ（先頭記録だけが持つ）
    pub tag: Option<ProfileName>,
    /// 時刻印
    pub stamp: u32,
}

/// プロファイルバッファ（台帳 G190:5）。
/// 空きがある間だけ記録を 1 件追加する。
#[derive(Debug, Default)]
pub struct ProfileBuffer {
    /// 記録列
    pub records: Vec<ProfileRecord>,
    /// 収容上限（レコード数）
    pub capacity: usize,
}

impl ProfileBuffer {
    /// 空きがあれば記録を追加する。
    pub fn record(&mut self, name: ProfileName, tag: Option<ProfileName>, stamp: u32) {
        if self.records.len() < self.capacity {
            self.records.push(ProfileRecord { name, tag, stamp });
        }
    }
}

/// 一時アリーナの状態（台帳 G190:5）。
#[derive(Debug, Clone, Copy)]
pub struct TempArena {
    /// 領域の先頭
    pub base: usize,
    /// 現在位置
    pub current: usize,
    /// 領域の終端
    pub end: usize,
}

/// 一時アリーナの確保／解放シーム（台帳 G190:5）。
pub trait TempAllocator {
    /// 指定サイズのブロックを確保する。
    fn allocate(&mut self, size: usize) -> usize;
    /// ブロックを解放する。
    fn free(&mut self, ptr: usize);
}

/// BV ツリー形状の状態（台帳 G190:5 で読まれるフィールドだけ）。
#[derive(Debug, Clone, Copy)]
pub struct BvTreeShapeState {
    /// オフセット 0x00 の値
    pub field0: i32,
    /// オフセット 0x04 の値（ツリー）
    pub field4: i32,
    /// オフセット 0x08 の値（ヒット上限）
    pub field8: i32,
    /// オフセット 0x54 の子オフセット値
    pub child_offset: i32,
    /// オフセット 0x60 の文脈トークン
    pub context_token: usize,
}

/// 子形状クエリの呼び先シーム群（台帳 G190:5）。
pub struct ChildQuerySeams {
    /// ローカル文脈を形状 +0x10 から初期化する
    pub init_local: fn(&mut ChildQueryLocal, usize),
    /// ヒット数クエリ本体
    pub query_hits: fn(i32, i32, &ChildQueryLocal, usize, i32, i32, usize, i32) -> i32,
    /// ツリーからキー値を得る
    pub tree_key: fn(i32) -> i32,
    /// 子への適用呼び出し
    pub apply_to_child: fn(usize, i32, usize, i32, usize, i32),
}

/// 子形状クエリのローカル文脈（台帳 G190:5）。中身はシーム側が持つ。
#[derive(Debug, Default, Clone, Copy)]
pub struct ChildQueryLocal {
    /// 文脈トークン
    pub token: usize,
}

/// BV ツリー形状の子クエリ（台帳 G190:5）— 部分着地。
/// 中核の計算（アリーナ確保 0x4010、ヒット数クエリ、子への適用、
/// アリーナ復元と解放判定）は着地し、プロファイル記録と TLS は
/// 名前つきシーム／構造体に置き換えた。
/// 戻り値は子ポインタ + 0x10。
#[allow(clippy::too_many_arguments)]
pub fn bv_tree_query_child(
    profile: &mut ProfileBuffer,
    stamp_of: &dyn Fn() -> u32,
    arena: &mut TempArena,
    allocator: &mut dyn TempAllocator,
    seams: &ChildQuerySeams,
    shape: &BvTreeShapeState,
    self_token: usize,
    child_token: usize,
    a4: i32,
) -> usize {
    profile.record(ProfileName::ChildQueryBegin, Some(ProfileName::ChildQueryTag), stamp_of());
    let mut mark = arena.current;
    if mark + 0x4010 <= arena.end {
        arena.current = mark + 0x4010;
    } else {
        mark = allocator.allocate(0x4010);
    }
    let mut local = ChildQueryLocal::default();
    (seams.init_local)(&mut local, self_token + 0x10);
    let num_hits = (seams.query_hits)(
        shape.field0,
        shape.field4,
        &local,
        shape.context_token,
        shape.field8,
        0,
        mark,
        0x1000,
    );
    let tree = shape.field4;
    let key = (seams.tree_key)(tree);
    profile.record(ProfileName::ChildQueryMiddle, None, stamp_of());
    let cond = if num_hits < 0 { 0 } else { mark };
    (seams.apply_to_child)(child_token, shape.child_offset, self_token, key, cond, a4);
    profile.record(ProfileName::End, None, stamp_of());
    let ret = child_token + 0x10;
    arena.current = mark;
    if mark == arena.base {
        allocator.free(mark);
    }
    ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_sort_u32_sorts() {
        let mut a = [5u32, 1, 4, 2, 3, 9, 0, 7];
        quick_sort_range_u32(&mut a, 0, 7, |x, y| x < y);
        assert_eq!(a, [0, 1, 2, 3, 4, 5, 7, 9]);
    }

    struct Src(i32);
    impl ValueSource for Src {
        fn get_value(&mut self) -> i32 {
            self.0
        }
    }

    thread_local! {
        static SEEN: std::cell::Cell<Option<ValueCallBuffer>> = const { std::cell::Cell::new(None) };
    }

    #[test]
    fn value_source_buffer_fields() {
        let mut src = Src(77);
        call_with_value_source(5, 1, &mut src, 0xAA, 2, 3, 4, |_t, b| {
            SEEN.with(|s| s.set(Some(*b)));
        });
        let seen = SEEN.with(|s| s.get()).unwrap();
        assert_eq!(seen.arg0, 1);
        assert_eq!(seen.source, 0xAA);
        assert_eq!(seen.result, 77);
        assert_eq!(seen.arg1, 2);
        assert_eq!(seen.arg2, 3);
        assert_eq!(seen.arg3, 4);
    }

    struct NoAlloc;
    impl TempAllocator for NoAlloc {
        fn allocate(&mut self, _size: usize) -> usize {
            0x9000
        }
        fn free(&mut self, _ptr: usize) {}
    }

    #[test]
    fn child_query_uses_arena_block() {
        let mut profile = ProfileBuffer { records: Vec::new(), capacity: 8 };
        let mut arena = TempArena { base: 0x1000, current: 0x1000, end: 0x9000 };
        let mut alloc = NoAlloc;
        let seams = ChildQuerySeams {
            init_local: |_l, _t| {},
            query_hits: |_a, _b, _l, _c, _d, _e, _m, _f| -1,
            tree_key: |t| t + 1,
            apply_to_child: |_c, _o, _s, _k, _cond, _a| {},
        };
        let shape = BvTreeShapeState {
            field0: 1,
            field4: 2,
            field8: 3,
            child_offset: 16,
            context_token: 0x60,
        };
        let ret = bv_tree_query_child(
            &mut profile,
            &|| 42,
            &mut arena,
            &mut alloc,
            &seams,
            &shape,
            0x5000,
            0x6000,
            7,
        );
        assert_eq!(ret, 0x6010);
        assert_eq!(profile.records.len(), 3);
        assert_eq!(profile.records[0].stamp, 42);
        assert_eq!(arena.current, 0x1000);
    }
}
