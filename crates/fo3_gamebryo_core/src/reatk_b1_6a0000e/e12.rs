//! 0x006b4c00: ヒット効果の対象シーン選択。

/// シーンの要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneIn {
    pub id: i32,
    pub bound_radius: f32,
    pub radius_value: f32,
}

/// 対象の要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TargetIn {
    pub as_actor: bool,
    pub is_player: bool,
    pub scene: Option<SceneIn>,
    pub is_actor: bool,
    pub base_is_weapon: bool,
    pub has_process: bool,
}

/// 選択結果（出力引数の写し）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PickOut {
    pub actor_found: bool,
    pub weapon_found: bool,
    pub radius: f32,
    pub scene: Option<i32>,
}

/// 0x006b4c00: まず actor 対象なら（プレイヤー以外はリセット、プレイヤーは
/// 対象効果が自分のものでない場合のみ切替処理）、次に無効でなければ対象の
/// シーンを取り、actor なら actor_found（プレイヤーは専用シーンへ差し替え）、
/// 武器なら weapon_found とし半径が非正なら更新してから半径を計算する。
/// 無効で actor 対象なら process を refresh。結果は 2 つの出力へ同じ値を書く。
#[allow(clippy::too_many_arguments)]
pub fn pick_scene(
    disabled: bool,
    alternate: bool,
    target: Option<TargetIn>,
    player_scene: Option<i32>,
    player_active: bool,
    is_self: bool,
    mut ev: impl FnMut(String),
) -> PickOut {
    let mut out = PickOut::default();
    if let Some(t) = target {
        if t.as_actor {
            if !t.is_player {
                ev("reset_actor".to_string());
            } else if !player_active || !is_self {
                ev(format!("player_cd20:{}", !alternate));
            }
        }
    }
    if !disabled {
        if let Some(t) = target {
            let mut result = t.scene.map(|s| s.id);
            if t.is_actor {
                if t.is_player {
                    ev(format!("player_scene:{}", !alternate));
                    result = player_scene;
                }
                out.actor_found = true;
            } else if t.base_is_weapon {
                out.weapon_found = true;
                if let Some(s) = t.scene {
                    if s.bound_radius <= 0.0 {
                        ev("scene_update".to_string());
                    }
                    out.radius = s.radius_value;
                }
            }
            out.scene = result;
        }
    } else if let Some(t) = target {
        if t.is_actor && t.has_process {
            ev("proc_refresh".to_string());
        }
    }
    out
}
