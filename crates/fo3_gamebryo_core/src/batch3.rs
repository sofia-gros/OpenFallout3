//! バッチ3: ファイル書き出し開始、アクション追加、チェーン合算、
//! 監視対象の終了処理、エントリ追加、パラメータ抽出などの下書き。

// ---- ファイル書き出し開始 ----

/// 書き出しファイルの状態。
#[derive(Clone, Debug, Default)]
pub struct WriterFile {
    /// 名前。
    pub name: Vec<u8>,
    /// ヘッダ文字列。
    pub header: Vec<u8>,
    /// 開いているかどうか。
    pub open: bool,
}

impl WriterFile {
    /// 閉じる: 開いていれば閉じシームを呼び、名前を空にし、閉状態にする。
    pub fn close(&mut self, mut close_file: impl FnMut()) {
        if self.open {
            close_file();
        }
        self.name = Vec::new();
        self.open = false;
    }

    /// 書き出し開始: まず閉じ、書き込みバイナリで開く (シーム)。
    /// 開けなければ報告シーム (重大度 5, 名前) を呼んで false。
    /// ヘッダ書き込み (シーム) に失敗したら報告し、閉じて false。
    /// 成功したら名前を保持して true。
    pub fn open_for_write(
        &mut self,
        name: Vec<u8>,
        mut open_file: impl FnMut(&[u8]) -> bool,
        mut write_header: impl FnMut(&[u8]) -> bool,
        mut report: impl FnMut(i32, &[u8]),
        mut close_file: impl FnMut(),
    ) -> bool {
        self.close(&mut close_file);
        if !open_file(&name) {
            report(5, &name);
            return false;
        }
        self.open = true;
        if !write_header(&self.header.clone()) {
            report(5, &name);
            self.close(&mut close_file);
            return false;
        }
        self.name = name;
        true
    }
}

// ---- アクションの追加 ----

/// 浮動小数アクション (種別と値)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatAction {
    /// 種別。生成直後は 2000、直後に呼び出し側の種別で上書きされる。
    pub action_type: i32,
    /// 値。
    pub value: f32,
}

/// アクション列の末尾へ新しいアクションを追加する。
/// 生成 (種別 2000 で初期化)、値の代入、種別の代入の順序を保つ。
pub fn append_action(actions: &mut Vec<FloatAction>, action_type: i32, value: f32) {
    let mut action = FloatAction { action_type: 2000, value: 0.0 };
    action.value = value;
    action.action_type = action_type;
    actions.push(action);
}

// ---- チェーン合算 (次リンク型) ----

/// 値エントリの参照先タイル: 次リンクと値照会を持つ。
pub struct SumTile<'a> {
    /// 次のタイル。
    pub next: Option<&'a SumTile<'a>>,
}

/// 次リンクを辿る合算: 自分の 0xfa1 値 (なければ 0) から始め、
/// チェーン各タイルについて 0xfa8 値が存在しその値が 0 でなければ、
/// そのタイルの 0xfa1 値 (なければ 0) を加える。
pub fn sum_along_next_chain(
    first: &SumTile<'_>,
    lookup: impl Fn(&SumTile<'_>, i32) -> Option<f32>,
) -> f32 {
    let mut sum = lookup(first, 0xfa1).unwrap_or(0.0);
    let mut tile = first.next;
    while let Some(t) = tile {
        if let Some(v) = lookup(t, 0xfa8) {
            if v != 0.0 {
                let w = lookup(t, 0xfa1).unwrap_or(0.0);
                sum += w;
            }
        }
        tile = t.next;
    }
    sum
}

// ---- チェーン合算 (親リンク型) ----

/// 親リンクを持つタイル。
pub struct ParentTile<'a> {
    /// 親タイル。
    pub parent: Option<&'a ParentTile<'a>>,
}

/// 親チェーンの合算: 自分の 0xfa2 値 (なければ 0) から始め、親を辿り、
/// 0xfa8 値が存在し 0 でなければ、そのタイルの 0xfa2 値 (なければ 0) を加える。
pub fn sum_along_parent_chain(
    first: &ParentTile<'_>,
    lookup: impl Fn(&ParentTile<'_>, i32) -> Option<f32>,
) -> f32 {
    let head = lookup(first, 0xfa2);
    let mut sum = head.unwrap_or(0.0);
    let mut tile = first.parent;
    while let Some(t) = tile {
        if let Some(flag) = lookup(t, 0xfa8) {
            if flag != 0.0 {
                let add = lookup(t, 0xfa2).unwrap_or(0.0);
                sum = add + sum;
            }
        }
        tile = t.parent;
    }
    sum
}

// ---- メニューの対象設定 ----

/// 対象設定の副作用を順序どおりに行う: テキスト設定シーム (0xfcc, 大域テキスト, true)、
/// 対象ポインタの代入、フラグシーム (0x30)。
pub fn set_menu_target(
    mut set_text: impl FnMut(i32, &[u8], bool),
    global_text: &[u8],
    mut assign: impl FnMut(),
    mut apply_flags: impl FnMut(i32),
) {
    set_text(0xfcc, global_text, true);
    assign();
    apply_flags(0x30);
}

// ---- 監視対象の終了処理 ----

/// 終了処理。アクティブバイトが立っている場合:
/// id が 0x3e5 なら何もしない。待機シームの結果が 0x3e4 でも何もしない。
/// カウンタが 0 なら 0 を書き戻し (原典の代入どおり)、ポインタを読み、
/// アクティブバイトを落としてから、ポインタがあれば解放シームを呼びポインタを 0 にする。
/// アクティブでない場合は初期化シーム 2 件を順に呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn watcher_teardown(
    raw: &mut [u8],
    mut wait_result: impl FnMut(u32) -> u32,
    mut release: impl FnMut(usize),
    mut init_first: impl FnMut(),
    mut init_second: impl FnMut(),
) {
    fn get_u32(raw: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(raw[offset..offset + 4].try_into().unwrap())
    }
    fn set_u32(raw: &mut [u8], offset: usize, value: u32) {
        raw[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }
    if raw[0x24] != 0 {
        let pid = get_u32(raw, 8);
        if pid == 0x3e5 {
            return;
        }
        if wait_result(pid) == 0x3e4 {
            return;
        }
        if get_u32(raw, 0x14278) == 0 {
            set_u32(raw, 0x14278, 0);
        }
        let pointer = get_u32(raw, 0x6c) as usize;
        raw[0x24] = 0;
        if pointer != 0 {
            release(pointer);
            set_u32(raw, 0x6c, 0);
        }
    } else {
        init_first();
        init_second();
    }
}

// ---- エントリ追加 ----

/// 固定長エントリ表 (5 件) への追加。有効シームが真で値が 0 でない場合だけ、
/// 現在件数の位置へ (source, value) を書き、件数を増やす。
pub fn append_entry(
    entries: &mut [(i32, i32); 5],
    count: &mut i32,
    source: i32,
    value: i32,
    enabled: impl Fn() -> bool,
) {
    if enabled() && value != 0 {
        entries[*count as usize].1 = value;
        entries[*count as usize].0 = source;
        *count += 1;
    }
}

// ---- テキストからのパラメータ抽出 ----

/// 括弧内パラメータを抽出する。テキストが空、または出力先がなければ
/// 最小値 (0x80000000) を返す。走査は最大 0xff 文字までで、各位置で
/// 出力と作業バッファの次位置を 0 で初期化しながら進む。
/// '(' でパラメータ開始、')' で走査終了、それ以外は開始前なら作業バッファへ、
/// 開始後ならパラメータへ写す。最後に作業バッファで照会シームを呼び、
/// その結果 (初期値は最小値) を返す。
pub fn extract_parameter(
    text: &[u8],
    param_out: Option<&mut [u8; 256]>,
    mut lookup: impl FnMut(&[u8], &mut u32),
) -> i32 {
    let param = match param_out {
        Some(p) => p,
        None => return i32::MIN,
    };
    if text.is_empty() || text[0] == 0 {
        return i32::MIN;
    }
    let mut param_index: i32 = -1;
    param[0] = 0;
    let mut work = [0u8; 256];
    let mut a: usize = 0;
    while a < 0xff && a < text.len() && text[a] != 0 {
        param[a + 1] = 0;
        work[a + 1] = 0;
        if text[a] == b'(' {
            param_index = 0;
        } else if text[a] == b')' {
            break;
        } else if param_index >= 0 {
            param[param_index as usize] = text[a];
            param_index += 1;
        } else {
            work[a] = text[a];
        }
        a += 1;
    }
    let mut result: u32 = 0x80000000;
    let work_len = work.iter().position(|&b| b == 0).unwrap_or(work.len());
    lookup(&work[..work_len], &mut result);
    result as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_entry_rules() {
        let mut entries = [(0, 0); 5];
        let mut count = 0;
        append_entry(&mut entries, &mut count, 7, 42, || true);
        assert_eq!(entries[0], (7, 42));
        assert_eq!(count, 1);
        append_entry(&mut entries, &mut count, 8, 0, || true);
        assert_eq!(count, 1);
        append_entry(&mut entries, &mut count, 9, 1, || false);
        assert_eq!(count, 1);
    }

    #[test]
    fn extract_parameter_cases() {
        let mut param = [0u8; 256];
        let result = extract_parameter(b"Name(abc)", Some(&mut param), |text, out| {
            assert_eq!(text, b"Name");
            *out = 123;
        });
        assert_eq!(result, 123);
        assert_eq!(&param[..3], b"abc");
        let mut param2 = [0u8; 256];
        let result2 = extract_parameter(b"", Some(&mut param2), |_, _| panic!("no lookup"));
        assert_eq!(result2, i32::MIN);
        let result3 = extract_parameter(b"x", None, |_, _| panic!("no lookup"));
        assert_eq!(result3, i32::MIN);
    }

    #[test]
    fn watcher_teardown_paths() {
        let mut raw = vec![0u8; 0x14280];
        raw[0x24] = 1;
        raw[8..12].copy_from_slice(&0x3e5u32.to_le_bytes());
        let mut released = Vec::new();
        watcher_teardown(&mut raw, |_| 0, |p| released.push(p), || panic!("no init"), || panic!("no init"));
        assert!(released.is_empty());
        assert_eq!(raw[0x24], 1);
        // 通常終了: ポインタ解放とフラグ消去。
        raw[8..12].copy_from_slice(&7u32.to_le_bytes());
        raw[0x6c..0x70].copy_from_slice(&0x1234u32.to_le_bytes());
        watcher_teardown(&mut raw, |_| 0, |p| released.push(p), || panic!("no init"), || panic!("no init"));
        assert_eq!(released, vec![0x1234]);
        assert_eq!(raw[0x24], 0);
        assert_eq!(&raw[0x6c..0x70], &[0, 0, 0, 0]);
        // 非アクティブ: 初期化 2 件。
        let calls = std::cell::Cell::new(0u32);
        watcher_teardown(&mut raw, |_| 0, |_| {}, || calls.set(calls.get() * 10 + 1), || calls.set(calls.get() * 10 + 2));
        assert_eq!(calls.get(), 12);
    }

    #[test]
    fn parent_chain_sum() {
        let leaf = ParentTile { parent: None };
        let root = ParentTile { parent: Some(&leaf) };
        // root: 0xfa2 = 1.5; leaf: 0xfa8 = 2.0 (非ゼロ), 0xfa2 = 0.5 → 合計 2.0。
        let sum = sum_along_parent_chain(&root, |tile, id| {
            if std::ptr::eq(tile, &root) {
                match id {
                    0xfa2 => Some(1.5),
                    _ => None,
                }
            } else {
                match id {
                    0xfa8 => Some(2.0),
                    0xfa2 => Some(0.5),
                    _ => None,
                }
            }
        });
        assert_eq!(sum, 2.0);
    }
}
