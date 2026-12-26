//! # キャラクター作成メニュー (Chargen & Message UI) の状態遷移
//!
//! 状態 (モード・カーソル・確定済みプレイヤー名) とその遷移だけを
//! 担う。物理キーから意味操作への変換と描画は提示側 (`fo3_game` の
//! `chargen_menu`) が担う (Phase 3 Step 8 S8-7 で `fo3_viewer`
//! から状態遷移側を移送)。
//!
//! 参照元:
//! - Fallout 3 実機メニュー (出荷データ Fallout - Misc.bsa 内):
//!   `menus\chargen\race_sex_menu.xml`、`menus\dialog\texteditmenu.xml`、
//!   `menus\specialbookmenu.xml`、`menus\chargen\char_gen_menu.xml`
//! - GECK スクリプトコマンド: `ShowRaceMenu`, `GetPlayerName`, `ShowMessage`

use fo3_script::ScriptVm;

use crate::chargen_points::{SpecialDistribution, TagSelection};

pub mod race_sex;
pub mod race_sex_adjust;
pub mod race_sex_ops;
pub mod race_sex_state;
pub mod race_sex_tables;
pub mod race_sex_wiring;

pub use race_sex::{HAIRS, RACES, RACE_EDIDS};
pub use race_sex_state::{RaceSexState, RsmActivate, RsmFocus, RsmItem, RsmItemKind};

/// キャラクター作成メニューの状態
#[derive(Clone, Debug, PartialEq)]
pub enum ChargenMode {
    /// メニュー非表示
    None,
    /// 名前入力ダイアログ (`GetPlayerName`)
    NameInput { name: String },
    /// 人種・性別・容姿カスタマイズ (`ShowRaceMenu`)
    RaceSex {
        /// 現在選択中の項目インデックス (0: Sex, 1: Race, 2: Hair, 3: [DONE])
        cursor: usize,
        is_female: bool,
        race_index: usize,
        hair_index: usize,
    },
    /// SPECIAL ブック (`ssbmp`、SPECIALBookMenu 種別 1060)。
    /// 状態は CharGenMenu の SPECIAL ページと共有する配分モデル。
    SpecialBook(SpecialDistribution),
    /// CharGenMenu の SPECIAL ページ (`SetSPECIALPoints`、種別 1048)。
    CharGenSpecial(SpecialDistribution),
    /// CharGenMenu のタグページ (`SetTagSkills`、種別 1048)。
    CharGenTags(TagSelection),
}

/// マウスクリックの対象領域 1 件 (キャラメイク系メニューの
/// タイル作動用)。提示器が描画のたびに画面矩形と意味動作を
/// 登録し、殻のマウス経路が消費する。提示器が登録しない
/// 間はクリックは無効 (キーボード経路のみ)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChargenClickAction {
    /// その行へカーソルを移す。
    Focus(usize),
    /// その行へカーソルを移して値を増減する (dir < 0: 左、
    /// dir > 0: 右)。スライダー / 矢印ボタン用。
    Adjust(usize, i32),
    /// その行へカーソルを移して決定する ([DONE] 行や
    /// タグ行のトグル用)。
    Activate(usize),
    /// RaceSexMenu の Back ボタン (戻り先リストへ遷移)。
    Back,
    /// RaceSexMenu の Next ボタン (トップ連鎖の次リストへ
    /// 遷移、最終リストでは確定)。
    Next,
}

/// クリック領域 (画面ピクセル矩形 + 動作)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChargenClickZone {
    /// [左, 上, 幅, 高さ]。
    pub rect: [f32; 4],
    pub action: ChargenClickAction,
}

pub struct ChargenMenu {
    pub mode: ChargenMode,
    pub selected_button: usize,
    /// 確定済みプレイヤー名 (名前入力で Enter 確定した時点で保持する)。
    /// セーブヘッダのプレイヤー名の供給元。未確定の間は空文字列。
    pub player_name: String,
    /// 提示器が登録したマウスクリック領域 (描画ごとに差し替え)。
    pub click_zones: Vec<ChargenClickZone>,
    /// RaceSexMenu の完全な状態 (全リスト・全スライダー)。
    /// `ChargenMode::RaceSex` の各フィールドは本状態からの
    /// 同期投影 (従来提示・テスト互換)。セッション開始
    /// (begin_session) 前は従来の簡略操作が使われる。
    pub racesex: RaceSexState,
}

impl Default for ChargenMenu {
    fn default() -> Self {
        Self {
            mode: ChargenMode::None,
            selected_button: 0,
            player_name: String::new(),
            click_zones: Vec::new(),
            racesex: RaceSexState::default(),
        }
    }
}

impl ChargenMenu {
    pub fn new() -> Self {
        Self::default()
    }

    /// メニューが開いているか判定。
    pub fn is_active(&self) -> bool {
        self.mode != ChargenMode::None
    }

    /// スクリプトイベントキュー (`chargen_events`) をポーリングしてメニューを開始する。
    /// イベントは "名前" または "名前:数値引数" の形式 (数値引数は
    /// ssbmp / SetSPECIALPoints の合計目標、SetTagSkills の指定数)。
    pub fn poll_events(&mut self, vm: &mut ScriptVm) {
        while !vm.chargen_events.is_empty() {
            // 新しいメニューが開くたびに旧提示のクリック領域は
            // 無効になる (別メニューの矩形で誤作動させない)。
            self.click_zones.clear();
            let evt = vm.chargen_events.remove(0);
            let (base, arg) = match evt.split_once(':') {
                Some((b, a)) => (b, a.parse::<i32>().ok()),
                None => (evt.as_str(), None),
            };
            match base.to_ascii_lowercase().as_str() {
                "getplayername" => {
                    // 初期文字列は空。根拠: 出荷データの TextEditMenu
                    // 定義 (menus\dialog\texteditmenu.xml) で入力欄
                    // textedit_text (id 0) の <string> は空であり、
                    // プロンプト textedit_prompt (id 2) は
                    // &-sEnterName; を指す。以前の "James" /
                    // "Catherine" (両親の名前) の初期値は根拠のない
                    // 発明だったため撤去した (2026-12-16 GUI レーン)。
                    self.mode = ChargenMode::NameInput {
                        name: String::new(),
                    };
                    println!("[ChargenMenu] 名前入力ダイアログ開始: 初期文字列は空");
                }
                "showracemenu" => {
                    self.mode = ChargenMode::RaceSex {
                        cursor: 0,
                        is_female: vm.player_is_female,
                        race_index: race_sex::race_index_of(vm),
                        hair_index: 0,
                    };
                    // 完全な状態のセッションは提示側が実データで
                    // 開始する (begin_session)。開始前は従来操作。
                    self.racesex.session_started = false;
                    println!("[ChargenMenu] キャラメイク画面 (RaceSexMenu) 開始");
                }
                // SSBMP (idx 494) / ShowSpecialBookMenu: SPECIAL
                // ブックを開く。引数なし (テキスト経路の同名
                // コマンド) では現在の合計を目標にする。
                "ssbmp" | "showspecialbookmenu" => {
                    let target = arg.unwrap_or_else(|| {
                        SpecialDistribution::from_vm(vm, 0).assigned()
                    });
                    let dist = SpecialDistribution::from_vm(vm, target);
                    println!(
                        "[ChargenMenu] SPECIAL ブック (SPECIALBookMenu) 開始: 合計目標 {}",
                        target
                    );
                    self.mode = ChargenMode::SpecialBook(dist);
                }
                // SetSPECIALPoints (idx 536): CharGenMenu の
                // SPECIAL ページ。ブックと同じ配分モデルを使う。
                "setspecialpoints" => {
                    let target = arg.unwrap_or_else(|| {
                        SpecialDistribution::from_vm(vm, 0).assigned()
                    });
                    let dist = SpecialDistribution::from_vm(vm, target);
                    println!(
                        "[ChargenMenu] CharGenMenu SPECIAL ページ開始: 合計目標 {}",
                        target
                    );
                    self.mode = ChargenMode::CharGenSpecial(dist);
                }
                // AddSpecialPoints (idx 537): CharGenMenu の
                // SPECIAL ページを「追加配分」形で開く。目標は
                // 現在の合計 + 引数、開始値未満へは下げない
                // (char_gen_menu.xml の _OnlyAdd)。実スクリプト:
                // クエスト Generic のステージ 101-110 が Intense
                // Training パークのランクごとに 1 点を呼ぶ。
                "addspecialpoints" => {
                    let extra = arg.unwrap_or(0);
                    let dist = SpecialDistribution::for_add(vm, extra);
                    println!(
                        "[ChargenMenu] CharGenMenu SPECIAL ページ開始 (追加配分 +{} 点)",
                        extra
                    );
                    self.mode = ChargenMode::CharGenSpecial(dist);
                }
                // ShowNameMenu (CG04 Vault 101 出口での名前再編集等):
                // 既存の player_name を初期値として TextEditMenu を開く。
                "shownamemenu" => {
                    self.mode = ChargenMode::NameInput {
                        name: self.player_name.clone(),
                    };
                    println!(
                        "[ChargenMenu] 名前再編集 (ShowNameMenu) 開始: \"{}\"",
                        self.player_name
                    );
                }
                // SetTagSkills (idx 538) / ShowClassMenu (CG03 G.O.A.T. / CG04 出口):
                // CharGenMenu のタグスキル選択ページを開く (既定 3 個)。
                "settagskills" | "showclassmenu" => {
                    let required = arg.map(|n| n.max(0) as usize).unwrap_or(3);
                    let tags = TagSelection::from_vm(vm, required);
                    println!(
                        "[ChargenMenu] CharGenMenu タグページ開始 ({}): {} 個指定",
                        base, required
                    );
                    self.mode = ChargenMode::CharGenTags(tags);
                }
                // 状態モデルが無いメニュー要求は黙って捨てない。
                // 状態モデルが無い要求 (shownamemenu /
                // showclassmenu) はシーム S-GUI-1。黙殺せずログに残す。
                _ => {
                    println!(
                        "[ChargenMenu] 未対応の chargen イベント (状態モデルなし、シーム S-GUI-1): {}",
                        evt
                    );
                }
            }
        }
    }

    /// 名前入力: 末尾の 1 文字を削除する (Backspace)。
    pub fn input_backspace(&mut self) {
        if let ChargenMode::NameInput { name } = &mut self.mode {
            name.pop();
        }
    }

    /// 名前入力: 入力を確定し、プレイヤー名として保持して閉じる (Enter)。
    pub fn input_confirm_name(&mut self) {
        if let ChargenMode::NameInput { name } = &self.mode {
            let name = name.clone();
            self.player_name = name.clone();
            println!("[ChargenMenu] プレイヤー名決定: \"{}\"", name);
            self.mode = ChargenMode::None;
        }
    }

    /// 文字入力を処理する (テキストフィールド用)。取り込んだら true。
    /// 原典 `TextEditMenu` (`f3blk_00680000_o2.cpp:327`) は `m_input->GetFloat(0xfba)`
    /// (`wrapwidth = 250`) を `TextInputF3::SetMaxLength` へ渡す。文字数判定は
    /// バイト長ではなく Unicode スカラ数で行い、日本語等のマルチバイト文字の途中切断を防ぐ。
    pub fn push_input_char(&mut self, c: char) -> bool {
        if let ChargenMode::NameInput { name } = &mut self.mode {
            if !c.is_control() && name.chars().count() < 26 {
                name.push(c);
                return true;
            }
        }
        false
    }

    /// カーソルを上へ移動する (W キーまたは上矢印)。
    /// RaceSex では項目送り、配分モードでは項目選択の前送り
    /// (SPECIAL ブックの previous_page / index_up 相当)、タグ
    /// ページでは行送り。
    pub fn cursor_up(&mut self) {
        if self.racesex_active() {
            self.racesex.move_focus(-1);
            self.sync_racesex_projection();
            return;
        }
        match &mut self.mode {
            ChargenMode::RaceSex { cursor, .. } => {
                *cursor = (*cursor + 3) % 4;
            }
            ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
                dist.select_prev();
            }
            ChargenMode::CharGenTags(tags) => tags.cursor_up(),
            _ => {}
        }
    }

    /// カーソルを下へ移動する (S キーまたは下矢印)。
    pub fn cursor_down(&mut self) {
        if self.racesex_active() {
            self.racesex.move_focus(1);
            self.sync_racesex_projection();
            return;
        }
        match &mut self.mode {
            ChargenMode::RaceSex { cursor, .. } => {
                *cursor = (*cursor + 1) % 4;
            }
            ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
                dist.select_next();
            }
            ChargenMode::CharGenTags(tags) => tags.cursor_down(),
            _ => {}
        }
    }

    /// カーソル項目の値を左方向へ変更する (A キーまたは左矢印)。
    /// 配分モードでは選択項目の減少 (SPECIAL ブックの
    /// decrease_value 相当)。
    pub fn value_left(&mut self) {
        if self.racesex_active() {
            self.racesex.adjust(-1);
            self.sync_racesex_projection();
            return;
        }
        match &mut self.mode {
            ChargenMode::RaceSex {
                cursor,
                is_female,
                race_index,
                hair_index,
            } => match *cursor {
                0 => *is_female = !*is_female,
                1 => *race_index = (*race_index + RACES.len() - 1) % RACES.len(),
                2 => *hair_index = (*hair_index + HAIRS.len() - 1) % HAIRS.len(),
                _ => {}
            },
            ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
                dist.decrease();
            }
            _ => {}
        }
    }

    /// カーソル項目の値を右方向へ変更する (D キーまたは右矢印)。
    /// 配分モードでは選択項目の増加 (increase_value 相当)。
    pub fn value_right(&mut self) {
        if self.racesex_active() {
            self.racesex.adjust(1);
            self.sync_racesex_projection();
            return;
        }
        match &mut self.mode {
            ChargenMode::RaceSex {
                cursor,
                is_female,
                race_index,
                hair_index,
            } => match *cursor {
                0 => *is_female = !*is_female,
                1 => *race_index = (*race_index + 1) % RACES.len(),
                2 => *hair_index = (*hair_index + 1) % HAIRS.len(),
                _ => {}
            },
            ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
                dist.increase();
            }
            _ => {}
        }
    }

    /// カーソルを指定行へ直接移す (マウスのホバー / クリック用)。
    /// モードごとに行の意味が違うため、範囲はモード側で丸める。
    pub fn focus_row(&mut self, row: usize) {
        if self.racesex_active() {
            self.racesex.focus_item(row);
            self.sync_racesex_projection();
            return;
        }
        match &mut self.mode {
            ChargenMode::RaceSex { cursor, .. } => {
                *cursor = row.min(3);
            }
            ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
                dist.selected = row.min(6);
            }
            ChargenMode::CharGenTags(tag) => {
                tag.cursor = row.min(tag.skills.len());
            }
            _ => {}
        }
    }

    /// 点 (x, y) に重なるクリック領域。無ければ None。
    pub fn zone_at(&self, x: f32, y: f32) -> Option<ChargenClickZone> {
        self.click_zones.iter().copied().find(|z| {
            let r = z.rect;
            x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]
        })
    }

    /// RaceSexMenu の Back ボタンへフォーカスを移す
    /// (マウスのホバー用)。完全状態でない間は何もしない。
    pub fn focus_back(&mut self) {
        if self.racesex_active() {
            self.racesex.focus = race_sex_state::RsmFocus::Back;
            self.sync_racesex_projection();
        }
    }

    /// RaceSexMenu の Next ボタンへフォーカスを移す
    /// (マウスのホバー用)。完全状態でない間は何もしない。
    pub fn focus_next(&mut self) {
        if self.racesex_active() {
            self.racesex.focus = race_sex_state::RsmFocus::Next;
            self.sync_racesex_projection();
        }
    }

    /// クリック領域の動作を実行する (殻のマウス経路から)。
    pub fn apply_click(&mut self, zone: ChargenClickZone, vm: &mut ScriptVm) {
        if matches!(self.mode, ChargenMode::NameInput { .. }) {
            if matches!(zone.action, ChargenClickAction::Next | ChargenClickAction::Activate(_)) {
                self.input_confirm_name();
            }
            return;
        }
        if let ChargenMode::SpecialBook(ref dist) = self.mode {
            let at_end = dist.selected >= 6;
            let complete = dist.is_complete();
            match zone.action {
                ChargenClickAction::Back => self.cursor_up(),
                ChargenClickAction::Next => {
                    if complete && at_end {
                        self.activate(vm);
                    } else if at_end {
                        self.activate(vm);
                    } else {
                        self.cursor_down();
                    }
                }
                ChargenClickAction::Adjust(row, dir) => {
                    self.focus_row(row);
                    if dir < 0 {
                        self.value_left();
                    } else if dir > 0 {
                        self.value_right();
                    }
                }
                ChargenClickAction::Focus(row) => self.focus_row(row),
                ChargenClickAction::Activate(_) => self.activate(vm),
            }
            return;
        }
        match zone.action {
            ChargenClickAction::Focus(row) => self.focus_row(row),
            ChargenClickAction::Adjust(row, dir) => {
                self.focus_row(row);
                if dir < 0 {
                    self.value_left();
                } else if dir > 0 {
                    self.value_right();
                }
            }
            ChargenClickAction::Activate(row) => {
                self.focus_row(row);
                self.activate(vm);
            }
            ChargenClickAction::Back => {
                self.focus_back();
                self.activate(vm);
            }
            ChargenClickAction::Next => {
                self.focus_next();
                self.activate(vm);
            }
        }
    }

    /// 項目を決定する (Enter / NumpadEnter / Space キー)。
    /// - RaceSex: [DONE] では性別と種族を VM へ反映して閉じ、
    ///   それ以外では項目送り (値の右方向変更と同じ)。
    /// - 配分モード: 全点配分済みのときだけ AV へ書いて閉じる
    ///   (CharGenMenu の Done 条件 _CurrPoints == _MaxPoints と
    ///   同じ意味論。ブックの exit_menu も同じ確定として扱う)。
    /// - タグページ: スキル行では指定を反転し、[DONE] 行では
    ///   指定数が満たされたときだけ書いて閉じる。
    pub fn activate(&mut self, vm: &mut ScriptVm) {
        if self.racesex_active() {
            match self.racesex.activate() {
                RsmActivate::Stay => self.sync_racesex_projection(),
                RsmActivate::Commit => self.commit_racesex(vm),
            }
            return;
        }
        match &self.mode {
            ChargenMode::RaceSex { cursor, .. } if *cursor != 3 => {
                // 項目送り
                self.value_right();
            }
            ChargenMode::RaceSex {
                is_female,
                race_index,
                hair_index,
                ..
            } => {
                println!(
                    "[ChargenMenu] キャラメイク完了: sex={}, race={}, hair={}",
                    if *is_female { "Female" } else { "Male" },
                    RACES[*race_index],
                    HAIRS[*hair_index],
                );
                vm.player_is_female = *is_female;
                // 種族の確定: EDID で実レコードへ解決し、VM の
                // プレイヤー基本種族へ書く。モデル再構築への適用は
                // race_change_requests をエンジン側消費者が drain
                // する管轄 (シーム S-GUI-4)。髪型は現行では提示
                // 状態のみで、VM への書き込み先が無い (同シーム)。
                if let Ok(race) = vm.resolve_form_id(RACE_EDIDS[*race_index]) {
                    if race != vm.player_race {
                        vm.player_race = race;
                        vm.race_change_requests.push(race);
                    }
                }
                self.mode = ChargenMode::None;
            }
            ChargenMode::SpecialBook(dist) | ChargenMode::CharGenSpecial(dist) => {
                let dist = dist.clone();
                if dist.is_complete() {
                    dist.commit(vm);
                    self.mode = ChargenMode::None;
                } else {
                    println!(
                        "[ChargenMenu] 未配分の点数が {} 点あるため閉じられません",
                        dist.remaining()
                    );
                }
            }
            ChargenMode::CharGenTags(tags) => {
                if tags.cursor_on_done() {
                    if tags.is_complete() {
                        let tags = tags.clone();
                        tags.commit(vm);
                        self.mode = ChargenMode::None;
                    } else {
                        println!(
                            "[ChargenMenu] タグ指定が {} / {} のため閉じられません",
                            tags.selected.len(),
                            tags.required
                        );
                    }
                } else if let ChargenMode::CharGenTags(tags) = &mut self.mode {
                    tags.toggle_current();
                }
            }
            _ => {}
        }
    }
}
