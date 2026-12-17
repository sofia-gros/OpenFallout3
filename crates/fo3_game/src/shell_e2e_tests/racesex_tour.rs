//! RaceSexMenu の全リスト完走ツアー (殻 E2E 頭脳の部品)。
//!
//! キーボードのみ / マウスクリックのみの 2 方式で、トップ
//! 連鎖 (Sex → Race → Face → Hair → 確定) とサブリスト
//! (Customize → Tone / Eye Color、Hair → Hair Style /
//! Hair Color / Facial Hair) を全て巡回する。入力は実入力
//! (キー / 絶対マウス移動 + クリック) だけを使い、状態は
//! 観測のみで遷移を確認する。
//!
//! リスト間グラフは `fo3_engine::chargen_menu::race_sex_ops`
//! の items() 構築規則 (リンク先・Back 先・トップ連鎖) の
//! 写しで、リンク項目の添字は観測した現在の項目列から
//! その都度引く (グラフ自体はハーネス側の知識として固定)。
//!
//! 方式は環境変数 `SHELL_E2E_RACESEX` で選ぶ: `click` =
//! クリックのみ、それ以外 (既定) = キーボードのみ。

use winit::keyboard::KeyCode;

use fo3_engine::chargen_menu::race_sex::list;
use fo3_engine::chargen_menu::{ChargenClickAction, ChargenClickZone, RsmFocus, RsmItemKind};

use super::brain::Act;

/// RaceSex 観測ビュー (スナップショットの一部)。
#[derive(Clone, Debug, PartialEq)]
pub struct RsView {
    /// 現在のリスト ID。
    pub list: usize,
    /// フォーカス。
    pub focus: RsmFocus,
    /// 現在リストの項目 (種別・選択中か)。
    pub items: Vec<(RsmItemKind, bool)>,
    /// 項目と並行なスライダー値 (現在値・下限・上限)。
    /// スライダーでない項目は None。
    pub sliders: Vec<Option<(i32, i32, i32)>>,
    /// Back ボタンがあるか。
    pub has_back: bool,
    /// Next ボタンがあるか。
    pub has_next: bool,
    /// 女性か (顔の髪リンクの有無判定)。
    pub female: bool,
    /// 顔プレビューの再構築キー (値調整の効果観測用)。
    pub revision: u64,
    /// 提示器が登録したクリック領域。
    pub zones: Vec<ChargenClickZone>,
}

impl RsView {
    /// フォーカス列の長さ (項目 + Back + Next)。
    fn focus_len(&self) -> usize {
        self.items.len() + self.has_back as usize + self.has_next as usize
    }

    /// 現在のフォーカス位置 (フォーカス列の添字)。
    fn focus_pos(&self) -> usize {
        let n = self.items.len();
        match self.focus {
            RsmFocus::Item(i) => i.min(n.saturating_sub(1).max(0)),
            RsmFocus::Back => n,
            RsmFocus::Next => n + self.has_back as usize,
        }
    }
}

/// 入力方式。
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// キーボードのみ。
    Keys,
    /// マウスクリックのみ。
    Click,
}

/// ツアーの 1 手順。
#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// 指定リストへグラフを辿って移動する。
    Goto(usize),
    /// 指定項目へフォーカスだけ移す。
    FocusItem(usize),
    /// フォーカス中のスライダーを 1 目盛り動かす (効果は
    /// revision の変化で確認する)。
    Adjust(i32),
    /// 指定項目を決定して選ぶ (選択肢用)。
    PickItem(usize),
    /// 現在選択中の次の項目を決定して選ぶ (髪型用)。
    PickNextSelected,
    /// 指定リストに居る間だけ Back を実行する。
    BackFrom(usize),
    /// 指定リストに居る間だけ Next を実行する。
    NextFrom(usize),
}

/// リスト間グラフ (隣接先)。items() の構築規則の写し。
fn neighbors(list_id: usize) -> &'static [usize] {
    match list_id {
        list::SEX => &[list::RACE],
        list::RACE => &[list::SEX, list::FACE],
        list::FACE => &[list::RACE, list::HAIR, list::CUSTOMIZE],
        list::HAIR => &[
            list::FACE,
            list::HAIR_STYLE,
            list::HAIR_COLOR,
            list::FACIAL_HAIR,
        ],
        list::CUSTOMIZE => &[list::FACE, list::SHAPE, list::TONE, list::EYE_COLOR],
        list::HAIR_STYLE | list::HAIR_COLOR | list::FACIAL_HAIR => &[list::HAIR],
        list::EYE_COLOR | list::TONE => &[list::CUSTOMIZE],
        list::SHAPE => &[
            list::CUSTOMIZE,
            list::GENERAL,
            list::FOREHEAD,
            list::BROW,
            list::EYES,
            list::NOSE,
            list::MOUTH,
            list::CHEEKS,
            list::JAW,
            list::CHIN,
        ],
        _ => &[list::SHAPE],
    }
}

/// 現在リストから目標リストへの最初の一手 (隣接先)。
fn next_hop(from: usize, target: usize) -> Option<usize> {
    if from == target {
        return None;
    }
    // 幅優先探索 (リスト数は 20)。
    let mut prev: [Option<usize>; 20] = [None; 20];
    let mut seen = [false; 20];
    let mut queue = std::collections::VecDeque::from([from]);
    seen[from] = true;
    while let Some(cur) = queue.pop_front() {
        for &next in neighbors(cur) {
            if next < 20 && !seen[next] {
                seen[next] = true;
                prev[next] = Some(cur);
                if next == target {
                    let mut hop = target;
                    while let Some(p) = prev[hop] {
                        if p == from {
                            return Some(hop);
                        }
                        hop = p;
                    }
                    return Some(hop);
                }
                queue.push_back(next);
            }
        }
    }
    None
}

/// 移動の一手の種別。
#[derive(Clone, Copy, PartialEq)]
enum Edge {
    /// リンク項目 (項目添字)。
    Item(usize),
    /// Back ボタン。
    Back,
    /// Next ボタン。
    Next,
}

/// 現在リストから隣接先への一手を、観測した項目列から引く。
fn edge_to(view: &RsView, dest: usize) -> Option<Edge> {
    // リンク項目があればそれが一手。
    for (i, (kind, _)) in view.items.iter().enumerate() {
        if *kind == RsmItemKind::Link(dest) {
            return Some(Edge::Item(i));
        }
    }
    // Back 先か。
    if view.has_back {
        if let Some(back) = fo3_engine::chargen_menu::race_sex::back_target(view.list) {
            if back == dest {
                return Some(Edge::Back);
            }
        }
    }
    // Next (トップ連鎖の次)。
    if view.has_next {
        let chain = fo3_engine::chargen_menu::race_sex::TOP_CHAIN;
        if let Some(pos) = chain.iter().position(|&l| l == view.list) {
            if chain.get(pos + 1) == Some(&dest) {
                return Some(Edge::Next);
            }
        }
    }
    None
}

/// RaceSex ツアーの保持状態。
pub struct RaceSexTour {
    mode: Mode,
    step: usize,
    /// Adjust 手順の開始時 revision。
    adjust_base: Option<u64>,
    /// PickNextSelected の目標添字。
    pick_target: Option<usize>,
    /// ツアー完了済みか。
    done: bool,
}

impl RaceSexTour {
    /// 環境変数で方式を選んで初期化する。
    pub fn new() -> Self {
        let mode = if std::env::var("SHELL_E2E_RACESEX").as_deref() == Ok("click") {
            Mode::Click
        } else {
            Mode::Keys
        };
        Self {
            mode,
            step: 0,
            adjust_base: None,
            pick_target: None,
            done: false,
        }
    }

    /// 手順表。
    fn steps(&self, view: &RsView) -> Vec<Step> {
        let mut s = vec![
            Step::Goto(list::FACE),
            Step::Goto(list::TONE),
            Step::FocusItem(0),
            Step::Adjust(1),
            Step::BackFrom(list::TONE),
            Step::Goto(list::EYE_COLOR),
            Step::PickItem(1),
            Step::BackFrom(list::EYE_COLOR),
            Step::BackFrom(list::CUSTOMIZE),
            Step::NextFrom(list::FACE),
            Step::Goto(list::HAIR_STYLE),
            Step::PickNextSelected,
            Step::BackFrom(list::HAIR_STYLE),
            Step::Goto(list::HAIR_COLOR),
            Step::FocusItem(0),
            Step::Adjust(1),
            Step::BackFrom(list::HAIR_COLOR),
        ];
        // 顔の髪は男性のみ (女性では Hair リストにリンクが無い)。
        if !view.female {
            s.push(Step::Goto(list::FACIAL_HAIR));
            s.push(Step::PickItem(0));
            s.push(Step::BackFrom(list::FACIAL_HAIR));
        }
        s.push(Step::NextFrom(list::HAIR));
        s
    }

    /// 1 拍分の行動。ツアー完了後は None (呼び出し側の
    /// 従来方策へ委ねる)。
    pub fn act(&mut self, view: &RsView) -> Option<Vec<Act>> {
        if self.done {
            return None;
        }
        let steps = self.steps(view);
        // 充足済みの手順を読み飛ばす。
        while self.step < steps.len() {
            if !self.satisfied(steps[self.step], view) {
                break;
            }
            self.step += 1;
            self.adjust_base = None;
            self.pick_target = None;
        }
        let Some(&step) = steps.get(self.step) else {
            self.done = true;
            return Some(vec![Act::Note(
                "RaceSex ツアー完了 (最終 Next で確定する)".into(),
            )]);
        };
        Some(self.execute(step, view))
    }

    /// 手順が既に充足しているか (観測ベース)。
    fn satisfied(&self, step: Step, view: &RsView) -> bool {
        match step {
            Step::Goto(target) => view.list == target,
            Step::FocusItem(i) => view.focus == RsmFocus::Item(i),
            Step::Adjust(_) => match self.adjust_base {
                Some(base) => view.revision != base,
                None => false,
            },
            Step::PickItem(i) => view.items.get(i).map(|(_, sel)| *sel).unwrap_or(false),
            Step::PickNextSelected => match self.pick_target {
                Some(t) => view.items.get(t).map(|(_, sel)| *sel).unwrap_or(false),
                None => false,
            },
            Step::BackFrom(from) | Step::NextFrom(from) => view.list != from,
        }
    }

    /// 手順を実行する (入力の発行)。
    fn execute(&mut self, step: Step, view: &RsView) -> Vec<Act> {
        match step {
            Step::Goto(target) => {
                let Some(hop) = next_hop(view.list, target) else {
                    return vec![Act::Note(format!(
                        "RaceSex ツアー: リスト {} から {} への経路なし",
                        view.list, target
                    ))];
                };
                let Some(edge) = edge_to(view, hop) else {
                    return vec![Act::Note(format!(
                        "RaceSex ツアー: リスト {} から {} への一手なし",
                        view.list, hop
                    ))];
                };
                self.fire(edge, view)
            }
            Step::FocusItem(i) => match self.mode {
                Mode::Keys => self.focus_keys(i, view),
                Mode::Click => match self.zone_for(view, ChargenClickAction::Activate(i))
                    .or_else(|| self.zone_for(view, ChargenClickAction::Adjust(i, 1)))
                {
                    Some(z) => {
                        let r = z.rect;
                        vec![Act::MoveTo(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)]
                    }
                    None => vec![Act::Note("RaceSex ツアー: フォーカス先の領域なし".into())],
                },
            },
            Step::Adjust(dir) => {
                if self.adjust_base.is_none() {
                    self.adjust_base = Some(view.revision);
                }
                // 端に張り付いている場合は逆方向へ動かす
                // (効果が出る方向でなければ revision が変わらず
                // 手順が充足しないため)。
                let dir = match view.focus {
                    RsmFocus::Item(i) => match view.sliders.get(i).copied().flatten() {
                        Some((v, lo, hi)) => {
                            if dir > 0 && v >= hi {
                                -1
                            } else if dir < 0 && v <= lo {
                                1
                            } else {
                                dir
                            }
                        }
                        None => dir,
                    },
                    _ => dir,
                };
                match self.mode {
                    Mode::Keys => vec![Act::Key(if dir > 0 {
                        KeyCode::KeyD
                    } else {
                        KeyCode::KeyA
                    })],
                    Mode::Click => {
                        // フォーカス中項目のスライダー半分を押す。
                        let RsmFocus::Item(i) = view.focus else {
                            return vec![];
                        };
                        match self.zone_for(view, ChargenClickAction::Adjust(i, dir.signum())) {
                            Some(z) => {
                                let r = z.rect;
                                vec![Act::ClickAt(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)]
                            }
                            None => vec![Act::Note(
                                "RaceSex ツアー: スライダー領域なし".into(),
                            )],
                        }
                    }
                }
            }
            Step::PickItem(i) => self.fire(Edge::Item(i), view),
            Step::PickNextSelected => {
                let target = match self.pick_target {
                    Some(t) => t,
                    None => {
                        let n = view.items.len();
                        if n == 0 {
                            return vec![];
                        }
                        let cur = view
                            .items
                            .iter()
                            .position(|(_, sel)| *sel)
                            .unwrap_or(0);
                        let t = (cur + 1) % n;
                        self.pick_target = Some(t);
                        t
                    }
                };
                self.fire(Edge::Item(target), view)
            }
            Step::BackFrom(_) => self.fire(Edge::Back, view),
            Step::NextFrom(_) => self.fire(Edge::Next, view),
        }
    }

    /// 一手を発行する (方式で分岐)。
    fn fire(&self, edge: Edge, view: &RsView) -> Vec<Act> {
        match self.mode {
            Mode::Keys => {
                let n = view.items.len();
                let target_pos = match edge {
                    Edge::Item(i) => i,
                    Edge::Back => n,
                    Edge::Next => n + view.has_back as usize,
                };
                let len = view.focus_len();
                if len == 0 {
                    return vec![];
                }
                let cur = view.focus_pos();
                let steps = (target_pos + len - cur) % len;
                let mut acts: Vec<Act> = (0..steps).map(|_| Act::Key(KeyCode::KeyS)).collect();
                acts.push(Act::Key(KeyCode::Enter));
                acts
            }
            Mode::Click => {
                let action = match edge {
                    Edge::Item(i) => ChargenClickAction::Activate(i),
                    Edge::Back => ChargenClickAction::Back,
                    Edge::Next => ChargenClickAction::Next,
                };
                match self.zone_for(view, action) {
                    Some(z) => {
                        let r = z.rect;
                        vec![Act::ClickAt(r[0] + r[2] * 0.5, r[1] + r[3] * 0.5)]
                    }
                    None => vec![Act::Note(format!(
                        "RaceSex ツアー: クリック領域なし ({action:?}、リスト {})",
                        view.list
                    ))],
                }
            }
        }
    }

    /// キーボードでフォーカスを指定項目へ移す (決定はしない)。
    fn focus_keys(&self, i: usize, view: &RsView) -> Vec<Act> {
        let len = view.focus_len();
        if len == 0 {
            return vec![];
        }
        let cur = view.focus_pos();
        let steps = (i + len - cur) % len;
        (0..steps).map(|_| Act::Key(KeyCode::KeyS)).collect()
    }

    /// 動作に一致するクリック領域を引く。
    fn zone_for(&self, view: &RsView, action: ChargenClickAction) -> Option<ChargenClickZone> {
        view.zones.iter().copied().find(|z| z.action == action)
    }
}
