//! m09: メニューピック・デストラクタ・分離・所有者ピック群。
use crate::reatk_b1_680000b::Log;

/// 0x0069b810 の入力。
#[derive(Default)]
pub struct PickMenuIn {
    pub should_pick: bool,
    pub roots_ok: bool,
    pub hits: [bool; 4],
    pub fallback: bool,
}

/// 0x0069b810: shouldPick なら4ルートを順にピックし、最初に当たった番号を
/// ウィジェットへ通知して true。当たらなければ 0069a010（seam）へ委譲する。
pub fn pick_menu_69b810(inp: &PickMenuIn, log: &mut Log) -> bool {
    if inp.should_pick && inp.roots_ok {
        for (i, hit) in inp.hits.iter().enumerate() {
            if *hit {
                log.push("sound");
                log.push(match i {
                    0 => "select_0",
                    1 => "select_1",
                    2 => "select_2",
                    _ => "select_3",
                });
                return true;
            }
        }
    }
    inp.fallback
}

/// 0x0069bb30: レース／性別メニューのデストラクタ相当。グループと対象を全て空へ戻す。
pub struct RaceSexMenu {
    pub groups: [[u32; 4]; 2],
    pub objects: [u32; 6],
}

/// 0x0069bb30: 全スロットを 0 へ戻す。
pub fn destroy_69bb30(m: &mut RaceSexMenu) {
    m.groups = [[0; 4]; 2];
    m.objects = [0; 6];
}

/// 0x0069c470 の結果。
pub struct DetachOut {
    pub g_flag: bool,
    pub completed: bool,
    pub culled: [Option<bool>; 4],
}

/// 0x0069c470: Pipboy 画面の分離。グローバルフラグを立て、active でなければ戻る。
/// 画面を隠し、モデルを親へ戻し、4ノードのカリングを設定する。
pub fn detach_69c470(active: bool, screen_present: bool, nodes: [bool; 4], log: &mut Log) -> DetachOut {
    let mut out = DetachOut { g_flag: true, completed: false, culled: [None; 4] };
    if !active {
        return out;
    }
    if screen_present {
        log.push("screen_hide");
    }
    for name in ["detach_108", "detach_model", "detach_root", "detach_scene_child", "attach_model", "set_model_transform", "world_update", "call_699dc0"] {
        log.push(name);
    }
    for i in 0..4 {
        if nodes[i] {
            out.culled[i] = Some(true);
        }
    }
    out.completed = true;
    out
}

/// 0x0069d4a0: 所有者があれば3ワードをコピーして更新を呼び、
/// 常時テール呼び出しを行う。コピーした値を返す。
pub fn holder_copy_69d4a0(has_owner: bool, words: (u32, u32, u32), log: &mut Log) -> Option<(u32, u32, u32)> {
    let copied = if has_owner {
        log.push("owner_update");
        Some(words)
    } else {
        None
    };
    log.push("tail_call");
    copied
}

/// 0x0069d820: 選択中かつ有効でピックが自分自身に当たれば処理を呼んで false、
/// それ以外は 0069a010（seam）の結果を返す。
pub fn owner_pick_69d820(selected: bool, enabled: bool, hit_self: bool, fallback: bool, log: &mut Log) -> bool {
    if selected && enabled && hit_self {
        log.push("call_69d720");
        return false;
    }
    fallback
}
