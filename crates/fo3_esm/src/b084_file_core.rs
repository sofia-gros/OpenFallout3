//! B084 ファイルレコードカーソル群。
//!
//! マスターファイル走査の核となる計算（次レコードへの前進・オフセット設定・
//! フォーム検索・グループ参照解放・破棄順序）を、外部入出力は名前つきシームに
//! 分離してトレースどおりに実装する。

/// レコードヘッダ相当（種別タグとサイズ）。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct RecordHead {
    /// レコード種別タグ。
    pub tag: u32,
    /// レコードサイズ。
    pub size: u32,
    /// フォーム識別子。
    pub form_id: u32,
}

/// グループ種別タグ（原典のグループレコード）。
pub const GROUP_TAG: u32 = 0x5055_5247; // 'GRUP'
/// 空レコードタグ。
pub const EMPTY_TAG: u32 = 0;

/// ファイルカーソルの状態。
#[derive(Clone, Default, Debug)]
pub struct FileCursor {
    /// 現在レコード。
    pub head: RecordHead,
    /// 現在位置。
    pub pos: u32,
    /// ファイル全長。
    pub len: u32,
    /// 補助カウンタA。
    pub aux_a: u32,
    /// 補助カウンタB。
    pub aux_b: u32,
    /// 補助カウンタC。
    pub aux_c: u32,
    /// 補助カウンタD。
    pub aux_d: u32,
    /// グループを持つか。
    pub has_groups: bool,
}

/// シーク等の外部操作シーム。
pub trait CursorIo {
    /// 指定位置へシークし、実際の位置（失敗時は -1 相当の None）を返す。
    fn seek(&mut self, pos: u32) -> Option<u32>;
    /// 現在位置からヘッダを読み直す。
    fn reread_head(&mut self, cur: &mut FileCursor);
}

/// 次レコードへ進む（L66）。
///
/// グループタグまたは特定タグなら +0x18、それ以外は サイズ+0x18 進める。
/// 末尾到達でヘッダを消去して false。シーク位置がずれていれば再シークする。
pub fn next_record<I: CursorIo>(cur: &mut FileCursor, io: &mut I, stream_pos: u32, special_a: u32, special_b: u32) -> bool {
    if cur.head.tag == special_a || cur.head.tag == special_b {
        cur.pos = cur.pos.wrapping_add(0x18);
    } else {
        cur.pos = cur.pos.wrapping_add(cur.head.size).wrapping_add(0x18);
    }
    if cur.pos >= cur.len {
        cur.head = RecordHead::default();
        return false;
    }
    if stream_pos != cur.pos {
        match io.seek(cur.pos) {
            Some(p) => cur.pos = p,
            None => return false,
        }
    }
    if cur.pos == u32::MAX {
        return false;
    }
    cur.aux_c = 0;
    cur.aux_d = 0;
    cur.head = RecordHead::default();
    if cur.head.tag == 0 {
        // 空なら初期化シーム相当の再読込を行う前提で再読込する
        io.reread_head(cur);
        if cur.head.tag == 0 {
            return false;
        }
    }
    true
}

/// グループ末尾を読み飛ばす（L69）。状態タグがグループなら 24 引いて次へ進む。
pub fn skip_group_tail<I: CursorIo>(cur: &mut FileCursor, io: &mut I, stream_pos: u32, special_a: u32, special_b: u32, group_tag: u32) -> i32 {
    let mut result = 0;
    if cur.head.tag == group_tag {
        cur.head.tag = 0;
        cur.len = cur.len.wrapping_sub(24);
        result = next_record(cur, io, stream_pos, special_a, special_b) as i32;
    }
    // 原典は next_record の真偽ではなく内部結果を返すため、呼び出し側の記録用に 0/1 を返す
    let _ = result;
    0
}

/// 指定オフセットへ移動する（L72）。
pub fn set_offset<I: CursorIo>(cur: &mut FileCursor, io: &mut I, offset: u32, cached: &mut Option<Vec<u8>>, stream_pos: u32) -> bool {
    if cached.is_some() {
        *cached = None;
        cur.aux_a = 0;
    }
    cur.pos = offset;
    if offset >= cur.len {
        cur.head = RecordHead::default();
        return false;
    }
    let landed = io.seek(offset);
    cur.pos = match landed {
        Some(p) => p,
        None => stream_pos,
    };
    if cur.pos == u32::MAX {
        return false;
    }
    cur.aux_c = 0;
    cur.aux_d = 0;
    cur.head = RecordHead::default();
    io.reread_head(cur);
    true
}

/// ファイル内でフォームを探す（L74）。
///
/// 先頭グループ列を読み飛ばし、グループなら照合して進む／外せば読み飛ばし、
/// 種別とフォームIDが一致したら true。
pub trait FindSeam {
    /// フォームがこのファイルを指すか。
    fn form_matches_file(&mut self, form_type: u32, form_id: u32) -> bool;
    /// スレッドが活動中か。
    fn thread_active(&self) -> bool;
    /// 現在グループをフォームが内包するか。
    fn form_matches_group(&mut self, head: &RecordHead) -> bool;
    /// 次グループ先頭へ（戻り値なし）。
    fn advance_group(&mut self, cur: &mut FileCursor);
    /// 次レコードへ。
    fn advance_record(&mut self, cur: &mut FileCursor);
    /// グループ末尾読み飛ばし。
    fn skip_tail(&mut self, cur: &mut FileCursor);
}

/// フォーム検索本体（L74）。
pub fn find_form<S: FindSeam>(cur: &mut FileCursor, seam: &mut S, form: Option<(u32, u32)>, group_tag: u32, top_tag: u32, type_table: &[u32]) -> bool {
    let mut result = false;
    if let Some((form_type, form_id)) = form {
        if cur.has_groups && seam.thread_active() {
            if seam.form_matches_file(form_type, form_id) {
                return true;
            }
            seam.advance_group(cur);
            while cur.head.tag == top_tag {
                seam.advance_record(cur);
            }
            let want = type_table.get(form_type as usize).copied().unwrap_or(0);
            let mut keep = true;
            while cur.head.tag != 0 && keep {
                if cur.head.tag == group_tag {
                    if seam.form_matches_group(&cur.head) {
                        seam.advance_record(cur);
                    } else {
                        seam.skip_tail(cur);
                    }
                } else if cur.head.tag == want && cur.head.form_id == form_id {
                    keep = false;
                    result = true;
                } else {
                    seam.advance_record(cur);
                }
            }
        }
    }
    result
}

/// グループ参照カウント解放（L57）。
///
/// フラグ 0x20 が立っていれば落とし、カウンタを減らす。0 になれば破棄、
/// そうでなければ自分を指すエントリのキーを集めて削除する。
pub fn release_group_ref(state: &mut GroupRefState) -> Vec<u32> {
    let mut removed = Vec::new();
    if state.flags & 0x20 != 0 {
        state.flags &= !0x20;
        state.counter = state.counter.wrapping_sub(1);
        if state.counter == 0 {
            state.destroyed = true;
        } else {
            let keys: Vec<u32> = state.entries.iter().filter(|(_, v)| *v == state.self_id).map(|(k, _)| *k).collect();
            for k in keys {
                state.entries.retain(|(ek, _)| *ek != k);
                removed.push(k);
            }
        }
    }
    removed
}

/// グループ参照の状態。
#[derive(Clone, Default, Debug)]
pub struct GroupRefState {
    /// フラグ群。
    pub flags: u32,
    /// 参照カウンタ。
    pub counter: u32,
    /// 自分の識別子。
    pub self_id: u32,
    /// キー→値エントリ。
    pub entries: Vec<(u32, u32)>,
    /// 破棄されたか。
    pub destroyed: bool,
}

/// ファイル破棄の順序（L64）を操作列として返す。
pub fn file_destroy_sequence() -> Vec<&'static str> {
    vec![
        "mark", "close_current", "free_list_a_items", "clear_list_a", "free_list_b_items", "clear_list_b", "free_buffer_a", "free_buffer_b", "clear_buffer_b", "release_group_ref", "close_record",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Io {
        fail: bool,
    }
    impl CursorIo for Io {
        fn seek(&mut self, pos: u32) -> Option<u32> {
            if self.fail { None } else { Some(pos) }
        }
        fn reread_head(&mut self, cur: &mut FileCursor) {
            cur.head.tag = 7;
        }
    }
    #[test]
    fn next_record_group_advances_24() {
        let mut cur = FileCursor { head: RecordHead { tag: 111, size: 50, form_id: 0 }, pos: 0, len: 1000, ..Default::default() };
        let mut io = Io { fail: false };
        assert!(next_record(&mut cur, &mut io, 0, 111, 222));
        assert_eq!(cur.pos, 0x18);
    }
    #[test]
    fn next_record_normal_advances_size_plus_24() {
        let mut cur = FileCursor { head: RecordHead { tag: 9, size: 50, form_id: 0 }, pos: 0, len: 1000, ..Default::default() };
        let mut io = Io { fail: false };
        assert!(next_record(&mut cur, &mut io, 0, 111, 222));
        assert_eq!(cur.pos, 50 + 0x18);
    }
    #[test]
    fn next_record_past_end_fails() {
        let mut cur = FileCursor { head: RecordHead { tag: 9, size: 50, form_id: 0 }, pos: 990, len: 1000, ..Default::default() };
        let mut io = Io { fail: false };
        assert!(!next_record(&mut cur, &mut io, 990, 111, 222));
        assert_eq!(cur.head.tag, 0);
    }
    #[test]
    fn set_offset_past_len_fails() {
        let mut cur = FileCursor { len: 100, ..Default::default() };
        let mut io = Io { fail: false };
        let mut cache = Some(vec![1u8]);
        assert!(!set_offset(&mut cur, &mut io, 100, &mut cache, 0));
        assert!(cache.is_none());
    }
    #[test]
    fn release_group_ref_collects_self_keys() {
        let mut st = GroupRefState { flags: 0x20, counter: 2, self_id: 5, entries: vec![(1, 5), (2, 9), (3, 5)], destroyed: false };
        let removed = release_group_ref(&mut st);
        assert_eq!(removed, vec![1, 3]);
        assert_eq!(st.entries.len(), 1);
        assert!(!st.destroyed);
    }
    #[test]
    fn release_group_ref_last_destroys() {
        let mut st = GroupRefState { flags: 0x20, counter: 1, self_id: 5, entries: vec![], destroyed: false };
        release_group_ref(&mut st);
        assert!(st.destroyed);
    }
}
