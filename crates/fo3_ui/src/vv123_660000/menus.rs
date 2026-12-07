//! メニュー構築群。正典根拠: f3blk_00660000_o2.cpp
//! 00662dc0 (21930-22017), 006631f0 (27233-27321), 00663620 (16260-16348),
//! 006647d0 (23058-23148) (同型の項目追加), 006698e0 (22018-22153),
//! 0066a700 (27066-27186)。

/// リストメニューのモデル (項目追加の対象)。
pub struct ListMenu {
    /// 親タイルがあるか。
    pub has_parent: bool,
    /// テンプレート名があるか。
    pub has_template: bool,
    /// 親の trait 値 (スクロールバー結線の判定用)。
    pub parent_trait: f32,
    /// フラグ (bit0 で並べ替え後の後処理が変わる)。
    pub flags: u8,
    /// 項目数。
    pub count: u16,
    /// 項目列 (タイル識別子, オブジェクト識別子)。
    pub items: Vec<(i32, i32)>,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl ListMenu {
    /// 正典の項目追加 (00662dc0 系 4 変種で同型):
    /// 親が無い、または テンプレートも名前も無ければ 0 を返す。
    /// tile を作り、trait 0xfaa が無ければ既定値を書き、text があれば
    /// テキスト trait へ書く。sort があれば Item(tile, obj) を作って
    /// sort キー付きで並べ替え挿入し、無ければ末尾追加して連番を書く。
    /// 項目が 1 件だけになり親 trait が正ならスクロールバーを結線する。
    /// 戻りは作った tile の識別子 (失敗は None)。
    pub fn add_list_item(
        &mut self,
        obj: i32,
        text: Option<&str>,
        sort_key: Option<i32>,
        name: Option<&str>,
        new_tile: i32,
        tile_has_default_trait: bool,
        default_trait_value: f32,
    ) -> Option<i32> {
        if !self.has_parent || (!self.has_template && name.is_none()) {
            return None;
        }
        self.log.push(format!("create_tile:{}", new_tile));
        if !tile_has_default_trait {
            self.log.push(format!("write_default_trait:{}", default_trait_value));
        }
        if let Some(t) = text {
            self.log.push(format!("write_text:{}", t));
        }
        if let Some(key) = sort_key {
            self.log.push(format!("insert_sorted:{}:{}:{}", new_tile, obj, key));
            self.items.push((new_tile, obj));
            if self.flags & 1 != 0 {
                self.log.push("reindex".into());
            }
        } else {
            self.log.push(format!("append:{}:{}", new_tile, obj));
            self.items.push((new_tile, obj));
            if self.flags & 1 != 0 {
                self.log.push(format!("refresh_tile:{}", new_tile));
                self.log.push("tail_refresh".into());
            }
            let c = self.count;
            self.count += 1;
            self.log.push(format!("write_index:{}:{}", new_tile, c));
        }
        if self.items.len() == 1 && self.parent_trait > 0.0 {
            self.log.push("scrollbar_link".into());
        }
        Some(new_tile)
    }
}

/// メッセージエントリ。正典 006698e0 が構築する対象。
pub struct MessageEntry {
    /// アイコンファイル名。
    pub icon: String,
    /// タイトル (空でない場合のみ保持)。
    pub title: Option<String>,
    /// 本文。
    pub message: String,
    /// ボタンテキスト (';' 連結)。
    pub buttons_text: String,
    /// 先頭ボタンの結果値。
    pub first_button_result: i32,
    /// ホットキー列。
    pub hotkeys: String,
    /// 結果コールバック (識別子で保持)。
    pub callback: i32,
    /// 警告コンテキスト。
    pub warning_context: i32,
}

/// 正典 006698e0: エントリを生成し callback を格納する。各ボタン文字列
/// について '&' があれば次の 1 文字をホットキーへ追加して '&' を除去し、
/// 空白単独でなければボタンテキストへ追加し、常時 ';' を追加する。
/// ボタン列は可変引数の列として引数で受ける。末尾で表示条件により
/// 通知か表示呼出を行い true を返す。
pub fn build_message_entry(
    message: &str,
    icon: &str,
    title: &str,
    callback: i32,
    first_button_result: i32,
    warning_context: i32,
    buttons: &[&str],
    suppressed: bool,
    current_present: bool,
    counter: i32,
    log: &mut Vec<String>,
) -> MessageEntry {
    let mut entry = MessageEntry {
        icon: icon.to_string(),
        title: None,
        message: message.to_string(),
        buttons_text: String::new(),
        first_button_result,
        hotkeys: String::new(),
        callback,
        warning_context,
    };
    if !title.is_empty() {
        entry.title = Some(title.to_string());
    }
    for raw in buttons {
        let mut s = raw.to_string();
        if s.is_empty() {
            break;
        }
        if let Some(pos) = s.find('&') {
            let hot: String = s.chars().skip(pos + 1).take(1).collect();
            entry.hotkeys.push_str(&hot);
            s.remove(pos);
        }
        if s != " " {
            entry.buttons_text.push_str(&s);
        }
        entry.buttons_text.push(';');
    }
    log.push("add_entry".into());
    if !suppressed && !current_present {
        if counter > 1 {
            log.push("notify".into());
        } else {
            log.push("show".into());
        }
    }
    entry
}

/// 数量メニューのモデル。正典 0066a700 の対象。
pub struct QuantityMenuBuilder {
    /// 旧メニューがあるか。
    pub has_old: bool,
    /// 構築フラグ。
    pub build_flag: bool,
    /// メニューが取れたか・ID が一致するか。
    pub menu_ok: bool,
    /// メニュー自体が取れたか (失敗経路の delete 条件の前半)。
    pub menu_present: bool,
    /// メニューのルートタイルがあるか (失敗経路の delete 条件の後半)。
    pub menu_has_root: bool,
    /// 子タイル 6 件の有無。
    pub children: [bool; 6],
    /// 解像度 trait の値。
    pub resolution_trait: f32,
    /// 言語が英語か。
    pub english: bool,
    /// 背景係数。
    pub background_factor: f32,
    /// 保存される callback。
    pub stored_callback: Option<i32>,
    /// 主タイルへの書込記録 (trait, 値)。
    pub writes: Vec<(i32, f32)>,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl QuantityMenuBuilder {
    /// 正典 0066a700: 旧メニューを消し、構築フラグを取り、tile を読み、
    /// メニューが一致すればまず tile をメニューへ取り付ける呼出
    /// (引数 false) を行い、子 6 件を確認し (欠落で 0)、音を鳴らし、
    /// 解像度 trait が 6006.0f か 102.0 なら適用値を書く。
    /// value=min(initial,max), bigStep=max(max/20,1) (>10 なら %10 を引く),
    /// smallStep=max(max/4,1) を計算順に書き、callback を大域へ格納する。
    /// 非英語ならラベル 3 件、構築フラグがあれば背景 alpha を書く。
    /// 背景 alpha は float を double へ昇格して 255.0 を掛け float へ
    /// 戻す (バイナリ 0x66a988-0x66a99f: flds → fmul QWORD 255.0 →
    /// fstp DWORD)。失敗経路の delete は メニュー有 && ルート有 の
    /// 条件付きでのみ記録される。
    pub fn create_quantity_menu(&mut self, max: i32, callback: i32, initial: i32) -> bool {
        if self.has_old {
            self.log.push("delete_old".into());
        }
        let flag = self.build_flag;
        self.log.push("load_tile".into());
        if self.menu_ok {
            self.log.push("attach_tile:false".into());
            for i in 0..6 {
                if !self.children[i] {
                    return false;
                }
            }
            self.log.push("sound".into());
            if self.resolution_trait == 6006.0 || self.resolution_trait == 102.0 {
                self.log.push("apply_resolution".into());
            }
            let value = initial.min(max);
            let mut big_step = (max / 20).max(1);
            let small_step = (max / 4).max(1);
            if big_step > 10 {
                big_step -= big_step % 10;
            }
            self.writes.push((0x1004, max as f32));
            self.writes.push((0x1006, value as f32));
            self.writes.push((0x1007, big_step as f32));
            self.writes.push((0x1008, small_step as f32));
            self.writes.push((0xff0, 0.0));
            self.stored_callback = Some(callback);
            if !self.english {
                self.log.push("labels_localized".into());
            }
            if flag {
                let f = ((self.background_factor as f64) * 255.0) as f32;
                self.log.push(format!("background_alpha:{}", f));
            }
            self.log.push("begin".into());
            return true;
        }
        if self.menu_present && self.menu_has_root {
            self.log.push("delete_failed_menu".into());
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_item_requires_parent_and_template() {
        let mut m = ListMenu { has_parent: false, has_template: true, parent_trait: 0.0, flags: 0, count: 0, items: Vec::new(), log: Vec::new() };
        assert_eq!(m.add_list_item(1, None, None, None, 10, true, 0.0), None);
    }

    #[test]
    fn add_item_append_writes_index() {
        let mut m = ListMenu { has_parent: true, has_template: true, parent_trait: 1.0, flags: 1, count: 0, items: Vec::new(), log: Vec::new() };
        let r = m.add_list_item(7, Some("hi"), None, None, 10, false, 3.5);
        assert_eq!(r, Some(10));
        assert!(m.log.contains(&"write_text:hi".to_string()));
        assert!(m.log.contains(&"write_index:10:0".to_string()));
        assert!(m.log.contains(&"scrollbar_link".to_string()));
        assert_eq!(m.count, 1);
    }

    #[test]
    fn message_entry_hotkeys_and_callback() {
        let mut log = Vec::new();
        let e = build_message_entry("msg", "icon", "T", 99, 1, 2, &["&Yes", "&No"], false, false, 1, &mut log);
        assert_eq!(e.callback, 99);
        assert_eq!(e.hotkeys, "YN");
        assert_eq!(e.buttons_text, "Yes;No;");
        assert_eq!(e.title.as_deref(), Some("T"));
    }

    #[test]
    fn quantity_steps() {
        let mut b = QuantityMenuBuilder {
            has_old: true,
            build_flag: true,
            menu_ok: true,
            menu_present: true,
            menu_has_root: true,
            children: [true; 6],
            resolution_trait: 102.0,
            english: true,
            background_factor: 0.5,
            stored_callback: None,
            writes: Vec::new(),
            log: Vec::new(),
        };
        assert!(b.create_quantity_menu(250, 42, 300));
        assert_eq!(b.writes[1], (0x1006, 250.0));
        assert_eq!(b.writes[2], (0x1007, 10.0));
        assert_eq!(b.writes[3], (0x1008, 62.0));
        assert_eq!(b.stored_callback, Some(42));
        // 取り付け呼出は子確認より前に記録される。
        assert_eq!(b.log[2], "attach_tile:false");
        // alpha は double 昇格→255.0 乗算→float の値で記録される。
        let expected = ((0.5f32 as f64) * 255.0) as f32;
        assert!(b.log.contains(&format!("background_alpha:{}", expected)));
    }

    #[test]
    fn quantity_failure_delete_is_conditional() {
        // メニューはあるがルートが無い失敗経路では delete は記録されない。
        let mut b = QuantityMenuBuilder {
            has_old: false,
            build_flag: false,
            menu_ok: false,
            menu_present: true,
            menu_has_root: false,
            children: [true; 6],
            resolution_trait: 0.0,
            english: true,
            background_factor: 0.0,
            stored_callback: None,
            writes: Vec::new(),
            log: Vec::new(),
        };
        assert!(!b.create_quantity_menu(10, 1, 1));
        assert!(!b.log.contains(&"delete_failed_menu".to_string()));
        b.menu_has_root = true;
        assert!(!b.create_quantity_menu(10, 1, 1));
        assert!(b.log.contains(&"delete_failed_menu".to_string()));
    }
}
