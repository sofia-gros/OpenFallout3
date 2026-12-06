//! d07: 0x00473c50, 0x00466b80 の下書き。
//! 未同定の呼び出し先・全域値は named seam（トレイト／引数）として差し込む。

// ---------- 0x00473c50: 顔生成パーツの接続 ----------

/// プレイヤー全域のトークン。
pub const PLAYER_TOKEN: usize = 0x0107_a104;
/// 名前書式のトークン。
pub const FMT_NAME: usize = 0x00db_feb4;

/// 親フォーム情報。
#[derive(Clone, Debug)]
pub struct ParentInfo {
    /// エディタ ID。
    pub editor_id: String,
    /// フォーム ID。
    pub form_id: u32,
}

/// 装着オブジェクト。
#[derive(Clone, Debug, Default)]
pub struct BipedObject {
    /// 親フォーム。
    pub parent: Option<ParentInfo>,
    /// アニメーション有無。
    pub has_animation: bool,
    /// 接続済みシーンオブジェクト。
    pub scene_object: Option<usize>,
}

/// 骨スロット。
#[derive(Clone, Copy, Debug)]
pub struct BoneSlot {
    /// 親ノード。
    pub parent: Option<usize>,
}

/// 保持者の状態。
#[derive(Clone, Debug)]
pub struct Holder {
    /// 行為者トークン。
    pub actor: Option<usize>,
    /// ルートノード。
    pub root: usize,
    /// 自身のトークン。
    pub self_token: usize,
    /// 装着オブジェクト列。
    pub objects: Vec<BipedObject>,
    /// 骨スロット列。
    pub bones: Vec<BoneSlot>,
}

/// 0x00473c50 が使う外部呼び出しの seam 群。
pub trait FaceSeams {
    /// プレイヤー判定（保持者に対して）。
    fn player_check(&mut self, holder: usize) -> bool;
    /// 骨インデックス表の引き。
    fn bone_index(&mut self, ae: i32) -> usize;
    /// パーツの複製。
    fn clone_part(&mut self, node: usize, ae: i32, first_person: bool, pipboy: bool, face: usize) -> Option<usize>;
    /// 接続処理（複製失敗時のフォールバック）。
    fn attach(&mut self, root: usize, node: usize, holder: usize, ae: i32, face: usize);
    /// 装着部位名の表引き。
    fn biped_name(&mut self, ae: i32) -> String;
    /// 名前の書式化。
    fn format_name(&mut self, fmt: usize, name: &str, editor: &str, form_id: u32) -> String;
    /// 名前の設定。
    fn set_name(&mut self, node: usize, name: &str);
    /// 参照付帯情報の適用。
    fn apply_extra(&mut self, node: usize, clone: usize, ae: i32, actor: Option<usize>);
    /// シーンノード判定。
    fn is_scene_node(&mut self, node: usize) -> bool;
    /// 親ノードの取得。
    fn node_parent(&mut self, node: usize) -> Option<usize>;
    /// オブジェクトの追加。
    fn add_object(&mut self, parent: usize, child: usize, flag: bool);
    /// 行為者の簡易3D取得。
    fn actor_3d_simple(&mut self, actor: usize) -> Option<usize>;
    /// ワールド更新。
    fn update_world(&mut self, node: usize);
}

/// 0x00473c50: 顔生成モデルとノードからパーツを複製して接続し、名前付けと
/// 骨への追加を行い、最後に行為者の簡易3Dを更新する。
/// プレイヤー判定 seam は原典どおり2回呼ばれる（1回目の結果は未使用）。
/// 親フォーム不在時の名前付けは原典ではヌル参照（未定義動作）のため、
/// ここでは名前付けを省く（記録のみ）。
pub fn attach_face_part(
    holder: &mut Holder,
    face: Option<usize>,
    node: Option<usize>,
    ae: i32,
    seams: &mut dyn FaceSeams,
) {
    if let (Some(face), Some(node)) = (face, node) {
        let bone_index = seams.bone_index(ae);
        if holder.actor == Some(PLAYER_TOKEN) && seams.player_check(holder.self_token) {
            // 結果は原典でも未使用（呼び出しのみ踏襲）。
        }
        let clone_node = node;
        let pipboy = holder.objects.get(6).and_then(|o| o.parent.as_ref()).is_some();
        let first_person = holder.actor == Some(PLAYER_TOKEN) && seams.player_check(holder.self_token);
        let mut part = seams.clone_part(clone_node, ae, first_person, pipboy, face);
        if part.is_none() {
            part = Some(clone_node);
            seams.attach(holder.root, clone_node, holder.self_token, ae, face);
        }
        if let Some(part_node) = part {
            let (parent_info, has_anim) = match holder.objects.get(ae as usize) {
                Some(o) => (o.parent.clone(), o.has_animation),
                None => (None, false),
            };
            if let Some(parent) = &parent_info {
                let base = seams.biped_name(ae);
                let name = seams.format_name(FMT_NAME, &base, &parent.editor_id, parent.form_id);
                seams.set_name(part_node, &name);
            }
            seams.apply_extra(node, clone_node, ae, holder.actor);
            if !has_anim && seams.is_scene_node(part_node) {
                let bone_parent = holder.bones.get(bone_index).and_then(|b| b.parent);
                if let Some(bp) = bone_parent {
                    seams.add_object(bp, part_node, true);
                } else if seams.node_parent(part_node).is_some() {
                    seams.add_object(holder.root, part_node, true);
                }
            }
            if let Some(obj) = holder.objects.get_mut(ae as usize) {
                obj.scene_object = Some(part_node);
            }
        }
    }
    if let Some(actor) = holder.actor {
        if let Some(n) = seams.actor_3d_simple(actor) {
            seams.update_world(n);
        }
    }
}

