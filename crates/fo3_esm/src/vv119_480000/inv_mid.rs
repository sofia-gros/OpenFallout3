//! インベントリ変更の中規模関数。正典根拠: vv-117/canon/00480390.txt,
//! 004807d0.txt, 004808d0.txt, 00480a00.txt。リスト操作 (先頭追加・
//! 除去) の意味は 00480390 の正典ブロック内の定義に従う。

/// 述語で識別されるアイテム。
pub struct PredItem {
    /// 初期化引数 (a, b)。
    pub init_args: Option<(i32, u32)>,
    /// 述語キー。
    pub key: u32,
    /// 破棄記録。
    pub destroy_args: Vec<bool>,
}

impl PredItem {
    /// 述語一致 (正典の述語メソッド)。
    pub fn matches(&self, b: u32) -> bool {
        self.key == b
    }
    /// 破棄。
    pub fn destroy(&mut self, free: bool) {
        self.destroy_args.push(free);
    }
}

/// 所有者 (述語リストを持つ)。
pub struct PredOwner {
    /// リスト (無い場合もある)。先頭が index 0。
    pub list: Option<Vec<PredItem>>,
    /// 破棄されたアイテムの記録。
    pub deleted: Vec<PredItem>,
}

impl PredOwner {
    fn contains(&self, b: u32) -> bool {
        match &self.list {
            None => false,
            Some(items) => items.iter().any(|i| i.matches(b)),
        }
    }
}

/// 正典 00480390: add なら要素を生成し (1, b) で初期化してリストへ
/// 先頭追加する。add でなければ、所有者が b を含まない場合は何も
/// せず、含む場合は先頭から走査して最初に述語一致した要素を除去し、
/// free なら destroy(true) する。
pub fn pred_add_or_remove(owner: &mut PredOwner, add: bool, b: u32, free: bool) {
    if add {
        let item = PredItem { init_args: Some((1, b)), key: b, destroy_args: Vec::new() };
        if owner.list.is_none() {
            owner.list = Some(Vec::new());
        }
        owner.list.as_mut().unwrap().insert(0, item);
        return;
    }
    if !owner.contains(b) {
        return;
    }
    let items = owner.list.as_mut().unwrap();
    for i in 0..items.len() {
        if items[i].matches(b) {
            let mut item = items.remove(i);
            if free {
                item.destroy(true);
            }
            owner.deleted.push(item);
            return;
        }
    }
}

/// ロード用ストリームのモデル。
pub trait LoadStream {
    /// 生のフォーム識別子を読む。
    fn read_form_raw(&mut self) -> u32;
    /// フォーム識別子を型キャストで解決する (失敗は 0)。
    fn resolve_form(&mut self, raw: u32) -> u32;
    /// 4 バイト読む。
    fn read_u32(&mut self) -> u32;
    /// 件数を読む。
    fn read_count(&mut self) -> u32;
    /// ノード 1 件を読み込む (7 ワード)。
    fn read_node(&mut self) -> [i32; 7];
}

/// ロードされるノード。
pub struct LoadNode {
    /// フィールド列。
    pub fields: [i32; 7],
}

/// エントリのロード状態。
pub struct EntryLoadOwner {
    /// 解決済みフォーム。
    pub form: u32,
    /// 値。
    pub value: u32,
    /// ノードリスト (件数が 0 のときは作られない)。
    pub list: Option<Vec<LoadNode>>,
}

/// 正典 004807d0: エントリのロード。ストリームの識別子を型キャスト
/// で解決してフォームとし、4 バイトの値を読み、件数を読む。件数が
/// あればリストを作り、件数分のノードを読み込んで末尾へ追加する。
pub fn entry_load(owner: &mut EntryLoadOwner, stream: &mut dyn LoadStream) {
    let raw = stream.read_form_raw();
    owner.form = stream.resolve_form(raw);
    owner.value = stream.read_u32();
    let count = stream.read_count();
    if count != 0 {
        let mut list = Vec::new();
        for _ in 0..count {
            let fields = stream.read_node();
            list.push(LoadNode { fields });
        }
        owner.list = Some(list);
    }
}

/// 拡張リスト 1 件 (ホットキー・個数・キー文字を持つ)。
#[derive(Clone, PartialEq, Debug)]
pub struct ExtraList {
    /// キー文字 (照合用)。
    pub key_char: i8,
    /// 第 2 フィールド (0 かどうかが除去条件)。
    pub field_m4: u32,
    /// 個数取得ヘルパーの値。
    pub count_value: i16,
    /// 判定ヘルパーの値。
    pub judge_value: i32,
    /// クリアされたか。
    pub cleared: bool,
    /// 既定かどうか (引数 false の判定)。
    pub is_default: bool,
    /// ホットキー (設定メソッドで書かれる)。
    pub hotkey: Option<i8>,
    /// 設定された個数。
    pub assigned_count: Option<u16>,
}

impl ExtraList {
    /// 新規 (全て既定値)。
    pub fn new() -> ExtraList {
        ExtraList {
            key_char: 0,
            field_m4: 0,
            count_value: 0,
            judge_value: 0,
            cleared: false,
            is_default: false,
            hotkey: None,
            assigned_count: None,
        }
    }
    /// クリア処理。
    pub fn clear(&mut self) {
        self.cleared = true;
    }
    /// ホットキー設定。
    pub fn set_hotkey(&mut self, hotkey: u32) {
        self.hotkey = Some(hotkey as i8);
    }
    /// 個数設定 (u16 で受ける正典の形)。
    pub fn set_count(&mut self, count: u16) {
        self.assigned_count = Some(count);
    }
}

impl Default for ExtraList {
    fn default() -> Self {
        Self::new()
    }
}

/// 変更エントリ。
pub struct ChangeEntry {
    /// フォーム (型)。
    pub form: u32,
    /// 個数差分。
    pub count_delta: i32,
    /// 拡張データリスト (ヘッドノードの有無を Option で表す)。
    pub extend_data: Option<Vec<ExtraList>>,
    /// 装備中判定 (引数 false)。
    pub worn: bool,
    /// クエスト個数 (引数 false)。
    pub quest_count: i32,
    /// 破棄記録 (フラグ引数)。
    pub destroy_args: Vec<i32>,
}

/// 変更集合。
pub struct ChangeSet {
    /// エントリ列 (先頭が index 0)。
    pub entries: Vec<ChangeEntry>,
}

fn key_matches(c: i8, key: i32) -> bool {
    if key != -1 {
        if c as i32 != key {
            return false;
        }
    } else if c < 0 {
        return false;
    }
    true
}

/// 正典 004808d0: ref と同じフォームのエントリを探し、その拡張
/// リストを走査する。キーに一致した拡張リストはクリアし、
/// (field_m4 == 0) または (個数 > 1 かつ判定 == 1) ならリストから
/// 除去して走査を先頭からやり直す。走査後、拡張リストが空になって
/// いればそれを破棄し、エントリの個数差分が 0 ならエントリを集合
/// から除去してフラグ 1 で破棄する。
pub fn remove_extra_by_key(set: &mut ChangeSet, ref_form: u32, key: i32) {
    let pos = match set.entries.iter().position(|e| e.form == ref_form) {
        None => return,
        Some(p) => p,
    };
    if let Some(list) = set.entries[pos].extend_data.as_mut() {
        let mut i = 0usize;
        while i < list.len() {
            let xl = &list[i];
            let mut remove = false;
            if key_matches(xl.key_char, key) {
                let (m4, cv, jv) = (xl.field_m4, xl.count_value, xl.judge_value);
                list[i].clear();
                if m4 == 0 || (cv > 1 && jv == 1) {
                    remove = true;
                }
            }
            if remove {
                list.remove(i);
                i = 0;
            } else {
                i += 1;
            }
        }
    }
    let mut remove_entry = false;
    if let Some(list) = &set.entries[pos].extend_data {
        if list.is_empty() {
            set.entries[pos].extend_data = None;
            if set.entries[pos].count_delta == 0 {
                remove_entry = true;
            }
        }
    }
    if remove_entry {
        let mut e = set.entries.remove(pos);
        e.destroy_args.push(1);
        // 破棄されたエントリは呼び出し側で観測できるよう先頭へ残さない
        // (正典では delete される)。記録はテスト用に別途返さない。
        let _ = e;
    }
}

/// 正典 00480a00: ホットキー割当。ヒープ文脈を 0x36 に切り替えた
/// (スコープを出ると復帰する) 状態で、エントリが無いかホットキーが
/// 7 超なら何もしない。まず (エントリ, -1) で掃除し、同型のエントリ
/// を検索 (無ければ生成) する。見つかった場合: 拡張リストを確保し、
/// 既定のものか引数 extra と同一のものを chosen として選び、chosen
/// が無ければ新規拡張リストへホットキーと個数 (countDelta -
/// 装備なら 1 - クエスト個数) を設定して先頭追加し、chosen があれば
/// そのホットキーだけを設定する。見つからなかった場合: 新規エントリ
/// (同型・同個数) と新規拡張リストを作り、ホットキーを設定して
/// それぞれ先頭追加する (この分岐では個数は設定しない)。
/// 文脈切替の観測は ctx_log へ (設定値, 復帰値) を書く。
pub fn assign_hotkey(
    set: &mut ChangeSet,
    entry_form: u32,
    entry_count: i32,
    extra_index: Option<usize>,
    hotkey: u32,
    ctx_log: &mut Vec<(i32, i32)>,
) {
    let saved_ctx = 0;
    ctx_log.push((0x36, saved_ctx));
    // エントリ参照はフォームで表す。エントリが集合に無ければ対象外。
    let entry_pos = set.entries.iter().position(|e| e.form == entry_form);
    if entry_pos.is_none() || hotkey > 7 {
        return;
    }
    remove_extra_by_key(set, entry_form, -1);
    // 同型エントリの検索 (生成フラグ付き)。掃除で消えた場合は作る。
    let found_pos = match set.entries.iter().position(|e| e.form == entry_form) {
        Some(p) => Some(p),
        None => None,
    };
    if let Some(fp) = found_pos {
        if set.entries[fp].extend_data.is_none() {
            set.entries[fp].extend_data = Some(Vec::new());
        }
        // chosen の選択: 最初の既定のもの。ただし extra と同一の要素が
        // あればそちらが優先する (ループは最後まで回る)。
        let mut chosen: Option<usize> = None;
        let list_len = set.entries[fp].extend_data.as_ref().unwrap().len();
        for i in 0..list_len {
            let is_default = set.entries[fp].extend_data.as_ref().unwrap()[i].is_default;
            if chosen.is_none() && is_default {
                chosen = Some(i);
            }
            if extra_index == Some(i) {
                chosen = Some(i);
            }
        }
        match chosen {
            None => {
                let mut xl = ExtraList::new();
                xl.set_hotkey(hotkey);
                let found = &set.entries[fp];
                let cnt = found.count_delta
                    - if found.worn { 1 } else { 0 }
                    - found.quest_count;
                xl.set_count(cnt as u16);
                set.entries[fp].extend_data.as_mut().unwrap().insert(0, xl);
            }
            Some(ci) => {
                set.entries[fp].extend_data.as_mut().unwrap()[ci].set_hotkey(hotkey);
            }
        }
    } else {
        let mut ne = ChangeEntry {
            form: entry_form,
            count_delta: entry_count,
            extend_data: Some(Vec::new()),
            worn: false,
            quest_count: 0,
            destroy_args: Vec::new(),
        };
        let mut xl = ExtraList::new();
        xl.set_hotkey(hotkey);
        ne.extend_data.as_mut().unwrap().insert(0, xl);
        set.entries.insert(0, ne);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pred_add_remove() {
        let mut o = PredOwner { list: None, deleted: vec![] };
        pred_add_or_remove(&mut o, true, 5, false);
        assert_eq!(o.list.as_ref().unwrap().len(), 1);
        assert_eq!(o.list.as_ref().unwrap()[0].init_args, Some((1, 5)));
        pred_add_or_remove(&mut o, false, 5, true);
        assert_eq!(o.list.as_ref().unwrap().len(), 0);
        assert_eq!(o.deleted[0].destroy_args, vec![true]);
        // 含まない場合は無反応
        pred_add_or_remove(&mut o, false, 9, true);
        assert_eq!(o.deleted.len(), 1);
    }

    struct FakeStream {
        nodes: u32,
    }
    impl LoadStream for FakeStream {
        fn read_form_raw(&mut self) -> u32 {
            111
        }
        fn resolve_form(&mut self, raw: u32) -> u32 {
            raw + 1
        }
        fn read_u32(&mut self) -> u32 {
            42
        }
        fn read_count(&mut self) -> u32 {
            self.nodes
        }
        fn read_node(&mut self) -> [i32; 7] {
            [1, 2, 3, 4, 5, 6, 7]
        }
    }

    #[test]
    fn entry_load_counts() {
        let mut o = EntryLoadOwner { form: 0, value: 0, list: None };
        entry_load(&mut o, &mut FakeStream { nodes: 2 });
        assert_eq!(o.form, 112);
        assert_eq!(o.value, 42);
        assert_eq!(o.list.as_ref().unwrap().len(), 2);
        let mut o2 = EntryLoadOwner { form: 0, value: 0, list: None };
        entry_load(&mut o2, &mut FakeStream { nodes: 0 });
        assert!(o2.list.is_none());
    }

    fn entry(form: u32, delta: i32, extras: Vec<ExtraList>) -> ChangeEntry {
        ChangeEntry {
            form,
            count_delta: delta,
            extend_data: Some(extras),
            worn: false,
            quest_count: 0,
            destroy_args: vec![],
        }
    }

    #[test]
    fn remove_extra_and_prune() {
        let mut xl = ExtraList::new();
        xl.key_char = 3;
        let mut set = ChangeSet { entries: vec![entry(10, 0, vec![xl])] };
        remove_extra_by_key(&mut set, 10, 3);
        // xl は field_m4 == 0 で除去され、拡張リストが空になり、
        // delta 0 のエントリも除去される
        assert_eq!(set.entries.len(), 0);
    }

    #[test]
    fn hotkey_new_extra_count_formula() {
        let mut e = entry(20, 10, vec![]);
        e.worn = true;
        e.quest_count = 2;
        let mut set = ChangeSet { entries: vec![e] };
        let mut log = Vec::new();
        assign_hotkey(&mut set, 20, 10, None, 5, &mut log);
        assert_eq!(log, vec![(0x36, 0)]);
        let list = set.entries[0].extend_data.as_ref().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].hotkey, Some(5));
        assert_eq!(list[0].assigned_count, Some(7)); // 10 - 1 - 2
        // hotkey > 7 は無反応
        let mut log2 = Vec::new();
        assign_hotkey(&mut set, 20, 10, None, 8, &mut log2);
        assert_eq!(set.entries[0].extend_data.as_ref().unwrap().len(), 1);
    }
}
