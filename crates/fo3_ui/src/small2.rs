//! 文字列・ファイル・挿入系の小規模関数群。

/// VA 00623bd0 / 00625460 / 00623c40 が共有する保留リストの項目。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingEntry {
    pub handle: usize,
    pub has_body: bool,
    pub unk34: bool,
}

/// 保留リスト（グローバル配列のシームモデル）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PendingList {
    pub data: Vec<PendingEntry>,
}

impl PendingList {
    fn find(&self, handle: usize) -> Option<usize> {
        self.data.iter().position(|e| e.handle == handle)
    }
}

/// VA 00623bd0: 値があればその位置を取り除く。
pub fn pending_remove(l: &mut PendingList, value: i32) {
    if let Some(i) = l.find(value as usize) {
        l.data.remove(i);
    }
}

/// VA 00625460: 項目が無く未登録なら末尾へ追加する。
pub fn pending_add(l: &mut PendingList, item: Option<usize>) {
    if let Some(h) = item {
        if l.find(h).is_none() {
            l.data.push(PendingEntry {
                handle: h,
                has_body: false,
                unk34: false,
            });
        }
    }
}

/// VA 00623c40: 全項目を走査し、本体があるものへ更新シーム (0.0, false, false) を呼び、
/// 全項目の unk34 を false にする。走査後、スレッド一致シームが真なら全消去する。
/// 注: トレースではスレッド判定の位置（ループ内/後）が曖昧なため、ループ後として解釈した。
pub fn pending_update_all<U: FnMut(usize, f32, bool, bool), T: FnMut() -> bool>(
    l: &mut PendingList,
    update: &mut U,
    same_thread: &mut T,
) {
    for i in 0..l.data.len() {
        let e = l.data[i];
        if e.has_body {
            update(e.handle, 0.0, false, false);
        }
        l.data[i].unk34 = false;
    }
    if same_thread() {
        l.data.clear();
    }
}

/// VA 0063f720: 16 進 4 桁の整形。前置ワードと数字変換はシーム。
/// out は 7 バイト: [前置ワード(LE), 桁x4, 0]。戻り値は最上位桁の文字。
pub fn format_hex<D: FnMut(u32) -> u8>(value: u16, prefix: u16, out: &mut [u8; 7], digit: &mut D) -> u8 {
    out[0] = (prefix & 0xff) as u8;
    out[1] = (prefix >> 8) as u8;
    let wide = value as u32;
    out[5] = digit(wide & 15);
    out[4] = digit((wide >> 4) & 15);
    out[3] = digit((wide >> 8) & 15);
    let last = digit((wide >> 12) & 15);
    out[2] = last;
    out[6] = 0;
    last
}

/// VA 0063f7b0: 2 文字列の同位置一致数を数える。どちらかが None なら 0。
pub fn count_matching_positions(a: Option<&[u8]>, b: Option<&[u8]>) -> u32 {
    let (a, b) = match (a, b) {
        (Some(x), Some(y)) => (x, y),
        _ => return 0,
    };
    let limit = a.len().min(b.len());
    let mut matches: u32 = 0;
    for i in 0..limit {
        if a[i] == b[i] {
            matches += 1;
        }
    }
    matches
}

/// VA 0062a750: パス中の各バックスラッシュ位置で接頭辞（6 バイト、大文字小文字無視）が
/// 一致するか探す。path_of: 仮想テーブル経由のパス取得シーム。needle: 未特定定数シーム。
pub fn path_has_segment<P: FnMut(usize) -> Vec<u8>>(
    object: Option<usize>,
    path_of: &mut P,
    needle: &[u8],
) -> bool {
    let mut found = false;
    if let Some(obj) = object {
        let path = path_of(obj);
        if !path.is_empty() && path[0] != 0 {
            let mut slash = path.iter().position(|c| *c == 92);
            while let Some(pos) = slash {
                if strnicmp(&path[pos..], needle, 6) == 0 {
                    found = true;
                    break;
                }
                slash = path[pos + 1..]
                    .iter()
                    .position(|c| *c == 92)
                    .map(|o| pos + 1 + o);
            }
        }
    }
    found
}

/// ASCII 大文字小文字無視の先頭 n バイト比較（CRT の strnicmp 相当）。
fn strnicmp(a: &[u8], b: &[u8], n: usize) -> i32 {
    for i in 0..n {
        let ca = a.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        let cb = b.get(i).copied().unwrap_or(0).to_ascii_lowercase();
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        if ca == 0 {
            return 0;
        }
    }
    0
}

/// VA 0062a800 のファイルシーム。
pub trait LogFile {
    fn open_ok(&mut self) -> bool;
    fn seek(&mut self, a: i32, b: usize);
    fn write(&mut self, bytes: &[u8]);
    fn close(&mut self);
}

/// VA 0062a800: パスが空でなくテキストが非空なら、ファイルを開いて追記する。
/// seek_target は未特定定数シーム。
pub fn console_log<F: LogFile>(
    path: &str,
    text: Option<&[u8]>,
    seek_target: usize,
    open_file: &mut dyn FnMut(&str) -> F,
) {
    if path.is_empty() {
        return;
    }
    let text = match text {
        Some(t) if !t.is_empty() => t,
        _ => return,
    };
    let mut file = open_file(path);
    if file.open_ok() {
        file.seek(0, seek_target);
        file.write(text);
        file.write(b"\r\n");
    }
    file.close();
}

/// VA 00635dd0 のチェーンノード。
#[derive(Clone, Debug, PartialEq)]
pub struct ChainNode<T> {
    pub data: Option<T>,
}

/// VA 00635dd0: 比較順序を保つ挿入。先頭ノードでの挿入時は head シームを呼ぶ。
/// compare: (新規値, 既存値) -> 順序。head_insert: 先頭用シーム (対象ノードの data, 新規値)。
pub fn sorted_insert<T: Clone, C: FnMut(&T, &T) -> i32, H: FnMut(&mut Option<T>, T)>(
    chain: &mut Vec<ChainNode<T>>,
    item: Option<T>,
    compare: &mut C,
    head_insert: &mut H,
) {
    let value = match item {
        Some(v) => v,
        None => return,
    };
    let mut inserted = false;
    let mut i = 0;
    while i < chain.len() && !inserted {
        if chain[i].data.is_none() {
            chain[i].data = Some(value.clone());
            inserted = true;
        } else if compare(&value, chain[i].data.as_ref().unwrap()) <= 0 {
            if i == 0 {
                head_insert(&mut chain[i].data, value.clone());
            } else {
                chain.insert(
                    i,
                    ChainNode {
                        data: Some(value.clone()),
                    },
                );
            }
            inserted = true;
        } else if i + 1 >= chain.len() {
            chain.push(ChainNode {
                data: Some(value.clone()),
            });
            inserted = true;
        }
        i += 1;
    }
}

/// VA 00637f50 の項目とコールバック。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item26 {
    pub key: i32,
    pub value: i32,
    pub callback: Option<usize>,
}

/// VA 00637f50 のリスト状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct List26 {
    pub items: Vec<Item26>,
    pub pool_count: usize,
}

/// VA 00637f50: 項目を作り、index=-1 なら末尾、そうでなければ位置へ挿入する。
/// 最後にコールバックがあれば invoke シーム (0.0, 1) を呼ぶ。
pub fn list26_insert<I: FnMut(usize, f32, i32)>(
    l: &mut List26,
    a: i32,
    b: i32,
    callback: Option<usize>,
    index: i32,
    invoke: &mut I,
) {
    let item = Item26 {
        key: a,
        value: b,
        callback,
    };
    if index == -1 {
        l.items.push(item);
        l.pool_count += 1;
    } else {
        let mut cur: Option<usize> = if l.items.is_empty() { None } else { Some(0) };
        let mut i = 0;
        while let Some(c) = cur {
            if i >= index {
                break;
            }
            i += 1;
            cur = if c + 1 < l.items.len() { Some(c + 1) } else { None };
        }
        match cur {
            Some(c) => {
                l.items.insert(c, item);
                l.pool_count += 1;
            }
            None => {
                l.items.push(item);
                l.pool_count += 1;
            }
        }
    }
    if let Some(cb) = callback {
        invoke(cb, 0.0, 1);
    }
}

/// VA 00637ec0: リストを先頭から順に全消去する。free_node / delete_data はシーム。
pub fn list637_clear<F: FnMut(), D: FnMut(usize)>(
    items: &mut Vec<usize>,
    count: &mut i32,
    free_node: &mut F,
    delete_data: &mut D,
) {
    while *count > 0 {
        let d = items.remove(0);
        free_node();
        *count -= 1;
        delete_data(d);
    }
}

/// VA 00638640 のノード。
pub struct DlgNode {
    pub unk00: usize,
    pub unk04: Option<Box<DlgNode>>,
}

/// VA 00638640 の所有者状態。
pub struct DlgSpeaker {
    pub head: Option<Box<DlgNode>>,
    pub unk098: usize,
    pub unk0a8: usize,
}

/// VA 00638640: 先頭ノードを取り出し、初期化シームと解放シームを呼ぶ。
/// 取り出した値が非 0 なら refresh_a、そうでなければ refresh_b を呼ぶ。
pub fn dlg_pop<I: FnMut(&mut DlgNode), F: FnMut(Box<DlgNode>), A: FnMut(), B: FnMut()>(
    s: &mut DlgSpeaker,
    init_node: &mut I,
    free_node: &mut F,
    refresh_a: &mut A,
    refresh_b: &mut B,
) {
    if let Some(mut node) = s.head.take() {
        s.head = node.unk04.take();
        s.unk098 = node.unk00;
        init_node(&mut node);
        free_node(node);
    } else {
        s.unk098 = 0;
    }
    s.unk0a8 = s.unk098;
    if s.unk098 != 0 {
        refresh_a();
    } else {
        refresh_b();
    }
}

/// VA 0062a5f0 の中間項目: ID と内包項目（キー）を持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MidItem {
    pub id: usize,
    pub inner_key: Option<i32>,
}

/// VA 0062a5f0: キーが一致する中間項目を集め、その ID を remove シームで消し、
/// 最後に一時リストの clear シームを呼ぶ。
pub fn list_select_remove<R: FnMut(usize), C: FnMut()>(
    nodes: &[Option<MidItem>],
    key: i32,
    remove: &mut R,
    clear_temp: &mut C,
) {
    let mut selected: Vec<MidItem> = Vec::new();
    for node in nodes {
        let item = match node {
            Some(it) => it,
            None => break,
        };
        if let Some(k) = item.inner_key {
            if k == key {
                selected.push(*item);
            }
        }
    }
    for s in &selected {
        if s.id != 0 {
            remove(s.id);
        }
    }
    clear_temp();
}
