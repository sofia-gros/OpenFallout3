//! 影まわりの小物群。
//!
//! シェーダプロパティ参照の消去、フェンス確保、影光源の破棄手順を、
//! 条件評価と代入の順序を保って記述する。実体の生成・解放は
//! 名前付きシーム（クロージャ引数）として分離する。

use crate::b055_shadow_light::is_shader_prop_in_range;

/// シェーダプロパティ。種別値と参照先スロットを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderProperty {
    /// プロパティ種別値。
    pub type_value: u32,
    /// 参照先オブジェクト。消去されると `None`。
    pub referenced_object: Option<usize>,
}

/// リスト項目。プロパティへの添字を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderItem {
    /// プロパティの添字。
    pub property: Option<usize>,
}

/// リストの 1 ノード。次ノードと項目への添字を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShaderListNode {
    /// 次ノードの添字。
    pub next: Option<usize>,
    /// 項目の添字。
    pub item: Option<usize>,
}

/// シェーダプロパティ参照の消去。
/// リストを先頭からたどり、各ノードは次へ進めてから項目を処理する。
/// 項目のプロパティ種別が 1 から 11 の範囲内なら、その参照先を消す。
/// 最後にリスト先頭を空にする。
pub fn clear_shader_prop_refs(
    nodes: &[ShaderListNode],
    items: &[ShaderItem],
    properties: &mut [ShaderProperty],
    head: &mut Option<usize>,
) {
    let mut node = *head;
    while let Some(index) = node {
        let current = nodes[index];
        node = current.next;
        if let Some(item_index) = current.item {
            if let Some(property_index) = items[item_index].property {
                let property = &mut properties[property_index];
                if is_shader_prop_in_range(property.type_value) {
                    property.referenced_object = None;
                }
            }
        }
    }
    *head = None;
}

/// フェンス保持側の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FenceState {
    /// 既存フェンスの識別子。
    pub fence: Option<usize>,
    /// 登録先リスト先頭の語（登録で更新されうる）。
    pub list_head_word: i32,
    /// 複写先の語。
    pub copied_word: i32,
}

/// フェンス確保。既存フェンスが無ければ生成して名前を付ける。
/// その後フェンスを登録先リストへ登録し、リスト先頭の語を
/// 複写先へそのまま写す。
pub fn ensure_fence(
    state: &mut FenceState,
    create: impl FnOnce() -> usize,
    set_name: impl FnOnce(usize, &str),
    register: impl FnOnce(&mut i32, usize),
) {
    if state.fence.is_none() {
        let created = create();
        set_name(created, "fence");
        state.fence = Some(created);
    }
    let fence = state.fence.unwrap_or(0);
    register(&mut state.list_head_word, fence);
    state.copied_word = state.list_head_word;
}

/// 単純配列の状態。バッファ・格納域・要素数を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimpleArrayState {
    /// バッファの識別子。
    pub buffer: Option<usize>,
    /// 格納域の値。
    pub storage: usize,
    /// 要素数。
    pub size: i32,
}

/// 影光源の破棄対象の状態。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShadowLightTeardownState {
    /// 影テクスチャ。
    pub shadow_texture: Option<usize>,
    /// メニュー光。
    pub menu_light: Option<usize>,
    /// 描画済みテクスチャ。
    pub light_rendered_texture: Option<usize>,
    /// 有効状態。
    pub enabled_state: u16,
    /// シーンオブジェクト。
    pub scene_object: Option<usize>,
    /// カメラ。
    pub camera: Option<usize>,
    /// 光源ノード。
    pub light_node: Option<usize>,
    /// 影シェーダ蓄積器。
    pub shadow_shader_accumulator: Option<usize>,
    /// 影データ。
    pub shadow_data: Option<usize>,
    /// 影形状。
    pub shadow_geometry: Option<usize>,
    /// マルチバウンドノード配列。
    pub multi_bound_nodes: SimpleArrayState,
    /// 影光データ配列 1。
    pub shadow_light_data1: SimpleArrayState,
    /// 影光データ配列 2。
    pub shadow_light_data2: SimpleArrayState,
}

/// 配列のバッファがあれば解放し、3 フィールドを初期値へ戻す。
fn free_array(array: &mut SimpleArrayState, free_buffer: &mut impl FnMut(usize)) {
    if let Some(buffer) = array.buffer.take() {
        free_buffer(buffer);
        array.storage = 0;
        array.size = 0;
    }
}

/// 影光源の破棄。基底側の後片付けを先に行い、次に各フィールドを
/// 定められた順序で消去する。描画済みテクスチャは消去前に
/// テクスチャ管理側へ返却する。最後に 3 つの配列を順に解放する。
pub fn teardown_shadow_light(
    state: &mut ShadowLightTeardownState,
    base_cleanup: impl FnOnce(),
    release_rendered_texture: impl FnOnce(usize),
    mut free_buffer: impl FnMut(usize),
) {
    base_cleanup();
    state.shadow_texture = None;
    state.menu_light = None;
    if let Some(texture) = state.light_rendered_texture {
        release_rendered_texture(texture);
    }
    state.light_rendered_texture = None;
    state.enabled_state = 0;
    state.scene_object = None;
    state.camera = None;
    state.light_node = None;
    state.shadow_shader_accumulator = None;
    state.shadow_data = None;
    state.shadow_geometry = None;
    free_array(&mut state.multi_bound_nodes, &mut free_buffer);
    free_array(&mut state.shadow_light_data1, &mut free_buffer);
    free_array(&mut state.shadow_light_data2, &mut free_buffer);
}
