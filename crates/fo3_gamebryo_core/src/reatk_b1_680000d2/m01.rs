//! 00693aa0: VATS 対象収集。未同定の呼び先・大域定数は seam（引数）で受ける。

/// 画面内判定: 主点は !(x<=0) && !(y<=0) && !(x>=1) && !(y>=1)、骨点は x>0 等の正形。
/// どちらも境界は不可視という同じ結果になる。
pub fn screen_visible(x: f64, y: f64) -> bool {
    !(x <= 0.0) && !(y <= 0.0) && !(x >= 1.0) && !(y >= 1.0)
}

/// 距離ゲート: 2.0 未満と上限超過を落とす（上限ちょうどは通る）。
pub fn distance_accepted(distance: f32, max_distance: f32) -> bool {
    !(distance < 2.0 || distance > max_distance)
}

/// 距離スケール変換: double 乗算して f32 へ（scaled / setEnd 共通）。
pub fn scaled_coord(v: f32, scale: f64) -> f32 {
    (v as f64 * scale) as f32
}

/// 射線クエリのフィルタ: (group << 16) | 0x25。
pub fn query_filter(group: u32) -> u32 {
    (group << 16) | 0x25
}

/// パーツのフラグバイト既定値: 先頭3バイト 0、4バイト目 1。
pub fn part_flag_bytes() -> [u8; 4] {
    [0, 0, 0, 1]
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub rejected: bool,
    pub distance: f32,
    pub los_ok: bool,
    pub screen: (f64, f64),
    pub bone_screens: Vec<Option<(f64, f64)>>,
    pub has_node: bool,
    pub bone_present: Vec<bool>,
    pub weapon_part: bool,
    pub parts_empty: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct CollectCfg {
    pub max_distance: f32,
    pub mode: bool,
    pub far_limit: f32,
    pub far_mult: f64,
    pub padding: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FirstPass {
    pub furthest: f32,
    pub found: bool,
    pub kinds: Vec<i32>,
    pub bone_part_counts: Vec<usize>,
    pub weapon_parts: Vec<bool>,
    pub extra_body_parts: Vec<bool>,
}

/// 第1パス: 候補走査。furthest は走査後に padding を加える（0 のままなら加えない）。
pub fn collect_first_pass(cands: &[Candidate], cfg: &CollectCfg) -> FirstPass {
    let mut out = FirstPass::default();
    for c in cands {
        if c.rejected {
            continue;
        }
        if !distance_accepted(c.distance, cfg.max_distance) || !c.los_ok {
            continue;
        }
        if c.distance > out.furthest {
            out.furthest = c.distance;
        }
        let mut visible = screen_visible(c.screen.0, c.screen.1);
        if !visible {
            for s in &c.bone_screens {
                if let Some((x, y)) = s {
                    if *x > 0.0 && *y > 0.0 && *x < 1.0 && *y < 1.0 {
                        visible = true;
                        out.found = true;
                        break;
                    }
                }
            }
        } else {
            out.found = true;
        }
        let far = if cfg.mode {
            c.distance > cfg.far_limit
        } else {
            (c.distance as f64) > cfg.far_limit as f64 * cfg.far_mult
        };
        if far && !visible {
            continue;
        }
        if c.has_node {
            out.bone_part_counts.push(c.bone_present.iter().filter(|b| **b).count());
            out.weapon_parts.push(c.weapon_part);
            if c.parts_empty {
                out.kinds.push(2);
                out.extra_body_parts.push(true);
            } else {
                out.kinds.push(1);
                out.extra_body_parts.push(false);
            }
        }
    }
    if out.furthest != 0.0 {
        out.furthest += cfg.padding;
    }
    out
}

#[derive(Clone, Debug)]
pub struct RefEntry {
    pub form_or_v220: bool,
    pub flag23: bool,
    pub flag11: bool,
    pub flag5: bool,
    pub distance: f32,
    pub can_target: bool,
    pub projectile_self_owned: bool,
}

/// 第2パス: 参照リスト側の採用判定（順序どおり）。
pub fn second_pass_accepted(e: &RefEntry, furthest: f32, mode: bool, limit: f32, mult: f32) -> bool {
    if e.form_or_v220 {
        return false;
    }
    if furthest > 0.0 && e.distance > furthest {
        return false;
    }
    if e.flag23 || e.flag11 || e.flag5 {
        return false;
    }
    if mode {
        if e.distance > limit {
            return false;
        }
    } else if e.distance > mult * limit {
        return false;
    }
    if !e.can_target {
        return false;
    }
    if e.projectile_self_owned {
        return false;
    }
    if e.flag23 {
        return false;
    }
    true
}

/// 射線ヒット列に一致が1件でもあれば found。
pub fn ray_found(matches: &[bool]) -> bool {
    matches.iter().any(|m| *m)
}
