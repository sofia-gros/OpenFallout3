//! 62-68行帯: 集合複製・表示行・接合試行・行列構築・凸化など。
use crate::{ev, Log};

/// 0x00aaf920: 基底処理のあと対応表で自分の複製を引き、各集合の各要素を
/// 対応表で置換（引けなければ空）して複製側へ入れ、最後に現在番号を戻す。
pub fn clone_sets(
    self_id: u32,
    sets: &[Option<Vec<Option<u32>>>],
    current: u32,
    log: &mut Log,
    lookup: &mut dyn FnMut(u32) -> Option<u32>,
    out: &mut Vec<Option<Vec<Option<u32>>>>,
    reset: &mut Vec<u32>,
) {
    ev(log, "base");
    if lookup(self_id).is_none() {
        return;
    }
    for source in sets {
        match source {
            Some(values) => {
                let mut dest = Vec::new();
                for v in values {
                    match v {
                        Some(id) => dest.push(lookup(*id)),
                        None => dest.push(None),
                    }
                }
                out.push(Some(dest));
            }
            None => out.push(None),
        }
    }
    ev(log, "reset_current");
    reset.push(current);
}

/// 0x00ab6dd0: 基底の表示行のあと、ラベル・2点・半径を順に追加。
pub fn viewer_sphere_lines(radius: f32, label: &str, log: &mut Log) -> Vec<String> {
    ev(log, "base");
    vec![
        label.to_string(),
        "PointA".to_string(),
        "PointB".to_string(),
        format!("Radius {}", radius),
    ]
}

/// フラグと値を持つ等価対象（0x00aa6fe0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EqObj {
    pub p: i32,
    pub flag: u8,
}
impl EqObj {
    /// 0x00aa6fe0: 基底の等価判定が真の時だけ、値とフラグの一致で上書きする。
    pub fn eq(&self, other: &EqObj, base: &mut dyn FnMut() -> bool) -> i8 {
        let mut result = base();
        if result {
            result = self.p == other.p && self.flag == other.flag;
        }
        result as i8
    }
}

/// 矩形つき対象（0x00ab54f0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectObj {
    pub base_args: [i32; 9],
    pub rect: [i32; 4],
}
impl RectObj {
    /// 0x00ab54f0: 基底を9引数で構築してから矩形4値を順に代入する。
    pub fn new(base_args: [i32; 9], rect: [i32; 4], log: &mut Log) -> RectObj {
        ev(log, "base_ctor");
        RectObj { base_args, rect }
    }
}

/// 0x00ab6840: 基底の表示行のあと、ラベル、百分率6件（順序固定）、色3件を追加。
pub fn viewer_color_lines(vals: [f32; 6], label: &str, log: &mut Log) -> Vec<String> {
    ev(log, "base");
    let names = [
        "Color 1 End Pct",
        "Color 2 Start Pct",
        "Color 2 End Pct",
        "Color 3 Start Pct",
        "Fade In Pct",
        "Fade Out Pct",
    ];
    let mut lines = vec![label.to_string()];
    for (i, n) in names.iter().enumerate() {
        lines.push(format!("{} {}", n, vals[i] * 100.0));
    }
    lines.push("Color 1".to_string());
    lines.push("Color 2".to_string());
    lines.push("Color 3".to_string());
    lines
}

/// 接合試行の状態（0x00aa3d10）。cas seam の第1引数は対象セルの番号
/// （0=左要素の次セル、1=前方参照セル）で、戻り値は以前の値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Splice {
    pub left_next: u32,
    pub prev_next_cell: u32,
    pub outs: [Option<u32>; 3],
}
impl Splice {
    /// 0x00aa3d10: 探索が成功したら印つき CAS を試し、競合なら再試行する。
    /// 2回目の CAS が成功すれば退役処理、失敗すれば再探索する。
    /// 最後に3つの出力を全て空にする。
    pub fn attempt(
        &mut self,
        left: u32,
        right: u32,
        search: &mut dyn FnMut() -> bool,
        cas: &mut dyn FnMut(u32, u32, u32) -> u32,
        log: &mut Log,
    ) -> bool {
        let ok;
        loop {
            if !search() {
                ok = false;
            } else {
                let old_next = right & !1u32;
                let new_next = right | 1u32;
                let prev = cas(0, new_next, old_next);
                if prev != old_next {
                    continue;
                }
                let cmp = left & !1u32;
                if cas(1, old_next, cmp) == cmp {
                    ev(log, "retire");
                } else {
                    search();
                    ev(log, "research");
                }
                ok = true;
            }
            break;
        }
        self.outs = [None, None, None];
        ok
    }
}

/// 4x4行列（行優先）。
pub type Mat4 = [[f32; 4]; 4];
/// 0x00aabd50: 非反転なら変換を取得し転置×拡縮＋平行移動で埋める。
/// 反転なら単位行列に大域位置（seam）を入れて反転 seam へ渡す。
pub fn build_matrix(
    transform: Option<([[f32; 3]; 3], [f32; 3], f32)>,
    inverse: bool,
    global_pos: [f32; 3],
    invert: &mut dyn FnMut(Mat4) -> Mat4,
    log: &mut Log,
) -> Mat4 {
    if !inverse {
        let (rot, trans, scale) = transform.unwrap_or(([[0.0; 3]; 3], [0.0; 3], 0.0));
        let mut m = [[0.0f32; 4]; 4];
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] = rot[j][i] * scale;
            }
            m[i][3] = 0.0;
        }
        m[3] = [trans[0], trans[1], trans[2], 1.0];
        m
    } else {
        let mut m = [[0.0f32; 4]; 4];
        m[0][0] = 1.0;
        m[1][1] = 1.0;
        m[2][2] = 1.0;
        m[3] = [global_pos[0], global_pos[1], global_pos[2], 1.0];
        ev(log, "invert");
        invert(m)
    }
}

fn side_of(v: f32) -> i32 {
    if v < 0.0 {
        1
    } else if v > 0.0 {
        -1
    } else {
        0
    }
}
/// 0x00aac680: 凸リストが既にあれば何もしない。無ければ作り、
/// 符号-1の頂点を集め、符号0の頂点を取り除く（除去時は同じ番号を再判定）。
pub fn convex_simplify(
    points: &mut Vec<[f32; 2]>,
    convex_exists: bool,
    log: &mut Log,
) -> Vec<i32> {
    if convex_exists {
        return Vec::new();
    }
    ev(log, "create_list");
    let mut indices: Vec<i32> = Vec::new();
    let mut count = points.len() as i32;
    let mut removed = false;
    let mut i: i32 = 0;
    while i < count {
        if removed {
            i -= 1;
        }
        let prev = if i == 0 { count - 1 } else { i - 1 };
        let next = (i + 1) % count;
        let a = points[next as usize];
        let b = points[prev as usize];
        let c = points[i as usize];
        let v = (c[0] - b[0]) * (a[1] - c[1]) - (c[1] - b[1]) * (a[0] - c[0]);
        let side = side_of(v);
        removed = false;
        if side == -1 {
            indices.push(i);
        } else if side == 0 {
            points.remove(i as usize);
            count -= 1;
            removed = true;
        }
        i += 1;
    }
    indices
}

