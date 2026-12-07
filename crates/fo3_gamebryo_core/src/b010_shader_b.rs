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
        let mut bound = 0;
        // どちらのコードでも、返るのは保持プログラムで差し替えられた値。
        assert_eq!(
            distant_tree_select_program(0x236, 11, 22, 77, &mut bound, &mut cur),
            Some(77)
        );
        assert_eq!(cur, 11);
        assert_eq!(bound, 77);
        assert_eq!(
            distant_tree_select_program(0x237, 11, 22, 88, &mut bound, &mut cur),
            Some(88)
        );
        assert_eq!(cur, 22);
        assert_eq!(bound, 88);
        assert_eq!(
            distant_tree_select_program(0x100, 11, 22, 99, &mut bound, &mut cur),
            None
        );
        assert_eq!(bound, 88);
    }

    fn blank_particle() -> ParticleRecord {
        ParticleRecord { y: 9.0, x: 9.0, scalar: 9.0, z: 9.0, extra: [9; 4] }
    }

    fn filled_particle() -> ParticleRecord {
        ParticleRecord { y: 0.0, x: 0.0, scalar: -100000.0, z: 0.0, extra: [9; 4] }
    }

    #[test]
    fn particle_fill_literals() {
        let mut dest = vec![blank_particle(); 50];
        let src = vec![ParticleRecord {
            y: 1.0,
            x: 2.0,
            scalar: 3.0,
            z: 4.0,
            extra: [5, 6, 7, 8],
        }];
        let mut cache = 0;
        copy_particles_from_source(&mut dest, &src, 1, &mut cache);
        // 有効な記録は整数フィールドまで含めて全体が複製される。
        assert_eq!(dest[0], src[0]);
        // 残りの枠は浮動小数成分だけが埋まり、整数フィールドは残る。
        assert_eq!(dest[1], filled_particle());
        assert_eq!(dest[39], filled_particle());
        assert_eq!(dest[40], blank_particle());
        assert_eq!(cache, 40);
    }

    #[test]
    fn particle_max_cache_first_call_wins() {
        let mut dest = vec![blank_particle(); 120];
        let src: Vec<ParticleRecord> = Vec::new();
        let mut cache = 0;
        // 最初の呼び出し (レベル 1) で上限 40 がキャッシュされる。
        copy_particles_from_source(&mut dest, &src, 1, &mut cache);
        assert_eq!(dest[39], filled_particle());
        assert_eq!(dest[40], blank_particle());
        // 2 回目にレベル 2 で呼んでも、キャッシュ済みの 40 が使われる。
        let mut dest2 = vec![blank_particle(); 120];
        copy_particles_from_source(&mut dest2, &src, 2, &mut cache);
        assert_eq!(dest2[39], filled_particle());
        assert_eq!(dest2[40], blank_particle());
        assert_eq!(cache, 40);
    }

    fn sentinel_lighting() -> LightingConstants {
        LightingConstants {
            fog_params: [1.0; 4],
            fog_color: [2.0; 4],
            ambient_a: [3.0; 4],
            ambient_b: [4.0; 4],
            direction_color: [5.0; 4],
        }
    }

    #[test]
    fn lighting_absent_inputs_leave_state_untouched() {
        let mut out = sentinel_lighting();
        distant_tree_lighting(&mut out, None, false, [8.0; 4], None);
        assert_eq!(out, sentinel_lighting());
    }

    #[test]
    fn lighting_fog_and_light_paths() {
        let mut out = sentinel_lighting();
        let fog = FogInput { start: 10.0, end: 30.0, color: [0.1, 0.2, 0.3], power: 2.0 };
        let light = LightInput {
            direction: [0.0, 3.0, 4.0],
            ambient_a: [0.4, 0.5, 0.6],
            ambient_b: [0.7, 0.8, 0.9],
        };
        distant_tree_lighting(&mut out, Some(fog), false, [8.0; 4], Some(light));
        assert_eq!(out.fog_params, [30.0, 20.0, 2.0, 0.0]);
        assert_eq!(out.fog_color, [0.1, 0.2, 0.3, 1.0]);
        assert_eq!(out.ambient_a, [0.4, 0.5, 0.6, 1.0]);
        assert_eq!(out.ambient_b, [0.7, 0.8, 0.9, 1.0]);
        // 長さ 5 > 閾値: 逆数を掛けて正規化し、反転させる。
        assert_eq!(out.direction_color, [0.0, -0.6, -0.8, 1.0]);
    }

    #[test]
    fn lighting_constants_are_the_proven_values() {
        // 閾値はビット列で固定し、既定色は (0, 0, 0, 1) に固定する。
        assert_eq!(DISTANT_TREE_NORMALISE_THRESHOLD.to_bits(), 0x358637BD);
        assert_eq!(DISTANT_TREE_DEFAULT_COLOR, [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn lighting_fog_zero_uses_default_color() {
        let mut out = sentinel_lighting();
        let fog = FogInput { start: 0.0, end: 0.0, color: [0.1, 0.2, 0.3], power: 2.0 };
        distant_tree_lighting(&mut out, Some(fog), false, [8.0; 4], None);
        assert_eq!(out.fog_params, [500000.0, 0.0, 2.0, 0.0]);
        assert_eq!(out.fog_color, [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn lighting_normalise_just_above_threshold_takes_reciprocal() {
        let mut out = sentinel_lighting();
        let light = LightInput {
            direction: [0.0, 3.0e-6, 4.0e-6],
            ambient_a: [0.4, 0.5, 0.6],
            ambient_b: [0.7, 0.8, 0.9],
        };
        distant_tree_lighting(&mut out, None, false, [8.0; 4], Some(light));
        // 長さ 5e-6 は閾値 (約 1e-6) を超えるため逆数分岐を取り、
        // 正規化した方向 (0, 0.6, 0.8) の反転になる (近似比較)。
        assert!(out.direction_color[0].abs() < 1.0e-6);
        assert!((out.direction_color[1] + 0.6).abs() < 1.0e-5);
        assert!((out.direction_color[2] + 0.8).abs() < 1.0e-5);
        assert_eq!(out.direction_color[3], 1.0);
    }

    #[test]
    fn lighting_normalise_below_threshold_zeroes_direction() {
        let mut out = sentinel_lighting();
        let light = LightInput {
            direction: [0.0, 3.0e-7, 4.0e-7],
            ambient_a: [0.4, 0.5, 0.6],
            ambient_b: [0.7, 0.8, 0.9],
        };
        distant_tree_lighting(&mut out, None, false, [8.0; 4], Some(light));
        // 長さ 5e-7 は閾値 (約 1e-6) を超えないため方向は零になる。
        assert_eq!(out.direction_color, [0.0, 0.0, 0.0, 1.0]);
        // 霧が無いので霧側には触れない。
        assert_eq!(out.fog_params, [1.0; 4]);
        assert_eq!(out.fog_color, [2.0; 4]);
    }

    #[test]
    fn lighting_mode15_uses_default_for_ambient_pair() {
        let mut out = sentinel_lighting();
        distant_tree_lighting(&mut out, None, true, [8.0; 4], None);
        assert_eq!(out.ambient_a, [8.0; 4]);
        assert_eq!(out.ambient_b, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(out.direction_color, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(out.fog_params, [1.0; 4]);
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
