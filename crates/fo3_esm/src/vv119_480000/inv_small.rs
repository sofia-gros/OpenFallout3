//! インベントリ系の小関数。正典根拠: vv-117/canon/00480250.txt,
//! 00487120.txt。リストの先頭追加・除去は正典のリスト操作メソッドの
//! 意味 (先頭追加は 004852e0 の分類根拠で確認) に従う。

/// 転送先アイテム (入力を受け取る)。
pub struct ForwardItem {
    /// 受け取った入力の記録。
    pub received: Vec<u32>,
}

impl ForwardItem {
    /// 入力の転送 (正典の転送メソッド)。
    pub fn forward(&mut self, input: u32) {
        self.received.push(input);
    }
}

/// アイテムリスト (先頭・末尾を持つ)。
pub struct ForwardList {
    /// 要素列 (先頭が index 0)。
    pub items: Vec<ForwardItem>,
}

impl ForwardList {
    /// 先頭追加。
    pub fn push_head(&mut self, item: ForwardItem) {
        self.items.insert(0, item);
    }
    /// 指定要素の除去 (先頭の一致要素)。
    pub fn remove_first(&mut self) -> Option<ForwardItem> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.items.remove(0))
        }
    }
}

/// 所有者 (リストを持つ)。
pub struct ForwardOwner {
    /// リスト (無い場合もある)。
    pub list: Option<ForwardList>,
    /// 破棄された要素の記録。
    pub deleted: Vec<ForwardItem>,
}

/// 正典 00480250: 入力があれば、リストと先頭要素があれば先頭へ転送
/// して戻る。そうでなければ要素を生成して転送し、リストが無ければ
/// 作ってから先頭追加する。入力が無ければ、リストの先頭要素を
/// 除去して破棄する。
pub fn forward_or_create(owner: &mut ForwardOwner, input: Option<u32>) {
    match input {
        Some(v) => {
            if let Some(list) = owner.list.as_mut() {
                if !list.items.is_empty() {
                    list.items[0].forward(v);
                    return;
                }
            }
            let mut item = ForwardItem { received: Vec::new() };
            item.forward(v);
            if owner.list.is_none() {
                owner.list = Some(ForwardList { items: Vec::new() });
            }
            owner.list.as_mut().unwrap().push_head(item);
        }
        None => {
            if let Some(list) = owner.list.as_mut() {
                if let Some(entry) = list.remove_first() {
                    owner.deleted.push(entry);
                }
            }
        }
    }
}

/// 拡張データ 1 件。
pub struct ExtraEntry {
    /// 対象述語 (引数 false) の結果。
    pub flagged: bool,
    /// 個数取得の値。
    pub count: i16,
}

/// インベントリエントリ。
pub struct InvEntry {
    /// フォーム識別子。
    pub form: u32,
    /// 拡張データ列。
    pub extras: Vec<ExtraEntry>,
}

impl InvEntry {
    /// 対象の拡張データがあるか (先頭から走査し value の無いノードで止まる
    /// 正典の形は、モデルでは列の走査に一致する)。
    pub fn has_extra(&self) -> bool {
        self.extras.iter().any(|e| e.flagged)
    }
    /// 個数: 最初の対象拡張データの個数。無ければ 1。
    pub fn get_count(&self) -> i32 {
        for e in self.extras.iter() {
            if e.flagged {
                return e.count as i32;
            }
        }
        1
    }
}

/// 拡張データ処理の外部関数 (引数: changed 参照, フォーム, 個数,
/// 引数, フラグ 3 個)。戻り値は changed の最終値。
pub trait ExtraProcessor {
    /// 処理を行い、変更があったかを返す。
    fn process(
        &mut self,
        form: u32,
        count: i32,
        argument: u32,
        flags: (bool, bool, bool),
    ) -> bool;
}

/// 正典 00487120: エントリ列を先頭から走査し、対象拡張データを持つ
/// エントリについて (フォーム, 個数, argument, false, false, true) で
/// 処理を呼ぶ。変更があったら走査を先頭からやり直し、無ければ次へ
/// 進む。エントリが無い位置はそのまま次へ進む。
pub fn extra_fixup_pass(
    entries: &[Option<InvEntry>],
    argument: u32,
    processor: &mut dyn ExtraProcessor,
) {
    let mut position = 0usize;
    while position < entries.len() {
        match &entries[position] {
            Some(entry) if entry.has_extra() => {
                let count = entry.get_count();
                let changed = processor.process(entry.form, count, argument, (false, false, true));
                if changed {
                    position = 0;
                } else {
                    position += 1;
                }
            }
            _ => {
                position += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_paths() {
        let mut o = ForwardOwner { list: None, deleted: vec![] };
        forward_or_create(&mut o, Some(7));
        assert_eq!(o.list.as_ref().unwrap().items.len(), 1);
        assert_eq!(o.list.as_ref().unwrap().items[0].received, vec![7]);
        // 先頭があれば転送のみ
        forward_or_create(&mut o, Some(8));
        assert_eq!(o.list.as_ref().unwrap().items.len(), 1);
        assert_eq!(o.list.as_ref().unwrap().items[0].received, vec![7, 8]);
        // 入力なしで先頭を除去・破棄
        forward_or_create(&mut o, None);
        assert_eq!(o.list.as_ref().unwrap().items.len(), 0);
        assert_eq!(o.deleted.len(), 1);
    }

    struct Proc {
        calls: Vec<(u32, i32, u32, (bool, bool, bool))>,
        change_first: bool,
    }
    impl ExtraProcessor for Proc {
        fn process(&mut self, form: u32, count: i32, argument: u32, flags: (bool, bool, bool)) -> bool {
            self.calls.push((form, count, argument, flags));
            if self.change_first {
                self.change_first = false;
                return true;
            }
            false
        }
    }

    #[test]
    fn fixup_restarts_on_change() {
        let entries = vec![
            Some(InvEntry {
                form: 10,
                extras: vec![ExtraEntry { flagged: true, count: 3 }],
            }),
            None,
            Some(InvEntry { form: 11, extras: vec![] }),
        ];
        let mut p = Proc { calls: vec![], change_first: true };
        extra_fixup_pass(&entries, 42, &mut p);
        // 変更で先頭から再走査するため同じエントリが 2 回処理される
        assert_eq!(p.calls.len(), 2);
        assert_eq!(p.calls[0], (10, 3, 42, (false, false, true)));
        assert_eq!(p.calls[1], (10, 3, 42, (false, false, true)));
    }
}
