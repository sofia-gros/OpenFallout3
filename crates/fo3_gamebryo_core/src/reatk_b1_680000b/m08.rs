//! m08: 描画メニュー生成・画面ピック・エフェクト適用・ライト生成群。
use crate::reatk_b1_680000b::Log;

/// 0x006999e0: 描画メニューのコンストラクタ。参照は全て空に戻し、
/// randomValue = (rand() % mod) + base、startValue = 定数で初期化する。
pub struct RenderedMenu {
    pub field18: u32,
    pub field20: u32,
    pub field8c: f32,
    pub field90: f32,
    pub flag28: bool,
    pub flag29: bool,
    pub flag2a: bool,
    pub flag4d: bool,
    pub flag60: bool,
    pub flag74: bool,
    pub flag94: bool,
    pub flag95: bool,
    pub flagb8: bool,
    pub flagb9: bool,
    pub start_value: f32,
    pub random_value: f32,
}

impl RenderedMenu {
    pub fn new_rendered(rand_val: i32, rand_mod: i32, base: u32, start_const: f32) -> Self {
        RenderedMenu {
            field18: 0,
            field20: 0,
            field8c: 0.0,
            field90: 0.0,
            flag28: false,
            flag29: false,
            flag2a: false,
            flag4d: false,
            flag60: false,
            flag74: false,
            flag94: false,
            flag95: false,
            flagb8: false,
            flagb9: false,
            start_value: start_const,
            random_value: (rand_val % rand_mod) as f32 + base as f32,
        }
    }
}

/// UV 補正定数（0x40c ゲート時）。
#[derive(Default, Clone, Copy)]
pub struct UvAdj {
    pub mul_x: f32,
    pub add_x: f32,
    pub mul_y: f32,
    pub add_y: f32,
}

/// 0x0069a010 の定数。
pub struct UvConsts {
    pub x_scale: f32,
}

/// 0x0069a010: ノードのフラグ bit0 を落とし、対象へのピック命中時に
/// UV を画面座標へ変換して返す。unk04 が無ければ即 false。
#[allow(clippy::too_many_arguments)]
pub fn pick_screen_uv_69a010(
    node_flags: &mut u32,
    has_unk04: bool,
    hit: Option<(bool, (f32, f32))>,
    gate_40c: bool,
    adj: UvAdj,
    consts: &UvConsts,
    height: u32,
    _log: &mut Log,
) -> (bool, Option<(f32, f32)>) {
    *node_flags &= !1;
    if !has_unk04 {
        return (false, None);
    }
    if let Some((is_target, mut uv)) = hit {
        if is_target {
            if gate_40c {
                // 正典は2段丸め: 積は f32 で計算・丸め (中間の単精度変数への
                // 格納)、その結果へ倍精度で定数を加算し単精度へ格納する
                uv.0 = ((uv.0 * adj.mul_x) as f64 + adj.add_x as f64) as f32;
                uv.1 = ((uv.1 * adj.mul_y) as f64 + adj.add_y as f64) as f32;
            }
            let extent = height as f32;
            let x_scale = extent * consts.x_scale;
            return (true, Some((x_scale * uv.0, extent * uv.1)));
        }
    }
    (false, None)
}

/// 0x0069a230 の入力（フィールドと定数）。
#[derive(Default)]
pub struct EffectIn {
    pub f40: f32,
    pub f44: f32,
    pub f48: f32,
    pub f4d: bool,
    pub f5c: f32,
    pub f60: bool,
    pub f70: f32,
    pub f74: bool,
    pub f88: f32,
    pub f8c: f32,
    pub f90: f32,
    pub f95: bool,
    pub f9c: f32,
    pub f2a: bool,
    pub c0: u32,
    pub c4: u32,
    pub c8: u32,
    pub cc: u32,
    pub fbc: u32,
    pub resource_present: bool,
    pub is_self: bool,
    pub self_value: f32,
    pub props_fb0: f32,
    pub source_ref: u32,
    /// 描画呼び出し直前に大域へ書き込む文脈値
    pub context: u32,
    pub g77844: f32,
    pub g77790: f32,
    pub db38b8: f32,
}

/// 0x0069a230 の出力グローバル群。
pub struct EffectOut {
    pub g8924: f32,
    pub g8928: f32,
    pub g892c: f32,
    pub g8930: f32,
    pub g8934: f32,
    pub m7568: f32,
    pub m7570: f32,
    pub m7574: f32,
    pub m7578: bool,
    pub m7580: u32,
    pub m7584: u32,
    pub m7588: u32,
    pub m758c: u32,
    pub m7590: u32,
    pub m7598: u32,
    pub m756c: u32,
}

/// 0x0069a230: エフェクトのフィールドをグローバル群へ展開する。
/// 順序・条件分岐は原典通り（f4d で拡縮、f60/f74 で加算、f95 で分岐）。
pub fn effect_apply_69a230(inp: &EffectIn, log: &mut Log) -> EffectOut {
    let mut o = EffectOut {
        g8924: inp.f40,
        g8928: inp.f44,
        g892c: inp.f48,
        g8930: 0.0,
        g8934: 0.0,
        m7568: 0.0,
        m7570: 0.0,
        m7574: 0.0,
        m7578: false,
        m7580: inp.c0,
        m7584: inp.c4,
        m7588: inp.c8,
        m758c: inp.cc,
        m7590: inp.fbc,
        m7598: inp.source_ref,
        m756c: 0,
    };
    o.g8930 = if inp.is_self { inp.self_value } else { inp.props_fb0 };
    if inp.f4d {
        o.g8928 *= 1.0 + inp.f5c;
        o.g8924 *= 1.0 + inp.f5c;
    }
    if inp.f60 {
        o.m7568 = inp.self_value * inp.f70;
    }
    if inp.f74 {
        o.m7568 += inp.self_value * inp.f88;
    }
    o.g8928 = inp.f8c + o.g8928;
    o.g8924 = inp.f90 + o.g8924;
    if inp.f95 {
        o.m7570 = inp.g77844;
        o.g8934 = inp.g77790;
        o.m7574 = inp.f9c;
        o.m7578 = true;
    } else {
        o.m7570 = 0.0;
        o.g8934 = 0.0;
        o.m7574 = inp.db38b8;
    }
    if inp.f2a && !inp.resource_present {
        log.push("create_resource");
    }
    if inp.f2a {
        log.push("set_resource");
    }
    // 正典: 文脈値の代入は描画呼び出しの直前に無条件で行う
    o.m756c = inp.context;
    log.push("render_call");
    o.m7598 = 0;
    o
}

/// 0x0069acc0: 描画メニューのライトを生成する。名前で見つかれば新規ライトを
/// シーンへ入れ、無ければ既存の "RenderedMenuLight" を流用し、
/// どちらも無ければエラーを記録する。
pub fn create_menu_light_69acc0(
    root_present: bool,
    found: bool,
    existing: bool,
    slot_found: bool,
    log: &mut Log,
) -> bool {
    if !root_present {
        return false;
    }
    log.push("call_69a630");
    if found {
        for name in ["new_light", "attach_scene", "attach_parent", "update_target", "light_on", "rename_light"] {
            log.push(name);
        }
        return true;
    }
    if existing {
        log.push("reuse_light");
        return slot_found;
    }
    log.push("log_error");
    false
}

/// 0x0069b200: 準備ができていなければ初期化を呼んで false。
/// できていれば更新手順を進め、最終判定（seam）の結果を返す。
pub fn owner_ready_69b200(ready: bool, final_result: bool, log: &mut Log) -> bool {
    if !ready {
        log.push("call_6194f0");
        return false;
    }
    log.push("action_update");
    log.push("table_update");
    log.push("apply_action");
    final_result
}

/// 0x0069b270 の入力。
#[derive(Default)]
pub struct Effect270In {
    pub f8c: f32,
    pub f154: f32,
    pub f158: u8,
    pub f160: f32,
    pub c0: u32,
    pub c4: u32,
    pub c8: u32,
    pub cc: u32,
    pub g77844: f32,
    pub g77790: f32,
}

/// 0x0069b270 の出力。
pub struct Effect270Out {
    pub g893c: f32,
    pub m759c: f32,
    pub g8940: f32,
    pub m75a0: f32,
    pub m75a4: f32,
    pub g8944: f32,
    pub m75a8: f32,
    pub m75ac: u32,
    pub m75b0: u32,
    pub m75b4: u32,
    pub m75b8: u32,
}

/// 0x0069b270: 第2エフェクトのフィールドをグローバル群へ展開する。
/// f158 バイトが非0なら第2組へ定数を、0 なら 0/0/-1.0 を書く。
pub fn effect_apply_69b270(inp: &Effect270In, log: &mut Log) -> Effect270Out {
    let (m75a4, g8944, m75a8) = if inp.f158 != 0 {
        (inp.g77844, inp.g77790, inp.f160)
    } else {
        (0.0, 0.0, -1.0)
    };
    log.push("render30");
    Effect270Out {
        g893c: inp.f8c,
        m759c: inp.g77844,
        g8940: inp.g77790,
        m75a0: inp.f154,
        m75a4,
        g8944,
        m75a8,
        m75ac: inp.c0,
        m75b0: inp.c4,
        m75b4: inp.c8,
        m75b8: inp.cc,
    }
}
