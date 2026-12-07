//! 雑多な小関数群。正典根拠: f3blk_00660000_o2.cpp
//! 0066a540 (5384-5471), 0066a6c0 (7901-7922), 0066bc70 (4100-4130),
//! 0066c6d0 (2356-2366), 00671b10 (34878-34902), 0067a5f0 (単独),
//! 00673c10 (14788-14798), 00674820 (17802-17830), 006673f0 (16927-17041),
//! 00674eb0 (34811-34853), 0066a3a0 (2367-2372)。

/// 対象を持つ所有者。正典 0066a540 の対象。
pub struct GuardedOwner {
    /// 対象があるか。
    pub has_target: bool,
    /// タイル trait 書込の記録。
    pub log: Vec<String>,
    /// 状態 (後段で 2 になる)。
    pub state: i32,
}

impl GuardedOwner {
    /// 正典 0066a540: item があれば対象リストへ item 自体を渡して追加し、
    /// 対象を更新し、後処理を呼ぶ。その後 (item の有無にかかわらず)
    /// tile へ trait=1.0f を書き state=2 とする。
    pub fn guarded_item_update(&mut self, item: Option<i32>) {
        if let Some(id) = item {
            if self.has_target {
                self.log.push(format!("list_append:{}", id));
                self.log.push("target_update:32".into());
                self.log.push("after_update".into());
            }
        }
        self.log.push("tile_write_visible:1".into());
        self.state = 2;
    }
}

/// 保留文字列の大域モデル。正典 0066a6c0 の対象。
pub struct PendingString {
    /// 保留文字列があるか。
    pub pending: Option<String>,
    /// 長さ 1。
    pub len_a: u16,
    /// 長さ 2。
    pub len_b: u16,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl PendingString {
    /// 正典 0066a6c0: pending がある場合のみ 消費→残れば解放→
    /// pending と長さ 2 件を 0 化する。無い場合は何もしない。
    pub fn flush_pending_string(&mut self, consume: &mut dyn FnMut(&str) -> bool) {
        if let Some(text) = self.pending.take() {
            let still = consume(&text);
            if still {
                self.log.push("free_pending".into());
            }
            self.len_a = 0;
            self.len_b = 0;
        }
    }
}

/// ペイロード列の所有者。正典 0066bc70 の対象。
pub struct PayloadList {
    /// ペイロードのオブジェクト有無 (走査順)。
    pub payloads: Vec<bool>,
    /// 件数 (末尾で 0 になる)。
    pub count: i32,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl PayloadList {
    /// 正典 0066bc70: 各 payload で object があれば Destroy()、payload を
    /// 解放し、最後に後処理呼出と count=0。
    pub fn clear_payload_list(&mut self) {
        for has_obj in std::mem::take(&mut self.payloads) {
            if has_obj {
                self.log.push("destroy_object".into());
            }
            self.log.push("free_payload".into());
        }
        self.log.push("after_clear".into());
        self.count = 0;
    }
}

/// 値タイルの生成結果。正典 0066c6d0 の対象。
pub struct ValueTile {
    /// フィールド 0 (0 初期化)。
    pub field0: i32,
    /// フィールド 1 (20 初期化)。
    pub field1: i32,
    /// フィールド 2 (20 初期化)。
    pub field2: i32,
    /// フィールド 3 (0 初期化)。
    pub field3: i32,
    /// 浮動小数フィールド (0.0 初期化)。
    pub value_field: f32,
    /// 末尾フィールド (0)。
    pub tail: i32,
    /// タイル書込の記録 (trait, 値)。
    pub float_writes: Vec<(i32, f32)>,
    /// テキスト書込の記録。
    pub text_writes: Vec<String>,
    /// 末尾呼出の引数記録 (正典末尾の更新呼出、引数 0)。
    pub tail_calls: Vec<i32>,
}

impl ValueTile {
    /// 正典 0066c6d0: コンストラクタは (value, text) を受け、生成した
    /// tile へ trait 値=(float)value、テキスト trait=text、0.0f、
    /// 解決済み trait=1.0f の順に書き、最後に引数 0 で更新呼出を行い、
    /// その後に末尾フィールドを 0 にする。
    pub fn create_value_tile(value: i32, text: &str, resolved_trait: i32) -> ValueTile {
        let mut t = ValueTile {
            field0: 0,
            field1: 20,
            field2: 20,
            field3: 0,
            value_field: 0.0,
            tail: 0,
            float_writes: Vec::new(),
            text_writes: Vec::new(),
            tail_calls: Vec::new(),
        };
        t.float_writes.push((0x1004, value as f32));
        t.text_writes.push(text.to_string());
        t.float_writes.push((0xfaf, 0.0));
        t.float_writes.push((resolved_trait, 1.0));
        // 正典末尾の更新呼出 (引数 0)。末尾フィールドの 0 化はこの後。
        t.tail_calls.push(0);
        t.tail = 0;
        t
    }
}

/// テキスト表示パネル。正典 00671b10 の対象。
pub struct TextPanel {
    /// 主タイルへの書込記録。
    pub log: Vec<String>,
    /// 主タイルがアニメーション trait を持つか。
    pub has_anim_trait: bool,
}

impl TextPanel {
    /// 正典 00671b10: text 引数を主タイルのテキスト trait へ書き、
    /// 副タイルの trait を 0.0f、主タイルを 1.0f とし、主タイルに
    /// アニメーション trait が無ければ開始値・終了値・期間の定数で
    /// アニメーションを開始する。
    pub fn set_panel_text(&mut self, text: &str, start: f32, end: f32, duration: f32) {
        self.log.push(format!("main_text:{}", text));
        self.log.push("sub_write:0".into());
        self.log.push("main_write:1".into());
        if !self.has_anim_trait {
            self.log.push(format!("animate:{}:{}:{}", start, end, duration));
        }
    }
}

/// フェード制御。正典 0067a5f0 の対象。
pub struct FadeControl {
    /// タイルごとの trait 値。
    pub values: Vec<f32>,
    /// アニメーション開始の記録 (trait, from, to, duration)。
    pub log: Vec<(i32, f32, f32, f32)>,
}

impl FadeControl {
    /// 正典 0067a5f0: trait が番兵値なら名前解決し、duration が負なら
    /// 既定値を使う。show かつ現在値 <255 なら 0→255、非 show かつ
    /// 現在値 >0 なら 255→0 のアニメーションを開始する。
    pub fn fade_tile(
        &mut self,
        index: usize,
        show: bool,
        trait_id: i32,
        duration: f32,
        resolve_trait: &mut dyn FnMut() -> i32,
        default_duration: f32,
    ) {
        let t = if trait_id == i32::MIN { resolve_trait() } else { trait_id };
        let d = if duration < 0.0 { default_duration } else { duration };
        if show && self.values[index] < 255.0 {
            self.log.push((t, 0.0, 255.0, d));
        } else if !show && self.values[index] > 0.0 {
            self.log.push((t, 255.0, 0.0, d));
        }
    }
}

/// 正典 00673c10: tile の trait 判定が真ならメニューへ arg を渡して呼ぶ。
pub fn tile_gate_forward(tile_trait_ok: bool, arg: i32, log: &mut Vec<String>) {
    if tile_trait_ok {
        log.push(format!("menu_call:{}", arg));
    }
}

/// 正典 00674820: 時刻文字列の生成。minutes は float の差を double へ
/// 昇格して 60.0 を掛け int 化する。hour は [0,1) で 12、13 以上で -12。
pub fn format_time_line(time: f32, weekday: &str, date: &str, am: &str, pm: &str) -> String {
    let mut hour = time as i32;
    let minute = ((time - hour as f32) as f64 * 60.0) as i32;
    if time >= 0.0 && time < 1.0 {
        hour = 12;
    } else if time >= 13.0 {
        hour -= 12;
    }
    format!("{}, {}, {}:{:02} {}", weekday, date, hour, minute, if time < 12.0 { am } else { pm })
}

/// 正典 006673f0 の中心計算: minutes は (hour - hours) を double へ
/// 昇格して 60.0 を掛ける。書式 "%s, %d:%02d"。
pub fn format_date_line(hour_value: f32, date: &str) -> String {
    let hours = hour_value as i32;
    let minutes = ((hour_value - hours as f32) as f64 * 60.0) as i32;
    format!("{}, {}:{:02}", date, hours, minutes)
}

/// ヘッダ表示更新のモデル。正典 006673f0 の対象 (本体全体)。
pub struct PipBoyHeader {
    /// メニューがあるか (前提ガードの前半)。
    pub menu_present: bool,
    /// 状態フラグ (前提ガードの後半)。
    pub state_flag: bool,
    /// 現在時刻の float 値。
    pub hour_value: f32,
    /// 日付文字列 (時刻取得側が返す文字列)。
    pub date_text: String,
    /// プレイヤー名 (名前取得呼出が文字列を上書きする)。
    pub player_name: String,
    /// 言語文字列 ("ENGLISH" と strcmp で比較される)。
    pub language: String,
    /// 先頭タイル群 1 へ書くタイトル文字列 5 件 (名前解決される
    /// タイトル trait 1..5 への書込値)。
    pub titles_first: [String; 5],
    /// 先頭タイル群 2 へ書くタイトル文字列 4 件 (同 1..4)。
    pub titles_second: [String; 4],
    /// 子タイル (番号 0x20 で取得) へ書く文字列。
    pub child_text: String,
    /// 見出しタイルへ書く文字列。
    pub headline_text: String,
    /// 選択呼出に渡す大域インデックス。
    pub select_index: i32,
    /// 呼出・書込の記録 (順序どおり)。
    pub log: Vec<String>,
}

impl PipBoyHeader {
    /// 正典 006673f0 本体全体: メニューが無いか状態フラグが無ければ
    /// 戻る。日時文字列を組み立てて第 2 タイルへ書き、名前取得で
    /// 文字列を上書きして第 1 タイルへ書く。言語が英語でなければ
    /// タイトル書込列 (タイル群 1 の 5 件→選択・刷新、タイル群 2 の
    /// 4 件→選択・刷新、子タイル書込、見出し書込) を実行し、
    /// 最後に末尾更新呼出を行う。
    pub fn update_header(&mut self) {
        if !self.menu_present || !self.state_flag {
            return;
        }
        let mut text = format_date_line(self.hour_value, &self.date_text);
        self.log.push(format!("tile_second_text:{}", text));
        // 名前取得呼出が文字列を上書きする。
        text = self.player_name.clone();
        self.log.push(format!("tile_first_text:{}", text));
        if self.language != "ENGLISH" {
            for (i, title) in self.titles_first.iter().enumerate() {
                self.log.push(format!("tile_first_title_{}:{}", i + 1, title));
            }
            self.log.push(format!("tile_first_select:{}:1", self.select_index));
            self.log.push("tile_first_refresh".into());
            for (i, title) in self.titles_second.iter().enumerate() {
                self.log.push(format!("tile_second_title_{}:{}", i + 1, title));
            }
            self.log.push(format!("tile_second_select:{}:1", self.select_index));
            self.log.push("tile_second_refresh".into());
            self.log.push("tile_child_get:32".into());
            self.log.push(format!("tile_child_text:{}", self.child_text));
            self.log.push(format!("headline_text:{}", self.headline_text));
        }
        self.log.push("final_update".into());
    }
}

/// 子オブジェクト参照の解決。正典 00674eb0 の対象。
pub struct ChildResolver {
    /// 名前引きの結果列 (名前ごとにオブジェクト識別子を返すシーム)。
    pub log: Vec<String>,
}

impl ChildResolver {
    /// 正典 00674eb0: 子取得は条件式の中で && の短絡評価により繰り返し
    /// 呼ばれ、子が無い時点で 1 回、2 回目の type<7 で 2 回、3 回目の
    /// type>11 で 3 回で打ち切られる。全て通った場合のみ三項演算子の
    /// 真側でもう 1 回 (4 回目) 呼ばれ、その結果が採用値になる。
    /// name2 側も同じ。取得シームは呼ぶたびに (識別子, type) を返す。
    /// なお正典では 2 回目・3 回目の取得が NULL の場合は解参照で
    /// 落ちる経路であり、その入力での打ち切りは定義された動作の
    /// 範囲外として None 扱いに留める。
    pub fn resolve_child(
        get_child: &mut dyn FnMut() -> Option<(i32, i32)>,
    ) -> Option<i32> {
        let passes = get_child().is_some()
            && matches!(get_child(), Some((_, t)) if t >= 7)
            && matches!(get_child(), Some((_, t)) if t <= 11);
        if passes {
            get_child().map(|(id, _)| id)
        } else {
            None
        }
    }
}

/// 表示切替の大域モデル。正典 0066a3a0 の対象。
/// 正典では保存元・保存先・現在位置・件数が全て別々の大域であり、
/// 代入の向きと条件判定に使う変数がそれぞれ異なる。
pub struct DisplayToggle {
    /// 現在位置 (大域)。enabled 時に件数で初期化され、条件判定にも使う。
    pub current_index: u32,
    /// 保存先バイト (大域)。enabled 時に保存元から代入される。
    pub saved_byte: u8,
    /// 保存元バイト (大域)。代入後に 0 化される。
    pub saved_source: u8,
    /// 件数 (大域)。刷新で変わり得るため条件判定は刷新後に再読する。
    pub entry_count: u32,
    /// エントリ配列 (現在位置で添字引きされる)。
    pub entries: Vec<bool>,
    /// カウンタ (>1 で通知呼出、そうでなければ表示呼出)。
    pub counter: i32,
    /// 抑止フラグ。
    pub suppressed: bool,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl DisplayToggle {
    /// 正典 0066a3a0: enabled 時は 現在位置=件数 → 刷新 (refresh シーム、
    /// 現在位置と件数を書き換え得る) → 保存先=保存元 → 保存元=0 の順。
    /// 条件は刷新後の 現在位置<件数 と エントリ[現在位置] で判定し、
    /// 抑止が無く全て揃えば counter>1 で通知呼出、それ以外で表示呼出。
    /// disabled 時は現在位置=0 とし、保存先バイトで再構築呼出を行う。
    pub fn toggle_display(
        &mut self,
        enabled: bool,
        refresh: &mut dyn FnMut(&mut u32, &mut u32),
    ) {
        if enabled {
            self.current_index = self.entry_count;
            refresh(&mut self.current_index, &mut self.entry_count);
            self.log.push("refresh".into());
            self.saved_byte = self.saved_source;
            self.saved_source = 0;
            if !self.suppressed
                && self.current_index < self.entry_count
                && self.entries.get(self.current_index as usize).copied().unwrap_or(false)
            {
                if self.counter > 1 {
                    self.log.push("notify_call:7".into());
                } else {
                    self.log.push("show_call".into());
                }
            }
        } else {
            self.current_index = 0;
            self.log.push(format!("rebuild:{}", self.saved_byte));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guarded_update_passes_item() {
        let mut o = GuardedOwner { has_target: true, log: Vec::new(), state: 0 };
        o.guarded_item_update(Some(42));
        assert_eq!(o.log[0], "list_append:42");
        assert_eq!(o.state, 2);
    }

    #[test]
    fn flush_only_when_pending() {
        let mut p = PendingString { pending: None, len_a: 3, len_b: 4, log: Vec::new() };
        let mut c = |_s: &str| true;
        p.flush_pending_string(&mut c);
        assert_eq!(p.len_a, 3);
        let mut p2 = PendingString { pending: Some("x".into()), len_a: 3, len_b: 4, log: Vec::new() };
        p2.flush_pending_string(&mut c);
        assert_eq!(p2.len_a, 0);
        assert_eq!(p2.len_b, 0);
    }

    #[test]
    fn time_line_double_promotion() {
        // 2.9999998 のような値で f32 乗算と結果が変わり得る経路の確認。
        let s = format_time_line(13.5, "Mon", "Jan 1", "AM", "PM");
        assert_eq!(s, "Mon, Jan 1, 1:30 PM");
        let s2 = format_time_line(0.25, "Tue", "Jan 2", "AM", "PM");
        assert_eq!(s2, "Tue, Jan 2, 12:15 AM");
    }

    #[test]
    fn child_resolver_short_circuits_like_canon() {
        // 成功経路: 条件 3 回 + 採用値の 4 回目。採用値は 4 回目の戻り。
        let mut seq = vec![Some((10, 9)), Some((11, 9)), Some((12, 9)), Some((13, 9))].into_iter();
        let mut calls = 0;
        let mut get = || {
            calls += 1;
            seq.next().flatten()
        };
        let r = ChildResolver::resolve_child(&mut get);
        assert_eq!(calls, 4);
        assert_eq!(r, Some(13));

        // 子が無い: 1 回で打ち切り。
        let mut calls = 0;
        let mut get_none = || {
            calls += 1;
            None
        };
        assert_eq!(ChildResolver::resolve_child(&mut get_none), None);
        assert_eq!(calls, 1);

        // 2 回目の type<7: 2 回で打ち切り。
        let mut seq = vec![Some((10, 9)), Some((11, 3))].into_iter();
        let mut calls = 0;
        let mut get = || {
            calls += 1;
            seq.next().flatten()
        };
        assert_eq!(ChildResolver::resolve_child(&mut get), None);
        assert_eq!(calls, 2);

        // 3 回目の type>11: 3 回で打ち切り。
        let mut seq = vec![Some((10, 9)), Some((11, 9)), Some((12, 20))].into_iter();
        let mut calls = 0;
        let mut get = || {
            calls += 1;
            seq.next().flatten()
        };
        assert_eq!(ChildResolver::resolve_child(&mut get), None);
        assert_eq!(calls, 3);
    }

    fn make_header(language: &str) -> PipBoyHeader {
        PipBoyHeader {
            menu_present: true,
            state_flag: true,
            hour_value: 13.5,
            date_text: "Jan 1".into(),
            player_name: "Hero".into(),
            language: language.into(),
            titles_first: ["a1".into(), "a2".into(), "a3".into(), "a4".into(), "a5".into()],
            titles_second: ["b1".into(), "b2".into(), "b3".into(), "b4".into()],
            child_text: "ct".into(),
            headline_text: "hl".into(),
            select_index: 7,
            log: Vec::new(),
        }
    }

    #[test]
    fn header_guard_blocks_all_writes() {
        let mut h = make_header("FRENCH");
        h.state_flag = false;
        h.update_header();
        assert!(h.log.is_empty());
        let mut h2 = make_header("FRENCH");
        h2.menu_present = false;
        h2.update_header();
        assert!(h2.log.is_empty());
    }

    #[test]
    fn header_full_sequence_non_english() {
        let mut h = make_header("FRENCH");
        h.update_header();
        assert_eq!(
            h.log,
            vec![
                "tile_second_text:Jan 1, 13:30",
                "tile_first_text:Hero",
                "tile_first_title_1:a1",
                "tile_first_title_2:a2",
                "tile_first_title_3:a3",
                "tile_first_title_4:a4",
                "tile_first_title_5:a5",
                "tile_first_select:7:1",
                "tile_first_refresh",
                "tile_second_title_1:b1",
                "tile_second_title_2:b2",
                "tile_second_title_3:b3",
                "tile_second_title_4:b4",
                "tile_second_select:7:1",
                "tile_second_refresh",
                "tile_child_get:32",
                "tile_child_text:ct",
                "headline_text:hl",
                "final_update",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn header_english_skips_titles_but_runs_tail() {
        let mut h = make_header("ENGLISH");
        h.update_header();
        assert_eq!(
            h.log,
            vec!["tile_second_text:Jan 1, 13:30", "tile_first_text:Hero", "final_update"]
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn toggle_uses_separate_globals_and_post_refresh_condition() {
        // 保存先は保存元 (現在位置ではない) から来て、保存元は 0 化される。
        // 現在位置は件数で初期化され、刷新が件数を増やすと条件が真になる。
        let mut d = DisplayToggle {
            current_index: 0,
            saved_byte: 0,
            saved_source: 3,
            entry_count: 5,
            entries: vec![true; 16],
            counter: 1,
            suppressed: false,
            log: Vec::new(),
        };
        let mut refresh = |_cur: &mut u32, count: &mut u32| {
            *count = 8;
        };
        d.toggle_display(true, &mut refresh);
        assert_eq!(d.saved_byte, 3);
        assert_eq!(d.saved_source, 0);
        assert_eq!(d.current_index, 5);
        assert!(d.log.contains(&"show_call".to_string()));

        // 刷新が件数を現在位置以下に下げると条件は偽 (刷新後の再読)。
        let mut d2 = DisplayToggle {
            current_index: 0,
            saved_byte: 0,
            saved_source: 1,
            entry_count: 9,
            entries: vec![true; 16],
            counter: 2,
            suppressed: false,
            log: Vec::new(),
        };
        let mut refresh2 = |_cur: &mut u32, count: &mut u32| {
            *count = 9;
        };
        d2.toggle_display(true, &mut refresh2);
        assert!(!d2.log.contains(&"notify_call:7".to_string()));
        assert!(!d2.log.contains(&"show_call".to_string()));

        // disabled: 現在位置 0 化と保存先バイトでの再構築。
        let mut noop = |_c: &mut u32, _n: &mut u32| {};
        d2.toggle_display(false, &mut noop);
        assert_eq!(d2.current_index, 0);
        assert!(d2.log.contains(&"rebuild:1".to_string()));
    }

    #[test]
    fn value_tile_tail_call_recorded() {
        let t = ValueTile::create_value_tile(5, "txt", 777);
        assert_eq!(t.tail_calls, vec![0]);
        assert_eq!(t.float_writes, vec![(0x1004, 5.0), (0xfaf, 0.0), (777, 1.0)]);
        assert_eq!(t.text_writes, vec!["txt".to_string()]);
        assert_eq!(t.tail, 0);
    }

    #[test]
    fn float_compare_rereads_after_notify() {
        // 通知の間に trait が動いた場合、保持値は再読み込み値になる。
        let mut stored = 1.0f32;
        let mut log = Vec::new();
        let mut reread = || 4.5f32;
        float_compare_update(3.0, &mut stored, 1.0, &mut reread, &mut log);
        assert_eq!(log, vec!["notify:4".to_string()]);
        assert_eq!(stored, 4.5);
        // 閾値未満では通知も再読み込みも無い。
        let mut stored2 = 1.0f32;
        let mut log2 = Vec::new();
        let mut reread_calls = 0;
        let mut reread2 = || {
            reread_calls += 1;
            9.0f32
        };
        float_compare_update(1.5, &mut stored2, 1.0, &mut reread2, &mut log2);
        assert!(log2.is_empty());
        assert_eq!(reread_calls, 0);
        assert_eq!(stored2, 1.0);
    }
}

/// 選択同期リスト。正典 00679a20 / 00679ad0 の対象 (which が 1 / 4)。
pub struct SyncList {
    /// 現在インデックス。
    pub index: u32,
    /// 先頭インデックス。
    pub first: u32,
    /// 件数。
    pub count: u32,
}

/// 正典 00679a20 / 00679ad0: 有効時は表[index] を制御へ設定し tile へ
/// (which, 0.0f) を書く。無効時は first/index を 0 化し、表の値が
/// 制御の現在値と一致するまで index を進め、件数に達したら
/// index=first として戻る。
pub fn sync_selection(
    active: bool,
    list: &mut SyncList,
    table: &[i32],
    control_value: i32,
    which: i32,
    log: &mut Vec<String>,
) {
    if active {
        log.push(format!("control_set:{}:{}", which, table[list.index as usize]));
        log.push(format!("tile_write:{}:0", which));
        return;
    }
    list.first = 0;
    list.index = 0;
    while table[list.index as usize] != control_value {
        list.index += 1;
        if list.index >= list.count {
            list.index = list.first;
            return;
        }
    }
}

/// 正典 0067d150: 項目のあるノード数を数え、タイルの除外数 trait
/// (double 戻り) を unsigned 化して引いたものを返す。
pub fn visible_count(node_items: &[bool], num_filtered: f64) -> i32 {
    let mut count: i32 = 0;
    for has in node_items {
        if *has {
            count += 1;
        }
    }
    count - (num_filtered as u32) as i32
}

/// スクロール刻み計算。正典 0067dd00 の対象。
pub struct ScrollStep {
    /// 主タイルがあるか。
    pub has_tile: bool,
    /// 主タイルの delta trait。
    pub delta: f32,
    /// 残り時間相当のフィールド。
    pub remaining: f32,
    /// 副タイルがあるか。
    pub has_secondary: bool,
    /// シーム呼出の記録。
    pub log: Vec<String>,
}

impl ScrollStep {
    /// 正典 0067dd00: タイルが無ければ戻る。n=1 初期化、
    /// remaining>0 かつ 0<delta<remaining のときだけ
    /// m=(int)round((float)件数*(remaining-delta)/remaining)+1、
    /// n=max(m,2) の意味で n>2?n:2、n>1 で刻み幅を書く。
    /// 副タイルへは常時 (float)n を書く。
    pub fn scroll_step_count(&mut self, visible: i32, round: &mut dyn FnMut(f32) -> f32) {
        if !self.has_tile {
            return;
        }
        let delta = self.delta;
        let mut n: i32 = 1;
        if self.remaining > 0.0 && delta > 0.0 && delta < self.remaining {
            let progress = (visible as u32 as f32) * (self.remaining - delta) / self.remaining;
            let m = round(progress) as i32 + 1;
            n = if m > 2 { m } else { 2 };
            if n > 1 {
                let step = (self.remaining - delta) / (n - 1) as f32;
                self.log.push(format!("write_step:{}", step));
            }
        }
        if self.has_secondary {
            self.log.push(format!("write_count:{}", n as f32));
        }
    }
}

/// 正典 0067af30: メニューが無ければ戻る。flags へ 0x10000 を立て、
/// 3 タイルについて trait 値 >0 のときだけ開始定数から 0.0f へ
/// 既定期間でフェードアウトする (中央のタイルは名前解決 trait)。
pub fn fade_out_three(
    has_menu: bool,
    values: [f32; 3],
    start: f32,
    duration: f32,
    log: &mut Vec<String>,
) -> Option<u32> {
    if !has_menu {
        return None;
    }
    for (i, v) in values.iter().enumerate() {
        if *v > 0.0 {
            log.push(format!("fade:{}:{}:0:{}", i, start, duration));
        }
    }
    Some(0x10000)
}

/// 正典 00676a80: 可変引数コンストラクタ。基底を (a, b, name) で構築し、
/// value を保持し、n 件の制御を順に配列へ追加する。
pub struct MultiControl {
    /// 保持値。
    pub value: i32,
    /// 追加された制御列。
    pub items: Vec<i32>,
}

impl MultiControl {
    /// 引数列 controls が可変引数列に対応する。
    pub fn new(value: i32, controls: &[i32]) -> MultiControl {
        let mut m = MultiControl { value, items: Vec::new() };
        for c in controls {
            m.items.push(*c);
        }
        m
    }
}

/// 正典 0066adc0 / 0066ae40: obj・obj のフィールド・ガード本体・
/// ガードの sub の 4 段の存在確認の上で sub のフィールドと
/// obj のフィールドが等しければ 1。
pub fn field_match_check(
    obj_field: Option<i32>,
    guard_present: bool,
    sub_field: Option<i32>,
) -> i32 {
    if let (Some(of), true, Some(sf)) = (obj_field, guard_present, sub_field) {
        if sf == of {
            return 1;
        }
    }
    0
}

/// 正典 0066b050: ControlValues の相互コピー。previousValue へ相手の
/// 制御値を、相手の currentValue へ自分の制御値を、それぞれ
/// (unsigned) キャストで格納する。
pub fn copy_control_values(self_read: f32, other_read: f32) -> (u32, u32) {
    let previous = other_read as u32;
    let other_current = self_read as u32;
    (previous, other_current)
}

/// 正典 0066acf0: QuantityMenu のキー処理。key==10 で HandleTile(5, 0)
/// を呼び handled=true。
pub fn quantity_key_deactivate(key: i32, log: &mut Vec<String>) -> bool {
    let mut handled = false;
    if key == 10 {
        log.push("handle_tile:5".into());
        handled = true;
    }
    handled
}

/// 正典 0066aa40: QuantityMenu のコード処理。値 v は対象タイルの trait。
/// code 4/5 では callback があれば (code4: (int)v、code5: 0) で呼び、
/// 後処理を呼ぶ。code 1/2 では d (2 なら 1.0f、1 なら負の定数) + v を
/// [0, 上限] へ収めて書き、0.0f も書く。
pub fn quantity_code_action(
    code: i32,
    value: f32,
    limit: f32,
    negative_step: f32,
    callback: Option<i32>,
    log: &mut Vec<String>,
) {
    match code {
        4 | 5 => {
            if callback.is_some() {
                let arg = if code == 4 { value as i32 } else { 0 };
                log.push(format!("callback:{}", arg));
            }
            log.push("close_menu".into());
        }
        1 | 2 => {
            let d = if code == 2 { 1.0 } else { negative_step };
            let n = d + value;
            let c = if n > 0.0 { n } else { 0.0 };
            let r = if c < limit { c } else { limit };
            log.push(format!("write_value:{}", r));
            log.push("write_zero".into());
        }
        _ => {}
    }
}

/// 正典 0066ab70: QuantityMenu のキー処理。key 13/14 は小刻み
/// (trait 0x1008)、15/16 は大刻み (0x1007) を符号付きで加え、
/// Min(Max(delta+pos, 0), limit) を書いて 0.0f も書き handled=true。
pub fn quantity_key_step(
    key: i32,
    pos: f32,
    limit: f32,
    small_step: f32,
    big_step: f32,
    log: &mut Vec<String>,
) -> bool {
    let mut handled = false;
    match key {
        13 | 14 => {
            let delta = if key == 14 { small_step } else { -small_step };
            let r = (delta + pos).max(0.0).min(limit);
            log.push(format!("write_value:{}", r));
            log.push("write_zero".into());
            handled = true;
        }
        15 | 16 => {
            let delta = if key == 16 { big_step } else { -big_step };
            let r = (delta + pos).max(0.0).min(limit);
            log.push(format!("write_value:{}", r));
            log.push("write_zero".into());
            handled = true;
        }
        _ => {}
    }
    handled
}

/// 正典 0066ad10: f = trait - 保持値。fabs を double へ昇格し、
/// 閾値 trait 以上なら通知呼出を行い、その後に trait を再読み込み
/// して (reread シーム) 保持値へ格納する。通知前の値は使わない。
pub fn float_compare_update(
    trait_value: f32,
    stored: &mut f32,
    threshold: f32,
    reread: &mut dyn FnMut() -> f32,
    log: &mut Vec<String>,
) {
    let f = trait_value - *stored;
    let a = (f as f64).abs();
    if (threshold as f64) <= a {
        log.push("notify:4".into());
        *stored = reread();
    }
}

/// 正典 0066aee0: ルートへプレイヤーのカメラ対象を渡して更新し、
/// パケットでシーンを更新し、アクティブノード取得を 2 回呼んで
/// (正典どおり) 存在すれば 1.0f で呼ぶ。
pub fn root_update(active_node: &mut dyn FnMut() -> bool, log: &mut Vec<String>) {
    log.push("root_set_camera".into());
    log.push("scene_update".into());
    if active_node() {
        if active_node() {
            log.push("node_update:1".into());
        }
    }
}
