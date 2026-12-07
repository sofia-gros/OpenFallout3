//! B010 ドラフト: シェーダ関連の行群 (後半)。

/// 血痕プロパティの生成キーと記録。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BloodSplatterState {
    /// 前回の生成キー。
    pub cache_key: u32,
    /// 生成時の追加フラグ。
    pub extra_flag: u32,
    /// 生成済みオブジェクトの識別子。
    pub object_id: u32,
    /// 生成済みオブジェクトの参照値。
    pub object_ref: u32,
}

/// 血痕オブジェクトの取得。キーは (a4 << 8) | a2。キーが変われば
/// 再生成 (引数 a1、フラグ有無 + 0x2f0、残り 0) を行いキーを更新する。
/// その後、記録列に空き (100 件未満) があれば (a1, 参照値) を追加し、
/// 生成済みオブジェクトを返す。
pub fn blood_splatter_acquire(
    state: &mut BloodSplatterState,
    records: &mut Vec<(u32, u32)>,
    a1: u32,
    a2: u32,
    a4: u32,
    regenerate: &mut dyn FnMut(u32, u32),
) -> u32 {
    let key = (a4 << 8) | a2;
    if state.cache_key != key {
        regenerate(a1, if state.extra_flag != 0 { 1 } else { 0 } + 0x2f0);
        state.object_ref = 0;
        state.cache_key = key;
    }
    if records.len() < 100 {
        records.push((a1, state.object_ref));
    }
    state.object_id
}

/// 子走査の対象。種別継承列をシームで受ける。
pub struct ChildNode<'a> {
    /// 継承列 (先頭が自身の種別識別子)。
    pub rtti_chain: &'a [usize],
}

/// 子への一括適用。2 件の子を順に処理し、それぞれについて
/// 第 1 の基準種別が継承列に無ければ第 2 の基準種別の有無を確認し
/// (結果は使わない)、最後にコールバックを (子, 0, 引数) で呼ぶ。
pub fn for_each_child(
    children: &[Option<ChildNode>],
    marker_a: usize,
    arg: i32,
    callback: &mut dyn FnMut(usize, i32, i32),
) {
    for i in 0..2 {
        if let Some(Some(child)) = children.get(i) {
            let _found = child.rtti_chain.iter().any(|&t| t == marker_a);
            callback(i, 0, arg);
        }
    }
}

/// ジオメトリ判定つきの再帰的な値設定。対象が無ければ戻る。
/// ジオメトリなら種別 3 のプロパティを引き、要求種別が 0x16 の
/// ときだけ値を書き込む。そうでなければシーンノードとして子を
/// 順に再帰処理する。
pub struct ValueTarget {
    /// ジオメトリかどうか。
    pub is_geometry: bool,
    /// プロパティの要求種別 (ジオメトリの場合)。
    pub property_request: Option<u32>,
    /// プロパティへ書かれた値。
    pub property_value: Option<i32>,
    /// 子 (シーンノードの場合)。
    pub children: Vec<ValueTarget>,
}

/// 値設定の再帰処理本体。
pub fn set_value_recursive(target: &mut ValueTarget, value: i32) {
    if target.is_geometry {
        if target.property_request == Some(0x16) {
            target.property_value = Some(value);
        }
    } else {
        for child in target.children.iter_mut() {
            set_value_recursive(child, value);
        }
    }
}

/// シェーダプロパティの不透明度。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderAlpha {
    /// 現在の不透明度。
    pub alpha: f32,
    /// 境界を跨いだときに 0 へ戻される作業値。
    pub work_value: i32,
}

impl ShaderAlpha {
    /// 不透明度の設定。1.0 との境界を跨ぐ場合 (現在 >= 1 かつ新値 < 1、
    /// または現在 < 1 かつ新値 >= 1) は作業値を 0 にしてから代入する。
    pub fn set_alpha(&mut self, new_alpha: f32) {
        if (self.alpha >= 1.0 && new_alpha < 1.0) || (self.alpha < 1.0 && new_alpha >= 1.0) {
            self.work_value = 0;
        }
        self.alpha = new_alpha;
    }
}

/// 基底処理へ引数を転送し、フラグ 0x4000000 が立っていれば深さを 1.0 にする。
pub fn forward_and_apply_depth(flags: u32, depth: &mut f32, arg: i32, forward: &mut dyn FnMut(i32)) {
    forward(arg);
    if flags & 0x4000000 > 0 {
        *depth = 1.0;
    }
}

/// レンダーパス列の選択結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PassListChoice {
    /// 専用列 (コード 0x237、光源添字 0)。
    Special,
    /// 通常列 (コード 0x236、光源添字 0xa)。
    Normal,
}

/// シェーダのパス列取得。引数 4 が 7 なら何も返さない。
/// ジオメトリ側シェーダの不透明度に自身の不透明度を掛けた値を
/// 不透明度設定へ渡す (シェーダが無ければ自身の不透明度のみ)。
/// 引数 4 が 0xf なら、まず生成済みオブジェクトの確認 (引数 1) を
/// 常に行い、専用列が空のときだけ 0x237 で 1 件追加し光源添字 0
/// として、専用列を返す。通常列はパス値 (引数4 << 8) | 引数2 が
/// 前回と違うときだけ、状態リセット (引数 1) の後に 0x236 で追加し
/// 光源添字 0xa として作り直し、パス値を記録する。
#[allow(clippy::too_many_arguments)]
pub fn select_pass_list(
    shader_alpha: Option<f32>,
    own_alpha: &mut ShaderAlpha,
    arg2: u32,
    arg4: u32,
    special_empty: bool,
    stored_pass: &mut u32,
    events: &mut Vec<(u32, u32)>,
    ensure_spawned: &mut dyn FnMut(i32),
    reset_pass_state: &mut dyn FnMut(i32),
) -> Option<PassListChoice> {
    if arg4 == 7 {
        return None;
    }
    let alpha = match shader_alpha {
        Some(a) => a * own_alpha.alpha,
        None => own_alpha.alpha,
    };
    own_alpha.set_alpha(alpha);
    if arg4 == 0xf {
        ensure_spawned(1);
        if special_empty {
            events.push((0x237, 0));
        }
        return Some(PassListChoice::Special);
    }
    let pass = (arg4 << 8) | arg2;
    if *stored_pass != pass {
        reset_pass_state(1);
        events.push((0x236, 0xa));
        *stored_pass = pass;
    }
    Some(PassListChoice::Normal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b010_shader_a::*;

    #[test]
    fn distant_tree_program_codes() {
        let mut cur = 0;
        assert_eq!(distant_tree_select_program(0x236, 11, 22, &mut cur), Some(11));
        assert_eq!(cur, 11);
        assert_eq!(distant_tree_select_program(0x237, 11, 22, &mut cur), Some(22));
        assert_eq!(distant_tree_select_program(0x100, 11, 22, &mut cur), None);
    }

    #[test]
    fn particle_fill_literals() {
        let mut dest = vec![[9.0; 4]; 50];
        let src = vec![[1.0, 2.0, 3.0, 4.0]];
        copy_particles_from_source(&mut dest, &src, 1);
        assert_eq!(dest[0], [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(dest[1], [0.0, 0.0, 0.0, -100000.0]);
        assert_eq!(dest[39], [0.0, 0.0, 0.0, -100000.0]);
        assert_eq!(dest[40], [9.0; 4]);
    }

    #[test]
    fn alpha_boundary_resets_work() {
        let mut a = ShaderAlpha { alpha: 1.0, work_value: 7 };
        a.set_alpha(0.5);
        assert_eq!(a.work_value, 0);
        let mut b = ShaderAlpha { alpha: 0.5, work_value: 7 };
        b.set_alpha(0.6);
        assert_eq!(b.work_value, 7);
    }

    #[test]
    fn pass_list_rules() {
        let mut alpha = ShaderAlpha { alpha: 0.5, work_value: 0 };
        let mut stored = 0_u32;
        let mut events = Vec::new();
        let mut ensured = Vec::new();
        let mut resets = Vec::new();
        assert_eq!(
            select_pass_list(None, &mut alpha, 3, 7, true, &mut stored, &mut events, &mut |v| ensured.push(v), &mut |v| resets.push(v)),
            None
        );
        assert_eq!(
            select_pass_list(None, &mut alpha, 3, 2, true, &mut stored, &mut events, &mut |v| ensured.push(v), &mut |v| resets.push(v)),
            Some(PassListChoice::Normal)
        );
        assert_eq!(events, vec![(0x236, 0xa)]);
        assert_eq!(stored, (2 << 8) | 3);
        assert_eq!(ensured, Vec::<i32>::new());
        assert_eq!(resets, vec![1]);
    }

    #[test]
    fn pass_list_special_branch_rules() {
        let mut alpha = ShaderAlpha { alpha: 0.5, work_value: 0 };
        let mut stored = 0_u32;
        let mut events = Vec::new();
        let mut ensured = Vec::new();
        let mut resets = Vec::new();
        // 専用列が空: 生成確認の後に 0x237 を 1 件追加する。
        assert_eq!(
            select_pass_list(None, &mut alpha, 3, 0xf, true, &mut stored, &mut events, &mut |v| ensured.push(v), &mut |v| resets.push(v)),
            Some(PassListChoice::Special)
        );
        assert_eq!(ensured, vec![1]);
        assert_eq!(events, vec![(0x237, 0)]);
        // 専用列が空でない: 生成確認は行うが追加はしない。
        assert_eq!(
            select_pass_list(None, &mut alpha, 3, 0xf, false, &mut stored, &mut events, &mut |v| ensured.push(v), &mut |v| resets.push(v)),
            Some(PassListChoice::Special)
        );
        assert_eq!(ensured, vec![1, 1]);
        assert_eq!(events, vec![(0x237, 0)]);
        assert_eq!(resets, Vec::<i32>::new());
    }

    #[test]
    fn blood_key_and_record_cap() {
        let mut state = BloodSplatterState { object_id: 9, object_ref: 4, ..Default::default() };
        let mut records = Vec::new();
        let mut regen = Vec::new();
        let id = blood_splatter_acquire(&mut state, &mut records, 10, 2, 3, &mut |a, f| regen.push((a, f)));
        assert_eq!(id, 9);
        assert_eq!(regen, vec![(10, 0x2f0)]);
        assert_eq!(records, vec![(10, 0)]);
        assert_eq!(state.cache_key, (3 << 8) | 2);
    }
}
