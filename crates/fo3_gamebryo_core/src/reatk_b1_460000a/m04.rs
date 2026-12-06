//! m04: 0x00471e50, 0x0047fe70, 0x00464b10, 0x0046fa90, 0x0047b310,
//! 0x0047d0a0, 0x00461a10, 0x00470770, 0x004635f0 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x00471e50 ----------

/// 一時参照の対象 seam。
pub trait TempRefObj {
    /// 参照カウントを減らし、新しい値を返す。
    fn dec_ref(&mut self) -> i64;
    /// カウント 0 での解放呼び出し（引数は原典の 1）。
    fn release(&mut self, flags: i32);
}

/// 0x00471e50: エントリ（(a3+3) 番目）が 0 でも -1 でもないときだけ検索 seam を
/// 呼び、一時参照へ結果を受ける。スコープ終了時に一時参照を減らし、
/// 0 になれば解放する（原典の一時オブジェクト破棄に相当）。
pub fn lookup_with_temp_ref<O: TempRefObj>(
    entries: &[i32],
    a3: i32,
    mut fill: impl FnMut(&mut Option<usize>),
    objs: &mut [O],
) {
    let mut tmp: Option<usize> = None;
    let entry = entries[(a3 + 3) as usize];
    if entry != 0 && entry != -1 {
        fill(&mut tmp);
    }
    if let Some(id) = tmp {
        let o = &mut objs[id];
        if o.dec_ref() == 0 {
            o.release(1);
        }
    }
}

// ---------- 0x0047fe70 ----------

/// 0x0047fe70 の要素 seam 群。
pub trait SumElemOps {
    /// 対象判定呼び出し。
    fn check(&mut self, mode: i32) -> bool;
    /// 値の取得。
    fn value(&mut self) -> i16;
    /// 解放呼び出し（引数は原典の 1）。
    fn release(&mut self, flags: i32);
    /// 残数フィールド。
    fn unk04(&self) -> i32;
}

/// 0x0047fe70 のノード。
pub struct SumNode {
    /// 要素添字。
    pub elem: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// リストから要素を持つノードを外す（原典の除去呼び出しに相当）。
fn unlink_elem(nodes: &mut [SumNode], head: &mut Option<usize>, elem: usize) {
    let mut prev: Option<usize> = None;
    let mut cur = *head;
    while let Some(i) = cur {
        if nodes[i].elem == Some(elem) {
            let nxt = nodes[i].next;
            match prev {
                Some(p) => nodes[p].next = nxt,
                None => *head = nxt,
            }
            return;
        }
        prev = cur;
        cur = nodes[i].next;
    }
}

/// 0x0047fe70: 要素が尽きるまで辿り、check が真の要素の値を合計する。
/// 残数 0 の要素に当たると、次へ進んでからその要素を除去・解放し、
/// 先頭から再走査して合計を 0 に戻す。
pub fn sum_list_restart<E: SumElemOps>(
    nodes: &mut Vec<SumNode>,
    head: &mut Option<usize>,
    elems: &mut [E],
) -> i32 {
    let mut total = 0;
    let mut node = *head;
    while let Some(n) = node {
        let eid = match nodes[n].elem {
            Some(e) => e,
            None => break,
        };
        if elems[eid].check(0) {
            total += elems[eid].value() as i32;
        }
        node = nodes[n].next;
        if elems[eid].unk04() == 0 {
            unlink_elem(nodes, head, eid);
            elems[eid].release(1);
            node = *head;
            total = 0;
        }
    }
    total
}

// ---------- 0x00464b10 ----------

/// タグスコープ seam（原典の RAII タグ切替）。
pub trait TagScope {
    /// タグへ入る。
    fn enter(&mut self, tag: u32);
    /// タグから出る。
    fn exit(&mut self);
}

/// 参照カウント対象 seam（スマートポインタ用）。
pub trait RefObjB {
    /// 参照カウントを減らし、新しい値を返す。
    fn dec_ref(&mut self) -> i64;
    /// カウント 0 での破棄呼び出し。
    fn destroy(&mut self);
    /// 参照カウントを増やす。
    fn inc_ref(&mut self);
}

/// スマート代入: 値が違えば旧を減らし（0 で破棄）、代入し、新を増やす。
fn assign_smart<T: RefObjB>(slot: &mut Option<usize>, objs: &mut [T], new: Option<usize>) {
    if *slot != new {
        if let Some(o) = *slot {
            if objs[o].dec_ref() == 0 {
                objs[o].destroy();
            }
        }
        *slot = new;
        if let Some(n) = new {
            objs[n].inc_ref();
        }
    }
}

/// 0x00464b10 の生成 seam 群。
pub trait ModeFactory {
    /// オブジェクト生成。引数順は原典のコンストラクタ呼び出しどおり
    /// (first, third, 0, second, alternate値, 所有者有無)。
    fn create(
        &mut self,
        first: u32,
        third: u32,
        zero: u32,
        second: u32,
        alt: u32,
        owner: bool,
    ) -> usize;
    /// 生成後の所有者フック呼び出し。
    fn post_create(&mut self);
}

/// 0x00464b10: タグ 0x33 のスコープ内で、モードに応じて生成引数を切り替え、
/// スマート代入し、生成後フックを呼ぶ。
pub fn create_mode_object<T: TagScope, F: ModeFactory, R: RefObjB>(
    tag: &mut T,
    factory: &mut F,
    objs: &mut [R],
    current: &mut Option<usize>,
    alternate: bool,
    first: u32,
    second: u32,
    third: u32,
) {
    tag.enter(0x33);
    let new = if !alternate {
        factory.create(first, third, 0, second, 0, true)
    } else {
        factory.create(first, third, 0, second, 1, false)
    };
    assign_smart(current, objs, Some(new));
    factory.post_create();
    tag.exit();
}

// ---------- 0x0046fa90 ----------

/// 0x0046fa90 のブロック（16ワード）。
pub struct LoaderBlock(pub [i32; 16]);

/// 0x0046fa90 の外部操作 seam 群。
pub trait LoadTimers {
    /// 第1タイマの呼び出し。
    fn poke_a(&mut self);
    /// 第2タイマの呼び出し。
    fn poke_b(&mut self);
    /// 第3タイマの呼び出し。
    fn poke_c(&mut self);
    /// 事前読み込み呼び出し。
    fn preload(&mut self);
    /// ブロック読み込み呼び出し（第4引数は原典の 0）。
    fn load_block(&mut self, a: i32, block: &[i32; 16], b: i32, c: i32);
}

/// 0x0046fa90: タイマ2つを呼び、条件が揃えば事前読み込みし、ブロックを
/// 0 初期化して読み込み、最後の条件で第3タイマを呼ぶ。
pub fn run_load<T: LoadTimers>(
    t: &mut T,
    block: &mut LoaderBlock,
    a: i32,
    flag: bool,
    b: i32,
    cond1: bool,
    counter: i32,
    cond2: bool,
) {
    t.poke_a();
    t.poke_b();
    if flag && cond1 && counter == 0 {
        t.preload();
    }
    *block = LoaderBlock([0; 16]);
    t.load_block(a, &block.0, b, 0);
    if cond2 {
        t.poke_c();
    }
}

// ---------- 0x0047b310 ----------

/// 0x0047b310 のセル。
pub struct MoveCell {
    /// 位置。
    pub pos: [f32; 3],
    /// 結果格納フィールド。
    pub unk20: bool,
}

/// 0x0047b310 の移動 seam 群。
pub trait Mover {
    /// 移動可否の判定（原典のセルメソッド）。
    fn try_move(&mut self, cell: &MoveCell, x: i32, y: i32) -> bool;
    /// 位置適用呼び出し。
    fn apply_pos(&mut self, pos: &[f32; 3]);
}

/// 0x0047b310: 移動できれば位置を (x<<12, y<<12, 0) にして適用 seam を呼び、
/// セルの結果フィールドへ移動前の結果（false）を書いて true を返す。
pub fn move_cell<M: Mover>(m: &mut M, cell: &mut MoveCell, x: i32, y: i32) -> bool {
    let mut result = false;
    if m.try_move(cell, x, y) {
        cell.pos = [(x << 12) as f32, (y << 12) as f32, 0.0];
        m.apply_pos(&cell.pos);
        cell.unk20 = result;
        result = true;
    }
    result
}

// ---------- 0x0047d0a0 ----------

/// 0x0047d0a0: 検索 seam が当たれば、内側オブジェクトの値（-1 でなければ。
/// その場合 seam は2回呼ばれる）を、無ければ結果フィールドを返す。
/// 検索 seam の引数は原典どおり (unk08, 0, 0xF460FC, 0xF46A4C, 0)。
/// 戻り値は結果構造体の u16 フィールドを写した seam。
pub fn float_value(
    lookup: &mut dyn FnMut(i32, i32, i32, i32, i32) -> Option<u16>,
    inner: Option<&mut dyn FnMut() -> f32>,
    unk08: i32,
) -> f32 {
    let result = lookup(unk08, 0, 0xF460FC, 0xF46A4C, 0);
    if let Some(field) = result {
        if let Some(p) = inner {
            if p() != -1.0 {
                return p();
            }
            return field as f32;
        }
        return field as f32;
    }
    -1.0
}

// ---------- 0x00461a10 ----------

/// 0x00461a10 の参照対象 seam。
pub trait RefObjA {
    /// 参照カウントを減らし、新しい値を返す。
    fn dec_ref(&mut self) -> i64;
    /// カウント 0 での仮想呼び出し。
    fn on_zero(&mut self);
}

/// 0x00461a10 の子オブジェクト seam。
pub trait ChildA {
    /// 次参照の取得（引数を書き換える）。
    fn fetch_next(&mut self, p: &mut Option<usize>);
    /// フィールド 08。
    fn field08(&self) -> i32;
    /// 破棄（原典の delete。破棄子呼び出し込み）。
    fn destroy(&mut self);
}

/// 0x00461a10 の所有者。
pub struct OwnerA<C> {
    /// 子オブジェクト。
    pub child: Option<C>,
}

/// 0x00461a10: 参照を減らし（0 なら仮想呼び出し）、子の取得 seam を呼び、
/// 子のフィールドが 0 なら子を破棄して true、それ以外は false。
/// 原典は参照引数が null の場合に未定義動作となるため、対象は必須とする。
pub fn release_child<R: RefObjA, C: ChildA>(
    owner: &mut OwnerA<C>,
    objs: &mut [R],
    p: usize,
) -> bool {
    let q = p;
    if objs[q].dec_ref() == 0 {
        objs[q].on_zero();
    }
    let mut pp = Some(p);
    let child = owner.child.as_mut().expect("child present");
    child.fetch_next(&mut pp);
    if child.field08() == 0 {
        let mut c = owner.child.take().expect("child present");
        c.destroy();
        return true;
    }
    false
}

// ---------- 0x00470770 ----------

/// 0x00470770 の外部操作 seam 群。
pub trait FormOps {
    /// 前処理呼び出し。
    fn pre(&mut self, form: i32);
    /// 管理者への通知呼び出し。
    fn mgr_notify(&mut self, form: i32);
    /// ツリー更新呼び出し（引数は原典の (form, 1, 0)）。
    fn tree_update(&mut self, form: i32, a: i32, b: i32);
    /// 所有者の変更通知呼び出し。
    fn on_changed(&mut self, form: i32);
}

/// 0x00470770: フォームが有れば前処理と管理者通知を行い、
/// 所有者が有ればツリー更新と変更通知も行う。
pub fn notify_form<F: FormOps>(f: &mut F, form: Option<i32>, has_owner: bool) {
    if let Some(form) = form {
        f.pre(form);
        f.mgr_notify(form);
        if has_owner {
            f.tree_update(form, 1, 0);
            f.on_changed(form);
        }
    }
}

// ---------- 0x004635f0 ----------

/// 0x004635f0 のタスク情報。
pub struct TaskInfo {
    /// 状態。
    pub state: i32,
    /// データ値。
    pub data: i32,
}

/// 0x004635f0: 現在タスクが状態 1 で、そのデータの検査 seam が真なら、
/// タスク参照を減らして（0 で破棄）スロットを空にし true。以外は false。
pub fn try_complete_task<T: RefObjB>(
    objs: &mut [T],
    task: &mut Option<usize>,
    infos: &[TaskInfo],
    check: &mut dyn FnMut(i32, i32) -> bool,
) -> bool {
    if let Some(cur) = *task {
        if infos[cur].state == 1 {
            let data = infos[cur].data;
            if check(data, 0) {
                if objs[cur].dec_ref() == 0 {
                    objs[cur].destroy();
                }
                *task = None;
                return true;
            }
        }
    }
    false
}
