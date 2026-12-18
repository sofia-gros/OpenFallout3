//! 評価済みタイルツリー → 描画リスト → `TextBatch` 変換。
//!
//! 参照元 (出荷データ実測, 2026-12-16):
//! - 描画順はツリー走査: 親自身 → 子を depth 昇順 (同値は文書順)。
//!   `menus/dialog/texteditmenu.xml` の TEM_Background (depth −1) が
//!   MainRect 内で最背面になる構造が根拠。
//! - 色は「最も近い祖先 (含む自身) の systemcolor」→ パレット色を
//!   brightness/255 で調光。自タイルに red/green/blue があれば優先。
//!   alpha はタイル自身の値 × メニュー全体のフェード (継承しない —
//!   子が親 alpha を copy 式で明示参照するのがコーパスの規約)。
//! - image の texatlas があれば `InterfaceShared.tai` の小テクスチャ、
//!   無ければ filename の単体 DDS を引く。

use super::eval::{Evaluator, TileBox, Value};
use super::xml::TileKind;
use crate::ui::font::UiTexture;
use crate::ui::TextBatch;
use crate::ui_xml::TextureAtlas;

/// 描画項目 1 件。
#[derive(Clone, Debug, PartialEq)]
pub enum DrawItem {
    Image {
        tile: String,
        /// [左, 上, 幅, 高さ] (画面ピクセル)。
        rect: [f32; 4],
        /// VFS テクスチャパス。
        texture: String,
        uv: [f32; 4],
        color: [f32; 4],
    },
    Text {
        tile: String,
        texture: String,
        color: [f32; 4],
        glyphs: Vec<DrawGlyph>,
    },
}

/// 配置済みグリフ 1 つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawGlyph {
    pub rect: [f32; 4],
    pub uv: [f32; 4],
}

/// 評価器とアトラスから描画リストを構築する。
/// `fade`: メニュー全体のフェード係数 (0..1、alpha へ乗算)。
pub fn build_draw_list(
    ev: &mut Evaluator,
    atlas: Option<&TextureAtlas>,
    fade: f32,
) -> Vec<DrawItem> {
    let layout = ev.layout_all();
    let mut out = Vec::new();
    let root = ev.tree.root;
    walk(ev, root, &layout, atlas, fade, &mut out);
    out
}

fn walk(
    ev: &mut Evaluator,
    tile: usize,
    layout: &[TileBox],
    atlas: Option<&TextureAtlas>,
    fade: f32,
    out: &mut Vec<DrawItem>,
) {
    // テンプレートは定義専用であり、それ自身の部分木は描かない
    // (実体は TileTree::instantiate_template で複製されてから描かれる)。
    if ev.tree.tiles[tile].kind == TileKind::Template {
        return;
    }
    if ev.trait_num(tile, "visible") == 0.0 {
        return;
    }
    let kind = ev.tree.tiles[tile].kind;
    let name = ev.tree.tiles[tile].name.clone();
    let bx = layout[tile].rect;
    match kind {
        // hotrect は filename を持てばそれ自身が地を描くタイルである
        // (出荷 race_sex_menu.xml の RSM_list_item / RSM_slider_option:
        // filename=solid.dds + texatlas、alpha は mouseover==1 で 255。
        // 選択行ハイライトはこの地そのもの)。filename の無い hotrect
        // (スクロール標的・ボタン) は image_item が None を返すため
        // 従来どおり描かれない。
        TileKind::Image | TileKind::HotRect => {
            if let Some(item) = image_item(ev, tile, &name, bx, atlas, fade) {
                out.push(item);
            }
        }
        TileKind::Text => {
            if let Some(item) = text_item(ev, tile, &name, bx, fade) {
                out.push(item);
            }
        }
        _ => {}
    }
    // 子は depth 昇順 (同値は文書順) に描く。
    let mut children: Vec<(f32, usize, usize)> = ev.tree.tiles[tile]
        .children
        .iter()
        .enumerate()
        .map(|(i, &c)| (ev.trait_num(c, "depth"), i, c))
        .collect();
    children.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
    for (_, _, child) in children {
        walk(ev, child, layout, atlas, fade, out);
    }
}

/// タイルの実効色 RGB (0..1、brightness 調光前) を求める。
fn effective_rgb(ev: &mut Evaluator, tile: usize) -> [f32; 3] {
    let mut cur = Some(tile);
    while let Some(t) = cur {
        if ev.has_trait(t, "systemcolor") {
            match ev.eval_trait(t, "systemcolor") {
                Value::Entity(name) => match name.as_str() {
                    "nosystemcolor" => return [1.0, 1.0, 1.0],
                    "uselocalcolor" => return rgb_of(ev, t),
                    _ => {
                        if let Some(c) = ev.env.palette.get(&name.to_lowercase()) {
                            return *c;
                        }
                        return [1.0, 1.0, 1.0];
                    }
                },
                _ => return [1.0, 1.0, 1.0],
            }
        }
        if ev.has_trait(t, "red") || ev.has_trait(t, "green") || ev.has_trait(t, "blue") {
            return rgb_of(ev, t);
        }
        cur = ev.tree.tiles[t].parent;
    }
    [1.0, 1.0, 1.0]
}

fn rgb_of(ev: &mut Evaluator, tile: usize) -> [f32; 3] {
    let chan = |ev: &mut Evaluator, name: &str| -> f32 {
        if ev.has_trait(tile, name) {
            ev.trait_num(tile, name) / 255.0
        } else {
            1.0
        }
    };
    [chan(ev, "red"), chan(ev, "green"), chan(ev, "blue")]
}

fn tile_color(ev: &mut Evaluator, tile: usize, fade: f32) -> [f32; 4] {
    let rgb = effective_rgb(ev, tile);
    let brightness = ev.trait_num(tile, "brightness") / 255.0;
    let alpha = ev.trait_num(tile, "alpha") / 255.0 * fade;
    [
        rgb[0] * brightness,
        rgb[1] * brightness,
        rgb[2] * brightness,
        alpha,
    ]
}

fn image_item(
    ev: &mut Evaluator,
    tile: usize,
    name: &str,
    bx: [f32; 4],
    atlas: Option<&TextureAtlas>,
    fade: f32,
) -> Option<DrawItem> {
    // filename / texatlas は任意トレイト。未定義を数値既定値 0 の
    // 文字列化 ("0") と誤認しないよう、定義の有無で判定する。
    if !ev.has_trait(tile, "filename") {
        return None;
    }
    let filename = ev.trait_string(tile, "filename");
    if filename.is_empty() {
        return None;
    }
    let color = tile_color(ev, tile, fade);
    if ev.has_trait(tile, "texatlas") {
        if let Some(atlas) = atlas {
            // .tai のキーはファイル名部のみ (例 solid.dds)。
            let key = filename.rsplit(['\\', '/']).next().unwrap_or(&filename);
            if let Some((atlas_file, sub)) = atlas.lookup(key) {
                return Some(DrawItem::Image {
                    tile: name.to_string(),
                    rect: bx,
                    texture: format!(
                        "textures/interface/{}",
                        atlas_file.to_lowercase()
                    ),
                    uv: [sub.u_min, sub.v_min, sub.u_max, sub.v_max],
                    color,
                });
            }
        }
        return None;
    }
    Some(DrawItem::Image {
        tile: name.to_string(),
        rect: bx,
        texture: format!(
            "textures/{}",
            filename.replace('\\', "/").to_lowercase()
        ),
        uv: [0.0, 0.0, 1.0, 1.0],
        color,
    })
}

fn text_item(
    ev: &mut Evaluator,
    tile: usize,
    name: &str,
    bx: [f32; 4],
    fade: f32,
) -> Option<DrawItem> {
    let text = ev.trait_string(tile, "string");
    let font_id = ev.trait_num(tile, "font") as u32;
    let wrap = ev.trait_num(tile, "wrapwidth");
    let font = ev.env.fonts.get(font_id)?;
    let texture = ev.env.fonts.texture_path(font_id)?.to_string();
    let layout = font.layout(&text, wrap);
    let justify = ev.trait_num(tile, "justify") as i32;
    let color = tile_color(ev, tile, fade);
    let mut glyphs = Vec::new();
    for (li, line) in layout.lines.iter().enumerate() {
        let line_w = layout.line_widths[li];
        let joff = match justify {
            1 => (bx[2] - line_w) / 2.0,
            2 => bx[2] - line_w,
            _ => 0.0,
        };
        for g in line {
            glyphs.push(DrawGlyph {
                rect: [bx[0] + joff + g.x, bx[1] + g.y, g.w, g.h],
                uv: g.uv,
            });
        }
    }
    Some(DrawItem::Text {
        tile: name.to_string(),
        texture,
        color,
        glyphs,
    })
}

/// 描画リストを既存の `TextBatch` へ流す (UiRenderer の 2D パスで描画)。
pub fn emit_batch(items: &[DrawItem], batch: &mut TextBatch) {
    for item in items {
        match item {
            DrawItem::Image {
                rect,
                texture,
                uv,
                color,
                ..
            } => {
                batch.set_texture(UiTexture::Image(texture.clone()));
                batch.add_textured_rect(rect[0], rect[1], rect[2], rect[3], *uv, *color);
            }
            DrawItem::Text {
                texture,
                glyphs,
                color,
                ..
            } => {
                batch.set_texture(UiTexture::Image(texture.clone()));
                for g in glyphs {
                    batch.add_textured_rect(g.rect[0], g.rect[1], g.rect[2], g.rect[3], g.uv, *color);
                }
            }
        }
    }
}
