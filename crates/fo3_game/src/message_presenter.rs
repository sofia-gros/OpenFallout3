//! MessageMenu (MESG / ShowMessage) のタイル提示。
//!
//! 出荷 `menus/message_menu.xml` を `fo3_render::menu_tile` で評価し、
//! app/render.rs の手描きメッセージボックス (460px 固定幅の緑枠) を
//! 置き換える。提示のみを担い、メッセージの状態・消去タイマ
//! (TNAM) には触れない。
//!
//! コード供給値の根拠 (全て出荷 XML / レコードから読む):
//! - io() = メニュー root のトレイト (_MinMenuWidth 200 /
//!   _MaxMenuWidth 700 / _horbuf 40 / _verbuf 20)。root に定義された
//!   値を子が io() で読むのが出荷 XML の構造であり、提示器は
//!   root トレイトを評価して io 表へ写す (値を埋め込まない)。
//! - MM_MainRect の width は XML が "Set in code" と明記する。
//!   提示器の合成規則: 本文の実測幅と最長ボタン幅 (+60) の大きい方
//!   + 2×_horbuf を [_MinMenuWidth, _MaxMenuWidth] でクランプ。
//!   +60 は ListItemText の wrapwidth が本文より 60 狭い
//!   (700−80−60=560) ことからの逆算。合成規則そのものは exe 側の
//!   未到達領域であり S-GUI-15 として明示する。
//! - ボタンは MM_ButtonTemplate の実体として MM_ButtonList へ
//!   複製する。各実体の高さ = ラベル実測高 + _VerticalSpacing (20)
//!   (list_box_template.xml のコメント "Amount of extra height to
//!   add to text height" が根拠)、_y は累積で供給する。
//!   MM_ButtonList の width / height は種として供給し、XML 側の
//!   min 式 (620 / 420) がクランプする (評価器の種意味論)。
//! - MM_Title: MesgRecord は FULL (題字) と DESC (本文) を分離して
//!   保持していないため、題字は空 + 非表示で供給する (S-GUI-17。
//!   headline の線は MM_Title の visible を copy するので連動する)。
//! - MM_MessageIcon: MESG の ICON があれば filename と visible を
//!   供給する (本文の wrapwidth / x がアイコン分を差し引く式は
//!   XML 側にある)。

use std::collections::HashMap;

use fo3_esm::records::MesgRecord;
use fo3_render::menu_tile::Value;
use fo3_render::TextBatch;
use fo3_vfs::VfsManager;

use crate::tile_assets::{eval_env, load_tile_assets, TileAssets};

/// MessageMenu のタイル提示器。初回表示時に VFS から読み込む。
pub struct MessagePresenter {
    loaded: Option<TileAssets>,
    load_failed: bool,
    /// MM_ButtonTemplate から複製済みのボタン実体のルート index。
    button_instances: Vec<usize>,
    /// 直近の描画での各ボタンの当たり判定
    /// (ボタン index, [左, 上, 幅, 高さ])。マウスクリックの
    /// 供給用 (殻のマウス経路が消費する)。
    button_boxes: Vec<(usize, [f32; 4])>,
}

impl Default for MessagePresenter {
    fn default() -> Self {
        Self::new()
    }
}

impl MessagePresenter {
    pub fn new() -> Self {
        Self {
            loaded: None,
            load_failed: false,
            button_instances: Vec::new(),
            button_boxes: Vec::new(),
        }
    }

    /// 点 (x, y) に重なるボタンの index。無ければ None。
    pub fn button_at(&self, x: f32, y: f32) -> Option<usize> {
        self.button_boxes.iter().find_map(|&(i, r)| {
            if x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3] {
                Some(i)
            } else {
                None
            }
        })
    }

    fn load(&mut self, vfs: &mut VfsManager) -> bool {
        let mut assets = match load_tile_assets(vfs, "menus/message_menu.xml", HashMap::new()) {
            Some(a) => a,
            None => return false,
        };
        // io() = root トレイト。bootstrap 環境 (io 空) で root の
        // 定数トレイトを評価し、io 表へ写す。
        let io_names = ["_MinMenuWidth", "_MaxMenuWidth", "_horbuf", "_verbuf"];
        let mut io = HashMap::new();
        {
            let TileAssets {
                menu,
                fonts,
                strings,
                palette,
                ..
            } = &mut assets;
            let empty_io: HashMap<String, Value> = HashMap::new();
            let env = eval_env(fonts, strings, palette, &empty_io, 0.0, 0.0);
            for name in io_names {
                let v = menu.root_trait_num(&env, name);
                io.insert(name.to_string(), Value::Num(v));
            }
        }
        assets.io = io;
        self.loaded = Some(assets);
        println!("[MenuTile] MessageMenu タイル提示を初期化しました");
        true
    }

    /// メッセージをタイルで描く。読み込み失敗時は false を返し、
    /// 呼び出し側が従来の手描き提示へフォールバックする。
    pub fn render(
        &mut self,
        mesg: &MesgRecord,
        batch: &mut TextBatch,
        vfs: &mut VfsManager,
        screen_w: f32,
        screen_h: f32,
    ) -> bool {
        if self.load_failed {
            return false;
        }
        if self.loaded.is_none() && !self.load(vfs) {
            self.load_failed = true;
            return false;
        }
        let assets = self.loaded.as_mut().expect("loaded");
        let TileAssets {
            menu,
            fonts,
            atlas,
            strings,
            palette,
            io,
        } = assets;
        let env = eval_env(fonts, strings, palette, io, screen_w, screen_h);

        let io_num = |name: &str| -> f32 {
            io.get(name).map(|v| v.as_num()).unwrap_or(0.0)
        };
        let min_w = io_num("_MinMenuWidth");
        let max_w = io_num("_MaxMenuWidth");
        let horbuf = io_num("_horbuf");

        // 本文フォント (MM_MessageText / ListItemText とも font 2)。
        let Some(font2) = fonts.get(2) else {
            return false;
        };
        let icon_present = mesg.icon.is_some();
        // 本文は表示時に操作名トークン (&sUActn...;) を現在バインドの
        // キー表示名へ置換する (原典の表示時置換。control_text 参照)。
        // レイアウト実測とタイル供給の双方に置換後の本文を使う。
        let text = crate::control_text::substitute_control_names(&mesg.text);
        // MM_MessageText の wrapwidth 式 (XML): MaxMenuWidth
        // − 2×_horbuf − (120 onlyif アイコン表示)。
        let text_wrap = max_w - 2.0 * horbuf - if icon_present { 120.0 } else { 0.0 };
        let text_layout = font2.layout(&text, text_wrap);
        // ListItemText の wrapwidth 式 (XML): 上記 − 60。
        let button_wrap = text_wrap - 60.0;
        // ボタン実体の行間 (list_box_template.xml の _VerticalSpacing)。
        let vspace = menu
            .tile_trait_num(&env, "MM_Button", "_VerticalSpacing")
            .unwrap_or(0.0);
        let mut item_heights = Vec::with_capacity(mesg.buttons.len());
        let mut max_label_w = 0.0f32;
        for label in &mesg.buttons {
            let l = font2.layout(label, button_wrap);
            max_label_w = max_label_w.max(l.width);
            item_heights.push(l.height + vspace);
        }
        let list_h: f32 = item_heights.iter().sum();
        // MM_MainRect width の合成規則 (doc コメント参照、S-GUI-15)。
        let content_w = if mesg.buttons.is_empty() {
            text_layout.width
        } else {
            text_layout.width.max(max_label_w + 60.0)
        };
        let menu_w = (content_w + 2.0 * horbuf).clamp(min_w, max_w);
        let list_w = menu_w - 2.0 * horbuf;

        // ボタン実体の確保 (不足分だけ複製し、余りは listindex −1 で隠す)。
        while self.button_instances.len() < mesg.buttons.len() {
            let roots = menu.instantiate("MM_ButtonTemplate", "MM_ButtonList");
            if roots.is_empty() {
                return false;
            }
            self.button_instances.extend(roots);
        }

        menu.clear_dynamics();
        menu.set_dynamic("MM_MainRect", "width", Value::Num(menu_w));
        // 題字は分離データが無いため空 + 非表示 (S-GUI-17)。
        menu.set_dynamic("MM_Title", "string", Value::Text(String::new()));
        menu.set_dynamic("MM_Title", "visible", Value::Num(0.0));
        menu.set_dynamic(
            "MM_MessageText",
            "string",
            Value::Text(text),
        );
        if let Some(icon) = &mesg.icon {
            menu.set_dynamic(
                "MM_MessageIcon",
                "filename",
                Value::Text(icon.clone()),
            );
            menu.set_dynamic("MM_MessageIcon", "visible", Value::Num(1.0));
        }
        // リスト寸法は種として供給し、XML の min 式がクランプする。
        menu.set_dynamic("MM_ButtonList", "width", Value::Num(list_w));
        menu.set_dynamic("MM_ButtonList", "height", Value::Num(list_h));
        // スクロールバーの項目数 (表示可否は XML の visible 式が決める)。
        let count = mesg.buttons.len();
        let visible_items = if let Some(&first_h) = item_heights.first() {
            if first_h > 0.0 {
                (list_h.min(420.0) / first_h).floor().max(1.0)
            } else {
                1.0
            }
        } else {
            1.0
        };
        menu.set_dynamic(
            "lb_scrollbar",
            "_number_of_items",
            Value::Num(count as f32),
        );
        menu.set_dynamic(
            "lb_scrollbar",
            "_number_of_visible_items",
            Value::Num(visible_items),
        );
        // ボタン実体への供給 (string / _y 累積 / listindex)。
        let mut y_acc = 0.0f32;
        for (i, &root) in self.button_instances.iter().enumerate() {
            if i < count {
                menu.set_dynamic_at(root, "string", Value::Text(mesg.buttons[i].clone()));
                menu.set_dynamic_at(root, "_y", Value::Num(y_acc));
                menu.set_dynamic_at(root, "listindex", Value::Num(i as f32));
                y_acc += item_heights[i];
            } else {
                menu.set_dynamic_at(root, "listindex", Value::Num(-1.0));
            }
        }

        // マウス当たり判定: 各ボタン実体の評価済み TileBox を正とし、
        // 取得できない場合のみリスト原点 + _y 累積へフォールバックする。
        self.button_boxes.clear();
        if count > 0 {
            let list_rect = menu.tile_box(&env, "MM_ButtonList").map(|b| b.rect);
            let mut y_acc = 0.0f32;
            for i in 0..count {
                let rect = self
                    .button_instances
                    .get(i)
                    .and_then(|&root| menu.tile_box_at(&env, root))
                    .map(|b| b.rect)
                    .filter(|r| r[2] > 1.0 && r[3] > 1.0)
                    .or_else(|| {
                        list_rect.map(|[lx, ly, lw, _]| {
                            let w = if lw > 1.0 { lw } else { list_w };
                            [lx, ly + y_acc, w, item_heights[i]]
                        })
                    });
                if let Some(r) = rect {
                    self.button_boxes.push((i, r));
                }
                y_acc += item_heights[i];
            }
        }

        let items = menu.draw(&env, atlas.as_ref(), 1.0);
        fo3_render::menu_tile::emit_batch(&items, batch);
        true
    }
}
