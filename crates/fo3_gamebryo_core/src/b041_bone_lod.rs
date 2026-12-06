//! 骨 LOD コントローラの下書き。
//!
//! LOD 番号・グループ別ノード有効化フラグ・参照カウント付け替えの
//! 計算順序を台帳トレースどおりに写す。ストリーム／クローン先オブジェクト
//! など外部オブジェクトへの委譲は名前つきシーム（クロージャ引数）にする。

/// LOD グループ内のノード状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LodNodeState {
    /// 状態フラグ（bit0=既定側、bit1=追従有効）。
    pub state_flags: u32,
    /// 現在の参照トークン。
    pub active_ref: i64,
    /// 参照カウント。
    pub ref_count: i32,
}

/// リンク付け替えで起きた参照操作の記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefEvent {
    /// 旧参照のカウント減算で 0 になり破棄された。
    Destroyed(i64),
    /// 旧参照のカウントを減算した。
    Decremented(i64),
    /// 新参照のカウントを加算した。
    Incremented(i64),
}

/// 骨 LOD コントローラ本体。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoneLodController {
    /// 現在の LOD（-1=未設定）。
    pub lod: i32,
    /// LOD 総数。
    pub num_lods: u32,
    /// LOD グループごとのノード列。
    pub groups: Vec<Vec<LodNodeState>>,
    /// 既定ノード列。
    pub default_nodes: Vec<LodNodeState>,
    /// リンク付け替え対象（対象ノード, 新参照トークン）の列。
    pub link_pairs: Vec<(usize, i64)>,
    /// リンク対象ノード列（link_pairs の添字が指す）。
    pub link_nodes: Vec<LodNodeState>,
}

impl BoneLodController {
    /// 構築：基底構築の後に lod=-1、num_lods=0 を置く。
    pub fn new() -> Self {
        Self { lod: -1, num_lods: 0, ..Default::default() }
    }

    /// LOD 設定本体。条件を満たさなければ何も変えず false。
    pub fn set_lod(&mut self, desired: i32, events: &mut Vec<RefEvent>) -> bool {
        let valid = self.num_lods > 0
            && self.lod != desired
            && (desired == -1 || (desired > -1 && (desired as u32) < self.num_lods));
        if !valid {
            return false;
        }
        let mut enable_following = false;
        for (gi, group) in self.groups.iter_mut().enumerate() {
            if gi as i32 == desired {
                enable_following = true;
            }
            for node in group.iter_mut() {
                if enable_following {
                    node.state_flags |= 2;
                } else {
                    node.state_flags &= !2u32;
                }
            }
        }
        for node in self.default_nodes.iter_mut() {
            node.state_flags = (node.state_flags & !2u32) | 1;
        }
        if desired != -1 {
            let pairs = std::mem::take(&mut self.link_pairs);
            for (idx, new_ref) in &pairs {
                let node = &mut self.link_nodes[*idx];
                node.state_flags = (node.state_flags & !1u32) | 2;
                let old_ref = node.active_ref;
                if old_ref != *new_ref {
                    if old_ref != 0 {
                        node.ref_count -= 1;
                        if node.ref_count == 0 {
                            events.push(RefEvent::Destroyed(old_ref));
                        } else {
                            events.push(RefEvent::Decremented(old_ref));
                        }
                    }
                    node.active_ref = *new_ref;
                    if *new_ref != 0 {
                        events.push(RefEvent::Incremented(*new_ref));
                    }
                }
            }
            self.link_pairs = pairs;
        }
        self.lod = desired;
        true
    }

    /// リンク処理：現在の LOD を保存し、-1 に戻してから再設定する。
    pub fn link_object(&mut self, events: &mut Vec<RefEvent>) {
        let saved = self.lod;
        self.lod = -1;
        self.set_lod(saved, events);
    }

    /// 全体 LOD 更新：-1 なら無動作、同値なら無動作、上限超過は num_lods-1 に丸める。
    pub fn update_lod(&mut self, global_lod: i32, events: &mut Vec<RefEvent>) {
        let mut new_lod = global_lod;
        if new_lod == -1 {
            return;
        }
        if new_lod == self.lod {
            return;
        }
        if new_lod > self.num_lods as i32 {
            new_lod = self.num_lods as i32 - 1;
        }
        if new_lod == self.lod {
            return;
        }
        self.set_lod(new_lod, events);
    }

    /// クローン生成：基底コピーの後に lod と num_lods を写す（シーム=基底コピー済み前提）。
    pub fn create_clone(&self) -> Self {
        let mut c = self.clone();
        c.lod = self.lod;
        c.num_lods = self.num_lods;
        c
    }

    /// ビューア文字列：クラス名シーム＋2項目。
    pub fn get_viewer_strings(&self, class_name: &str) -> Vec<String> {
        vec![
            class_name.to_string(),
            format!("m_iLOD = {}", self.lod),
            format!("m_uiNumLODs = {}", self.num_lods),
        ]
    }
}

/// ストリーム登録：基底が失敗したら即 false、成功したら各スキン情報の
/// 非空インスタンスへ順に登録を委譲（シーム）し true。
pub fn register_streamables(
    base_ok: bool,
    skin_sets: &[Vec<Option<&dyn Fn()>>],
) -> bool {
    if !base_ok {
        return false;
    }
    for set in skin_sets {
        for info in set.iter().flatten() {
            info();
        }
    }
    true
}

/// 等価判定の核：LOD 値・総数・集合サイズが違えば false。
/// 要素比較はシーム（要素ごとの等価クロージャ）が担う。
pub fn bone_lod_core_equal(
    a_lod: i32,
    a_num: u32,
    b_lod: i32,
    b_num: u32,
    a_sizes: &[usize],
    b_sizes: &[usize],
) -> bool {
    if a_lod != b_lod || a_num != b_num || a_sizes.len() != b_sizes.len() {
        return false;
    }
    a_sizes.iter().zip(b_sizes.iter()).all(|(x, y)| x == y)
}

/// 型判定：対象の RTTI チェーン（型トークン列）を基底方向へ辿り、
/// 目標トークンに一致したら true。対象なし／チェーンなしは false。
pub fn is_target_of_type(target_chain: Option<&[u64]>, wanted: u64) -> bool {
    match target_chain {
        None => false,
        Some(chain) => chain.iter().any(|t| *t == wanted),
    }
}

/// リンク時の骨／スキン／形状の差し替え順序を表す操作記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkOp {
    /// 骨集合の要素差し替え（集合, 要素）。
    Bone(usize, usize),
    /// スキン情報の形状差し替え（集合, 要素）。
    SkinGeom(usize, usize),
    /// スキン情報のインスタンス差し替え（集合, 要素）。
    SkinInstance(usize, usize),
    /// 形状グループの差し替え（要素）。
    Shape(usize),
}

/// リンク処理の走査順序：骨集合→スキン集合（形状→インスタンス）→形状グループ。
pub fn link_object_scan(
    bone_sets: &[usize],
    skin_sets: &[usize],
    shape_count: usize,
) -> Vec<LinkOp> {
    let mut ops = Vec::new();
    for (i, n) in bone_sets.iter().enumerate() {
        for j in 0..*n {
            ops.push(LinkOp::Bone(i, j));
        }
    }
    for (i, n) in skin_sets.iter().enumerate() {
        for j in 0..*n {
            ops.push(LinkOp::SkinGeom(i, j));
            ops.push(LinkOp::SkinInstance(i, j));
        }
    }
    for i in 0..shape_count {
        ops.push(LinkOp::Shape(i));
    }
    ops
}

/// クローン処理の写像：写像表にあれば置換値、なければ元の値を残す。
pub fn process_clone_map(values: &[i64], map: &dyn Fn(i64) -> Option<i64>) -> Vec<i64> {
    values.iter().map(|v| map(*v).unwrap_or(*v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_defaults() {
        let c = BoneLodController::new();
        assert_eq!(c.lod, -1);
        assert_eq!(c.num_lods, 0);
    }

    #[test]
    fn set_lod_enables_matching_group_only() {
        let mut c = BoneLodController::new();
        c.num_lods = 2;
        c.groups = vec![
            vec![LodNodeState::default()],
            vec![LodNodeState::default()],
        ];
        c.default_nodes = vec![LodNodeState { state_flags: 2, ..Default::default() }];
        let mut ev = Vec::new();
        assert!(c.set_lod(1, &mut ev));
        assert_eq!(c.groups[0][0].state_flags & 2, 0);
        assert_eq!(c.groups[1][0].state_flags & 2, 2);
        assert_eq!(c.default_nodes[0].state_flags, 1);
        assert_eq!(c.lod, 1);
        // 同値再設定は false で無変更
        assert!(!c.set_lod(1, &mut ev));
        // 範囲外は false
        assert!(!c.set_lod(2, &mut ev));
    }

    #[test]
    fn update_lod_clamps_and_skips() {
        let mut c = BoneLodController::new();
        c.num_lods = 3;
        c.groups = vec![vec![LodNodeState::default()], vec![LodNodeState::default()], vec![LodNodeState::default()]];
        let mut ev = Vec::new();
        c.update_lod(-1, &mut ev);
        assert_eq!(c.lod, -1);
        c.update_lod(9, &mut ev);
        assert_eq!(c.lod, 2);
        c.update_lod(2, &mut ev);
        assert_eq!(c.lod, 2);
    }

    #[test]
    fn viewer_strings_order() {
        let c = BoneLodController::new();
        let s = c.get_viewer_strings("Cls");
        assert_eq!(s, vec!["Cls".to_string(), "m_iLOD = -1".to_string(), "m_uiNumLODs = 0".to_string()]);
    }

    #[test]
    fn rtti_walk() {
        assert!(!is_target_of_type(None, 7));
        assert!(is_target_of_type(Some(&[1, 7, 3]), 7));
        assert!(!is_target_of_type(Some(&[1, 2]), 7));
    }

    #[test]
    fn link_scan_order() {
        let ops = link_object_scan(&[1], &[1], 1);
        assert_eq!(ops, vec![LinkOp::Bone(0, 0), LinkOp::SkinGeom(0, 0), LinkOp::SkinInstance(0, 0), LinkOp::Shape(0)]);
    }
}
