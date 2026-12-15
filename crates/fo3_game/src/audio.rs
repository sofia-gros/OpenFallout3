//! # オーディオ出力 (提示側)
//!
//! `rodio` (cpal) による音声デバイス出力とデコード。OGG Vorbis の
//! デコードだけは lewton で全デコードしてから rodio のバッファとして
//! 渡す (途中パケットの異常で台詞が打ち切られないため。詳細は
//! `collect_vorbis_samples` のコメント参照)。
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
use lewton::inside_ogg::OggStreamReader;
use rodio::buffer::SamplesBuffer;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::io::Cursor;
use std::sync::Arc;

/// Vorbis デコードで許容する連続パケットエラーの上限。
///
/// 1 パケットの破損で再生全体を打ち切らないための配管上の上限であり、
/// ゲーム挙動の値ではない。先例は rodio 自身の symphonia デコーダの
/// `MAX_DECODE_RETRIES` (= 3、rodio 0.20.1 `src/decoder/symphonia.rs`:
/// 「デコードエラーは致命的ではない。新パケットで再試行する。ただし
/// 3 パケット連続のエラーは致命的」)。
const MAX_CONSECUTIVE_PACKET_ERRORS: usize = 3;

/// バイト列が OGG Vorbis かどうか (先頭ページ内の `\x01vorbis` 識別
/// ヘッダで判定する)。
fn is_vorbis_ogg(bytes: &[u8]) -> bool {
    if !bytes.starts_with(b"OggS") {
        return false;
    }
    let head = &bytes[..bytes.len().min(128)];
    head.windows(7).any(|w| w == b"\x01vorbis")
}

/// Vorbis パケット列を終端 (`Ok(None)`) まで読み切り、PCM サンプルを
/// 集める。空パケット (0 サンプルにデコードされるパケット) は無音と
/// して読み飛ばし、単発のパケットエラーも後続パケットで回復を試みる。
/// 連続エラーが [`MAX_CONSECUTIVE_PACKET_ERRORS`] を超えた場合のみ
/// ストリームが壊れているとみなして打ち切る。
///
/// 原典のデコーダ (libvorbis 系) はパケット単位で読み進め、0 サンプル
/// のパケットや単発の破損でストリーム全体を終了しない。本関数はその
/// 契約に合わせるためのもので、rodio 0.20.1 の `VorbisDecoder`
/// イテレータ (`src/decoder/vorbis.rs` の `next()`) が最初の空パケット
/// / エラーパケットで `None` を返して再生を打ち切る欠陥への対処。
fn collect_vorbis_samples<E>(
    mut next_packet: impl FnMut() -> Result<Option<Vec<i16>>, E>,
) -> Vec<i16> {
    let mut samples = Vec::new();
    let mut consecutive_errors = 0usize;
    loop {
        match next_packet() {
            Ok(Some(packet)) => {
                consecutive_errors = 0;
                samples.extend_from_slice(&packet);
            }
            Ok(None) => break,
            Err(_) => {
                consecutive_errors += 1;
                if consecutive_errors > MAX_CONSECUTIVE_PACKET_ERRORS {
                    break;
                }
            }
        }
    }
    samples
}

/// OGG Vorbis を全デコードし、(PCM サンプル, チャンネル数, サンプル
/// レート) を返す。Vorbis でない・ヘッダが読めない場合は None。
fn decode_vorbis_fully(bytes: &[u8]) -> Option<(Vec<i16>, u16, u32)> {
    let mut reader = OggStreamReader::new(Cursor::new(bytes.to_vec())).ok()?;
    let channels = reader.ident_hdr.audio_channels as u16;
    let sample_rate = reader.ident_hdr.audio_sample_rate;
    let samples = collect_vorbis_samples(|| reader.read_dec_packet_itl());
    Some((samples, channels, sample_rate))
}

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
        // 再生ソースの構築。OGG Vorbis は rodio の VorbisDecoder
        // イテレータが途中パケットの異常で打ち切られるため、lewton で
        // 全デコードしてからバッファとして渡す (collect_vorbis_samples
        // のコメント参照)。WAV / MP3 は従来どおり rodio Decoder を使う。
        let (duration_sec, source): (Option<f32>, Box<dyn Source<Item = i16> + Send>) =
            if is_vorbis_ogg(&bytes) {
                match decode_vorbis_fully(&bytes) {
                    Some((samples, channels, sample_rate)) => {
                        let denom = (channels as f32 * sample_rate as f32).max(1.0);
                        let duration = samples.len() as f32 / denom;
                        (
                            Some(duration),
                            Box::new(SamplesBuffer::new(channels, sample_rate, samples)),
                        )
                    }
                    None => {
                        eprintln!("[SoundEngine] 音声デコード失敗 ({}): Vorbis ヘッダ不正", rel_path);
                        return None;
                    }
                }
            } else {
                match Decoder::new(Cursor::new(bytes)) {
                    Ok(decoder) => {
                        let duration = decoder.total_duration().map(|d| d.as_secs_f32());
                        (duration, Box::new(decoder))
                    }
                    Err(e) => {
                        eprintln!("[SoundEngine] 音声デコード失敗 ({}): {:?}", rel_path, e);
                        return None;
                    }
                }
            };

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
}

#[cfg(test)]
mod tests {
    use super::{collect_vorbis_samples, decode_vorbis_fully};

    /// パケット列をスクリプトどおりに返すテスト用の供給関数を作る。
    fn scripted(
        seq: Vec<Result<Option<Vec<i16>>, ()>>,
    ) -> impl FnMut() -> Result<Option<Vec<i16>>, ()> {
        let mut iter = seq.into_iter();
        move || iter.next().unwrap_or(Ok(None))
    }

    #[test]
    fn empty_and_error_packets_do_not_end_the_stream() {
        // 既知長 250 サンプルのストリーム: 途中に空パケットと単発
        // エラーを挟んでも、終端 (Ok(None)) まで全て集まること。
        // rodio 0.20.1 の VorbisDecoder イテレータはこの列の 2 番目
        // (空パケット) で None を返し、再生を打ち切っていた。
        let samples = collect_vorbis_samples(scripted(vec![
            Ok(Some(vec![1i16; 100])),
            Ok(Some(Vec::new())),
            Err(()),
            Ok(Some(vec![2i16; 150])),
            Ok(None),
        ]));
        assert_eq!(samples.len(), 250);
        assert_eq!(samples[0], 1);
        assert_eq!(samples[100], 2);
    }

    #[test]
    fn stream_ends_at_true_eof() {
        let samples = collect_vorbis_samples(scripted(vec![
            Ok(Some(vec![7i16; 10])),
            Ok(None),
            Ok(Some(vec![9i16; 10])),
        ]));
        assert_eq!(samples.len(), 10);
    }

    #[test]
    fn consecutive_errors_are_bounded() {
        // 連続エラーが上限を超えたらストリーム破損として打ち切る
        // (回復可能な単発エラーとの区別)。
        let samples = collect_vorbis_samples(scripted(vec![
            Ok(Some(vec![1i16; 10])),
            Err(()),
            Err(()),
            Err(()),
            Err(()),
            Ok(Some(vec![2i16; 10])),
            Ok(None),
        ]));
        assert_eq!(samples.len(), 10);
    }

    /// 実データ回帰: Voices BSA の実ボイス (CG00 Dad/Mom の代表3行) を
    /// 本番デコードで全長読み切る。S18-VOICE-REALDATA の実測
    /// (2026-12-15) では、出荷ボイスの広域走査 1,291 件 + 精密比較
    /// 158 件で途中位置の空/エラーパケットは 0 件 (空パケットは
    /// 全ファイル先頭の 1 個のみで rodio の事前読みに吸収される)、
    /// 旧 rodio 経路と新経路のサンプル数は全件一致した。本テストは
    /// その実測を代表行で固定する。
    #[test]
    fn real_voice_files_decode_to_full_length() {
        use std::io::Cursor;
        let mut bsa = fo3_bsa::BsaArchive::open(
            "/home/hatch/workspace/openfallout3/game-data/Fallout - Voices.bsa",
        )
        .expect("Voices BSA を開く");
        let files: Vec<String> = bsa.list_files().to_vec();
        let targets = [
            "sound\\voice\\fallout3.esm\\maleuniquedad\\cg00_cg00dadspeech_0001f386_1.ogg",
            "sound\\voice\\fallout3.esm\\maleuniquedad\\cg00_cg00dadspeech_0001f383_1.ogg",
            "sound\\voice\\fallout3.esm\\femaleuniquemom\\cg00_cg00momspeech_0005edd7_1.ogg",
        ];
        for target in targets {
            // .lip 随伴の存在 (リップシンク側の前提条件)。
            let lip = format!("{}.lip", &target[..target.len() - 4]);
            assert!(files.iter().any(|f| f == &lip), ".lip が無い: {}", lip);
            let bytes = bsa.extract_file(target).expect("ボイス抽出");
            // 独立走査: 空パケットは先頭のみ、エラーは無し、全長を数える。
            let mut reader =
                lewton::inside_ogg::OggStreamReader::new(Cursor::new(bytes.clone()))
                    .expect("ogg reader");
            let mut walk = 0usize;
            let mut idx = 0usize;
            loop {
                match reader.read_dec_packet_itl() {
                    Ok(Some(s)) => {
                        assert!(
                            !s.is_empty() || idx == 0,
                            "途中位置に空パケット: {} idx={}",
                            target,
                            idx
                        );
                        walk += s.len();
                        idx += 1;
                    }
                    Ok(None) => break,
                    Err(e) => panic!("実ボイスでデコードエラー: {} idx={} {:?}", target, idx, e),
                }
            }
            // 本番デコードが独立走査の全長に一致する。
            let (samples, _, _) = decode_vorbis_fully(&bytes).expect("本番デコード");
            assert_eq!(samples.len(), walk, "本番デコード長が不一致: {}", target);
            // 旧 rodio イテレータ経路とも一致する (実データでは打ち切られない)。
            let old = rodio::Decoder::new(Cursor::new(bytes))
                .expect("rodio decoder")
                .count();
            assert_eq!(old, walk, "旧経路長が不一致: {}", target);
        }
    }
}
