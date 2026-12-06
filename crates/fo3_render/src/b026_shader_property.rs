//! B026 ドラフト: シェーダプロパティ更新と材質プロパティ複製。
//!
//! 判定とフラグ計算はトレース通り、実体操作は名前つきシーム。

/// シェーダの種別判定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderKind {
    /// 種別 A。
    A,
    /// 種別 B。
    B,
    /// 種別 C。
    C,
    /// その他。
    Other,
}

/// シェーダプロパティ更新の対象状態。
#[derive(Debug, Clone, Default)]
pub struct ShaderPropertyState {
    /// プロパティがあるか。
    pub has_property: bool,
    /// プロパティの内部インデックスが有効 (-1 でない) か。
    pub property_index_valid: bool,
    /// シェーダ ID があるか。
    pub has_shader_id: bool,
    /// フラグ (オフセット 0x38)。
    pub flags38: i32,
    /// オブジェクト名。
    pub name: String,
}

/// シェーダプロパティ更新の結果。
#[derive(Debug, Clone, PartialEq)]
pub enum ShaderPropertyOutcome {
    /// プロパティが無くエラーメッセージが作られた。
    ErrorMessage(String),
    /// シェーダ ID が無くプロパティが外された。
    RemovedNoShader,
    /// 更新され、レンダラ適用が行われたか。
    Updated { renderer_applied: bool },
}

/// シェーダプロパティ更新 (部分着地: 判定とフラグ計算はトレース通り、
/// プロパティ差し替え・シェーダ検索・レンダラ適用はシーム)。
///
/// 順序: プロパティが無ければエラーメッセージ。差し替えシームが新
/// プロパティを返せば付け替える。シェーダ ID が無ければ外して戻る。
/// シェーダ種別 A/B/C を判定し、a3 へ (B か、A と B の相違か、
/// オブジェクトフラグ) を OR する。フラグは元値 | 0x33 を基に
/// C なら 4、(引数フラグか C) なら 8 を立てる。a3 が偽なら
/// レンダラ適用シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn update_shader_property(
    state: &mut ShaderPropertyState,
    flag8_arg: bool,
    a3: bool,
    mut replace_property: impl FnMut() -> bool,
    mut shader_kind: impl FnMut() -> ShaderKind,
    mut object_flag30: impl FnMut() -> bool,
    mut shader_param: impl FnMut() -> u32,
    mut renderer_apply: impl FnMut(u32, u32, u32),
) -> ShaderPropertyOutcome {
    if !state.has_property || !state.property_index_valid {
        return ShaderPropertyOutcome::ErrorMessage(format!(
            "ERROR: {} does not have a shader property. ",
            state.name
        ));
    }
    let _ = replace_property();
    if !state.has_shader_id {
        state.has_property = false;
        return ShaderPropertyOutcome::RemovedNoShader;
    }
    let kind = shader_kind();
    let is_a = kind == ShaderKind::A;
    let is_b = kind == ShaderKind::B;
    let is_c = kind == ShaderKind::C;
    let mut a3 = a3;
    a3 |= is_b || (is_a != is_b) || object_flag30();
    let flags = state.flags38 | 0x33;
    state.flags38 = (if is_c { 4 } else { 0 }) | (if flag8_arg || is_c { 8 } else { 0 }) | flags;
    if !a3 {
        renderer_apply(0x12, 4, shader_param());
        return ShaderPropertyOutcome::Updated { renderer_applied: true };
    }
    ShaderPropertyOutcome::Updated { renderer_applied: false }
}

/// 色 (3 成分)。
pub type Color3 = [f32; 3];

/// 材質データ。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialData {
    /// コントローラを持つか (持つ場合は複製せず同一物を使う)。
    pub has_controller: bool,
    /// 色 1。
    pub color1: Color3,
    /// 色 2。
    pub color2: Color3,
    /// 色 2 の上書き (あれば優先)。
    pub color_override: Option<Color3>,
    /// 値 0x40。
    pub value40: f32,
    /// 値 0x38。
    pub value38: f32,
    /// 値 0x3c。
    pub value3c: f32,
}

/// 材質を持つ歩行ツリーのノード。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialWalker {
    /// 材質 (あれば)。
    pub material: Option<MaterialData>,
    /// 子ノード列。
    pub children: Vec<MaterialWalker>,
}

/// 材質プロパティを再帰的に複製する: 材質があれば一度外し、
/// コントローラ持ちなら同一物を、そうでなければ色 1・色 2
/// (上書き優先) と 3 つの値をコピーした新規材質を付け直す。
/// その後、子ノード列を順に再帰する。
pub fn copy_material_property_recursive(node: &mut MaterialWalker) {
    if let Some(source) = node.material.take() {
        let dest = if source.has_controller {
            source.clone()
        } else {
            MaterialData {
                has_controller: false,
                color1: source.color1,
                color2: source.color_override.unwrap_or(source.color2),
                color_override: source.color_override,
                value40: source.value40,
                value38: source.value38,
                value3c: source.value3c,
            }
        };
        node.material = Some(dest);
    }
    for child in node.children.iter_mut() {
        copy_material_property_recursive(child);
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shader_property_flags_computation() {
        let mut state = ShaderPropertyState {
            has_property: true,
            property_index_valid: true,
            has_shader_id: true,
            flags38: 0,
            name: "obj".to_string(),
        };
        let mut applied: Option<(u32, u32, u32)> = None;
        let out = update_shader_property(
            &mut state,
            false,
            false,
            || false,
            || ShaderKind::C,
            || false,
            || 42,
            |a, b, c| applied = Some((a, b, c)),
        );
        // 種別 C: a3 = false||false||false で偽 → レンダラ適用される。
        // フラグ = (0 | 0x33) | 4 (C) | 8 (C) = 0x3f。
        assert_eq!(state.flags38, 0x3f);
        assert_eq!(applied, Some((0x12, 4, 42)));
        assert_eq!(out, ShaderPropertyOutcome::Updated { renderer_applied: true });
    }

    #[test]
    fn material_copy_prefers_override() {
        let mut node = MaterialWalker {
            material: Some(MaterialData {
                has_controller: false,
                color1: [1.0, 0.0, 0.0],
                color2: [0.0, 1.0, 0.0],
                color_override: Some([0.0, 0.0, 1.0]),
                value40: 1.0,
                value38: 2.0,
                value3c: 3.0,
            }),
            children: vec![],
        };
        copy_material_property_recursive(&mut node);
        let m = node.material.expect("material");
        assert_eq!(m.color2, [0.0, 0.0, 1.0]);
        assert_eq!(m.value38, 2.0);
    }
}
