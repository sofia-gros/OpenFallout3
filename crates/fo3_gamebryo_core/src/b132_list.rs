//! B132 バンドル下書き: リスト複製・読み込み・保存レコード等の原典本体群。
//!
//! 割り当て・複製・ストリーム等の呼び先は名前付きシームとして分離し、
//! 反復回数・分岐・代入の順序は原典本体のトレースどおりに保つ。

/// 28 バイトレコード（原典アドレス 0x00421cf0 の複製単位、i32×7）。
pub type Record28 = [i32; 7];

/// 連結リストノード（value と next を保持する原典レイアウトの表現）。
pub struct ChainNode {
    pub value: Option<Record28>,
    pub next: Option<Box<ChainNode>>,
}

impl ChainNode {
    pub fn new(value: Option<Record28>) -> Self {
        ChainNode { value, next: None }
    }
}

/// 原典アドレス 0x00421cf0: 参照元（シームで解決）のリストを複製する。
///
/// トレース: source が null なら何もしない。クリア（シーム）を呼んだ後、
/// source の head から do-while で辿る。各ノードで「next が無く value も無い」
/// なら break。レコードを割り当てて複製（シーム）し、複製が成功したら
/// 旧 head.value を新ノードとして head の後ろへ挿入し、head.value を複製で置き換える。
pub fn copy_record_list(
    head: &mut ChainNode,
    input: u32,
    resolve_source: &dyn Fn(u32) -> Option<ChainNode>,
    clear: &mut dyn FnMut(),
    alloc_copy: &dyn Fn(&Record28) -> Option<Record28>,
) {
    if let Some(source) = resolve_source(input) {
        clear();
        let mut it = &source;
        loop {
            if it.next.is_none() && it.value.is_none() {
                break;
            }
            if let Some(value) = &it.value {
                if let Some(copy) = alloc_copy(value) {
                    if let Some(old) = head.value.take() {
                        let mut node = ChainNode::new(Some(old));
                        node.next = head.next.take();
                        head.next = Some(Box::new(node));
                    }
                    head.value = Some(copy);
                }
            }
            match &it.next {
                Some(next) => it = next,
                None => break,
            }
        }
    }
}

/// 読み込みストリームのシーム（原典アドレス 0x00422700 の Reader）。
pub trait TagReader {
    /// 次のタグ（4 バイト種別）を読み進める。
    fn read_tag(&mut self) -> u32;
    /// 現在位置の有効性確認。
    fn ok(&mut self) -> bool;
    /// 1 バイト読み込み。
    fn read_u8(&mut self) -> u8;
    /// u16 読み込み。
    fn read_u16(&mut self) -> u16;
    /// 埋め込みブロック読み込み（シーム対象関数への委譲）。
    fn read_embedded(&mut self, owner_first: u8);
}

/// 原典アドレス 0x00422700 の所有者フィールド。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadOwner {
    pub first: u8,
    pub second: u8,
    pub value: u16,
}

/// 原典アドレス 0x00422700: タグ列の検証読み込み。
/// 順序: reader が null でないこと、タグ 0x4b524d58、ok、の全てが真のときだけ進む。
/// タグ 0x4d414e46 なら 1 バイト読み first/second へ入れ、ok でなければ偽で戻る。
/// タグ 0x4c4c5546 なら埋め込み読み込みを行い、ok かつタグ 0x4d414e54 なら
/// u16 を読んで真で戻る。それ以外は偽。
pub fn load_tagged_block(owner: &mut LoadOwner, reader: Option<&mut dyn TagReader>) -> bool {
    if let Some(r) = reader {
        if r.read_tag() == 0x4b52_4d58 && r.ok() {
            if r.read_tag() == 0x4d41_4e46 {
                owner.first = r.read_u8();
                owner.second = owner.first;
                if !r.ok() {
                    return false;
                }
            }
            if r.read_tag() == 0x4c4c_5546 {
                r.read_embedded(owner.first);
                if r.ok() && r.read_tag() == 0x4d41_4e54 {
                    owner.value = r.read_u16();
                    return true;
                }
            }
        }
    }
    false
}

/// 原典アドレス 0x00423d00: ストリーム（シーム）から first(12B)・second(12B)・
/// flag(1B) の順に読み、最後に登録（シーム）を呼ぶ。
pub fn load_two_vecs_and_flag(
    first: &mut [f32; 3],
    second: &mut [f32; 3],
    flag: &mut u8,
    read: &mut dyn FnMut(&mut [u8]),
    register: &mut dyn FnMut(),
) {
    let mut buf12 = [0u8; 12];
    read(&mut buf12);
    *first = [
        f32::from_le_bytes(buf12[0..4].try_into().unwrap()),
        f32::from_le_bytes(buf12[4..8].try_into().unwrap()),
        f32::from_le_bytes(buf12[8..12].try_into().unwrap()),
    ];
    read(&mut buf12);
    *second = [
        f32::from_le_bytes(buf12[0..4].try_into().unwrap()),
        f32::from_le_bytes(buf12[4..8].try_into().unwrap()),
        f32::from_le_bytes(buf12[8..12].try_into().unwrap()),
    ];
    let mut buf1 = [0u8; 1];
    read(&mut buf1);
    *flag = buf1[0];
    register();
}

/// 原典アドレス 0x00423e00 の保存レコード（0x20 バイト）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveRecord {
    pub id: u32,
    pub field04: u32,
    pub field08: u32,
    pub field0c: u32,
    pub field10: u32,
    pub field14: u32,
    pub field18: u32,
    pub flag1c: u8,
}

/// 原典アドレス 0x00423e00: フォームがあればレコードをゼロ初期化してから
/// id と各フィールドを順に詰め、大域フラグ（シーム）が真なら 7 ワードを
/// バイトスワップし、種別 0x4c455458 で書き出す（シーム、長さ 0x20）。
pub fn save_form_record(
    form_id: Option<u32>,
    fields: [u32; 6],
    flag: u8,
    big_endian: bool,
    write: &mut dyn FnMut(u32, &SaveRecord, u32),
) {
    if let Some(id) = form_id {
        let mut record = SaveRecord::default();
        record.id = id;
        record.field04 = fields[0];
        record.field08 = fields[1];
        record.field0c = fields[2];
        record.field10 = fields[3];
        record.field14 = fields[4];
        record.field18 = fields[5];
        record.flag1c = flag;
        if big_endian {
            record.id = record.id.swap_bytes();
            record.field04 = record.field04.swap_bytes();
            record.field08 = record.field08.swap_bytes();
            record.field0c = record.field0c.swap_bytes();
            record.field10 = record.field10.swap_bytes();
            record.field14 = record.field14.swap_bytes();
            record.field18 = record.field18.swap_bytes();
        }
        write(0x4c45_5458, &record, 0x20);
    }
}

/// 原典アドレス 0x00423d40: 参照があれば ID 化（シーム）→型キャスト（シーム）で
/// 更新し、無ければ 0 にする。戻り値は更新後の参照。
pub fn resolve_reference(
    reference: u32,
    id_of: &dyn Fn(u32) -> u32,
    cast: &dyn Fn(u32, u32, u32) -> u32,
    target_type_token: u32,
) -> u32 {
    if reference != 0 {
        cast(id_of(reference), 0, target_type_token)
    } else {
        0
    }
}

/// セマフォ通知ペア（原典アドレス 0x004247f0）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SemPair {
    pub count: i32,
    pub semaphore: u32,
}

/// 原典アドレス 0x004247f0 の Signal: セマフォ解放（シーム）の後に原子加算（シーム）。
pub fn sem_pair_signal(pair: &mut SemPair, release: &mut dyn FnMut(u32), increment: &mut dyn FnMut(&mut i32)) {
    release(pair.semaphore);
    increment(&mut pair.count);
}

/// 原典アドレス 0x004247f0 の Notify: スレッドが所有スレッドと異なれば、
/// first の count が 0 のときだけ first を Signal し、常に second を Signal する。
pub fn manager_notify(
    state_thread: u32,
    first: &mut SemPair,
    second: &mut SemPair,
    current_thread: u32,
    release: &mut dyn FnMut(u32),
    increment: &mut dyn FnMut(&mut i32),
) {
    let thread = state_thread;
    if thread != current_thread {
        if first.count == 0 {
            sem_pair_signal(first, release, increment);
        }
        sem_pair_signal(second, release, increment);
    }
}

/// 原典アドレス 0x00426010: タスク排出判定。
/// state>=4 のときだけ判定し、キューが無いか head==tail なら空とみなす。
/// 空なら所有者通知（シーム）を呼び、参照が 0 なら削除（呼び出し側が
/// 戻り値 true を見て破棄する）。
pub fn task_drain_check(
    state: i32,
    queue_head_tail: Option<(i32, i32)>,
    refs: i32,
    notify_owner: &mut dyn FnMut(),
) -> bool {
    if state >= 4 {
        let mut empty = 1i32;
        if let Some((head, tail)) = queue_head_tail {
            empty = (head == tail) as i32;
        }
        if empty as u8 != 0 {
            notify_owner();
            if refs == 0 {
                return true;
            }
        }
    }
    false
}

/// 原典アドレス 0x00426af0: mode が 6 なら偽。でなければ書式化（シーム）へ
/// （名前, ID, 種別名）を渡して真を返す。
pub fn format_object_name(
    mode: i32,
    name: u32,
    id: u32,
    type_name: u32,
    format: &mut dyn FnMut(u32, u32, u32),
) -> bool {
    if mode == 6 {
        return false;
    }
    format(name, id, type_name);
    true
}

/// 原典アドレス 0x0042cac0: 8 引数の取得（シーム）を一時スマート参照で受け、
/// スコープ終了時に解放（シーム、参照減算相当）を必ず行う。
pub fn fetch_with_temp_ref(
    args: [i32; 7],
    fetch: &mut dyn FnMut([i32; 7]) -> u32,
    release_temp: &mut dyn FnMut(u32),
) {
    let result = fetch([args[0], args[1], args[2], args[3], args[4], args[5], args[6]]);
    if result != 0 {
        release_temp(result);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn chain(values: &[Option<Record28>]) -> ChainNode {
        let mut head = ChainNode::new(values[0]);
        let mut cur = &mut head;
        for v in &values[1..] {
            cur.next = Some(Box::new(ChainNode::new(*v)));
            cur = cur.next.as_mut().unwrap();
        }
        head
    }

    fn flatten(head: &ChainNode) -> Vec<Option<Record28>> {
        let mut out = vec![head.value];
        let mut cur = head;
        while let Some(n) = &cur.next {
            out.push(n.value);
            cur = n;
        }
        out
    }

    #[test]
    fn copy_list_reverses_into_head() {
        // source: [A, B, 終端None] → head へ B、A の順に積まれる想定:
        // 1回目: head.value=A'、2回目: 旧 head.value を後ろへ逃がし head.value=B'
        let a = [1; 7];
        let b = [2; 7];
        let mut head = ChainNode::new(None);
        let mut cleared = false;
        copy_record_list(
            &mut head,
            0,
            &|_| Some(chain(&[Some(a), Some(b), None])),
            &mut || cleared = true,
            &|r| Some(*r),
        );
        assert!(cleared);
        assert_eq!(flatten(&head), vec![Some(b), Some(a)]);
    }

    #[test]
    fn copy_list_null_source_noop() {
        let mut head = ChainNode::new(Some([9; 7]));
        copy_record_list(&mut head, 0, &|_| None, &mut || panic!("clear must not run"), &|r| Some(*r));
        assert_eq!(flatten(&head), vec![Some([9; 7])]);
    }

    struct ScriptReader {
        tags: Vec<u32>,
        oks: Vec<bool>,
        byte: u8,
        word: u16,
        embedded: RefCell<bool>,
    }
    impl TagReader for ScriptReader {
        fn read_tag(&mut self) -> u32 {
            self.tags.remove(0)
        }
        fn ok(&mut self) -> bool {
            self.oks.remove(0)
        }
        fn read_u8(&mut self) -> u8 {
            self.byte
        }
        fn read_u16(&mut self) -> u16 {
            self.word
        }
        fn read_embedded(&mut self, _f: u8) {
            *self.embedded.borrow_mut() = true;
        }
    }

    #[test]
    fn load_tagged_success() {
        let mut r = ScriptReader {
            tags: vec![0x4b524d58, 0x4d414e46, 0x4c4c5546, 0x4d414e54],
            oks: vec![true, true, true],
            byte: 0x55,
            word: 0x1234,
            embedded: RefCell::new(false),
        };
        let mut owner = LoadOwner::default();
        assert!(load_tagged_block(&mut owner, Some(&mut r)));
        assert_eq!(owner, LoadOwner { first: 0x55, second: 0x55, value: 0x1234 });
        assert!(*r.embedded.borrow());
    }

    #[test]
    fn load_tagged_bad_first_tag() {
        let mut r = ScriptReader {
            tags: vec![0x11111111],
            oks: vec![],
            byte: 0,
            word: 0,
            embedded: RefCell::new(false),
        };
        let mut owner = LoadOwner::default();
        assert!(!load_tagged_block(&mut owner, Some(&mut r)));
        assert!(!load_tagged_block(&mut owner, None));
    }

    #[test]
    fn load_tagged_second_ok_failure() {
        // MANF の後 ok が偽 → first/second は入るが偽で戻る
        let mut r = ScriptReader {
            tags: vec![0x4b524d58, 0x4d414e46],
            oks: vec![true, false],
            byte: 0x77,
            word: 0,
            embedded: RefCell::new(false),
        };
        let mut owner = LoadOwner::default();
        assert!(!load_tagged_block(&mut owner, Some(&mut r)));
        assert_eq!((owner.first, owner.second), (0x77, 0x77));
    }

    #[test]
    fn save_record_endian() {
        let mut written = None;
        save_form_record(Some(0x01020304), [1, 2, 3, 4, 5, 6], 0xAA, true, &mut |tag, rec, len| {
            written = Some((tag, *rec, len));
        });
        let (tag, rec, len) = written.unwrap();
        assert_eq!(tag, 0x4c455458);
        assert_eq!(len, 0x20);
        assert_eq!(rec.id, 0x04030201);
        assert_eq!(rec.field04, 0x01000000);
        assert_eq!(rec.flag1c, 0xAA); // フラグバイトはスワップ対象外
    }

    #[test]
    fn save_record_no_form() {
        let mut called = false;
        save_form_record(None, [0; 6], 0, false, &mut |_, _, _| called = true);
        assert!(!called);
    }

    #[test]
    fn notify_thread_rules() {
        let mut first = SemPair { count: 1, semaphore: 10 };
        let mut second = SemPair { count: 0, semaphore: 20 };
        let released = RefCell::new(Vec::new());
        // 同一スレッド: 何もしない
        manager_notify(7, &mut first, &mut second, 7, &mut |_| {}, &mut |_| {});
        // 別スレッド: first は count!=0 なので second のみ
        manager_notify(7, &mut first, &mut second, 8, &mut |h| released.borrow_mut().push(h), &mut |c| *c += 1);
        assert_eq!(*released.borrow(), vec![20]);
        assert_eq!(second.count, 1);
    }

    #[test]
    fn drain_rules() {
        let mut notified = false;
        assert!(task_drain_check(4, None, 0, &mut || notified = true));
        assert!(notified);
        assert!(!task_drain_check(3, None, 0, &mut || {}));
        assert!(!task_drain_check(4, Some((1, 2)), 0, &mut || {}));
        assert!(!task_drain_check(4, Some((2, 2)), 5, &mut || {}));
    }

    #[test]
    fn format_mode6() {
        assert!(!format_object_name(6, 1, 2, 3, &mut |_, _, _| panic!("must not format")));
        assert!(format_object_name(5, 1, 2, 3, &mut |_, _, _| {}));
    }
}
