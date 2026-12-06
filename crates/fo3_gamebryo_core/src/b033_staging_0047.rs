//! B033 ドラフト: 0047 台帳ブロック (クアッドノード構築の頂点
//! 計算、名前分類、骨格へのボーン付け替え)。
//!
//! クアッド構築とボーン付け替えは部分着地: 頂点/添字の計算と
//! ボーン付け替え走査が中核で、シーングラフ組み立てと警告出力は
//! 名前付きシームとして明示する。

/// クアッドの頂点数。
pub const QUAD_VERTEX_COUNT: usize = 0x70;

/// クアッド頂点表から配置頂点を計算する。各頂点の 3 成分へ
/// スケールを掛ける。色は保持色を全頂点へ複製し、添字は連番。
pub fn build_quad_vertices(
    table: &[f32],
    scale: f32,
    quad_color: [f32; 4],
) -> (Vec<[f32; 3]>, Vec<[f32; 4]>, Vec<u16>, u16) {
    let mut positions = Vec::with_capacity(QUAD_VERTEX_COUNT);
    let mut colors = Vec::with_capacity(QUAD_VERTEX_COUNT);
    let mut indices = Vec::with_capacity(QUAD_VERTEX_COUNT);
    for i in 0..QUAD_VERTEX_COUNT {
        positions.push([
            table[i * 3] * scale,
            table[i * 3 + 1] * scale,
            table[i * 3 + 2] * scale,
        ]);
        colors.push(quad_color);
        indices.push(i as u16);
    }
    (positions, colors, indices, QUAD_VERTEX_COUNT as u16)
}

/// クアッドノード構築の分岐状態。追加スロットのフラグ bit0 が
/// 立っていればフラグを落として専用ノードを作り、そうでなければ
/// 再構築 + 更新パス (シーム) を取る。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadNodeBranch {
    /// フラグあり: 専用ノード生成側
    DedicatedNode,
    /// フラグなし: 再構築側
    Rebuild,
}

/// 追加スロットのフラグから分岐を決め、フラグありの場合は
/// 対象フィールドを 0 へ戻し bit0 を落とす。
pub fn quad_node_branch(extra_flags: &mut i32, extra_field: &mut i32) -> QuadNodeBranch {
    if *extra_flags & 1 != 0 {
        *extra_field = 0;
        *extra_flags &= !1;
        QuadNodeBranch::DedicatedNode
    } else {
        QuadNodeBranch::Rebuild
    }
}

/// レコードの種別を名前で分類する。レコードが無い、または
/// フラグ 0x400 が立っていなければ -1。名前が表の 0/1/4 番に
/// 一致すれば 2、2 番は 3、3 番は 4、どれでもなければ警告
/// シームを呼んで 2。名前比較は表文字列の長さぶんの前方一致。
pub fn classify_record_by_name(
    record_flags: Option<u32>,
    name: Option<&str>,
    name_table: &[&str; 5],
    warn: &mut dyn FnMut(&str),
) -> i32 {
    let flags = match record_flags {
        Some(f) => f,
        None => return -1,
    };
    if flags & 0x400 == 0 {
        return -1;
    }
    let mut result = 2;
    let mut i = 0usize;
    while i < 5 {
        if let Some(name) = name {
            let entry = name_table[i];
            if name.len() >= entry.len() && &name[..entry.len()] == entry {
                break;
            }
        }
        i += 1;
    }
    match i {
        0 | 1 | 4 => {}
        2 => result = 3,
        3 => result = 4,
        _ => {
            if let Some(name) = name {
                warn(name);
            }
        }
    }
    result
}

/// ボーン付け替えの警告種別。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoneWarning {
    /// 名前前方一致時の警告 (骨名, 親名, ノード名)
    PrefixMatch(String, String, String),
    /// 骨が見つからない警告 (骨名, ノード名, 骨格名)
    NotFound(String, String, String),
    /// 骨名のみの警告
    NameOnly(String),
    /// 子持ちノード切り離し警告 (親名, ノード名, 骨格名)
    DetachChild(String, String, String),
}

/// スキン (ボーン列を持つジオメトリ)。
#[derive(Clone, Debug)]
pub struct SkinData {
    /// ボーン名の列 (無いボーンは None)
    pub bone_names: Vec<Option<String>>,
    /// 付け替え後のボーン対象 (骨格内 ID、解決先が無ければ骨格ルート)
    pub bone_targets: Vec<Option<u64>>,
    /// ルート親が設定されたかどうか
    pub root_parent_set: bool,
}

/// 付け替え対象ツリーのノード。
#[derive(Clone, Debug)]
pub struct AttachNode {
    /// 名前
    pub name: String,
    /// 親の名前
    pub parent_name: String,
    /// ノード種別かどうか
    pub is_node: bool,
    /// ジオメトリ種別かどうか
    pub is_geometry: bool,
    /// スキン (ジオメトリの場合)
    pub skin: Option<SkinData>,
    /// 子
    pub children: Vec<AttachNode>,
    /// 親へアタッチされたかどうか
    pub attached_to_parent: bool,
}

/// 骨格へのボーン付け替え (再帰)。スキンを持つジオメトリでは
/// 各ボーンを骨格から名前で引き、引ければ付け替え、引けなければ
/// 骨格ルートへ向け、警告条件に応じて警告を集める。親ノードが
/// あればルート親設定とアタッチを行う。ノードの子は走査し、
/// 特殊種別のときはノード子を警告つき再帰、ジオメトリでない子は
/// 子持ちなら警告して切り離し (戻り値の切り離し列へ)、そうで
/// なければ再帰する。ジオメトリ子は原典トレース上ここでは
/// 再帰しない。
#[allow(clippy::too_many_arguments)]
pub fn remap_skin_bones(
    skeleton_name: &str,
    skeleton_root: u64,
    find_bone: &dyn Fn(&str) -> Option<u64>,
    node: &mut AttachNode,
    has_parent_node: bool,
    show_warnings: bool,
    skeleton_is_special_kind: bool,
    warnings: &mut Vec<BoneWarning>,
    detached: &mut Vec<AttachNode>,
) {
    if node.is_geometry {
        if let Some(skin) = node.skin.as_mut() {
            for m in 0..skin.bone_names.len() {
                if let Some(bone_name) = skin.bone_names[m].clone() {
                    match find_bone(&bone_name) {
                        Some(found) => skin.bone_targets[m] = Some(found),
                        None => {
                            skin.bone_targets[m] = Some(skeleton_root);
                            if show_warnings {
                                if node.is_node
                                    && node
                                        .name
                                        .to_lowercase()
                                        .starts_with(&bone_name.to_lowercase())
                                {
                                    warnings.push(BoneWarning::PrefixMatch(
                                        bone_name.clone(),
                                        node.parent_name.clone(),
                                        node.name.clone(),
                                    ));
                                } else if node.is_node {
                                    warnings.push(BoneWarning::NotFound(
                                        bone_name.clone(),
                                        node.name.clone(),
                                        skeleton_name.to_string(),
                                    ));
                                } else {
                                    warnings.push(BoneWarning::NameOnly(bone_name.clone()));
                                }
                            }
                        }
                    }
                }
            }
            if has_parent_node {
                skin.root_parent_set = true;
                node.attached_to_parent = true;
            }
        }
    }
    if node.is_node {
        let mut warned = false;
        let mut i = 0;
        while i < node.children.len() {
            let child_is_node = node.children[i].is_node;
            let child_is_geometry = node.children[i].is_geometry;
            let child_child_count = node.children[i].children.len();
            if skeleton_is_special_kind && child_is_node {
                let mut child = node.children.remove(i);
                remap_skin_bones(
                    skeleton_name,
                    skeleton_root,
                    find_bone,
                    &mut child,
                    has_parent_node,
                    true,
                    skeleton_is_special_kind,
                    warnings,
                    detached,
                );
                node.children.insert(i, child);
                i += 1;
            } else if !child_is_geometry {
                if !warned && child_is_node && child_child_count > 0 {
                    warnings.push(BoneWarning::DetachChild(
                        node.parent_name.clone(),
                        node.name.clone(),
                        skeleton_name.to_string(),
                    ));
                    warned = true;
                    let child = node.children.remove(i);
                    detached.push(child);
                } else {
                    let mut child = node.children.remove(i);
                    remap_skin_bones(
                        skeleton_name,
                        skeleton_root,
                        find_bone,
                        &mut child,
                        has_parent_node,
                        show_warnings,
                        skeleton_is_special_kind,
                        warnings,
                        detached,
                    );
                    node.children.insert(i, child);
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_vertices_scaled() {
        let table: Vec<f32> = (0..QUAD_VERTEX_COUNT * 3).map(|i| i as f32).collect();
        let (pos, colors, idx, count) = build_quad_vertices(&table, 2.0, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(count, 0x70);
        assert_eq!(pos[1], [6.0, 8.0, 10.0]);
        assert_eq!(colors[5], [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(idx[0x6f], 0x6f);
        let mut flags = 1;
        let mut field = 9;
        assert_eq!(quad_node_branch(&mut flags, &mut field), QuadNodeBranch::DedicatedNode);
        assert_eq!(flags, 0);
        assert_eq!(field, 0);
    }

    #[test]
    fn classify_names() {
        let table = ["aa", "bb", "cc", "dd", "ee"];
        let mut warned = String::new();
        assert_eq!(
            classify_record_by_name(Some(0x400), Some("ccx"), &table, &mut |s| warned = s.to_string()),
            3
        );
        assert_eq!(
            classify_record_by_name(Some(0x400), Some("dd"), &table, &mut |_| {}),
            4
        );
        assert_eq!(
            classify_record_by_name(Some(0x000), Some("aa"), &table, &mut |_| {}),
            -1
        );
        assert_eq!(
            classify_record_by_name(Some(0x400), Some("zz"), &table, &mut |s| warned = s.to_string()),
            2
        );
        assert_eq!(warned, "zz");
    }

    #[test]
    fn remap_bones_found_and_missing() {
        let mut node = AttachNode {
            name: "mesh".to_string(),
            parent_name: "root".to_string(),
            is_node: false,
            is_geometry: true,
            skin: Some(SkinData {
                bone_names: vec![Some("hip".to_string()), Some("nope".to_string())],
                bone_targets: vec![None, None],
                root_parent_set: false,
            }),
            children: vec![],
            attached_to_parent: false,
        };
        let mut warnings = Vec::new();
        let mut detached = Vec::new();
        remap_skin_bones(
            "skel",
            99,
            &|name| if name == "hip" { Some(5) } else { None },
            &mut node,
            true,
            true,
            false,
            &mut warnings,
            &mut detached,
        );
        let skin = node.skin.as_ref().unwrap();
        assert_eq!(skin.bone_targets, vec![Some(5), Some(99)]);
        assert!(skin.root_parent_set);
        assert_eq!(warnings.len(), 1);
    }
}
