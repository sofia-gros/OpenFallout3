//! リップシンク駆動 (Step 18): 発話中アクターの顔重みを毎フレーム供給する。
//!
//! 原典の仕組み (バイナリ + 実データで確定済み):
//! - 台詞 (INFO 応答) のボイスファイルと同名の `.lip` が音素/汎用チャンネルの
//!   30 fps トラックを持つ (ローダ `FUN_0048c130` / 解析 `FUN_0048be80`)。
//! - 台詞開始時、原典は表全体を顔オブジェクトへ適用する (`FUN_0048bd00`:
//!   フレーム毎に音素バッファ 0x40 バイトと汎用バッファ 0x44 バイトを
//!   scale 1/30 で適用) — 顔側はそれを音声時刻で再生する。
//! - チャンネルの意味は exe の名前表で確定: 音素 16 は @0xF65AA0、
//!   汎用 17 は @0xF65A58 (内 [14..16] = HeadPitch/Roll/Yaw は頭ボーン回転)。
//!
//! 本モジュールはその供給側: [`SoundEngine`] の公開状態
//! (`current_lip_frame` — 音声時刻でサンプル済みの現在フレーム) を読み、
//! FaceGen 評価器 (`fo3_render::tri`) の重み一式へ変換する。音声エンジン
//! 本体には触らない (読み取りのみ)。
//!
//! ジオメトリへの最終適用 (シーン構築時の TRI 保持とバインド頂点の
//! 毎フレーム再評価) はシーム S18-LIP-GEOM として SEAMS.md に登録済み。
//! ここで供給する重みは `RenderActorInstance::face_weights` に保持され、
//! 適用側の接続を待つ。

use fo3_esm::FormId;
use fo3_render::FaceMorphWeights;

use crate::sound::SoundEngine;

/// 話者の現在の顔アニメーション重み (.lip 由来)。
/// 発話中でない、または台詞に .lip が無い場合は `None`。
pub fn current_face_weights(sound: &SoundEngine, speaker: FormId) -> Option<FaceMorphWeights> {
    sound
        .current_lip_frame(speaker)
        .map(|frame| FaceMorphWeights::from_lip_frame(&frame))
}

/// .lip 汎用チャンネル [14..16] = 頭部回転チャンネル (HeadPitch/Roll/Yaw、
/// exe 名前表 @0xF65A58) の現在値 (生値)。
///
/// 原典ローダは読み込み時にこの 3 チャンネルへ実行時定数 (exe VA
/// 0x0106eac8/ead4/eae0、BSS で静的値を持たない) を乗算する。本ポートの
/// パーサは生値を保持するため (Phase 11a の台帳済みシーム)、ここで返す
/// のも生値であり、頭ボーンへの角度適用はその定数の同定待ち
/// (シーム S18-LIP-HEADROT)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LipHeadChannels {
    /// HeadPitch (generic[14]) の生値。
    pub pitch: f32,
    /// HeadRoll (generic[15]) の生値。
    pub roll: f32,
    /// HeadYaw (generic[16]) の生値。
    pub yaw: f32,
}

/// 話者の現在の頭部回転チャンネル (生値)。発話中でなければ `None`。
pub fn current_head_channels(sound: &SoundEngine, speaker: FormId) -> Option<LipHeadChannels> {
    sound.current_lip_frame(speaker).map(|frame| LipHeadChannels {
        pitch: frame.generic[14],
        roll: frame.generic[15],
        yaw: frame.generic[16],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::Subtitle;
    use fo3_render::{LipFrame, LipSync};

    const SPEAKER: FormId = FormId(0x1234);

    fn engine_with_line(elapsed: f32) -> SoundEngine {
        // 2 フレームの合成 .lip: phoneme[0] が 0 → 1、generic[14] は 0.3 固定
        let mut f0 = LipFrame::ZERO;
        f0.generic[14] = 0.3;
        let mut f1 = LipFrame::ZERO;
        f1.phonemes[0] = 1.0;
        f1.generic[14] = 0.3;
        let lip = LipSync { start_offset_frames: 0, frames: vec![f0, f1] };
        let mut engine = SoundEngine::new();
        engine.active_subtitles.insert(
            SPEAKER,
            (
                Subtitle {
                    form_id: FormId(0x99),
                    speaker: "Test".to_string(),
                    text: "line".to_string(),
                    remaining: 10.0,
                    on_complete_script: None,
                    topic: None,
                    lip: Some(lip),
                    elapsed,
                },
                None,
            ),
        );
        engine
    }

    #[test]
    fn weights_track_the_sampled_frame() {
        // t=0 → フレーム 0 (Aah 0)
        let engine = engine_with_line(0.0);
        let w = current_face_weights(&engine, SPEAKER).unwrap();
        assert_eq!(w.phonemes[0], 0.0);
        // t=1/60 → フレーム 0/1 の中間 (Aah 0.5)
        let engine = engine_with_line(1.0 / 60.0);
        let w = current_face_weights(&engine, SPEAKER).unwrap();
        assert!((w.phonemes[0] - 0.5).abs() < 1e-6);
        // t=1/30 → フレーム 1 (Aah 1)
        let engine = engine_with_line(1.0 / 30.0);
        let w = current_face_weights(&engine, SPEAKER).unwrap();
        assert_eq!(w.phonemes[0], 1.0);
        // モディファイア側にも generic がそのまま載る
        assert_eq!(w.modifiers[14], 0.3);
    }

    #[test]
    fn no_line_or_no_lip_yields_none() {
        let engine = SoundEngine::new();
        assert!(current_face_weights(&engine, SPEAKER).is_none());
        assert!(current_head_channels(&engine, SPEAKER).is_none());

        // 字幕はあるが .lip が無い台詞
        let mut engine = SoundEngine::new();
        engine.active_subtitles.insert(
            SPEAKER,
            (
                Subtitle {
                    form_id: FormId(0x99),
                    speaker: "Test".to_string(),
                    text: "line".to_string(),
                    remaining: 10.0,
                    on_complete_script: None,
                    topic: None,
                    lip: None,
                    elapsed: 0.0,
                },
                None,
            ),
        );
        assert!(current_face_weights(&engine, SPEAKER).is_none());
    }

    #[test]
    fn head_channels_read_generic_tail() {
        let engine = engine_with_line(0.0);
        let ch = current_head_channels(&engine, SPEAKER).unwrap();
        assert_eq!(ch.pitch, 0.3);
        assert_eq!(ch.roll, 0.0);
        assert_eq!(ch.yaw, 0.0);
    }
}
