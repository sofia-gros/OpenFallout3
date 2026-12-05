//! # .lip リップシンクデータ (BSA 内音声付随ファイル)
//!
//! Fallout 3 の各ボイスファイル (`....ogg`) に対応する `.lip` ファイルの
//! パーサとデータモデル。原典バイナリ (`Fallout3.exe` v1.7.0.3) の
//! ローダ関数群から Phase 11a でフォーマットを確定した:
//! - パス変換/オープン: `FUN_0048c2d0` / `FUN_0048c280` (Say 経路
//!   `FUN_004f5b60` から呼ばれる)
//! - ヘッダ読み込み: `FUN_0048c130`
//! - RLE 展開: `FUN_0048c070`、非圧縮読み: `FUN_0048be50`
//! - ペイロード解釈: `FUN_0048be80`
//!
//! ## フォーマット (実データ 58,750 件全件 + バイナリで検証)
//! - ヘッダ 12 バイト: `u32 flags` (=1、bit0 = ペイロードが RLE 圧縮),
//!   `u32 stored_size` (= ペイロード長 + 16), `u32 variant` (=1、
//!   ローダは 1 以外を拒否する)
//! - RLE 形式: バイト != 0 はリテラル、バイト == 0 の次は u16 LE の
//!   「0 バイトを繰り返す回数」
//! - 展開後ペイロード: `u32 frame_count N` (ローダは N < 0xF4241 を要求)、
//!   `i32 start_offset_frames` (負値あり: 音声開始より前にトラックが始まる)、
//!   以後 N フレーム × 132 バイト = `f32 phoneme[16]` + `f32 generic[17]`
//! - フレームは 30 fps のポーズスナップショット列。フレーム i の音声時刻は
//!   `(i + start_offset_frames) / 30` 秒 (実 .ogg 長との突合で ±0.06 秒以内)
//! - phoneme[16] は音素/ビゼーム重み (滑らかなクロスフェード曲線、[0,1])。
//!   generic[17] は汎用フェイスカーブ。ローダは generic[14..16] に
//!   実行時初期化定数 (exe VA 0x0106eac8/ead4/eae0、.data の BSS 領域で
//!   静的値を持たない) を乗算する — 本パーサは生値を保持し、乗算は
//!   呼び出し側の課題として残す (seam)。

use std::io;

/// .lip のフレームレート (原典の顔アニメーション更新レート)。
pub const LIP_FPS: f32 = 30.0;
/// 1 フレームの音素チャンネル数。
pub const PHONEME_CHANNELS: usize = 16;
/// 1 フレームの汎用チャンネル数。
pub const GENERIC_CHANNELS: usize = 17;
/// 1 フレームのバイト数 (33 × f32)。
pub const FRAME_BYTES: usize = (PHONEME_CHANNELS + GENERIC_CHANNELS) * 4;

/// .lip の 1 フレーム分の顔ポーズ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LipFrame {
    /// 音素/ビゼーム重み (16 チャンネル、概ね [0, 1])
    pub phonemes: [f32; PHONEME_CHANNELS],
    /// 汎用フェイスカーブ (17 チャンネル、生値)
    pub generic: [f32; GENERIC_CHANNELS],
}

impl LipFrame {
    /// 全チャンネル 0 のフレーム (無音・口閉じ)。
    pub const ZERO: Self = Self {
        phonemes: [0.0; PHONEME_CHANNELS],
        generic: [0.0; GENERIC_CHANNELS],
    };

    /// 2 フレーム間を線形補間する。
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        let mut out = Self::ZERO;
        for i in 0..PHONEME_CHANNELS {
            out.phonemes[i] = self.phonemes[i] + (other.phonemes[i] - self.phonemes[i]) * t;
        }
        for i in 0..GENERIC_CHANNELS {
            out.generic[i] = self.generic[i] + (other.generic[i] - self.generic[i]) * t;
        }
        out
    }
}

/// パース済み .lip リップシンクトラック。
#[derive(Clone, Debug, PartialEq)]
pub struct LipSync {
    /// 音声開始位置に対するフレームオフセット (負値 = 音声より前に開始)。
    /// フレーム i の音声時刻は `(i + start_offset_frames) / LIP_FPS` 秒。
    pub start_offset_frames: i32,
    /// フレーム列 (30 fps スナップショット)。
    pub frames: Vec<LipFrame>,
}

impl LipSync {
    /// .lip ファイル全体のバイト列をパースする。
    ///
    /// 原典ローダと同様に以下を厳密に検証する (全件センサスで 0 エラーが目標):
    /// - ヘッダ variant == 1
    /// - 展開後ペイロード長 == stored_size - 16
    /// - ペイロード消費が完全一致 (8 + 132*N == ペイロード長)
    pub fn parse(data: &[u8]) -> io::Result<Self> {
        if data.len() < 12 {
            return Err(invalid("lip: file shorter than 12-byte header"));
        }
        let rd32 = |o: usize| u32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let flags = rd32(0);
        let stored_size = rd32(4);
        let variant = rd32(8);
        if variant != 1 {
            return Err(invalid("lip: unsupported variant (loader requires 1)"));
        }
        let payload_len = stored_size.checked_sub(16).ok_or_else(|| invalid("lip: stored_size < 16"))? as usize;

        let payload: Vec<u8>;
        if flags & 1 != 0 {
            // RLE 展開 (FUN_0048c070): 0 バイト → u16 LE 回数分の 0 を出力
            let mut out = Vec::with_capacity(payload_len);
            let mut pos = 12usize;
            while pos < data.len() {
                let b = data[pos];
                pos += 1;
                if b != 0 {
                    out.push(b);
                } else {
                    if pos + 2 > data.len() {
                        return Err(invalid("lip: truncated RLE zero run"));
                    }
                    let count = u16::from_le_bytes(data[pos..pos + 2].try_into().unwrap()) as usize;
                    pos += 2;
                    out.resize(out.len() + count, 0);
                }
            }
            payload = out;
        } else {
            if data.len() < 12 + payload_len {
                return Err(invalid("lip: truncated raw payload"));
            }
            payload = data[12..12 + payload_len].to_vec();
        }
        if payload.len() != payload_len {
            return Err(invalid("lip: payload length != stored_size - 16"));
        }
        if payload.len() < 8 {
            return Err(invalid("lip: payload shorter than frame header"));
        }
        let frame_count = u32::from_le_bytes(payload[0..4].try_into().unwrap());
        if frame_count >= 0xF4241 {
            return Err(invalid("lip: frame count exceeds loader limit"));
        }
        let start_offset_frames =
            i32::from_le_bytes(payload[4..8].try_into().unwrap());
        let expected = 8 + FRAME_BYTES * frame_count as usize;
        if payload.len() != expected {
            return Err(invalid("lip: payload not exactly consumed by frames"));
        }
        let mut frames = Vec::with_capacity(frame_count as usize);
        for i in 0..frame_count as usize {
            let base = 8 + i * FRAME_BYTES;
            let mut frame = LipFrame::ZERO;
            for (j, v) in frame.phonemes.iter_mut().enumerate() {
                let o = base + j * 4;
                *v = f32::from_le_bytes(payload[o..o + 4].try_into().unwrap());
            }
            for (j, v) in frame.generic.iter_mut().enumerate() {
                let o = base + (PHONEME_CHANNELS + j) * 4;
                *v = f32::from_le_bytes(payload[o..o + 4].try_into().unwrap());
            }
            frames.push(frame);
        }
        Ok(Self {
            start_offset_frames,
            frames,
        })
    }

    /// トラック全体の長さ (秒)。音声時刻 0 からの再生尺。
    pub fn duration_seconds(&self) -> f32 {
        (self.frames.len() as i32 + self.start_offset_frames) as f32 / LIP_FPS
    }

    /// 音声時刻 (秒) におけるフレームを線形補間でサンプルする。
    /// トラック範囲外は端フレームにクランプする。
    pub fn sample(&self, time_seconds: f32) -> LipFrame {
        if self.frames.is_empty() {
            return LipFrame::ZERO;
        }
        let pos = time_seconds * LIP_FPS - self.start_offset_frames as f32;
        if pos <= 0.0 {
            return self.frames[0];
        }
        let idx = pos.floor() as usize;
        if idx + 1 >= self.frames.len() {
            return self.frames[self.frames.len() - 1];
        }
        let frac = pos - idx as f32;
        self.frames[idx].lerp(&self.frames[idx + 1], frac)
    }
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_lip(frames: &[(i32, Vec<[f32; 33]>)]) -> Vec<u8> {
        // 単一トラック分のテストデータ構築 (RLE なし版と RLE 版の両方で使う)
        let (offset, frames) = &frames[0];
        let mut payload = Vec::new();
        payload.extend_from_slice(&(frames.len() as u32).to_le_bytes());
        payload.extend_from_slice(&offset.to_le_bytes());
        for f in frames {
            for v in f {
                payload.extend_from_slice(&v.to_le_bytes());
            }
        }
        let mut out = Vec::new();
        out.extend_from_slice(&0u32.to_le_bytes()); // flags: raw
        out.extend_from_slice(&((payload.len() + 16) as u32).to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes()); // variant
        out.extend_from_slice(&payload);
        out
    }

    fn rle_encode(payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < payload.len() {
            if payload[i] == 0 {
                let mut run = 0usize;
                while i < payload.len() && payload[i] == 0 && run < u16::MAX as usize {
                    run += 1;
                    i += 1;
                }
                out.push(0);
                out.extend_from_slice(&(run as u16).to_le_bytes());
            } else {
                out.push(payload[i]);
                i += 1;
            }
        }
        out
    }

    #[test]
    fn parse_raw_and_rle_roundtrip() {
        let mut f0 = [0.0f32; 33];
        f0[0] = 0.5;
        f0[16] = 0.25;
        let mut f1 = [0.0f32; 33];
        f1[1] = 1.0;
        let frames = vec![f0, f1];
        let raw = build_lip(&[(-6, frames.clone())]);
        let lip = LipSync::parse(&raw).unwrap();
        assert_eq!(lip.start_offset_frames, -6);
        assert_eq!(lip.frames.len(), 2);
        assert_eq!(lip.frames[0].phonemes[0], 0.5);
        assert_eq!(lip.frames[0].generic[0], 0.25);
        assert_eq!(lip.frames[1].phonemes[1], 1.0);

        // RLE 版: フラグ bit0 を立て、ペイロードを RLE 化しても同一結果
        let payload = &raw[12..];
        let mut rle_file = Vec::new();
        rle_file.extend_from_slice(&1u32.to_le_bytes());
        rle_file.extend_from_slice(&raw[4..8]);
        rle_file.extend_from_slice(&1u32.to_le_bytes());
        rle_file.extend_from_slice(&rle_encode(payload));
        let lip2 = LipSync::parse(&rle_file).unwrap();
        assert_eq!(lip, lip2);
    }

    #[test]
    fn sample_timing_uses_start_offset() {
        let mut f0 = [0.0f32; 33];
        f0[0] = 0.0;
        let mut f1 = [0.0f32; 33];
        f1[0] = 1.0;
        let raw = build_lip(&[(30, vec![f0, f1])]); // offset +30 frames = +1s
        let lip = LipSync::parse(&raw).unwrap();
        // t=0 → pos = -30 → 先頭フレームにクランプ
        assert_eq!(lip.sample(0.0).phonemes[0], 0.0);
        // t=1.0 → pos = 0 → フレーム 0
        assert_eq!(lip.sample(1.0).phonemes[0], 0.0);
        // t=1.0+1/60 → pos = 0.5 → 中間値 0.5
        let mid = lip.sample(1.0 + 1.0 / 60.0);
        assert!((mid.phonemes[0] - 0.5).abs() < 1e-6);
        assert!((lip.duration_seconds() - (2.0 + 30.0) / 30.0).abs() < 1e-6);
    }

    #[test]
    fn rejects_bad_variant_and_truncation() {
        let raw = build_lip(&[(0, vec![[0.0f32; 33]])]);
        let mut bad = raw.clone();
        bad[8] = 2; // variant != 1
        assert!(LipSync::parse(&bad).is_err());
        assert!(LipSync::parse(&raw[..raw.len() - 4]).is_err());
        assert!(LipSync::parse(&raw[..8]).is_err());
    }
}
