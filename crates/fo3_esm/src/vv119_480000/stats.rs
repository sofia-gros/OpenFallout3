//! 雑多統計 (MiscStat) まわり。正典根拠: vv-117/canon/0048c5c0.txt,
//! 0048c610.txt, 0048c6b0.txt。書式文字列 'sMiscStat%03d' は台帳データ行
//! (audit/chunks/ledger-G012.tsv 行 76、実行ファイル .rdata から抽出)。

/// 統計スロット数。
pub const MISC_STAT_COUNT: usize = 26;

/// 統計エントリが保持するアイテム (破棄時に true で破棄される)。
pub struct StatItem {
    /// 破棄呼び出しの引数記録。
    pub destroy_args: Vec<bool>,
}

impl StatItem {
    /// 新規アイテム。
    pub fn new() -> StatItem {
        StatItem { destroy_args: Vec::new() }
    }
    /// 破棄 (引数を記録する)。
    pub fn destroy(&mut self, arg: bool) {
        self.destroy_args.push(arg);
    }
}

impl Default for StatItem {
    fn default() -> Self {
        Self::new()
    }
}

/// 統計エントリ (アイテムへの参照を持つ)。
pub struct StatEntry {
    /// 保持アイテム (無い場合もある)。
    pub item: Option<StatItem>,
}

/// 正典 0048c5c0: 26 スロットを先頭から順に走査し、エントリがあれば
/// アイテムを destroy(true) してからエントリを解放する。全走査後に
/// テーブル全体をゼロクリアする。戻り値は destroy(true) が呼ばれた
/// 回数ではなく、破棄されたアイテムの記録 (観測用)。
pub fn stat_clear_all(slots: &mut [Option<StatEntry>; MISC_STAT_COUNT]) -> Vec<bool> {
    let mut destroyed: Vec<bool> = Vec::new();
    for slot in slots.iter_mut() {
        if let Some(entry) = slot.as_mut() {
            if let Some(item) = entry.item.as_mut() {
                item.destroy(true);
                destroyed.extend_from_slice(&item.destroy_args);
            }
        }
        // エントリの解放はループ後にまとめて行う正典の memset と合わせて
        // ここで None 化する (走査順序は正典どおり)。
        *slot = None;
    }
    destroyed
}

/// 設定オブジェクト (名前文字列と入力参照を保持する 3 ワードラッパ)。
pub struct SettingObject {
    /// 13 バイトバッファの名前 (末尾 NUL 含む)。
    pub name: [u8; 13],
    /// 構築時に入力された参照 (モデルでは識別子)。
    pub input: u32,
}

/// 統計設定エントリ。正典 0048c610 のコンストラクタ結果。
pub struct StatSettingEntry {
    /// 状態値 (コンストラクタ引数 state がそのまま入る)。
    pub value: u32,
    /// 設定オブジェクト。
    pub object: SettingObject,
}

/// 正典 0048c610: value = state とし、13 バイトバッファへ
/// 'sMiscStat%03d' 書式で id を整形し (バッファ長 13 のため表示は
/// 12 文字 + NUL まで)、その文字列と input で設定オブジェクトを作る。
pub fn stat_setting_entry_new(input: u32, id: u32, state: u32) -> StatSettingEntry {
    let text = format!("sMiscStat{:03}", id);
    let mut name = [0u8; 13];
    let bytes = text.as_bytes();
    let n = bytes.len().min(12);
    name[..n].copy_from_slice(&bytes[..n]);
    StatSettingEntry { value: state, object: SettingObject { name, input } }
}

/// 個別統計 (名前と値のみを保持する。正典のコンストラクタは index を
/// フィールドへ保持しない)。
pub struct MiscStat {
    /// 統計名。
    pub name: String,
    /// 現在値。
    pub value: i32,
}

/// 正典 0048c6b0: スロット 0 が空のときだけ、26 スロット全てへ
/// 名前表の名前・初期値 0 で統計を生成する。スロット 0 が埋まって
/// いれば何もしない。
pub fn stat_manager_init(
    slots: &mut [Option<MiscStat>; MISC_STAT_COUNT],
    names: &[String; MISC_STAT_COUNT],
) {
    if slots[0].is_none() {
        for i in 0..MISC_STAT_COUNT {
            slots[i] = Some(MiscStat { name: names[i].clone(), value: 0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_all_destroys_in_order_and_zeroes() {
        let mut slots: [Option<StatEntry>; MISC_STAT_COUNT] = Default::default();
        slots[0] = Some(StatEntry { item: Some(StatItem::new()) });
        slots[1] = Some(StatEntry { item: None });
        slots[25] = Some(StatEntry { item: Some(StatItem::new()) });
        let log = stat_clear_all(&mut slots);
        assert_eq!(log, vec![true, true]);
        assert!(slots.iter().all(|s| s.is_none()));
    }

    #[test]
    fn setting_entry_name_format() {
        let e = stat_setting_entry_new(7, 5, 42);
        assert_eq!(e.value, 42);
        assert_eq!(e.object.input, 7);
        assert_eq!(&e.object.name[..12], b"sMiscStat005");
        assert_eq!(e.object.name[12], 0);
        // 4 桁 id は 12 文字で切れる
        let e2 = stat_setting_entry_new(0, 1234, 0);
        assert_eq!(&e2.object.name[..12], b"sMiscStat123");
    }

    #[test]
    fn manager_init_only_when_empty() {
        let names: [String; MISC_STAT_COUNT] =
            std::array::from_fn(|i| format!("stat{}", i));
        let mut slots: [Option<MiscStat>; MISC_STAT_COUNT] = Default::default();
        stat_manager_init(&mut slots, &names);
        assert_eq!(slots[3].as_ref().unwrap().name, "stat3");
        assert_eq!(slots[3].as_ref().unwrap().value, 0);
        slots[3].as_mut().unwrap().value = 9;
        stat_manager_init(&mut slots, &names);
        assert_eq!(slots[3].as_ref().unwrap().value, 9);
    }
}
