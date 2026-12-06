//! 0x006bacb0 / 0x006a6120: 召喚配置と参照リンク。

/// 0x006bacb0: 対象 actor が無ければ何もしない。フォームが対象種別でなければ
/// 名前付きでエラーログ。配置できれば、actor なら保持フィールドへ記録し
/// 位置設定→無効化解除→3D更新→リンク→process フラグ設定、
/// actor でなければ名前付きエラーログとフラグ呼び出し。
pub fn summon(
    saved: &mut Option<i32>,
    has_actor: bool,
    form_is_bound: bool,
    placed: Option<(i32, bool)>,
    name: &str,
    actor_name: &str,
    mut ev: impl FnMut(String),
) {
    if !has_actor {
        return;
    }
    if !form_is_bound {
        ev(format!("log:badform:{}", name));
        return;
    }
    if let Some((ref_id, is_actor)) = placed {
        ev("place".to_string());
        if is_actor {
            *saved = Some(ref_id);
            ev("set_pos".to_string());
            ev("set_disabled:0".to_string());
            ev("update3d".to_string());
            ev("link".to_string());
            ev("proc_set:1".to_string());
        } else {
            ev(format!("log:notactor:{}", actor_name));
            ev("flag68e0:1".to_string());
        }
    }
}

/// 0x006a6120: 大域値を添えて slot450(相手, 値)→第一オブジェクト側ターゲットの
/// slot520(相手)→slot39c(1, 100, 0)→相手がプレイヤーでなければ相手側 slot278。
pub fn link_refs(second_is_player: bool, global_value: f32, mut ev: impl FnMut(String)) {
    ev(format!("slot450:{}", global_value));
    ev("slot520".to_string());
    ev("slot39c:1:100:0".to_string());
    if !second_is_player {
        ev("slot278".to_string());
    }
}
