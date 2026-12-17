//! ハーネスの頭脳: セッション状態の観測 (スナップショット) と、
//! プレイヤー相当の行動決定 (汎用 UI 操作 + シーン別移動)。
//!
//! 行動は全て「人間がその画面で押すキー」に限定する。クエスト
//! ステージや VM 変数を直接書き換えることはしない (それは
//! ドライブリグの領分であり、本ハーネスの目的は殻経路の検証)。
//! 汎用 UI 操作 (メッセージ・キャラメイク・会話) はシーンに
//! 依らず優先し、残り時間でシーン別の移動 (CG01 のゲート等)
//! を行う。

use glam::Vec3;
use winit::keyboard::KeyCode;

use fo3_engine::chargen_menu::ChargenMode;

use crate::app::GameSession;
use crate::ui::PlayMode;

use super::driver::{CG00, CG01, CG02};

/// プレイペンゲートの配置参照 (実 ESM 実測、ゲートテストと同一)。
const GATE_REF: u32 = 0x0004_7803;
/// CG01 のお父さんの配置参照 (実 ESM 実測)。
const CG01_DAD_REF: u32 = 0x0002_EA4D;

/// 頭脳からドライバへの行動指示。
pub enum Act {
    /// 何もしない。
    None,
    /// キーの押下+解放。
    Key(KeyCode),
    /// キーを押したままにする。
    KeyDown(KeyCode),
    /// キーを解放する。
    KeyUp(KeyCode),
    /// 文字列をタイプする (名前入力用)。
    TypeText(String),
    /// マウス移動デルタ (視点回転)。
    Look(f64, f64),
    /// ポインタの絶対移動 (ウィンドウ内座標、ホバー用)。
    MoveTo(f32, f32),
    /// ポインタを指定座標 (ウィンドウ内) へ移して左クリック。
    ClickAt(f32, f32),
    /// 左マウスボタンの押下/解放 (攻撃の保持入力)。
    MouseLeft(bool),
    /// 記録への注記。
    Note(String),
}

/// キャラメイク画面の観測値。
#[derive(Clone, Debug, PartialEq)]
pub enum ChargenSnap {
    /// 非表示。
    None,
    /// 名前入力。
    NameInput,
    /// 種族・性別。完全状態 (複数リスト制) が有効な場合は
    /// 「Next ボタンにフォーカスがあるか」で観測し、そうで
    /// なければ従来投影のカーソル行で観測する。`view` は
    /// 全リストツアー (キーボード / クリック両方式) 用の
    /// 完全観測。
    RaceSex {
        full: bool,
        on_next: bool,
        cursor: usize,
        view: super::racesex_tour::RsView,
    },
    /// SPECIAL 配分 (残り点・選択行・現在値)。
    Special {
        remaining: i32,
        selected: usize,
        values: Vec<i32>,
    },
    /// タグ選択 (指定済み数・必要数・DONE 行か)。
    Tags {
        selected: usize,
        required: usize,
        on_done: bool,
    },
}

/// セッション状態の観測スナップショット。
pub struct Snapshot {
    /// CG00 のステージ。
    pub cg00: u32,
    /// CG01 のステージ。
    pub cg01: u32,
    /// CG02 のステージ。
    pub cg02: u32,
    /// キャラメイク画面の状態。
    pub chargen: ChargenSnap,
    /// 表示中メッセージの数。
    pub messages: usize,
    /// 先頭メッセージのボタン数 (解決できない場合は None)。
    pub front_buttons: Option<usize>,
    /// 会話モードかと、その選択肢情報 (総数・現在位置・Goodbye 位置)。
    pub dialog: Option<(usize, usize, Option<usize>)>,
    /// Bink 再生中か。
    pub bink_playing: bool,
    /// V.A.T.S. 選択中か (誤入場の検出と取消し用)。
    pub vats_selecting: bool,
    /// プレイヤー位置 (カプセル中心)。
    pub player_pos: Vec3,
    /// プレイヤーカメラの保持ピッチ。
    pub player_pitch: f32,
    /// 現在の視線方向 (オービットカメラ同期後の前方ベクトル)。
    pub forward: Vec3,
    /// フォーカス中の対象 (FormID・表示名・位置)。
    pub focused: Option<(u32, String, Vec3)>,
    /// 移動コントロールが有効か。
    pub controls_movement: bool,
    /// 全インタラクト対象 (FormID・表示名・位置)。
    pub interactables: Vec<(u32, String, Vec3)>,
}

impl Snapshot {
    /// セッションから観測値を取る (読み取りのみ)。
    pub fn observe(state: &GameSession) -> Self {
        let game = &state.game;
        let chargen = match &game.chargen_menu.mode {
            ChargenMode::None => ChargenSnap::None,
            ChargenMode::NameInput { .. } => ChargenSnap::NameInput,
            ChargenMode::RaceSex { cursor, .. } => {
                let st = &game.chargen_menu.racesex;
                let items = st.items();
                ChargenSnap::RaceSex {
                    full: st.session_started,
                    on_next: matches!(st.focus, fo3_engine::chargen_menu::RsmFocus::Next),
                    cursor: *cursor,
                    view: super::racesex_tour::RsView {
                        list: st.active_list,
                        focus: st.focus,
                        items: items.iter().map(|i| (i.kind, i.selected)).collect(),
                        sliders: items
                            .iter()
                            .map(|i| i.slider.as_ref().map(|(v, lo, hi, _)| (*v, *lo, *hi)))
                            .collect(),
                        has_back: st.has_back(),
                        has_next: st.has_next(),
                        female: st.is_female,
                        revision: st.face_revision,
                        zones: game.chargen_menu.click_zones.clone(),
                    },
                }
            }
            ChargenMode::SpecialBook(d) | ChargenMode::CharGenSpecial(d) => {
                ChargenSnap::Special {
                    remaining: d.remaining(),
                    selected: d.selected,
                    values: d.values.to_vec(),
                }
            }
            ChargenMode::CharGenTags(t) => ChargenSnap::Tags {
                selected: t.selected.len(),
                required: t.required,
                on_done: t.cursor_on_done(),
            },
        };
        let front_buttons = game
            .vm
            .show_messages
            .first()
            .and_then(|id| game.resolve_message(id))
            .map(|m| m.buttons.len());
        let dialog = match &state.mode {
            PlayMode::Dialog(d) => Some((
                d.choices.len(),
                d.selected_index,
                d.choices.iter().position(|c| c.is_goodbye),
            )),
            _ => None,
        };
        Self {
            cg00: game.vm.get_stage(CG00),
            cg01: game.vm.get_stage(CG01),
            cg02: game.vm.get_stage(CG02),
            chargen,
            messages: game.vm.show_messages.len(),
            front_buttons,
            dialog,
            bink_playing: state.bink_player.is_some(),
            vats_selecting: state.vats.is_selecting(),
            player_pos: game.player.character_controller.position,
            player_pitch: game.player.player_camera.pitch,
            forward: state.camera.forward_vector(),
            focused: game
                .focused_interactable
                .as_ref()
                .map(|o| (o.form_id, o.name.clone(), o.position)),
            controls_movement: game.vm.player_controls.movement,
            interactables: game
                .interactables
                .iter()
                .map(|o| (o.form_id, o.name.clone(), o.position))
                .collect(),
        }
    }

    /// 対象の現在位置を引く。
    pub fn target_pos(&self, form_id: u32) -> Option<Vec3> {
        self.interactables
            .iter()
            .find(|(id, _, _)| *id == form_id)
            .map(|(_, _, p)| *p)
    }

    /// 状態の署名 (停滞判定用: 変化があれば進行とみなす)。
    /// 位置は 25 単位に丸めて含める (移動中は停滞ではない)。
    fn signature(&self) -> String {
        // RaceSex はリスト・フォーカス・revision まで含める
        // (ツアーの遷移を進行として数えるため)。
        let chargen_sig = match &self.chargen {
            ChargenSnap::RaceSex { view, .. } => format!(
                "rs{}:{:?}:{}",
                view.list, view.focus, view.revision
            ),
            other => format!("{:?}", std::mem::discriminant(other)),
        };
        format!(
            "{}|{}|{}|{}|m{}|d{}|v{}|p{},{}",
            self.cg00,
            self.cg01,
            self.cg02,
            chargen_sig,
            self.messages,
            self.dialog.is_some(),
            self.vats_selecting,
            (self.player_pos.x / 25.0) as i32,
            (self.player_pos.y / 25.0) as i32
        )
    }
}

/// 移動ナビゲーションの保持状態。
#[derive(Default)]
struct Nav {
    /// 現在の目標 (FormID)。
    target: Option<u32>,
    /// W を保持中か。
    w_held: bool,
    /// 最後にプレイヤーが居た位置 (停滞観測用)。
    last_pos: Vec3,
    /// A (左) を保持中か (壁沿い移動用)。
    a_held: bool,
    /// D (右) を保持中か (壁沿い移動用)。
    d_held: bool,
    /// 停滞判定の基準位置。
    anchor: Vec3,
    /// 基準位置から動けていないティック数。
    anchor_ticks: u32,
}

/// 頭脳の保持状態。
pub struct Brain {
    /// 直近の署名と、その最終変化時刻 (秒)。
    last_signature: String,
    last_change_at: f32,
    /// 決定ティック数 (UI 操作の間引き用)。
    tick: u64,
    /// メッセージ操作の試行回数 (同じ先頭メッセージに対して)。
    msg_attempts: u32,
    /// 会話操作の試行回数 (同じ会話に対して)。
    dialog_attempts: u32,
    /// 名前をタイプ済みか。
    name_typed: bool,
    /// ナビゲーション状態。
    nav: Nav,
    /// CG01 の局面。
    cg01_phase: u8,
    /// E を一度だけ押した対象 (局面が変わるまで保持)。
    interact_done: Option<u32>,
    /// ゲート通過の試行ティック数 (開閉取り違え時の再試行用)。
    pass_ticks: u32,
    /// 扉口中心の横オフセットの向き (+1 = 軸の時計回り側、
    /// -1 = 反時計回り側)。ヒンジは REFR 原点にあり、葉は
    /// どちらか一方へ伸びる。再試行ごとに反転する。
    pass_side: i32,
    /// RaceSex 全リストツアー (キーボード / クリック両方式)。
    tour: super::racesex_tour::RaceSexTour,
}

const STALL_SECS: f32 = 240.0;
/// UI 操作を行うティック間隔 (毎ティック押すと会話・メニューの
/// 観測が追いつかないため間引く)。
const UI_ACT_EVERY: u64 = 4;

impl Brain {
    /// 初期化。
    pub fn new() -> Self {
        Self {
            last_signature: String::new(),
            last_change_at: 0.0,
            tick: 0,
            msg_attempts: 0,
            dialog_attempts: 0,
            name_typed: false,
            nav: Nav::default(),
            cg01_phase: 0,
            interact_done: None,
            pass_ticks: 0,
            pass_side: 1,
            tour: super::racesex_tour::RaceSexTour::new(),
        }
    }

    /// 停滞検査: 署名が `STALL_SECS` 変わらなければ停滞として
    /// 観測値の要約を返す。
    pub fn stall_check(&mut self, snap: &Snapshot, now: f32) -> Option<String> {
        let sig = snap.signature();
        if sig != self.last_signature {
            self.last_signature = sig;
            self.last_change_at = now;
            self.msg_attempts = 0;
            self.dialog_attempts = 0;
            return None;
        }
        if now - self.last_change_at > STALL_SECS {
            return Some(format!(
                "署名不変 {:.0} 秒: CG00={} CG01={} CG02={} chargen={:?} msg={} dialog={:?} player={:?} focused={:?}",
                now - self.last_change_at,
                snap.cg00,
                snap.cg01,
                snap.cg02,
                snap.chargen,
                snap.messages,
                snap.dialog,
                snap.player_pos,
                snap.focused.as_ref().map(|(id, n, _)| (*id, n.clone())),
            ));
        }
        None
    }

    /// 行動決定。優先順: Bink → メッセージ → キャラメイク →
    /// 会話 → シーン別移動/待機。UI 操作は `UI_ACT_EVERY`
    /// ティックに 1 回だけ行う (間のティックは観測のみ)。
    pub fn decide(&mut self, snap: &Snapshot) -> Vec<Act> {
        self.tick += 1;
        // Bink 再生中はスキップキー (実機でも任意キーで飛ばせる)。
        if snap.bink_playing {
            return vec![Act::Key(KeyCode::Space)];
        }
        // V.A.T.S. 選択中は想定外 (本頭脳は V.A.T.S. を使わない)。
        // 選択中はワールドが静止して進行が止まるため、V キーの
        // トグルで即座に取り消す。
        if snap.vats_selecting {
            return vec![Act::Key(KeyCode::KeyV)];
        }
        let ui_due = self.tick % UI_ACT_EVERY == 0;
        // メッセージ (ボタン有無でキーを変える)。
        if snap.messages > 0 {
            return if ui_due {
                self.message_policy(snap)
            } else {
                vec![]
            };
        }
        // キャラメイク系画面。
        if snap.chargen != ChargenSnap::None {
            return if ui_due {
                self.chargen_policy(snap)
            } else {
                vec![]
            };
        }
        // 会話。
        if snap.dialog.is_some() {
            return if ui_due {
                self.dialog_policy(snap)
            } else {
                vec![]
            };
        }
        // シーン別。
        if snap.cg01 >= 5 && snap.cg01 < 100 {
            return self.cg01_policy(snap);
        }
        // CG00 / CG02 は基本的にスクリプト駆動 (待機)。
        self.release_nav()
    }

    /// メッセージ操作: ボタン付きは数字キー、無しは Enter。
    /// 同じメッセージが残る場合はキーを切り替えて再試行する。
    fn message_policy(&mut self, snap: &Snapshot) -> Vec<Act> {
        self.msg_attempts += 1;
        match (snap.front_buttons, self.msg_attempts % 3) {
            (Some(n), _) if n > 0 && self.msg_attempts <= 2 => {
                vec![Act::Key(KeyCode::Digit1)]
            }
            (Some(n), _) if n > 1 && self.msg_attempts == 3 => {
                vec![Act::Key(KeyCode::Digit2)]
            }
            _ => vec![Act::Key(KeyCode::Enter)],
        }
    }

    /// キャラメイク操作。
    fn chargen_policy(&mut self, snap: &Snapshot) -> Vec<Act> {
        match &snap.chargen {
            ChargenSnap::NameInput => {
                if !self.name_typed {
                    self.name_typed = true;
                    vec![Act::TypeText("Ava".to_string())]
                } else {
                    vec![Act::Key(KeyCode::Enter)]
                }
            }
            ChargenSnap::RaceSex {
                full,
                on_next,
                cursor,
                view,
            } => {
                // 完全状態のセッション開始 (提示器の初回描画)
                // までは入力しない。人間も画面が出る前には
                // 操作できないし、開始前に従来投影で操作すると
                // 別経路 (従来カーソル) で確定してしまい、
                // 方式別の完走証明にならない (run21 で実測)。
                if !*full {
                    return vec![];
                }
                // 全リストツアー (キーボードのみ / クリックのみ
                // の両方式を実シェルで完走させる)。ツアー完了
                // 後は従来方策 (Next 送り) へ委ねる。
                if let Some(acts) = self.tour.act(view) {
                    return acts;
                }
                if *full {
                    // 完全状態: 各リストで Next へフォーカスを
                    // 送り、決定する。最終リスト (3) の Next が
                    // 確定になる (値は全て初期値のまま進む)。
                    if *on_next {
                        vec![Act::Key(KeyCode::Enter)]
                    } else {
                        vec![Act::Key(KeyCode::KeyS)]
                    }
                } else if *cursor < 3 {
                    vec![Act::Key(KeyCode::KeyS)]
                } else {
                    vec![Act::Key(KeyCode::Enter)]
                }
            }
            ChargenSnap::Special {
                remaining,
                selected,
                values,
            } => {
                if *remaining > 0 {
                    if values.get(*selected).copied().unwrap_or(10) < 10 {
                        vec![Act::Key(KeyCode::KeyD)]
                    } else {
                        vec![Act::Key(KeyCode::KeyS)]
                    }
                } else {
                    vec![Act::Key(KeyCode::Enter)]
                }
            }
            ChargenSnap::Tags {
                selected,
                required,
                on_done,
            } => {
                if selected >= required {
                    if *on_done {
                        vec![Act::Key(KeyCode::Enter)]
                    } else {
                        vec![Act::Key(KeyCode::KeyS)]
                    }
                } else {
                    vec![Act::Key(KeyCode::Enter), Act::Key(KeyCode::KeyS)]
                }
            }
            ChargenSnap::None => vec![],
        }
    }

    /// 会話操作: 決定キーで読み進め、進まなければ選択をずらす。
    /// 長引く場合は Goodbye を選んで閉じる。
    fn dialog_policy(&mut self, snap: &Snapshot) -> Vec<Act> {
        self.dialog_attempts += 1;
        let (count, _selected, goodbye) = snap.dialog.unwrap_or((0, 0, None));
        if self.dialog_attempts > 24 {
            // Goodbye へ合わせて閉じる。
            if let Some(g) = goodbye {
                let cur = snap.dialog.map(|(_, s, _)| s).unwrap_or(0);
                let steps = (g + count - cur) % count.max(1);
                let mut acts = Vec::new();
                for _ in 0..steps {
                    acts.push(Act::Key(KeyCode::KeyS));
                }
                acts.push(Act::Key(KeyCode::Enter));
                return acts;
            }
            return vec![Act::Key(KeyCode::KeyT)];
        }
        if self.dialog_attempts % 3 == 0 {
            vec![Act::Key(KeyCode::KeyS), Act::Key(KeyCode::Enter)]
        } else {
            vec![Act::Key(KeyCode::Enter)]
        }
    }

    /// CG01 の局面駆動 (正典連鎖: 10 ゲートを開ける → 外へ →
    /// 20 ゲート再作動 → 30 本 → 50 以降は父の帰還を待つ)。
    fn cg01_policy(&mut self, snap: &Snapshot) -> Vec<Act> {
        let stage = snap.cg01;
        let phase = if stage < 10 {
            0 // 父の導入会話を待つ
        } else if stage < 12 {
            1 // ゲートを開けて外へ
        } else if stage < 20 {
            2 // 父の接近・会話を待つ
        } else if stage < 30 {
            3 // ゲート再作動
        } else if stage < 50 {
            4 // SPECIAL 本を読む
        } else {
            5 // 父の帰還〜フェードを待つ
        };
        if phase != self.cg01_phase {
            self.cg01_phase = phase;
            self.nav.target = None;
            self.interact_done = None;
            self.pass_ticks = 0;
            return vec![Act::Note(format!(
                "CG01 局面 {phase} (ステージ {stage})"
            ))];
        }
        match phase {
            1 => {
                // ゲートを開けて (E は一度だけ) 父の所まで出る。
                if self.gate_passed(snap) {
                    self.nav_to(Some(CG01_DAD_REF), snap)
                } else {
                    self.pass_gate(snap, CG01_DAD_REF)
                }
            }
            3 => {
                // ゲート再作動: 近づいて E を一度だけ押す
                // (作動でステージ 30 へ進むのが原典の連鎖)。
                self.interact_once(GATE_REF, snap)
            }
            4 => {
                // 本は名前で特定する ("You're SPECIAL!")。
                let book = snap
                    .interactables
                    .iter()
                    .find(|(_, name, _)| name.contains("SPECIAL"))
                    .map(|(id, _, _)| *id);
                match book {
                    // ゲートの内側に戻ってから本を作動させる。
                    Some(id) if !self.book_side_passed(snap, id) => {
                        self.pass_gate(snap, id)
                    }
                    Some(id) => self.interact_once(id, snap),
                    None => self.release_nav(),
                }
            }
            _ => self.release_nav(),
        }
    }

    /// ゲートを開けて向こう側 (beyond の対象方向) へ通過する。
    /// E は一度だけ押し、通過できないまま時間が過ぎたら
    /// 開閉の取り違えとみなして一度だけ押し直す。通過の
    /// 判定は「ゲート平面を beyond 方向へ 20 単位越えたか」
    /// で行い、歩行目標は平面の 150 先に置く (対象そのものを
    /// 目標にすると、対象が平面際へ寄った場合に到着半径で
    /// 止まって平面を越えられない。run10 で実測)。
    fn pass_gate(&mut self, snap: &Snapshot, beyond: u32) -> Vec<Act> {
        if self.interact_done != Some(GATE_REF) {
            // まずゲートへ近づき、フォーカスが合ったら開ける。
            return self.interact_once(GATE_REF, snap);
        }
        let (Some(gate), Some(beyond_pos)) =
            (snap.target_pos(GATE_REF), snap.target_pos(beyond))
        else {
            return self.release_nav();
        };
        let mut dir = beyond_pos - gate;
        dir.z = 0.0;
        let len = dir.length();
        if len < 1.0 {
            return self.release_nav();
        }
        let dir = dir / len;
        // 扉口の中心はヒンジ (REFR 原点) から葉の伸びる側へ
        // 約 30 ずれた位置にある (プレイペンゲート実測: 葉は
        // 原点から幅 63.5 で内開きに回る。ヒンジ軸上は開いた
        // 葉の根元に塞がれるのが原典どおり)。整列点と通過
        // 目標をその分だけ横へずらす。葉の向きが逆の扉では
        // 再試行時に向きを反転する。
        let perp = Vec3::new(dir.y, -dir.x, 0.0) * (30.0 * self.pass_side as f32);
        // 開けた直後は扉口の軸に整列してから平面を越える。
        // ゲート原点は柵の平面上にあるため原点そのものへは
        // 寄り切れず、斜行すると柵沿いに流れる (run11〜14
        // で実測)。手順: (1) 軸の手前 30 の点へ歩いて整列
        // (横ずれ 12 以内)、(2) 軸の向こう 120 の点へ直進。
        let rel = snap.player_pos - gate;
        let axial = rel.dot(dir);
        let mut lateral = rel - dir * axial;
        lateral.z = 0.0;
        if lateral.length() > 12.0 && axial < 10.0 {
            let staging = gate - dir * 30.0 + perp;
            return self.nav_to_pos(staging, 5.0, snap);
        }
        // 開けた後は平面の向こう側へ歩き続ける。
        self.pass_ticks += 1;
        if self.pass_ticks > 4000 {
            // 通過できない: 開けたつもりが閉まっていた
            // (または逆) 可能性。再度作動させて取り直す。
            // あわせて扉口オフセットの向きも反転する。
            self.pass_ticks = 0;
            self.interact_done = None;
            self.pass_side = -self.pass_side;
            return vec![Act::Note("ゲート通過を再試行".into())];
        }
        let aim = gate + dir * 150.0 + perp;
        self.nav_to_pos(aim, 10.0, snap)
    }

    /// 本がゲートの向こう側かどうか (プレイヤーが本の側に
    /// 渡ったか) を、ゲート→本の軸で判定する。
    fn book_side_passed(&self, snap: &Snapshot, book: u32) -> bool {
        let (Some(gate), Some(book_pos)) =
            (snap.target_pos(GATE_REF), snap.target_pos(book))
        else {
            return false;
        };
        let mut dir = book_pos - gate;
        dir.z = 0.0;
        let len = dir.length();
        if len < 1.0 {
            return false;
        }
        let dir = dir / len;
        (snap.player_pos - gate).dot(dir) > 20.0
    }

    /// 対象へ近づき、フォーカスが合ったら E を一度だけ押す。
    /// 押し直しは局面の切り替わり (interact_done のリセット)
    /// でのみ起きる。近距離では歩行を止めて対象へ正対し、
    /// フォーカス (レイキャスト) を確実に取る (柵沿いに
    /// 歩きながらではフォーカスが合わず開けられない事象が
    /// run16 で発生したため)。
    fn interact_once(&mut self, target: u32, snap: &Snapshot) -> Vec<Act> {
        let focused = snap.focused.as_ref().map(|(id, _, _)| *id) == Some(target);
        let dist = snap
            .target_pos(target)
            .map(|p| (p - snap.player_pos).length())
            .unwrap_or(f32::MAX);
        if focused && dist < 190.0 {
            let mut acts = self.release_nav();
            if self.interact_done != Some(target) {
                self.interact_done = Some(target);
                acts.push(Act::Key(KeyCode::KeyE));
            }
            return acts;
        }
        if dist < 185.0 {
            // ピック到達圏内: 歩行を止めて正対する (照準だけ
            // 行う)。圏外では通常の接近歩行へ戻す (この分岐が
            // 250 以内全域だと、圏外で正対したまま近づけなく
            // なる。run17 で実測)。
            let mut acts = self.release_nav();
            if let Some(tpos) = snap.target_pos(target) {
                acts.extend(self.aim_acts(tpos, snap));
            }
            return acts;
        }
        self.nav_to(Some(target), snap)
    }

    /// 目標への照準アクションだけを返す (歩行なし)。
    fn aim_acts(&mut self, tpos: Vec3, snap: &Snapshot) -> Vec<Act> {
        let dir = tpos - snap.player_pos;
        let desired = dir.y.atan2(dir.x);
        let current = snap.forward.y.atan2(snap.forward.x);
        let mut err = desired - current;
        while err > std::f32::consts::PI {
            err -= 2.0 * std::f32::consts::PI;
        }
        while err < -std::f32::consts::PI {
            err += 2.0 * std::f32::consts::PI;
        }
        if err.abs() > 0.02 || snap.player_pitch.abs() > 0.02 {
            if self.tick % 2 == 0 {
                let dx = (-(err as f64 * 0.7) / 0.0018).clamp(-200.0, 200.0);
                let dy = ((snap.player_pitch as f64 * 0.7) / 0.0018).clamp(-150.0, 150.0);
                return vec![Act::Look(dx, dy)];
            }
        }
        Vec::new()
    }

    /// ゲートを通過したか (ゲート平面を父方向へ 20 単位
    /// 越えたか)。父は平面際まで寄るため、符号だけの判定では
    /// 通過前に真になる (run10 で実測)。
    fn gate_passed(&self, snap: &Snapshot) -> bool {
        let (Some(gate), Some(dad)) = (snap.target_pos(GATE_REF), snap.target_pos(CG01_DAD_REF))
        else {
            return false;
        };
        let mut dir = dad - gate;
        dir.z = 0.0;
        let len = dir.length();
        if len < 1.0 {
            return false;
        }
        let dir = dir / len;
        (snap.player_pos - gate).dot(dir) > 20.0
    }

    /// ナビを止めて W を解放する。
    fn release_nav(&mut self) -> Vec<Act> {
        self.nav.target = None;
        let mut acts = Vec::new();
        if self.nav.w_held {
            self.nav.w_held = false;
            acts.push(Act::KeyUp(KeyCode::KeyW));
        }
        if self.nav.a_held {
            self.nav.a_held = false;
            acts.push(Act::KeyUp(KeyCode::KeyA));
        }
        if self.nav.d_held {
            self.nav.d_held = false;
            acts.push(Act::KeyUp(KeyCode::KeyD));
        }
        self.nav.anchor_ticks = 0;
        acts
    }

    /// 目標へ歩く (照準 + W 保持)。作動 (E) は担わない
    /// (`interact_once` の管轄)。
    fn nav_to(&mut self, target: Option<u32>, snap: &Snapshot) -> Vec<Act> {
        let Some(target) = target else {
            return self.release_nav();
        };
        let Some(tpos) = snap.target_pos(target) else {
            return self.release_nav();
        };
        if self.nav.target != Some(target) {
            self.nav.target = Some(target);
            self.nav.last_pos = snap.player_pos;
        }
        self.nav_to_pos(tpos, 60.0, snap)
    }

    /// 座標へ歩く (照準 + W 保持)。`stop_dist` 以内では止まる。
    fn nav_to_pos(&mut self, tpos: Vec3, stop_dist: f32, snap: &Snapshot) -> Vec<Act> {
        let mut acts = Vec::new();
        // 視線を目標へ向ける (前方ベクトルの角度誤差をマウスへ)。
        let dir = tpos - snap.player_pos;
        let desired = dir.y.atan2(dir.x);
        let current = snap.forward.y.atan2(snap.forward.x);
        let mut err = desired - current;
        while err > std::f32::consts::PI {
            err -= 2.0 * std::f32::consts::PI;
        }
        while err < -std::f32::consts::PI {
            err += 2.0 * std::f32::consts::PI;
        }
        if err.abs() > 0.03 || snap.player_pitch.abs() > 0.03 {
            // 照準は間引いて少しずつ寄せる (毎ティック最大量を
            // 送ると発振して歩行が円を描く。run8 で実測)。
            // 殻の換算: yaw += -dx * 0.0018 / pitch -= dy * 0.0018。
            if self.tick % 4 == 0 {
                let dx = (-(err as f64 * 0.6) / 0.0018).clamp(-160.0, 160.0);
                let dy = ((snap.player_pitch as f64 * 0.6) / 0.0018).clamp(-120.0, 120.0);
                acts.push(Act::Look(dx, dy));
            }
        }
        // 距離があれば前進を保持する。
        let dist_xy = Vec3::new(dir.x, dir.y, 0.0).length();
        if dist_xy > stop_dist {
            if !self.nav.w_held {
                self.nav.w_held = true;
                acts.push(Act::KeyDown(KeyCode::KeyW));
            }
            acts.extend(self.wall_slide(snap, tpos));
        } else {
            if self.nav.w_held {
                self.nav.w_held = false;
                acts.push(Act::KeyUp(KeyCode::KeyW));
            }
            acts.extend(self.release_strafe());
        }
        acts
    }

    /// 横移動キーを解放する。
    fn release_strafe(&mut self) -> Vec<Act> {
        let mut acts = Vec::new();
        if self.nav.a_held {
            self.nav.a_held = false;
            acts.push(Act::KeyUp(KeyCode::KeyA));
        }
        if self.nav.d_held {
            self.nav.d_held = false;
            acts.push(Act::KeyUp(KeyCode::KeyD));
        }
        self.nav.anchor_ticks = 0;
        acts
    }

    /// 壁沿い移動: 前進を保持しても位置が動かない場合、
    /// 扉口を探して横移動する (プレイペンのゲート前で
    /// 実測した張り付きへの対処)。横方向は目標の左右で
    /// 決める (目標が視線の左にあれば左へ)。
    fn wall_slide(&mut self, snap: &Snapshot, tpos: Vec3) -> Vec<Act> {
        if (snap.player_pos - self.nav.anchor).length() > 12.0 {
            self.nav.anchor = snap.player_pos;
            self.nav.anchor_ticks = 0;
            return self.release_strafe();
        }
        self.nav.anchor_ticks += 1;
        if self.nav.anchor_ticks <= 200 {
            return Vec::new();
        }
        // 目標の左右: 前方と目標方向の外積 z 成分。
        let dir = tpos - snap.player_pos;
        let lateral = snap.forward.x * dir.y - snap.forward.y * dir.x;
        let mut want_left = lateral > 0.0;
        // 長時間張り付く場合は反対側も試す。
        if self.nav.anchor_ticks > 1000 {
            want_left = !want_left;
        }
        let mut acts = Vec::new();
        if want_left && !self.nav.a_held {
            if self.nav.d_held {
                self.nav.d_held = false;
                acts.push(Act::KeyUp(KeyCode::KeyD));
            }
            self.nav.a_held = true;
            acts.push(Act::KeyDown(KeyCode::KeyA));
        } else if !want_left && !self.nav.d_held {
            if self.nav.a_held {
                self.nav.a_held = false;
                acts.push(Act::KeyUp(KeyCode::KeyA));
            }
            self.nav.d_held = true;
            acts.push(Act::KeyDown(KeyCode::KeyD));
        }
        acts
    }
}
