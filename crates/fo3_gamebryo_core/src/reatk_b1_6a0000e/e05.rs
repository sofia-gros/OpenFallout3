//! 0x006b2bd0: ヒット効果モデルの読み込みと再生開始。

/// 所有者の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitState {
    pub first_time: f32,
    pub was_playing: bool,
    pub third_person: bool,
}

/// 読み込み結果の要約。
/// model_seq: None=モデルなし、Some(None)=管理なし、Some(Some(b))=専用シーケンスの有無。
/// retained_seq: 保持モデルについて同じ形。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitWorld {
    pub model_seq: Option<Option<bool>>,
    pub retained: Option<i32>,
    pub retained_seq: Option<Option<bool>>,
}

/// 0x006b2bd0: 効果があれば経過時間と再生状態を取り込む。対象ノードがあり、
/// ファイル名が非空なら、モデルを読み込んで専用シーケンスの存在を確認し
/// （管理があるのにシーケンスが無ければ false）、保持用モデルを取得・解放し、
/// 保持できれば装着→後処理→時刻 0 からの更新→管理側で時刻リセット・再生・
/// フラグ設定を行い、開始時刻が正ならシーケンスをその位置へ進めて true。
#[allow(clippy::too_many_arguments)]
pub fn start_hit_effect(
    st: &mut HitState,
    effect: Option<(f32, u32)>,
    target_has_node: Option<bool>,
    is_player_target: bool,
    player_third: bool,
    filename: Option<&str>,
    timestamp_ms: u32,
    world: &HitWorld,
    mut ev: impl FnMut(String),
) -> bool {
    if let Some((age, setting_flags)) = effect {
        st.first_time = age;
        st.was_playing = setting_flags & 0x400 == 0;
    }
    if let Some(has_node) = target_has_node {
        if has_node {
            if is_player_target {
                st.third_person = player_third;
            }
            if let Some(name) = filename {
                if !name.is_empty() {
                    ev(format!("load_model:{}", name));
                    if let Some(Some(seq_exists)) = world.model_seq {
                        if !seq_exists {
                            return false;
                        }
                    }
                    ev(format!("retain:{}", name));
                    ev(format!("release:{}", name));
                    if world.retained.is_some() && has_node {
                        ev("attach".to_string());
                        ev("post_attach".to_string());
                        let time = ((timestamp_ms as f32) as f64 / 1000.0) as f32;
                        ev(format!("update:{}", time));
                        if let Some(Some(true)) = world.retained_seq {
                            ev("mgr:time0".to_string());
                            ev("mgr:play".to_string());
                            ev("mgr:flags8".to_string());
                            if st.first_time > 0.0 {
                                ev(format!("seq:seek:{}", st.first_time));
                            }
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}
