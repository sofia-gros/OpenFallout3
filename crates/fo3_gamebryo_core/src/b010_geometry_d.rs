//! B010 ドラフト (続き): 草グループの構築行。
//!
//! 構築は生成シーム (オブジェクト生成・エンジン全体設定・
//! ジオメトリ初期フラグ) を注入し、フィールド代入と呼び出し順を
//! イベント列として記録する。ジオメトリの初期フラグはその
//! オブジェクト自身の構築側が決めるもので、この行の範囲では
//! 仮定せずシードとして受け取る。

use crate::b010_geometry_a::reset_grass_group;

/// 構築の入力となるモデルソース。参照類は識別トークンで表し、
/// 参照なしは `None` (ポインタの 0 / 整数の 0) に対応する。
#[derive(Clone, Debug, Default)]
pub struct GrassModelSource {
    /// 基底オブジェクトへの参照トークン (ソース先頭側の参照)。
    pub base_ref: u32,
    /// 頂点データ (グリッドバッファへ渡される元データ)。
    pub vertex_data: Vec<u32>,
    /// 頂点数。
    pub vertex_count: u32,
    /// マテリアルへの参照トークン。
    pub material_ref: u32,
    /// プロパティ参照 (高品質側)。
    pub property_ref_high: Option<u32>,
    /// プロパティ参照 (通常側)。
    pub property_ref_low: Option<u32>,
    /// 追加で取り付ける参照 (0 でない場合のみ取り付ける)。
    pub extra_ref: Option<u32>,
    /// ストランド数 (下位 16 ビット)。
    pub strand_count: u16,
    /// ストランド数フィールドの続きの 16 ビット
    /// (合計計算では 1 つの 32 ビット値として読まれる)。
    pub strand_count_high: u16,
    /// 様式 1 を使うかどうか (1 のとき様式 1)。
    pub use_style_one: u8,
    /// テクスチャフラグ (0 でないとき有効)。
    pub use_texture_flag: u8,
}

/// ジオメトリ生成シーム: 生成直後のジオメトリのフラグ類。
/// 生成側の構築で決まる値であり、この行では仮定しない。
#[derive(Clone, Copy, Debug, Default)]
pub struct GrassGeometrySeed {
    /// フラグ語 1 (ビット 2 が構築で書き換わる)。
    pub flags_a: u32,
    /// フラグ語 2 (ビット 0x2000 が構築で書き換わる)。
    pub flags_b: u32,
    /// フラグ変化時に 0 へ戻されるフィールド。
    pub field_38: i32,
}

/// 構築で記録されるイベント。
#[derive(Clone, Debug, PartialEq)]
pub enum GrassConstructEvent {
    /// ソース参照を保持フィールドへ設定。
    AssignSourceRef,
    /// 頂点添字バッファの確保 (要素数)。
    AllocateVertexIndices(usize),
    /// 線添字バッファの確保 (要素数)。
    AllocateLineIndices(usize),
    /// リセット処理の呼び出し。
    ResetGroup,
    /// 既存ルートの解放。
    ReleaseRoot,
    /// 様式 1 の生成 (基底参照トークン)。
    CreateStyleOne(u32),
    /// 様式 2 の生成 (基底参照トークン)。
    CreateStyleTwo(u32),
    /// 参照の取り付け (トークン)。
    AttachRef(u32),
    /// ジオメトリの生成。
    CreateGeometry,
    /// ジオメトリへマテリアル参照を設定 (トークン)。
    SetGeometryMaterial(u32),
    /// ジオメトリの取り付け。
    AttachGeometry,
    /// グリッドバッファの生成 (総数, 1)。
    CreateGridBuffer(i32, i32),
    /// グリッドバッファの設定 (1)。
    ConfigureGridBuffer(i32),
    /// 頂点データの転送 (0, バイト数, 0)。
    UploadVertexData(i32, i32, i32),
    /// グリッドバッファのセットアップ引数 7 個。
    SetupGridBuffer([i32; 7]),
    /// ルートのデータへバッファを設定。
    SetRootDataBuffer,
    /// ルートの確定 (0, 0)。
    FinalizeRoot(i32, i32),
    /// ノードの生成。
    CreateNode,
    /// 旧ノードの解放。
    ReleaseOldNode,
    /// ノード保持フィールドの設定と保持カウント加算。
    AssignAndRetainNode,
    /// 小さい参照オブジェクトの生成。
    CreateSmallRef,
    /// もう一方の参照オブジェクトの生成。
    CreateOtherRef,
    /// 小さい参照オブジェクトへ子参照を設定。
    SetSmallRefChild,
    /// ノードへ子参照を設定。
    SetNodeChild,
    /// ノードへルートを取り付け (1)。
    AttachRootToNode(i32),
}

/// 構築後の草グループの状態。
#[derive(Clone, Debug, Default)]
pub struct GrassGroupState {
    /// フラグタグ (引数のフラグそのもの)。
    pub flag_tag: u8,
    /// ストランド数。
    pub strand_count: u16,
    /// 寄与 (構築直後は 0)。
    pub contribution: u16,
    /// モードタグ。
    pub mode_tag: i32,
    /// バリアントタグ。
    pub variant_tag: i32,
    /// ソース参照を保持しているかどうか。
    pub has_source_ref: bool,
    /// ルートの様式 (様式 1 なら true、様式 2 なら false、無しは None)。
    pub root_style_one: Option<bool>,
    /// ジオメトリ参照を保持しているかどうか。
    pub has_geometry_ref: bool,
    /// ジオメトリのマテリアル参照。
    pub geometry_material_ref: Option<u32>,
    /// ジオメトリの親がこのグループに設定されたかどうか。
    pub geometry_parent_set: bool,
    /// ジオメトリのフラグ語 1。
    pub geometry_flags_a: u32,
    /// ジオメトリのフラグ語 2。
    pub geometry_flags_b: u32,
    /// ジオメトリのフィールド (フラグ変化時に 0)。
    pub geometry_field_38: i32,
    /// ジオメトリのフィールド (構築の最後に 2)。
    pub geometry_field_58: i32,
    /// 頂点添字バッファ。
    pub vertex_indices: Vec<u32>,
    /// 線添字バッファ (16 バイト要素を 4 成分で表す)。
    pub line_indices: Vec<[f32; 4]>,
    /// 頂点総数 (頂点数 × ストランド数の 32 ビット読み)。
    pub total_vertices: i32,
    /// ノードを保持しているかどうか。
    pub has_node: bool,
    /// ノードへ子参照が設定されたかどうか。
    pub node_child_set: bool,
    /// ノードへルートが取り付けられたかどうか。
    pub root_attached_to_node: bool,
}

/// 草グループの構築。タグとストランド数を写し、ソース参照を保持し、
/// 2 本の添字バッファを確保してリセットし、様式オブジェクトを
/// ルートに据え、プロパティと追加参照を取り付け、ジオメトリを
/// 生成してフラグ 2 語を引数とテクスチャフラグで書き換え、
/// グリッドバッファへ頂点データを送り、最後にノード側の
/// 参照つながりを作る。
#[allow(clippy::too_many_arguments)]
pub fn construct_grass_group(
    source: &GrassModelSource,
    mode: i32,
    variant: i32,
    flag: u8,
    renderer_level: i32,
    detail_flag: bool,
    geometry_seed: GrassGeometrySeed,
    shared_total: &mut u32,
) -> (GrassGroupState, Vec<GrassConstructEvent>) {
    let mut events = Vec::new();
    let mut state = GrassGroupState::default();
    state.flag_tag = flag;
    state.strand_count = source.strand_count;
    state.has_source_ref = true;
    events.push(GrassConstructEvent::AssignSourceRef);
    state.mode_tag = mode;
    state.variant_tag = variant;
    let count = source.strand_count as usize;
    state.vertex_indices = vec![0; count];
    events.push(GrassConstructEvent::AllocateVertexIndices(count));
    state.line_indices = vec![[0.0; 4]; count];
    events.push(GrassConstructEvent::AllocateLineIndices(count));
    state.contribution = 0;
    let mut contribution_wide: u32 = 0;
    let mut bounds_calls = 0_u32;
    reset_grass_group(
        &mut state.vertex_indices,
        &mut state.line_indices,
        shared_total,
        &mut contribution_wide,
        &mut || bounds_calls += 1,
    );
    let _ = bounds_calls;
    state.contribution = contribution_wide as u16;
    events.push(GrassConstructEvent::ResetGroup);
    if state.root_style_one.is_some() {
        events.push(GrassConstructEvent::ReleaseRoot);
        state.root_style_one = None;
    }
    if source.use_style_one == 1 {
        events.push(GrassConstructEvent::CreateStyleOne(source.base_ref));
        state.root_style_one = Some(true);
    } else {
        events.push(GrassConstructEvent::CreateStyleTwo(source.base_ref));
        state.root_style_one = Some(false);
    }
    let property = if renderer_level >= 2 && detail_flag {
        source.property_ref_high
    } else {
        source.property_ref_low
    };
    if let Some(property) = property {
        events.push(GrassConstructEvent::AttachRef(property));
    }
    if let Some(extra) = source.extra_ref {
        events.push(GrassConstructEvent::AttachRef(extra));
    }
    events.push(GrassConstructEvent::CreateGeometry);
    state.geometry_material_ref = Some(source.material_ref);
    events.push(GrassConstructEvent::SetGeometryMaterial(source.material_ref));
    state.geometry_parent_set = true;
    let mut flags_a = geometry_seed.flags_a;
    let mut flags_b = geometry_seed.flags_b;
    let mut field_38 = geometry_seed.field_38;
    if flag != 0 {
        if (flags_a as u8) & 4 == 0 {
            field_38 = 0;
        }
        flags_a |= 4;
    } else {
        if (flags_a as u8) & 4 != 0 {
            field_38 = 0;
        }
        flags_a &= !4;
    }
    if source.use_texture_flag != 0 {
        if flags_b & 0x2000 == 0 {
            field_38 = 0;
        }
        flags_b |= 0x2000;
    } else {
        if flags_b & 0x2000 != 0 {
            field_38 = 0;
        }
        flags_b &= !0x2000;
    }
    state.geometry_flags_a = flags_a;
    state.geometry_flags_b = flags_b;
    state.geometry_field_38 = field_38;
    events.push(GrassConstructEvent::AttachGeometry);
    state.geometry_field_58 = 2;
    state.has_geometry_ref = true;
    let strand_wide = (source.strand_count as i32) | ((source.strand_count_high as i32) << 16);
    let total = (source.vertex_count as i32).wrapping_mul(strand_wide);
    state.total_vertices = total;
    events.push(GrassConstructEvent::CreateGridBuffer(total, 1));
    events.push(GrassConstructEvent::ConfigureGridBuffer(1));
    events.push(GrassConstructEvent::UploadVertexData(
        0,
        total.wrapping_mul(4),
        0,
    ));
    events.push(GrassConstructEvent::SetupGridBuffer([
        0, 0, 0, 1, total, 4, 4,
    ]));
    events.push(GrassConstructEvent::SetRootDataBuffer);
    events.push(GrassConstructEvent::FinalizeRoot(0, 0));
    events.push(GrassConstructEvent::CreateNode);
    if state.has_node {
        events.push(GrassConstructEvent::ReleaseOldNode);
    }
    state.has_node = true;
    events.push(GrassConstructEvent::AssignAndRetainNode);
    events.push(GrassConstructEvent::CreateSmallRef);
    events.push(GrassConstructEvent::CreateOtherRef);
    events.push(GrassConstructEvent::SetSmallRefChild);
    state.node_child_set = true;
    events.push(GrassConstructEvent::SetNodeChild);
    state.root_attached_to_node = true;
    events.push(GrassConstructEvent::AttachRootToNode(1));
    (state, events)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b010_geometry_a::{destroy_grass_group, reset_grass_group, GrassDestroyEvent, GrassGroupRefs};

    #[test]
    fn reset_row_zeroes_and_marks() {
        let mut counts = vec![7_u32, 8];
        let mut blocks = vec![[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]];
        let mut shared: u32 = 100;
        let mut contribution: u32 = 30;
        let mut bounds = 0_u32;
        reset_grass_group(
            &mut counts,
            &mut blocks,
            &mut shared,
            &mut contribution,
            &mut || bounds += 1,
        );
        assert_eq!(counts, vec![0, 0]);
        assert_eq!(blocks, vec![[0.0, 0.0, -10.0, 0.0], [0.0, 0.0, -10.0, 0.0]]);
        assert_eq!(shared, 70);
        assert_eq!(contribution, 0);
        assert_eq!(bounds, 1);
    }

    #[test]
    fn destroy_row_event_order() {
        let mut refs = GrassGroupRefs {
            has_referenced: true,
            has_node: true,
            has_parent: true,
            has_aux_a: true,
            has_aux_b: true,
            has_buffer_a: true,
            has_buffer_b: true,
        };
        let events = destroy_grass_group(&mut refs);
        assert_eq!(
            events,
            vec![
                GrassDestroyEvent::InsertReferenced,
                GrassDestroyEvent::InsertIntoParent,
                GrassDestroyEvent::Reset,
                GrassDestroyEvent::FreeBufferA,
                GrassDestroyEvent::FreeBufferB,
            ]
        );
        // 親フラグはノード側の所属であり、この処理では消されない。
        assert_eq!(
            refs,
            GrassGroupRefs {
                has_parent: true,
                ..Default::default()
            }
        );
        let mut sparse = GrassGroupRefs {
            has_node: true,
            has_buffer_b: true,
            ..Default::default()
        };
        let events = destroy_grass_group(&mut sparse);
        assert_eq!(
            events,
            vec![
                GrassDestroyEvent::InsertReferenced,
                GrassDestroyEvent::Reset,
                GrassDestroyEvent::FreeBufferB,
            ]
        );
    }

    fn sample_source() -> GrassModelSource {
        GrassModelSource {
            base_ref: 11,
            vertex_data: vec![0; 8],
            vertex_count: 4,
            material_ref: 22,
            property_ref_high: Some(33),
            property_ref_low: Some(44),
            extra_ref: Some(55),
            strand_count: 3,
            strand_count_high: 0,
            use_style_one: 1,
            use_texture_flag: 1,
        }
    }

    #[test]
    fn construct_row_style_one_high_quality() {
        let source = sample_source();
        let mut shared: u32 = 9;
        let seed = GrassGeometrySeed {
            flags_a: 0,
            flags_b: 0,
            field_38: 77,
        };
        let (state, events) = construct_grass_group(&source, 5, 6, 1, 2, true, seed, &mut shared);
        assert_eq!(state.flag_tag, 1);
        assert_eq!(state.strand_count, 3);
        assert_eq!(state.mode_tag, 5);
        assert_eq!(state.variant_tag, 6);
        assert_eq!(state.contribution, 0);
        assert_eq!(state.vertex_indices, vec![0, 0, 0]);
        assert_eq!(
            state.line_indices,
            vec![[0.0, 0.0, -10.0, 0.0]; 3]
        );
        assert_eq!(shared, 9);
        assert_eq!(state.root_style_one, Some(true));
        assert_eq!(state.geometry_flags_a, 4);
        assert_eq!(state.geometry_flags_b, 0x2000);
        assert_eq!(state.geometry_field_38, 0);
        assert_eq!(state.geometry_field_58, 2);
        assert_eq!(state.geometry_material_ref, Some(22));
        assert_eq!(state.total_vertices, 12);
        assert_eq!(
            events,
            vec![
                GrassConstructEvent::AssignSourceRef,
                GrassConstructEvent::AllocateVertexIndices(3),
                GrassConstructEvent::AllocateLineIndices(3),
                GrassConstructEvent::ResetGroup,
                GrassConstructEvent::CreateStyleOne(11),
                GrassConstructEvent::AttachRef(33),
                GrassConstructEvent::AttachRef(55),
                GrassConstructEvent::CreateGeometry,
                GrassConstructEvent::SetGeometryMaterial(22),
                GrassConstructEvent::AttachGeometry,
                GrassConstructEvent::CreateGridBuffer(12, 1),
                GrassConstructEvent::ConfigureGridBuffer(1),
                GrassConstructEvent::UploadVertexData(0, 48, 0),
                GrassConstructEvent::SetupGridBuffer([0, 0, 0, 1, 12, 4, 4]),
                GrassConstructEvent::SetRootDataBuffer,
                GrassConstructEvent::FinalizeRoot(0, 0),
                GrassConstructEvent::CreateNode,
                GrassConstructEvent::AssignAndRetainNode,
                GrassConstructEvent::CreateSmallRef,
                GrassConstructEvent::CreateOtherRef,
                GrassConstructEvent::SetSmallRefChild,
                GrassConstructEvent::SetNodeChild,
                GrassConstructEvent::AttachRootToNode(1),
            ]
        );
    }

    #[test]
    fn construct_row_style_two_flag_clearing() {
        let mut source = sample_source();
        source.use_style_one = 0;
        source.use_texture_flag = 0;
        source.extra_ref = None;
        source.strand_count_high = 1;
        let mut shared: u32 = 0;
        let seed = GrassGeometrySeed {
            flags_a: 4,
            flags_b: 0x2000,
            field_38: 88,
        };
        let (state, events) = construct_grass_group(&source, 0, 0, 0, 1, true, seed, &mut shared);
        assert_eq!(state.root_style_one, Some(false));
        assert_eq!(state.geometry_flags_a, 0);
        assert_eq!(state.geometry_flags_b, 0);
        assert_eq!(state.geometry_field_38, 0);
        // 合計は頂点数 × (下位 3 | 上位 1 << 16) = 4 × 65539。
        assert_eq!(state.total_vertices, 4 * 65_539);
        assert!(events.contains(&GrassConstructEvent::AttachRef(44)));
        assert!(!events.contains(&GrassConstructEvent::AttachRef(33)));
        assert!(!events.contains(&GrassConstructEvent::AttachRef(55)));
        assert!(events.contains(&GrassConstructEvent::CreateStyleTwo(11)));
    }

    #[test]
    fn construct_row_flag_bit_already_set_keeps_field() {
        let source = sample_source();
        let mut shared: u32 = 0;
        let seed = GrassGeometrySeed {
            flags_a: 4,
            flags_b: 0x2000,
            field_38: 99,
        };
        let (state, _) = construct_grass_group(&source, 0, 0, 1, 0, false, seed, &mut shared);
        // 両ビットとも既に立っているため、フィールドは 0 に戻らない。
        assert_eq!(state.geometry_field_38, 99);
        assert_eq!(state.geometry_flags_a, 4);
        assert_eq!(state.geometry_flags_b, 0x2000);
    }
}
