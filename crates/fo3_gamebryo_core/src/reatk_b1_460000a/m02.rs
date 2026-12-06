//! m02: 0x00478b70, 0x00474930, 0x004789f0, 0x0046e5c0, 0x00470a30,
//! 0x004784d0, 0x0047ba30, 0x0047def0, 0x004707c0 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x00478b70 ----------

/// 0x00478b70 のローカル検索構造体。
pub struct TreeSearch {
    /// 先頭フィールド。
    pub unk00: i32,
    /// フラグバイト（原典は 1 で初期化）。
    pub unk04: u8,
    /// 種別（原典は 0x12 で初期化）。
    pub unk08: i32,
    /// 予備（原典は 0 で初期化）。
    pub unk0c: i32,
    /// 結果（原典は 0 で初期化、walker が書く）。
    pub result: i32,
    /// キー（引数 param_2）。
    pub key: i32,
}

/// 0x00478b70: ローカルを初期化順どおりに埋め、ツリー走査 seam を呼び、result を返す。
pub fn search_tree<W: FnMut(&mut TreeSearch)>(mut walk: W, param2: i32) -> i32 {
    let mut local = TreeSearch {
        unk00: 0,
        unk04: 1,
        unk08: 0x12,
        unk0c: 0,
        result: 0,
        key: param2,
    };
    local.unk0c = 0;
    local.result = 0;
    local.unk08 = 0x12;
    local.unk04 = 1;
    walk(&mut local);
    local.result
}

// ---------- 0x00474930 ----------

/// 0x00474930 のディスパッチエントリ。
pub struct DispatchEntry {
    /// 照合する id。
    pub id: i32,
}

/// 引数側の id 保持。
pub struct DispatchArg {
    /// 照合される id。
    pub id: i32,
}

/// 0x00474930: 全エントリを順に走査し、id が一致するものだけ handler seam を呼ぶ。
pub fn dispatch_by_id<E: FnMut(usize)>(entries: &[DispatchEntry], arg_id: i32, mut call: E) {
    for (i, entry) in entries.iter().enumerate() {
        if entry.id == arg_id {
            call(i);
        }
    }
}

// ---------- 0x004789f0 ----------

/// 0x004789f0 のオプション構造体。
pub struct WalkOpts {
    /// 先頭フィールド。
    pub unk00: i32,
    /// フラグバイト（原典は 1 で初期化）。
    pub unk04: u8,
    /// 種別（原典は 0x12 で初期化）。
    pub unk08: i32,
    /// 結果（walker が書く）。
    pub result: i32,
    /// 予備フィールド。
    pub unk10: i32,
    /// フラグビット（b→1, c→2, d→4）。
    pub flags: i32,
}

/// 0x004789f0: オプションを初期化し、3つの真偽からビットを立て、
/// ツリー走査 seam を呼んで result を返す。
pub fn collect_with_flags<W: FnMut(&mut WalkOpts)>(
    mut walk: W,
    b: bool,
    c: bool,
    d: bool,
) -> i32 {
    let mut o = WalkOpts {
        unk00: 0,
        unk04: 1,
        unk08: 0x12,
        result: 0,
        unk10: 0,
        flags: 0,
    };
    if b {
        o.flags = 1;
    }
    if c {
        o.flags |= 2;
    }
    if d {
        o.flags |= 4;
    }
    walk(&mut o);
    o.result
}

// ---------- 0x0046e5c0 ----------

/// 0x0046e5c0 の要素（16ワード＝64バイト）。
#[derive(Clone, Copy)]
pub struct BigElement(pub [i32; 16]);

/// 0x0046e5c0: 要素配列のコピー。dest < src なら前方向、dest > src なら後方向、
/// 等しい場合は何もしない。1要素のコピーは seam が行う（原典は64バイト転送）。
pub fn copy_elements<C: FnMut(&mut [BigElement], usize, usize)>(
    buf: &mut [BigElement],
    dest: usize,
    src: usize,
    count: usize,
    mut copy_one: C,
) {
    if count > 0 {
        if dest < src {
            for i in 0..count {
                copy_one(buf, dest + i, src + i);
            }
        } else if dest > src {
            let mut i = count as i64 - 1;
            while i >= 0 {
                copy_one(buf, dest + i as usize, src + i as usize);
                i -= 1;
            }
        }
    }
}

// ---------- 0x00470a30 ----------

/// モデルパス取得 seam。
pub trait ModelPath {
    /// モデルパスを返す。
    fn model_path(&self) -> String;
}

/// 0x00470a30: モデルパスの拡張子を "1st.nif" に差し替え、
/// "Data\Meshes\" を前置してファイル探索 seam に問い合わせる。
/// 拡張子が無い場合、または探索器グローバルが無い場合は false。
pub fn check_first_person<S: ModelPath>(
    source: &S,
    finder: Option<&mut dyn FnMut(&str) -> bool>,
) -> bool {
    let mut path = source.model_path();
    if let Some(dot) = path.rfind('.') {
        path.truncate(dot);
        path.push_str("1st.nif");
        let full = format!("Data\\Meshes\\{path}");
        if let Some(f) = finder {
            if f(&full) {
                return true;
            }
        }
    }
    false
}

// ---------- 0x004784d0 ----------

/// バウンディング球。
#[derive(Clone, Copy)]
pub struct Bound {
    /// 中心。
    pub center: [f32; 3],
    /// 半径。
    pub radius: f32,
}

/// 0x004784d0 の所有者。bound は無い場合がある。
pub struct BoundOwner {
    /// 所有する境界（None なら既定境界を使う）。
    pub bound: Option<Bound>,
}

/// 0x004784d0: 所有者が無ければ false。境界が無ければ既定境界で判定 seam を呼ぶ。
pub fn check_bound<V: FnMut(&Bound) -> bool>(
    owner: Option<&BoundOwner>,
    default_bound: &Bound,
    mut vis: V,
) -> bool {
    if let Some(owner) = owner {
        let bound = owner.bound.as_ref().unwrap_or(default_bound);
        return vis(bound);
    }
    false
}

// ---------- 0x0047ba30 ----------

/// 0x0047ba30 のグローバル状態。
pub struct ReleaseGlobals {
    /// 共有リソース（id）。
    pub shared: Option<usize>,
    /// メンバリソース（id）。
    pub member: Option<usize>,
    /// 終了フラグ。
    pub flag: bool,
}

/// 0x0047ba30 の外部操作 seam 群。
pub trait ReleaseOps {
    /// 参照チェック（原典は対象+4 に対して呼び、0 が解放可）。
    fn check(&mut self, id: usize) -> i32;
    /// 解放呼び出し。
    fn release(&mut self, id: usize);
    /// 所有者への通知呼び出し。
    fn notify(&mut self, id: usize);
}

/// 0x0047ba30: member が無ければ即 return。共有→通知→member の順に処理し、
/// 最後にフラグを立てる。各リソースは check が 0 のときだけ解放する。
pub fn release_all<G: ReleaseOps>(g: &mut ReleaseGlobals, ops: &mut G) {
    let member = match g.member {
        Some(m) => m,
        None => return,
    };
    if let Some(s) = g.shared {
        if ops.check(s) == 0 {
            ops.release(s);
        }
        g.shared = None;
    }
    ops.notify(member);
    if ops.check(member) == 0 {
        ops.release(member);
    }
    g.member = None;
    g.flag = true;
}

// ---------- 0x0047def0 ----------

/// 0x0047def0 のノード。
pub struct SaveNode {
    /// アイテム id（無い場合は数えない）。
    pub item: Option<i32>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// 保存ストリーム seam 群。
pub trait SaveStream {
    /// ヘッダ値の書き込み。
    fn write_header(&mut self, v: i32);
    /// 4バイトブロックの書き込み。
    fn write_block(&mut self, v: i32);
    /// 現在位置の取得。
    fn position(&mut self) -> i32;
    /// 件数の後付け書き込み。
    fn patch_count(&mut self, count: i32, pos: i32);
}

/// 0x0047def0: ヘッダ→ブロック→位置取得→アイテム保存（件数集計）→件数書き戻し。
pub fn save_list<S: SaveStream, W: FnMut(&mut S, i32)>(
    stream: &mut S,
    head: Option<usize>,
    nodes: &[SaveNode],
    unk04: i32,
    unk08: i32,
    mut save_item: W,
) {
    stream.write_header(unk08);
    stream.write_block(unk04);
    let mut count = 0;
    let position = stream.position();
    let mut node = head;
    while let Some(i) = node {
        let n = &nodes[i];
        if let Some(item) = n.item {
            save_item(stream, item);
            count += 1;
        }
        node = n.next;
    }
    stream.patch_count(count, position);
}

// ---------- 0x004707c0 ----------

/// キー検索 seam。
pub trait KeyFinder {
    /// キーでパスを探し、見つかれば out に書いて true。
    fn find(&mut self, key: i32, out: &mut String) -> bool;
}

/// パス読み込み seam。
pub trait PathLoader {
    /// パスの読み込み。
    fn load(&mut self, path: &str, a3: i32, flags: i32);
}

/// 0x004707c0: finder がパスを見つけたら読み込み、正規化 seam の結果が
/// 空でなければそちらも読み込む。suffix は未同定のグローバル文字列定数の seam。
pub fn load_by_key<F: KeyFinder + PathLoader, N: FnOnce(&str, &str) -> String>(
    fl: &mut F,
    key: i32,
    a3: i32,
    flags: i32,
    suffix: &str,
    normalize: N,
) {
    let mut path = String::new();
    if fl.find(key, &mut path) {
        fl.load(&path, a3, flags);
        let normal = normalize(&path, suffix);
        if !normal.is_empty() {
            fl.load(&normal, a3, flags);
        }
    }
}
