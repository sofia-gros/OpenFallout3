//! 粒子システムデータの下書き。
//!
//! 粒子の確保・除去・圧縮、複写、等価判定、読み書き手順などを表す。

/// 粒子データのスカラー状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleState {
    /// 頂点数。
    pub num_vertices: u16,
    /// アクティブ数（欄 50 と対応する現在数）。
    pub active: u16,
    /// 追加済みアクティブ数。
    pub num_active: u16,
    /// 粒子数。
    pub num_particles: u16,
    /// 欄 78。
    pub f78: u16,
    /// 欄 7a。
    pub f7a: u16,
    /// 粒子情報列。
    pub infos: Vec<[f32; 4]>,
    /// 回転速度列（無ければ None）。
    pub rotation_speeds: Option<Vec<f32>>,
}

/// 初期状態。対象欄群を 0 にし、整合性欄と末尾欄も 0 にする順序を値で表す。
pub fn particle_data_new() -> ParticleState { ParticleState::default() }

/// アクティブ数の設定。要求が現在の頂点側上限以下なら要求を、超えれば上限を書く。
pub fn set_active_count(stored: &mut u16, limit: u16, requested: u16) {
    *stored = if requested <= limit { requested } else { limit };
}

/// 粒子の除去。末尾粒子を除去対象へ詰める（基底除去シームの後）。
/// 除去対象が末尾でない場合だけ情報と回転速度（ある場合）を末尾から複写する。
pub fn remove_particle(state: &mut ParticleState, index: u16, base_remove: &mut dyn FnMut(u16)) {
    let last = state.active.wrapping_sub(1);
    base_remove(index);
    if index != last {
        let (i, l) = (index as usize, last as usize);
        if i < state.infos.len() && l < state.infos.len() {
            state.infos[i] = state.infos[l];
        }
        if let Some(speeds) = &mut state.rotation_speeds {
            if i < speeds.len() && l < speeds.len() {
                speeds[i] = speeds[l];
            }
        }
    }
}

/// アクティブ範囲の圧縮。状態遷移は原典の代入順序に従う。
pub fn compact_particles(state: &mut ParticleState, remove: &mut dyn FnMut(&mut ParticleState, u16)) {
    if state.active < state.num_particles {
        let mut i = state.active;
        state.active = state.num_active + state.num_particles;
        while i < state.num_particles {
            if state.active <= state.num_particles { break; }
            remove(state, i);
            i += 1;
            if i < state.num_particles {
                state.active = i;
            } else {
                state.active = state.num_active + state.active;
                state.num_active = 0;
                state.num_particles = state.active;
            }
        }
    }
}

/// 粒子データ生成。確保できなければ無し、できれば初期状態に零欄を書いたものを返す。
pub fn create_particle_data(allocated: bool) -> Option<ParticleState> {
    if !allocated { return None; }
    Some(ParticleState::default())
}

/// 等価判定。基底不一致、回転速度の有無不一致、粒子ごとの情報不一致と
/// 速度不一致、末尾 2 欄の不一致の順に偽を返す。
pub fn particle_data_equal(base_equal: bool, a: &ParticleState, b: &ParticleState) -> bool {
    if !base_equal { return false; }
    if a.rotation_speeds.is_some() != b.rotation_speeds.is_some() { return false; }
    let mut i = 0u16;
    while i < a.active {
        let idx = i as usize;
        if a.infos.get(idx) != b.infos.get(idx) { return false; }
        if let (Some(x), Some(y)) = (&a.rotation_speeds, &b.rotation_speeds) {
            if x.get(idx) != y.get(idx) { return false; }
        }
        i += 1;
    }
    !(a.f78 != b.f78 || a.f7a != b.f7a)
}

/// 次の粒子添字の確保。追加済みが 0 の場合は粒子数をアクティブ数へ揃えてから判定し、
/// 空きがあれば現在の合計を返して追加済みを増やし、無ければ 0xffff を返す。
pub fn next_particle_index(state: &mut ParticleState) -> u16 {
    if state.num_active == 0 {
        state.num_particles = state.active;
        if state.num_particles < state.num_vertices {
            let r = state.num_particles + state.num_active;
            state.num_active += 1;
            return r;
        }
    }
    if state.num_particles + state.num_active < state.num_vertices {
        let r = state.num_particles + state.num_active;
        state.num_active += 1;
        return r;
    }
    0xffff
}

/// 破棄手順。2 つの確保領域の解放シームの後に基底破棄シームを呼ぶ。
pub fn destroy_particle_data(dealloc_a: &mut dyn FnMut(), free_b: &mut dyn FnMut(),
    base: &mut dyn FnMut()) {
    dealloc_a();
    free_b();
    base();
}

/// 複写先の粒子データ（配列群を値で保持）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleArrays {
    /// 頂点列。
    pub vertices: Vec<[f32; 3]>,
    /// 法線列。
    pub normals: Option<Vec<[f32; 3]>>,
    /// 色列。
    pub colors: Option<Vec<[f32; 4]>>,
    /// 回転列。
    pub rotations: Option<Vec<[f32; 4]>>,
    /// 寸法列。
    pub sizes: Vec<f32>,
    /// 半径列。
    pub radii: Vec<f32>,
    /// 回転角列。
    pub rotation_angles: Option<Vec<f32>>,
    /// 回転軸列。
    pub rotation_axes: Option<Vec<[f32; 3]>>,
    /// テクスチャ添字列。
    pub texture_indices: Option<Vec<u8>>,
    /// サブテクスチャずれ列。
    pub sub_offsets: Option<Vec<[f32; 4]>>,
    /// 粒子情報列。
    pub infos: Option<Vec<[f32; 4]>>,
    /// 回転速度列。
    pub rotation_speeds: Option<Vec<f32>>,
    /// アクティブ数。
    pub active: u16,
    /// 追加済み数。
    pub num_active: u16,
    /// 粒子数。
    pub num_particles: u16,
}

/// 深い複写。基底複写シームの後、各配列を有無に応じて複写し、
/// アクティブ数等を移し、最後に中心と半径の設定シームを呼ぶ。
pub fn copy_particle_arrays(src: &ParticleArrays, base: &mut dyn FnMut(),
    set_bound: &mut dyn FnMut()) -> ParticleArrays {
    base();
    let mut dst = ParticleArrays {
        vertices: src.vertices.clone(),
        normals: src.normals.clone(),
        colors: src.colors.clone(),
        rotations: src.rotations.clone(),
        sizes: src.sizes.clone(),
        radii: src.radii.clone(),
        active: src.active,
        rotation_angles: src.rotation_angles.clone(),
        rotation_axes: src.rotation_axes.clone(),
        texture_indices: src.texture_indices.clone(),
        sub_offsets: src.sub_offsets.clone(),
        infos: src.infos.clone(),
        rotation_speeds: src.rotation_speeds.clone(),
        num_active: src.num_active,
        num_particles: src.num_particles,
    };
    let _ = &mut dst;
    set_bound();
    dst
}

/// 複製。新しい配列群を作り深い複写シームで移して返す。
pub fn clone_particle_data(src: &ParticleArrays,
    copy: &mut dyn FnMut(&ParticleArrays) -> ParticleArrays) -> ParticleArrays {
    copy(src)
}

/// 読み込み手順の記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PsysLoadStep {
    /// 基底。
    Base,
    /// 回転から角と軸を抽出（版数 < 0x0a030005 かつ回転あり）。
    ExtractAngles,
    /// 粒子情報の読み込み（ヘッダ版数 < 0x13）。
    LoadInfos,
    /// 回転速度有無の 1 バイト読み。
    ReadSpeedFlag,
    /// 回転速度の読み込み。
    ReadSpeeds,
    /// 回転速度の零埋め。
    ZeroSpeeds,
    /// アクティブ数の読み込み。
    ReadNumActive,
    /// 粒子数の読み込み。
    ReadNumParticles,
}

/// 読み込み手順。版数条件で分岐する追加手順を含む。
pub fn psys_load_steps(nif_version: u32, header_version: u32, has_rotations: bool,
    has_speed_flag: bool, has_angles: bool) -> Vec<PsysLoadStep> {
    let mut v = vec![PsysLoadStep::Base];
    if nif_version < 0x0a030005 && has_rotations { v.push(PsysLoadStep::ExtractAngles); }
    if header_version < 0x13 { v.push(PsysLoadStep::LoadInfos); }
    if nif_version >= 0x14000002 {
        v.push(PsysLoadStep::ReadSpeedFlag);
        if has_speed_flag {
            if header_version < 0x13 { v.push(PsysLoadStep::ReadSpeeds); }
        } else if has_angles {
            v.push(PsysLoadStep::ZeroSpeeds);
        }
    }
    if header_version < 0x13 {
        v.push(PsysLoadStep::ReadNumActive);
        v.push(PsysLoadStep::ReadNumParticles);
    }
    v
}

/// 保存。基底保存シームの後、回転速度の有無を 1 バイト書く（書き込みシーム）。
pub fn save_particle_data(has_speeds: bool, base: &mut dyn FnMut(),
    write: &mut dyn FnMut(bool, usize)) {
    base();
    write(has_speeds, 1);
}

/// 文字列一覧への追加。基底の後に 5 件（全体文字列 1 件、参照値 2 件、値 2 件）を追加する。
pub fn append_particle_strings(list: &mut Vec<String>,
    builders: &mut [&mut dyn FnMut() -> String]) {
    for b in builders.iter_mut() { list.push(b()); }
}

/// 別種データの初期値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OtherDataInit {
    /// 値 08。
    pub value08: i32,
    /// 値 0c。
    pub value0c: i32,
    /// 値 10。
    pub value10: f32,
}

/// 別種データ生成。基底生成シームの後に 3 欄を零にする。
pub fn create_other_data(base: &mut dyn FnMut()) -> OtherDataInit {
    base();
    OtherDataInit::default()
}

/// 全体文字列表への参照を返す（シームとして渡された表をそのまま返す）。
pub fn global_string_table<'a>(table: &'a [&'a str]) -> &'a [&'a str] { table }
