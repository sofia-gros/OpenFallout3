//! B038 下書き: ラグドール／シーンノード系の計算トレース移植。
//!
//! シーン所有者の初期化、ノードラッパーの構築既定値、コントローラの
//! 有効化、ラグドール更新のモード分岐、描画ノードへの項目追加、
//! 逆位置ベクトルの SIMD 相当計算を扱う。外部系は名前つきシーム。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// シーン所有者の共有状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShareState {
    pub has_skeleton: bool,
    pub has_ragdoll_to_anim: bool,
    pub has_anim_to_ragdoll: bool,
}

/// シーン所有者。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneOwner {
    pub name: String,
    pub has_share: bool,
    pub skeleton_handle: usize,
    pub control_values: Option<[f32; 12]>,
    pub initialized: u8,
    pub mode: i32,
}

/// シーン所有者初期化のシーム群。
pub struct SceneSeams<'a> {
    /// 共有検索シーム: 見つかれば真。
    pub lookup_share: &'a mut dyn FnMut(&str) -> bool,
    /// 共有登録シーム。
    pub register_share: &'a mut dyn FnMut(&str),
    /// 衝突オブジェクト取得シーム。
    pub collision_of: &'a mut dyn FnMut() -> Option<usize>,
    /// 本体／制約の収集シーム。
    pub collect_bodies: &'a mut dyn FnMut(usize),
    /// スケルトン構築判定シーム: 1 なら構築済み扱い。
    pub build_check: &'a mut dyn FnMut() -> i32,
    /// スケルトン構築シーム。
    pub build_skeleton: &'a mut dyn FnMut(),
    /// スキン生成シーム。
    pub make_skin: &'a mut dyn FnMut() -> bool,
    /// モード取得シーム。
    pub query_mode: &'a mut dyn FnMut() -> i32,
    /// 後処理シーム。
    pub post_init: &'a mut dyn FnMut(),
    /// マッパー構築シーム。
    pub build_mappers: &'a mut dyn FnMut(),
    /// マッパー前処理シーム。
    pub pre_mappers: &'a mut dyn FnMut(),
}

/// シーン所有者の初期化: 名前は引数優先、無ければ元入力の名前。
/// 共有が無ければ作る。衝突があればスケルトン構築を試み、
/// 成功すればスキン状態へ 12 個の制御値を入れ、初期化済みにする。
/// 両マッパーが無ければ構築する。
pub fn init_scene_owner(
    owner: &mut SceneOwner,
    share: &mut ShareState,
    source_name: &str,
    requested_name: Option<&str>,
    control_consts: [f32; 12],
    seams: &mut SceneSeams,
) {
    owner.name = requested_name.unwrap_or(source_name).to_string();
    if !(seams.lookup_share)(&owner.name) {
        owner.has_share = true;
        (seams.register_share)(&owner.name);
    } else {
        owner.has_share = true;
    }
    if let Some(collision) = (seams.collision_of)() {
        owner.skeleton_handle = collision;
        (seams.collect_bodies)(collision);
        let result = (seams.build_check)();
        if result != 1 {
            if !share.has_skeleton {
                (seams.build_skeleton)();
                share.has_skeleton = true;
            }
            if share.has_skeleton {
                let skin_ok = (seams.make_skin)();
                if skin_ok {
                    owner.control_values = Some(control_consts);
                    owner.initialized = 1;
                    owner.mode = (seams.query_mode)();
                }
            }
            (seams.post_init)();
            if !share.has_ragdoll_to_anim && !share.has_anim_to_ragdoll {
                (seams.build_mappers)();
                (seams.pre_mappers)();
                share.has_ragdoll_to_anim = true;
                share.has_anim_to_ragdoll = true;
            }
        }
    }
}

/// ノードラッパーの構築既定値。
#[derive(Clone, Debug, PartialEq)]
pub struct NodeWrapper {
    /// レコード対（2 件）と構築既定値群。
    pub records: [(i32, i32, f32, bool, bool); 2],
    pub flag240: bool,
    pub flag241: bool,
    pub flag242: bool,
    pub value280: f32,
    pub value27c: f32,
    pub value290: f32,
    pub value258: i32,
    pub value288: i32,
    pub value0c: i32,
    pub value224: i32,
    pub value284: i32,
}

impl Default for NodeWrapper {
    fn default() -> Self {
        NodeWrapper {
            records: [(-1, -1, 1.04719758, false, true); 2],
            flag240: false,
            flag241: true,
            flag242: true,
            value280: 10000.0,
            value27c: 20.0,
            value290: 1.0,
            value258: -1,
            value288: -1,
            value0c: 2,
            value224: 1,
            value284: 1,
        }
    }
}

/// ノードラッパー構築: 既定値を置き、2 ノードが揃えば対検索シームを
/// 呼び、シーン初期化シーム、復元シームの順に実行する。
pub fn construct_node_wrapper(
    first_present: bool,
    second_present: bool,
    pair_search: &mut dyn FnMut() -> (bool, u32),
    scene_init: &mut dyn FnMut(),
    restore: &mut dyn FnMut(bool, u32),
) -> NodeWrapper {
    let wrapper = NodeWrapper::default();
    let (flag, count) = if first_present && second_present {
        pair_search()
    } else {
        (false, 0)
    };
    scene_init();
    restore(flag, count);
    wrapper
}

/// コントローラの有効化切替の状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ControllerState {
    /// コントローラ自体の有効フラグ。
    pub enabled: bool,
    /// アクティブか。
    pub active: bool,
    /// タイマー期間（無効化時に 0）。
    pub timer_duration: f32,
}

/// コントローラ有効化: 自体が無効なら即リターン。無効化要求かつ
/// 非アクティブなら即リターン。アクティブかつ有効化ならタイマーを
/// 再開してリターン。それ以外は切替シームを呼び、タイマー開始／
/// 期間 0 を設定し、各ボディの速度を退避してから種別切替を行う。
#[allow(clippy::too_many_arguments)]
pub fn set_controller_enabled(
    state: &mut ControllerState,
    enable: bool,
    timer_name: &str,
    bone_count: usize,
    selected: &[i32],
    body_kind: &dyn Fn(usize) -> Option<(i32, i32, Vec4, Vec4)>,
    kind_predicate: &dyn Fn(i32) -> bool,
    switch_body: &mut dyn FnMut(usize, bool, Vec4, Vec4),
    apply_enable: &mut dyn FnMut(bool),
    events: &mut Vec<String>,
) {
    if !state.enabled {
        return;
    }
    if !enable && !state.active {
        return;
    }
    if state.active && enable {
        events.push(format!("timer_restart:{timer_name}"));
        return;
    }
    apply_enable(enable);
    if enable {
        events.push(format!("timer_begin:{timer_name}"));
    } else {
        state.timer_duration = 0.0;
    }
    let mut positions = vec![[0.0; 4]; bone_count];
    let mut rotations = vec![[0.0; 4]; bone_count];
    for i in 0..bone_count {
        if let Some((kind, _quality, lin, ang)) = body_kind(i) {
            if kind_predicate(kind) {
                positions[i] = lin;
                rotations[i] = ang;
            }
        }
    }
    for i in 0..bone_count {
        if body_kind(i).is_some() && selected.get(i).copied().unwrap_or(-1) != -1 {
            switch_body(i, enable, positions[i], rotations[i]);
        }
    }
    state.active = enable;
}

/// ラグドール更新のモード分岐中核。
/// 入力が無ければ参照ポーズ経路、あればモード 3/2/1 の分岐を行う。
/// 強制モードは処理後に元へ戻す。
#[allow(clippy::too_many_arguments)]
pub fn ragdoll_update_modes(
    mode: &mut i32,
    force_mode: bool,
    has_input: bool,
    active: &mut bool,
    needs_init: &mut bool,
    fast_threshold_check: &dyn Fn() -> bool,
    events: &mut Vec<String>,
) {
    let old_mode = *mode;
    let mut force = force_mode;
    if force {
        *mode = 1;
    }
    if *needs_init {
        events.push("update_entries".to_string());
        *needs_init = false;
    }
    if !has_input {
        events.push("reference_pose".to_string());
        if *mode != 1 {
            events.push("local_to_model".to_string());
        }
    } else {
        match *mode {
            3 => {
                events.push("enable_behaviors".to_string());
                events.push("apply_skeleton".to_string());
                *mode = 0;
            }
            2 => {
                if *active {
                    events.push("processor_stop".to_string());
                    *active = false;
                }
                events.push("processor_process".to_string());
                if fast_threshold_check() {
                    events.push("skeleton_update".to_string());
                    *active = true;
                }
            }
            1 => {
                events.push("skeleton_update".to_string());
            }
            _ => {}
        }
    }
    if force {
        *mode = old_mode;
        force = false;
    }
    let _ = force;
}

/// SIMD シャッフル相当（2 入力のレーン選択）。
pub fn shuffle_ps(a: Vec4, b: Vec4, imm: u8) -> Vec4 {
    let sel = |src: Vec4, i: u8| src[(i & 3) as usize];
    [
        sel(a, imm),
        sel(a, imm >> 2),
        sel(b, imm >> 4),
        sel(b, imm >> 6),
    ]
}

fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

/// 逆位置ベクトル: 差分とクォータニオンから回転オフセット付きの
/// 逆回転を近似し、スケールの逆数近似（ニュートン補正）で割る。
pub fn inverse_position_vector(t: &[Vec4; 3], p: &Vec4, rotation_offset: Vec4) -> Vec4 {
    let d = sub_ps(*p, t[0]);
    let q = t[1];
    let w4 = shuffle_ps(q, q, 0xff);
    let qd = mul_ps(q, d);
    let mut dot = add_ps(shuffle_ps(qd, qd, 0x55), qd);
    dot = add_ps(shuffle_ps(qd, qd, 0xaa), dot);
    let c1 = mul_ps(shuffle_ps(q, q, 0xc9), shuffle_ps(d, d, 0xd2));
    let c2 = mul_ps(shuffle_ps(q, q, 0xd2), shuffle_ps(d, d, 0xc9));
    let cr = sub_ps(c2, c1);
    let mut r = mul_ps(add_ps(mul_ps(w4, w4), rotation_offset), d);
    r = add_ps(r, mul_ps(shuffle_ps(dot, dot, 0), q));
    r = add_ps(mul_ps(cr, w4), r);
    let v = add_ps(r, r);
    let s = t[2];
    let rc = [1.0 / s[0], 1.0 / s[1], 1.0 / s[2], 1.0 / s[3]];
    let e = mul_ps(mul_ps(rc, s), rc);
    mul_ps(sub_ps(add_ps(rc, rc), e), v)
}

/// 描画ノードへの項目追加: アクティブで、項目登録シームが成功したら
/// 状態を 1 にする。生成フラグがあり所有者にルートが無ければ、
/// ルートとソースバッファ（2 要素）を作り、フレーム変換で頂点を
/// 埋め、クローンを所有して状態を 0 に戻す。
#[allow(clippy::too_many_arguments)]
pub fn render_node_add_item(
    active: bool,
    create: bool,
    has_root: bool,
    register_item: &mut dyn FnMut(&str) -> bool,
    item: &str,
    frame_point: [f32; 3],
    unit_value: Vec4,
    state: &mut i32,
    success: &mut bool,
    events: &mut Vec<String>,
) -> bool {
    let mut ok = active;
    if ok {
        ok = register_item(item);
        if ok {
            *state = 1;
            if create && !has_root {
                events.push("set_root".to_string());
                events.push("alloc_indices_2".to_string());
                events.push("alloc_points_2".to_string());
                events.push("alloc_vertices_2".to_string());
                events.push("point0=-1".to_string());
                events.push("point1=0".to_string());
                // フレーム変換で頂点 0 を埋め、点を設定して頂点 1 を埋める。
                events.push(format!("frame:{frame_point:?}"));
                events.push("clone_buffer".to_string());
                events.push("bone0_setup".to_string());
                let _ = unit_value;
                *state = 0;
            }
            *success = ok;
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapper_defaults() {
        let w = NodeWrapper::default();
        assert_eq!(w.records[0].2, 1.04719758f32);
        assert_eq!(w.value280, 10000.0);
        assert_eq!(w.value27c, 20.0);
        assert!(w.flag241 && w.flag242 && !w.flag240);
    }

    #[test]
    fn ragdoll_force_mode_restores() {
        let mut mode = 3;
        let mut active = false;
        let mut needs_init = false;
        let mut events = Vec::new();
        ragdoll_update_modes(&mut mode, true, false, &mut active, &mut needs_init, &|| false, &mut events);
        assert_eq!(mode, 3);
        assert_eq!(events, vec!["reference_pose"]);
    }

    #[test]
    fn inverse_position_identity() {
        // q=(0,0,0,1)、オフセット 0、スケール 1: 結果は差分の 2 倍。
        let t = [[0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]];
        let out = inverse_position_vector(&t, &[1.0, 0.0, 0.0, 0.0], [0.0; 4]);
        assert!((out[0] - 2.0).abs() < 1e-5, "got {out:?}");
        assert!(out[1].abs() < 1e-5 && out[2].abs() < 1e-5);
    }
}
