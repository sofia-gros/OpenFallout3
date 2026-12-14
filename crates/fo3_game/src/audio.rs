//! # オーディオ出力 (提示側)
//!
//! `rodio` (cpal + symphonia) による音声デバイス出力とデコード。
//! 再生の進行管理 (字幕・台詞キュー・音楽・ラジオ) は中核
//! (`fo3_engine::sound` / `music` / `radio`) が担い、本モジュールは
//! [`SoundOutput`] の実装として開始要求を受けて実再生を行い、
//! 再生ハンドル ([`PlaybackHandle`]) を返す (Phase 3 Step 8 S8-7
//! で `fo3_viewer` の旧 `audio.rs` から出力側を分離。Step 11 で
//! PlatformBackend へ形式化する継ぎ目)。
//!
//! 参照元: `references/openmw/components/esm4/loadinfo.cpp`, `Fallout3.esm:DIAL`, `Fallout3.esm:INFO`, `Fallout3.esm:SOUN`

use fo3_engine::sound::{PlaybackHandle, SharedPlayback, SoundOutput};
use fo3_vfs::VfsManager;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::io::Cursor;
use std::sync::Arc;

/// rodio の Sink を中核向け再生ハンドルとして包む。
struct RodioPlayback(Sink);

impl PlaybackHandle for RodioPlayback {
    fn is_empty(&self) -> bool {
        self.0.empty()
    }

    fn stop(&self) {
        self.0.stop();
    }

    fn set_volume(&self, volume: f32) {
        self.0.set_volume(volume);
    }
}

/// オーディオ出力の実体 (出力ストリームの保持と再生開始)。
pub struct AudioOutput {
    /// rodio 出力ストリーム (ドロップされると再生が止まるため保持)
    _stream: Option<OutputStream>,
    /// rodio 出力ストリームハンドル
    stream_handle: Option<OutputStreamHandle>,
}

impl AudioOutput {
    /// 出力デバイスを初期化する。失敗した場合は無音モードで動作する。
    pub fn new() -> Self {
        let (stream, stream_handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(e) => {
                eprintln!("[SoundEngine] オーディオ出力デバイスの初期化に失敗しました (無音モードで動作します): {:?}", e);
                (None, None)
            }
        };

        Self {
            _stream: stream,
            stream_handle,
        }
    }

    /// rodio 出力ストリームハンドルを複製して返す。
    ///
    /// Bink ムービー音声 (s16le パイプ → rodio) のシンク生成に使う。
    /// ストリーム本体 (`OutputStream`) は AudioOutput が保持し続ける必要がある。
    pub fn output_handle(&self) -> Option<OutputStreamHandle> {
        self.stream_handle.clone()
    }
}

impl SoundOutput for AudioOutput {
    /// 相対パスに基づいて音声 (WAV / OGG) を非同期再生する。
    fn play_sound_file(
        &mut self,
        rel_path: &str,
        vfs: &mut VfsManager,
        is_voice: bool,
    ) -> Option<(Option<f32>, SharedPlayback)> {
        let handle = match self.stream_handle.as_ref() {
            Some(h) => h,
            None => return None,
        };

        // パス区切りの正規化
        let normalized = rel_path.replace('/', "\\");
        let (bytes, resolved_path) = match vfs.read(&normalized) {
            Ok(b) => (b, normalized.clone()),
            Err(_) => {
                // 先頭に sound\ を補正して再試行
                let fallback = format!("sound\\{}", normalized.trim_start_matches("sound\\"));
                match vfs.read(&fallback) {
                    Ok(b) => (b, fallback),
                    Err(_) => {
                        // ディレクトリパスや部分プレフィックスから音声ファイルを探索
                        let candidates = [fallback.clone(), normalized.clone()];
                        let mut found = None;
                        for cand in &candidates {
                            if let Some(matched) = vfs.find_path_by_prefix(cand) {
                                if let Ok(b) = vfs.read(&matched) {
                                    found = Some((b, matched));
                                    break;
                                }
                            }
                        }
                        match found {
                            Some(res) => res,
                            None => {
                                println!(
                                    "[SoundEngine] 音声ファイルが見つかりません: \"{}\"",
                                    rel_path
                                );
                                return None;
                            }
                        }
                    }
                }
            }
        };

        println!(
            "[SoundEngine] 音声データ再生開始: \"{}\" ({} bytes, is_voice={})",
            resolved_path,
            bytes.len(),
            is_voice
        );
        let cursor = Cursor::new(bytes);
        match Decoder::new(cursor) {
            Ok(source) => {
                // 再生時間の概算（秒）
                let duration_sec = source.total_duration().map(|d| d.as_secs_f32());
                let sink = match Sink::try_new(handle) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("[SoundEngine] シンク生成失敗: {:?}", e);
                        return None;
                    }
                };

                sink.append(source);
                sink.play();
                let playback: SharedPlayback = Arc::new(RodioPlayback(sink));
                Some((duration_sec, playback))
            }
            Err(e) => {
                eprintln!("[SoundEngine] 音声デコード失敗 ({}): {:?}", rel_path, e);
                None
            }
        }
    }
}
