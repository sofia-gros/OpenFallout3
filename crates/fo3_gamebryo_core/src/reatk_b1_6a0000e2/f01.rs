//! 0x006a81a0: 効果の毎フレーム処理。先頭で自身の効果データを消去し、対象から
//! actor が引けて、その actor 値が 0.0 のときだけ、player 判定／プロセス通知、
//! 後処理、設定名からの新規効果生成を行う。

/// 入力は原典のフィールド／大域／callee 結果を seam として切り出したもの。
#[derive(Clone, Copy, Debug, Default)]
pub struct DispelInput {
    /// 対象リンクの有無（actor 解決の前段）。
    pub has_target: bool,
    /// 対象から解決した actor（無ければ None）。
    pub actor: Option<i32>,
    /// actor の対象値（avIndex 位置）。
    pub actor_value: f32,
    /// ランタイム大域の有無。
    pub runtime_present: bool,
    /// actor が player 大域と同一か。
    pub is_player_actor: bool,
    /// 高位プロセスの状態（プロセスが無い／型が違えば None）。
    pub process_state: Option<i32>,
    /// アイテム設定名の長さ。
    pub setting_len: i32,
    /// 生成した効果の有効判定。
    pub effect_valid: bool,
}

pub fn dispel_tick(inp: &DispelInput, mut ev: impl FnMut(String)) {
    ev("clear_effect".to_string());
    let actor = if inp.has_target { inp.actor } else { None };
    if let Some(actor_id) = actor {
        if inp.actor_value == 0.0 {
            if inp.runtime_present && inp.is_player_actor {
                ev("player:set_float:1,0".to_string());
            } else if let Some(state) = inp.process_state {
                if state != 4 {
                    ev(format!("process:notify:{actor_id},0"));
                }
            }
            ev(format!("actor:after:{actor_id}"));
            if inp.setting_len > 0 {
                ev(format!("effect:create:{actor_id}"));
                if inp.effect_valid {
                    ev("manager:add_effect".to_string());
                } else {
                    ev("effect:delete".to_string());
                }
            }
        }
    }
}
