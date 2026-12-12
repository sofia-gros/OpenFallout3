#!/usr/bin/env python3
"""Replace draw_hud_bars (closure version) with the 'rpass-unified version
+ associated draw_bar fn, preserving the file's CRLF line endings."""
import sys

path = "/home/hatch/workspace/openfallout3/p12hud-src/crates/fo3_viewer/src/app/hud_render.rs"
with open(path, "rb") as f:
    text = f.read().decode("utf-8")

start_marker = "    /// HP / AP バーをメインパスへ描く"
end_marker = "    /// HUD のテキスト/アイコン要素を UI バッチへ積む"
start = text.index(start_marker)
end = text.index(end_marker)
old_segment = text[start:end]
assert "let draw_bar = |pass" in old_segment, "closure not found in segment"
assert "draw_hud_bars(&mut self" in old_segment

new_lines = [
    "    /// HP / AP バーをメインパスへ描く (HudRenderer の中心原点座標系)。",
    "    ///",
    "    /// 寿命は `HudRenderer::render_rect` / `render_crosshair` と同じ",
    "    /// `&'rpass self` + `RenderPass<'rpass>` の形に統一する",
    "    /// (render_rect が `&'rpass self` を要求するため、パスを受ける",
    "    /// ヘルパー側も同じ 'rpass で結ぶ必要がある)。",
    "    pub fn draw_hud_bars<'rpass>(",
    "        &'rpass self,",
    "        render_pass: &mut wgpu::RenderPass<'rpass>,",
    "    ) {",
    "        let w = self.size.width as f32;",
    "        let h = self.size.height as f32;",
    "        let vitals = self.hud_snapshot.vitals;",
    "        let bar_w = 230.0f32;",
    "        let bar_h = 12.0f32;",
    "        let margin = 36.0f32;",
    "        let cy = h / 2.0 - 52.0;",
    "        // HP: 左下",
    "        Self::draw_bar(",
    "            &self.hud,",
    "            &self.queue,",
    "            render_pass,",
    "            -w / 2.0 + margin + bar_w / 2.0,",
    "            cy,",
    "            bar_w,",
    "            bar_h,",
    "            vitals.health_fraction(),",
    "            true,",
    "            w,",
    "            h,",
    "        );",
    "        // AP: 右下",
    "        Self::draw_bar(",
    "            &self.hud,",
    "            &self.queue,",
    "            render_pass,",
    "            w / 2.0 - margin - bar_w / 2.0,",
    "            cy,",
    "            bar_w,",
    "            bar_h,",
    "            vitals.ap_fraction(),",
    "            false,",
    "            w,",
    "            h,",
    "        );",
    "    }",
    "",
    "    /// バー 1 本 (背景 + 充填) を描く小ヘルパー (中心原点)。",
    "    /// render_rect の `&'rpass self` と寿命を結ぶため、クロージャでは",
    "    /// なく寿命パラメータ付きの関連関数にする。",
    "    fn draw_bar<'rpass>(",
    "        hud: &'rpass crate::hud::HudRenderer,",
    "        queue: &wgpu::Queue,",
    "        pass: &mut wgpu::RenderPass<'rpass>,",
    "        cx: f32,",
    "        cy: f32,",
    "        bar_w: f32,",
    "        bar_h: f32,",
    "        frac: f32,",
    "        align_left: bool,",
    "        w: f32,",
    "        h: f32,",
    "    ) {",
    "        hud.render_rect(",
    "            pass,",
    "            queue,",
    "            cx,",
    "            cy,",
    "            bar_w,",
    "            bar_h,",
    "            [0.02, 0.06, 0.02, 0.78],",
    "            w,",
    "            h,",
    "        );",
    "        let fill_w = (bar_w * frac).max(0.0);",
    "        if fill_w > 0.5 {",
    "            let fill_cx = if align_left {",
    "                cx - (bar_w - fill_w) / 2.0",
    "            } else {",
    "                cx + (bar_w - fill_w) / 2.0",
    "            };",
    "            hud.render_rect(",
    "                pass,",
    "                queue,",
    "                fill_cx,",
    "                cy,",
    "                fill_w,",
    "                bar_h - 4.0,",
    "                PHOSPHOR,",
    "                w,",
    "                h,",
    "            );",
    "        }",
    "    }",
    "",
]
new_segment = "\r\n".join(new_lines) + "\r\n"
text = text[:start] + new_segment + text[end:]
with open(path, "wb") as f:
    f.write(text.encode("utf-8"))
print("replaced OK; old segment chars:", len(old_segment), "new:", len(new_segment))
