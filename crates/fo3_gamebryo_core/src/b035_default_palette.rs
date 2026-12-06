//! 既定オブジェクトパレットの下書き。
//!
//! シーングラフを再帰走査して名前つきオブジェクトを名前マップへ
//! 集めるパレットの本体群。

use std::collections::BTreeMap;

/// パレット対象オブジェクトのモデル（アリーナ上のノード）。
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteNode {
    /// 名前（無い場合は None）。
    pub name: Option<String>,
    /// 子ノードのインデックス列。ノードでない場合は None。
    pub children: Option<Vec<usize>>,
}

/// オブジェクトパレットの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct PaletteState {
    /// 名前からオブジェクトインデックスへのマップ。
    pub map: BTreeMap<String, usize>,
    /// シーンのルートオブジェクト。
    pub scene: Option<usize>,
    /// ハッシュ容量（生成時は 37）。
    pub capacity: usize,
}

impl Default for PaletteState {
    fn default() -> Self {
        Self { map: BTreeMap::new(), scene: None, capacity: 37 }
    }
}

/// パレットへの再帰追加本体。オブジェクトまたはパレットが
/// 無ければ即座に戻る。名前があれば名前つきで追加し、ノード
/// なら子を先頭から順に再帰する。
pub fn add_object_to_palette_recursive(
    arena: &[PaletteNode],
    object: Option<usize>,
    palette: &mut PaletteState,
) {
    let idx = match object {
        None => return,
        Some(i) => i,
    };
    if let Some(name) = arena[idx].name.clone() {
        palette.map.insert(name, idx);
    }
    if let Some(children) = arena[idx].children.clone() {
        for child in children {
            add_object_to_palette_recursive(arena, Some(child), palette);
        }
    }
}

/// パレット構築本体。シーンがあるときだけマップを空にして、
/// シーンから再帰追加を行う。
pub fn build_palette(arena: &[PaletteNode], palette: &mut PaletteState) {
    if let Some(scene) = palette.scene {
        palette.map.clear();
        add_object_to_palette_recursive(arena, Some(scene), palette);
    }
}

/// 複製処理本体。基底複製フックの後、複製マップ引きフックで
/// シーンと各登録オブジェクトの複製先を引き、名前つきで複製先
/// パレットへ追加する（部分着地：複製マップは名前つきシーム）。
pub fn process_clone_palette(
    arena: &[PaletteNode],
    source: &PaletteState,
    dest: &mut PaletteState,
    base_clone: &mut dyn FnMut(),
    clone_of: &mut dyn FnMut(usize) -> Option<usize>,
) {
    base_clone();
    if source.scene.is_some() {
        dest.scene = clone_of(source.scene.unwrap());
    }
    for (name, &obj) in source.map.iter() {
        if name.is_empty() {
            continue;
        }
        if let Some(cloned) = clone_of(obj) {
            let _ = arena;
            dest.map.insert(name.clone(), cloned);
        }
    }
}

/// 等値判定本体。基底等値でなければ false。登録数が違い、
/// 自分のキーのいずれかが相手に無ければ false。全てあれば true。
pub fn palette_is_equal(
    base_equal: bool,
    state: &PaletteState,
    other: &PaletteState,
) -> bool {
    if !base_equal {
        return false;
    }
    if state.map.len() != other.map.len() {
        return false;
    }
    for key in state.map.keys() {
        if !other.map.contains_key(key) {
            return false;
        }
    }
    true
}

/// パレット生成本体。容量 37・登録数 0 で初期化し、初期化フック
/// へシーン引数を渡した状態を返す。
pub fn create_palette(argument: Option<usize>, init: &mut dyn FnMut(&mut PaletteState)) -> PaletteState {
    let mut palette = PaletteState::default();
    palette.capacity = 37;
    init(&mut palette);
    palette.scene = argument;
    palette
}

/// 名前変更を伴う複製処理本体。基底複製フックの後、各登録に
/// ついてキーとオブジェクト名が異なれば変更表へ記録し、変更表
/// の各件について新しい名前で登録し直して古いキーを消す
/// （部分着地：基底複製は名前つきシーム）。
pub fn process_clone_palette_rename(
    arena: &[PaletteNode],
    palette: &mut PaletteState,
    base_clone: &mut dyn FnMut(),
) {
    base_clone();
    let mut changes: Vec<(String, String)> = Vec::new();
    for (key, &obj) in palette.map.iter() {
        if let Some(name) = arena[obj].name.clone() {
            if name != *key {
                changes.push((key.clone(), name));
            }
        }
    }
    for (old_key, new_name) in changes {
        if let Some(obj) = palette.map.remove(&old_key) {
            palette.map.insert(new_name, obj);
        }
    }
}

/// 閲覧文字列書き出し本体。基底書き出しフック、型名文字列の
/// 追加、シーン名（無ければ UNKNOWN）の書式化追加、登録が
/// あれば各キーの追加の順に進む。
pub fn palette_get_viewer_strings(
    palette: &PaletteState,
    arena: &[PaletteNode],
    strings: &mut Vec<String>,
    base_write: &mut dyn FnMut(&mut Vec<String>),
    type_name: String,
) {
    base_write(strings);
    strings.push(type_name);
    let scene_name = palette
        .scene
        .and_then(|i| arena[i].name.clone())
        .unwrap_or_else(|| "UNKNOWN".to_string());
    strings.push(format!("m_pkScene = {}", scene_name));
    if !palette.map.is_empty() {
        for key in palette.map.keys() {
            strings.push(key.clone());
        }
    }
}

/// 粒子エミッタ生成本体の初期値。形状エミッタ列は最大 1・伸長 2、
/// 種別列は最大 0・伸長 1、初期速度種別と放射種別は 0、放射点は
/// 原点で初期化される。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleEmitterInit {
    /// 形状エミッタ列の最大数。
    pub geometry_emitters_max: u32,
    /// 形状エミッタ列の伸長量。
    pub geometry_emitters_grow: u32,
    /// エミッタ種別列の最大数。
    pub emitter_types_max: u32,
    /// エミッタ種別列の伸長量。
    pub emitter_types_grow: u32,
    /// 初期速度種別。
    pub init_velocity_type: u32,
    /// 放射種別。
    pub emission_type: u32,
    /// 放射点。
    pub emitter_point: [f32; 3],
}

/// 粒子エミッタ生成本体。初期値をそのまま返す。
pub fn particle_emitter_init() -> ParticleEmitterInit {
    ParticleEmitterInit {
        geometry_emitters_max: 1,
        geometry_emitters_grow: 2,
        emitter_types_max: 0,
        emitter_types_grow: 1,
        init_velocity_type: 0,
        emission_type: 0,
        emitter_point: [0.0; 3],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Vec<PaletteNode> {
        vec![
            PaletteNode { name: Some("root".into()), children: Some(vec![1, 2]) },
            PaletteNode { name: Some("a".into()), children: None },
            PaletteNode { name: None, children: Some(vec![3]) },
            PaletteNode { name: Some("c".into()), children: None },
        ]
    }

    #[test]
    fn recursive_add_collects_named_objects() {
        let a = arena();
        let mut p = PaletteState::default();
        add_object_to_palette_recursive(&a, Some(0), &mut p);
        assert_eq!(p.map.len(), 3);
        assert_eq!(p.map["root"], 0);
        assert_eq!(p.map["a"], 1);
        assert_eq!(p.map["c"], 3);
        add_object_to_palette_recursive(&a, None, &mut p);
        assert_eq!(p.map.len(), 3);
    }

    #[test]
    fn build_palette_clears_then_collects() {
        let a = arena();
        let mut p = PaletteState { scene: Some(0), ..Default::default() };
        p.map.insert("stale".into(), 99);
        build_palette(&a, &mut p);
        assert!(!p.map.contains_key("stale"));
        assert_eq!(p.map.len(), 3);
    }

    #[test]
    fn rename_pass_rekeys_changed_entries() {
        let a = arena();
        let mut p = PaletteState::default();
        p.map.insert("old".into(), 1);
        process_clone_palette_rename(&a, &mut p, &mut || {});
        assert!(!p.map.contains_key("old"));
        assert_eq!(p.map["a"], 1);
    }

    #[test]
    fn emitter_init_values() {
        let e = particle_emitter_init();
        assert_eq!((e.geometry_emitters_max, e.geometry_emitters_grow), (1, 2));
        assert_eq!((e.emitter_types_max, e.emitter_types_grow), (0, 1));
        assert_eq!(e.emitter_point, [0.0; 3]);
    }
}
