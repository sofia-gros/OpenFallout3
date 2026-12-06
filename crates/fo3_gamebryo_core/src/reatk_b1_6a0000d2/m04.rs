//! その4: メニュー適用、登録解除の配信、エミッタ初期化。

/// メニュー適用のアクター入力。
#[derive(Clone, Debug)]
pub struct MenuActor {
    pub has_item: bool,
}

/// メニュー適用の入力。
#[derive(Clone, Debug)]
pub struct MenuInput {
    pub has_target: bool,
    pub actor: Option<MenuActor>,
    pub global_flag: bool,
    pub amount: f32,
}

/// 0x006a79c0: 対象とアクターが解決できた場合だけアイテムを適用し、
/// 大域フラグが真なら続けてログ呼び出しを行う。
/// アイテムが無いのに大域フラグが真の場合、原典はアイテム参照が
/// 未定義動作になる（MAPPING 参照）。ここではログイベントのみ記録する。
pub fn menu_apply(inp: MenuInput, event: &mut dyn FnMut(&str)) {
    if !inp.has_target {
        return;
    }
    let actor = match &inp.actor {
        Some(a) => a,
        None => return,
    };
    if actor.has_item {
        event("apply");
    }
    if inp.global_flag {
        event("log");
    }
}

/// 配信対象オブジェクトの入力。
#[derive(Clone, Debug)]
pub struct BroadcastObject {
    pub is_target: bool,
    pub present: bool,
    pub vf100: i32,
    pub has_f8: bool,
}

/// 配信対象（ターゲット）の入力。
#[derive(Clone, Debug)]
pub struct BroadcastTarget {
    pub has_f8: bool,
}

/// 登録解除配信の入力。
#[derive(Clone, Debug)]
pub struct BroadcastInput {
    pub unk4c: i32,
    pub has_ref: bool,
    pub target: Option<BroadcastTarget>,
    pub objects: Vec<BroadcastObject>,
}

/// 0x006a7e40: 自身を消去した後、参照が未設定で対象が有効な場合だけ、
/// 全オブジェクトへ対象の登録解除を配信する。
pub fn broadcast_unregister(inp: BroadcastInput, event: &mut dyn FnMut(&str)) {
    event("clear_self");
    if inp.unk4c == 0 && inp.has_ref {
        let target = match &inp.target {
            Some(t) => t,
            None => return,
        };
        if target.has_f8 {
            event("target_clear");
            for object in inp.objects.iter() {
                if !object.is_target && object.present {
                    if object.vf100 != 0 {
                        event("attach");
                        if object.has_f8 {
                            event("obj_clear");
                        }
                    }
                }
            }
        }
    }
}

/// エミッタ初期化の入力（大域定数15個の seam を含む）。
#[derive(Clone, Debug)]
pub struct EmitterInput {
    pub position: [f32; 3],
    pub angles: [f32; 3],
    pub property_present: bool,
    pub emitter_created: bool,
    pub values: [f32; 15],
}

/// エミッタ初期化の結果。
#[derive(Clone, Debug, PartialEq)]
pub struct EmitterOut {
    pub property_created: bool,
    pub emitter: Option<[f32; 15]>,
}

/// 0x006aa9b0: 2つのノードを作り、プロパティを確保してフラグを立て、
/// 回転行列（z, x, y の順で構築）を設定し、エミッタへ定数を原典順に代入する。
pub fn emitter_setup(inp: EmitterInput, event: &mut dyn FnMut(&str)) -> EmitterOut {
    event("node_b8_create");
    event("node_b8_set_world");
    event("node_ac_create");
    event("node_ac_set_pos");
    event("property_get");
    let mut property_created = false;
    if !inp.property_present {
        event("property_create");
        event("property_attach");
        property_created = true;
    }
    event("property_flag");
    event("matrix_build");
    event("node_ac_set_rot");
    event("emitter_create");
    let mut emitter = None;
    if inp.emitter_created {
        emitter = Some(inp.values);
        event("emitter_assign");
        event("emitter_init");
    }
    EmitterOut {
        property_created,
        emitter,
    }
}
