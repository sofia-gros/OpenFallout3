//! m06: 0x004708d0, 0x00478a70, 0x0047b3c0, 0x0046ffe0, 0x004757a0,
//! 0x0047d170, 0x0046b800, 0x0047b2a0, 0x0047b940, 0x0047f6a0 の下書き。

/// 追加情報（0x004708d0 用）。
#[derive(Clone, Copy)]
pub struct ExtraInfo {
    /// フラグフィールド（オフセット 0x0C）。
    pub flags_field: u32,
}

/// 追加情報の取得 seam を持つ対象（0x004708d0 用）。
pub trait ExtraSource {
    /// 名前トークンで追加情報を取得する seam。
    fn get_extra(&mut self, name_token: usize) -> Option<ExtraInfo>;
}

/// 0x004708d0: 追加情報があれば、フラグを 4 ビット右シフトし、
/// 最下位ビットが立っていれば値 seam を呼ぶ。
pub fn apply_flagged_extra(
    source: &mut dyn ExtraSource,
    name_token: usize,
    value: usize,
    seam: &mut dyn FnMut(usize),
) {
    if let Some(extra) = source.get_extra(name_token) {
        let flags = extra.flags_field >> 4;
        if (flags as u8) & 1 == 1 {
            seam(value);
        }
    }
}

/// 走査オプション（0x00478a70 用）。
#[derive(Default)]
pub struct WalkOpts {
    /// コールバック先トークン。
    pub target: usize,
    /// フラグバイト。
    pub flag04: u8,
    /// 種別値。
    pub kind08: i32,
    /// 結果カウンタ。
    pub count0c: i32,
}

/// 0x00478a70: オプションを kind08=18、flag04=1、count0c=0 で初期化し、
/// 走査 seam へ（要素 seam を表すコールバックと共に）渡し、count0c を返す。
pub fn walk_and_count(
    node_token: usize,
    walk: &mut dyn FnMut(usize, &mut WalkOpts, &dyn Fn(&mut WalkOpts)),
    elem: &dyn Fn(&mut WalkOpts),
) -> i32 {
    let mut opts = WalkOpts::default();
    opts.kind08 = 18;
    opts.flag04 = 1;
    opts.count0c = 0;
    walk(node_token, &mut opts, elem);
    opts.count0c
}

/// 0x0047b3c0: セルを 0 にし、valid フラグを下げる。
/// 原典は範囲外セルへの書き込みが無ガード（未定義動作・記録のみ）。
pub struct ValidMatrix {
    /// 辺の長さ。
    pub size: usize,
    /// 要素群。
    pub data: Vec<i32>,
    /// 妥当性フラグ。
    pub valid: bool,
}

impl ValidMatrix {
    /// 原典の処理: セルへ 0 を書き、valid=false にする。
    pub fn clear_cell(&mut self, row: usize, col: usize) {
        if row < self.size && col < self.size {
            self.data[row * self.size + col] = 0;
        }
        self.valid = false;
    }
}

/// 0x0046ffe0 の破棄モデル: 本体でリスト後始末 seam を呼び、その後の
/// メンバ破棄でもう一度後始末 seam が呼ばれ、参照ポインタが dec される。
pub fn destroy_with_owned_list(cleanup: &mut dyn FnMut(), ref_dec: &mut dyn FnMut()) {
    cleanup();
    cleanup();
    ref_dec();
}

/// カウンタ群 seam（0x004757a0 用）。
#[derive(Default)]
pub struct ActionCounters {
    /// 基底アクションの生成カウンタ。
    pub action: i32,
    /// 単項アクションの生成カウンタ。
    pub unary: i32,
    /// 本対象の生成カウンタ。
    pub mouse_spring: i32,
}

/// 0x004757a0: 基底構築で action カウンタ、単項基底構築で unary カウンタが
/// 先に増え、本体で参照設定 seam を呼んでから mouse_spring カウンタが増える。
pub fn construct_mouse_spring(
    target: usize,
    counters: &mut ActionCounters,
    set_reference: &mut dyn FnMut(usize),
) {
    counters.action += 1;
    counters.unary += 1;
    set_reference(target);
    counters.mouse_spring += 1;
}

/// 件数問い合わせ seam を持つリスト（0x0047d170 用）。
pub trait CountList {
    /// 件数問い合わせ seam。
    fn count_query(&mut self) -> i32;
}

/// 保持者（0x0047d170 用）。
pub struct ListHolder {
    /// リスト。
    pub list: Option<Box<dyn CountList>>,
}

/// 0x0047d170: 保持者があり、リストがあり、その問い合わせが真なら
/// もう一度問い合わせた結果を返す。それ以外は 0。
/// 原典は問い合わせを条件と戻り値で2回呼ぶ。
pub fn holder_count(holder: &mut Option<ListHolder>) -> i32 {
    if let Some(h) = holder {
        if let Some(list) = &mut h.list {
            if list.count_query() != 0 {
                return list.count_query();
            }
        }
    }
    0
}

/// レジストリ要素（0x0046b800 用）。
pub struct RegistryEntry {
    /// 所有者トークン（無ければ None）。
    pub owner: Option<usize>,
}

/// 結果オブジェクト seam（0x0046b800 用）。
pub trait ResultObject {
    /// 実行 seam。
    fn run(&mut self);
}

/// 0x0046b800: 要素に所有者が無ければ呼び出し元を記録し、
/// 検索 seam の結果オブジェクトを実行する。
pub fn register_and_run(
    this_token: usize,
    entry: &mut RegistryEntry,
    arg2: i32,
    arg3: i32,
    lookup: &mut dyn FnMut(&RegistryEntry, i32, i32) -> Box<dyn ResultObject>,
) {
    if entry.owner.is_none() {
        entry.owner = Some(this_token);
    }
    let mut result = lookup(entry, arg2, arg3);
    result.run();
}

/// セル（0x0047b2a0 用）。
pub struct KindCell {
    /// 種別バイト。
    pub kind: u8,
}

/// 0x0047b2a0: (x, y) のセルがあり、種別が 6 なら true。
/// 原典は範囲外取得の結果を無ガードで解参照する（未定義動作・記録のみ）。
pub fn cell_is_kind6(cells: &[Option<KindCell>], size: usize, x: usize, y: usize) -> bool {
    if x < size && y < size {
        if let Some(cell) = &cells[x * size + y] {
            return cell.kind == 6;
        }
    }
    false
}

/// フラグ設定 seam を持つ要素（0x0047b940 用）。
pub trait FlagElement {
    /// 種別バイトの読み取り。
    fn kind(&self) -> u8;
    /// フラグ設定 seam。
    fn set_flag(&mut self, flag: bool);
}

/// 0x0047b940: グローバル状態 seam が無ければ戻る。反転フラグ
/// b = (global.flag == 0) を求め、count×count の全要素のうち
/// 種別 6 の要素だけへ set_flag(b) を呼ぶ。
pub fn set_all_kind6(
    global_flag: Option<u8>,
    elements: &mut [Option<Box<dyn FlagElement>>],
    count: usize,
) {
    let flag_byte = match global_flag {
        None => return,
        Some(f) => f,
    };
    let b = flag_byte == 0;
    for row in 0..count {
        for col in 0..count {
            if let Some(e) = &mut elements[row * count + col] {
                if e.kind() == 6 {
                    e.set_flag(b);
                }
            }
        }
    }
}

/// サイズ問い合わせ seam を持つ要素（0x0047f6a0 用）。
pub trait SizeItem {
    /// サイズ問い合わせ seam。
    fn size_query(&mut self) -> u16;
}

/// 連結節点（0x0047f6a0 用）。
pub struct SizeNode {
    /// 要素。
    pub item: Option<Box<dyn SizeItem>>,
    /// 次節点の添字。
    pub next: Option<usize>,
}

impl SizeNode {
    /// 要素も次節点も無いかどうか。
    pub fn is_empty(&self) -> bool {
        self.next.is_none() && self.item.is_none()
    }
}

/// デバッグ対象の実体（0x0047f6a0 用）。
pub struct DebugEntity {
    /// フォーム値。
    pub form: i32,
    /// id バイト列。
    pub id_bytes: [u8; 4],
}

/// 0x0047f6a0: 保存サイズを計算する。
/// データ seam が真なら 6、無条件で +2、連結リストを辿り空節点で止め、
/// 要素がある節点はサイズ seam の戻り値を加算する（u16 の回り込みあり）。
/// デバッグフラグ seam が真で実体があれば、検索 seam とログ seam へ渡す。
#[allow(clippy::too_many_arguments)]
pub fn compute_save_size(
    nodes: &mut [SizeNode],
    head: Option<usize>,
    data_ready: &mut dyn FnMut() -> bool,
    debug_flag: &mut dyn FnMut() -> bool,
    entity: Option<DebugEntity>,
    lookup_name: &mut dyn FnMut(i32) -> String,
    log: &mut dyn FnMut(String),
) -> u16 {
    let mut size: u16 = 0;
    if data_ready() {
        size = 6;
    }
    size = size.wrapping_add(2);
    let mut current = head;
    while let Some(idx) = current {
        if nodes[idx].is_empty() {
            break;
        }
        if let Some(item) = &mut nodes[idx].item {
            size = size.wrapping_add(item.size_query());
        }
        current = nodes[idx].next;
    }
    if debug_flag() {
        if let Some(e) = &entity {
            let name = lookup_name(e.form);
            let flags = i32::from_le_bytes(e.id_bytes);
            log(format!(
                "GetSaveSize(): {size:<5} for form {form:08X} {name} with flags {flags:08X} ending at line {line} in file {file}",
                form = e.form,
                flags = flags,
                line = 0x236a,
                file = "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\InventoryChanges.cpp"
            ));
        }
    }
    size
}
