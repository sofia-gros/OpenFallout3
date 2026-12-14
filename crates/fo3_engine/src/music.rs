//! # 音楽状態マネージャ (MUSC 駆動)
//!
//! 実データ調査 (Phase 11b) に基づく Fallout 3 の音楽モデル:
//! - 現在セルの `CELL.XCMO` があればその MUSC が最優先 (616 セルが明示指定)。
//! - 無ければ文脈デフォルト: 内装+公共フラグ (DATA bit 0x0020) →
//!   `DefaultPublic`、内装 → `DefaultDungeon`、屋外 → `DefaultExplore`。
//! - 戦闘中は探索系セット (Explore/Dungeon/Public/Base) の代わりに
//!   `DefaultBattle`。明示指定の特殊セット (TranquilityLaneLP 等) は維持。
//! - MUSC がフォルダ指定ならフォルダ内全曲をシャッフル再生 (即時リピート
//!   回避のシャッフルバッグ)、単一ファイルならループ再生、`FNAM` 無し
//!   (`1NoMusic`) は無音。
//! - ラジオ再生中は BGM を止める (原典の Pip-Boy ラジオと同様)。
//!
//! 再生の開始は [`SoundOutput`] 経由で殻側へ要求し、本マネージャは
//! MUSC 解決・シャッフルバッグ・トラック進行の状態だけを保持する
//! (Phase 3 Step 8 S8-7 で `fo3_viewer` から移送)。
//! - 死亡 / クエスト完了の特殊キューは [`MusicManager::play_special_cue`]
//!   から割り込む (原典の DefaultDeath / DefaultSuccess)。

use fo3_esm::records::{MuscRecord, MuscTarget};
use fo3_esm::{CellRecord, EsmMasterContext, FormId};
use fo3_vfs::VfsManager;

use crate::sound::{SharedPlayback, SoundOutput};

/// 特殊キューの種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialCue {
    /// プレイヤー死亡時 (`DefaultDeath`)
    Death,
    /// クエスト完了時 (`DefaultSuccess`)
    Success,
}

/// 毎フレームの音楽入力。
pub struct MusicInput<'a> {
    /// プレイヤーの現在セル (ロード直後など不明な場合は None)
    pub cell: Option<&'a CellRecord>,
    /// プレイヤーが戦闘中か
    pub in_combat: bool,
    /// ラジオが再生中か (BGM は停止する)
    pub radio_playing: bool,
}

/// 探索系セットの EDID (戦闘時に DefaultBattle へ切り替わる対象)。
const EXPLORATION_FAMILY: [&str; 4] = [
    "DEFAULTEXPLORE",
    "DEFAULTDUNGEON",
    "DEFAULTPUBLIC",
    "DEFAULTBASE",
];

/// 決定論的シャッフル用の小さな RNG (xorshift64)。
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// 現在の文脈で流すべき MUSC を解決する (純粋関数・テスト対象)。
///
/// 戻り値が None の場合は「デフォルト MUSC が見つからない」= 無音。
pub fn resolve_desired_musc(
    ctx: &EsmMasterContext,
    cell: Option<&CellRecord>,
    in_combat: bool,
) -> Option<FormId> {
    let by_edid = |edid: &str| ctx.musc_edid_map.get(edid).copied();

    let base: Option<FormId> = match cell {
        Some(c) => {
            if let Some(m) = c.music_type {
                Some(m)
            } else if c.is_interior() {
                if c.is_public_area() {
                    by_edid("DEFAULTPUBLIC")
                } else {
                    by_edid("DEFAULTDUNGEON")
                }
            } else {
                by_edid("DEFAULTEXPLORE")
            }
        }
        None => by_edid("DEFAULTEXPLORE"),
    };

    if in_combat {
        if let Some(base_id) = base {
            if let Some(rec) = ctx.musc_map.get(&base_id) {
                if EXPLORATION_FAMILY.contains(&rec.edid.to_ascii_uppercase().as_str()) {
                    if let Some(battle) = by_edid("DEFAULTBATTLE") {
                        return Some(battle);
                    }
                }
            }
        }
    }
    base
}

/// 音楽マネージャ。
pub struct MusicManager {
    /// 現在選択中の MUSC
    current_musc: Option<FormId>,
    /// 現在の MUSC の再生対象
    current_target: Option<MuscTarget>,
    /// 再生中トラックの再生ハンドル
    sink: Option<SharedPlayback>,
    /// フォルダ再生のシャッフルバッグ (残りトラックの VFS パス)
    bag: Vec<String>,
    /// バッグを構築したフォルダ (再構築判定用)
    bag_folder: Option<String>,
    /// 現在トラックの経過秒 (フェードイン用)
    track_age: f32,
    /// 特殊キュー再生中の再生ハンドル
    special_sink: Option<SharedPlayback>,
    rng: Rng,
}

impl MusicManager {
    pub fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15)
            | 1;
        Self {
            current_musc: None,
            current_target: None,
            sink: None,
            bag: Vec::new(),
            bag_folder: None,
            track_age: 0.0,
            special_sink: None,
            rng: Rng(seed),
        }
    }

    /// 現在選択中の MUSC (テスト/診断用)。
    pub fn current_musc(&self) -> Option<FormId> {
        self.current_musc
    }

    /// 特殊キュー (死亡 / 成功ジングル) を割り込ませる。
    /// 通常 BGM を止め、キュー終了後に通常選択へ復帰する。
    pub fn play_special_cue(
        &mut self,
        cue: SpecialCue,
        ctx: &EsmMasterContext,
        output: &mut dyn SoundOutput,
        vfs: &mut VfsManager,
    ) {
        let edid = match cue {
            SpecialCue::Death => "DEFAULTDEATH",
            SpecialCue::Success => "DEFAULTSUCCESS",
        };
        let Some(id) = ctx.musc_edid_map.get(edid).copied() else {
            return;
        };
        let Some(rec) = ctx.musc_map.get(&id) else {
            return;
        };
        if let MuscTarget::File(f) = rec.target() {
            self.stop_current();
            let path = format!("music\\{}", f.replace('/', "\\"));
            if let Some((_, sink)) = output.play_sound_file(&path, vfs, false) {
                println!("[Music] 特殊キュー再生: {} ({})", rec.edid, f);
                self.special_sink = Some(sink);
            }
        }
    }

    fn stop_current(&mut self) {
        if let Some(s) = self.sink.take() {
            s.stop();
        }
        self.current_musc = None;
        self.current_target = None;
        self.bag.clear();
        self.bag_folder = None;
        self.track_age = 0.0;
    }

    /// フォルダ内の全オーディオファイルを VFS から列挙する。
    fn folder_tracks(vfs: &VfsManager, folder: &str) -> Vec<String> {
        let prefix = format!("music\\{}\\", folder.replace('/', "\\").to_lowercase());
        let mut tracks: Vec<String> = vfs
            .all_file_paths()
            .into_iter()
            .filter(|p| {
                let lp = p.to_lowercase();
                lp.starts_with(&prefix)
                    && (lp.ends_with(".mp3") || lp.ends_with(".wav") || lp.ends_with(".ogg"))
            })
            .collect();
        tracks.sort();
        tracks
    }

    /// シャッフルバッグを (再) 構築する。
    fn refill_bag(&mut self, vfs: &VfsManager, folder: &str) {
        let mut tracks = Self::folder_tracks(vfs, folder);
        // Fisher-Yates (自前 RNG)
        let n = tracks.len();
        for i in (1..n).rev() {
            let j = (self.rng.next() % (i as u64 + 1)) as usize;
            tracks.swap(i, j);
        }
        self.bag = tracks;
        self.bag_folder = Some(folder.to_string());
    }

    /// 次トラックを開始する。開始できたら true。
    fn start_next(
        &mut self,
        rec: &MuscRecord,
        output: &mut dyn SoundOutput,
        vfs: &mut VfsManager,
    ) -> bool {
        match rec.target() {
            MuscTarget::Silent => false,
            MuscTarget::File(f) => {
                let path = format!("music\\{}", f.replace('/', "\\"));
                match output.play_sound_file(&path, vfs, false) {
                    Some((_, sink)) => {
                        sink.set_volume(0.0);
                        self.sink = Some(sink);
                        self.track_age = 0.0;
                        true
                    }
                    None => false,
                }
            }
            MuscTarget::Folder(folder) => {
                if self.bag_folder.as_deref() != Some(folder.as_str()) || self.bag.is_empty() {
                    self.refill_bag(vfs, &folder);
                }
                // バッグから 1 曲取り出して再生。失敗したら次の候補へ。
                while let Some(path) = self.bag.pop() {
                    if let Some((_, sink)) = output.play_sound_file(&path, vfs, false) {
                        sink.set_volume(0.0);
                        self.sink = Some(sink);
                        self.track_age = 0.0;
                        return true;
                    }
                }
                false
            }
        }
    }

    /// 毎フレーム更新。
    pub fn update(
        &mut self,
        dt: f32,
        input: &MusicInput,
        ctx: &EsmMasterContext,
        output: &mut dyn SoundOutput,
        vfs: &mut VfsManager,
    ) {
        // 特殊キュー再生中は通常 BGM を止めたまま待つ
        if let Some(s) = &self.special_sink {
            if s.is_empty() {
                self.special_sink = None;
            } else {
                return;
            }
        }

        let desired = if input.radio_playing {
            None
        } else {
            resolve_desired_musc(ctx, input.cell, input.in_combat)
        };

        if desired != self.current_musc {
            self.stop_current();
            self.current_musc = desired;
            if let Some(id) = desired {
                if let Some(rec) = ctx.musc_map.get(&id) {
                    self.current_target = Some(rec.target());
                    if !matches!(self.current_target, Some(MuscTarget::Silent)) {
                        let rec = rec.clone();
                        self.start_next(&rec, output, vfs);
                    }
                }
            }
        }

        // フェードイン + トラック終了検出
        if let Some(s) = &self.sink {
            self.track_age += dt;
            let vol = (self.track_age / 1.0).clamp(0.0, 1.0);
            s.set_volume(vol);
            if s.is_empty() {
                self.sink = None;
                if let Some(id) = self.current_musc {
                    if let Some(rec) = ctx.musc_map.get(&id).cloned() {
                        // フォルダ: 次の曲へ。単一ファイル: ループ再生。
                        self.start_next(&rec, output, vfs);
                    }
                }
            }
        }
    }
}

impl Default for MusicManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn musc(ctx: &mut EsmMasterContext, id: u32, edid: &str, fnam: Option<&str>) {
        let rec = MuscRecord {
            form_id: FormId(id),
            edid: edid.to_string(),
            file_name: fnam.map(|s| s.to_string()),
            unknown_subrecords: Vec::new(),
        };
        ctx.musc_map.insert(FormId(id), rec);
        ctx.musc_edid_map
            .insert(edid.to_ascii_uppercase(), FormId(id));
    }

    fn ctx() -> EsmMasterContext {
        let mut ctx = EsmMasterContext::default();
        musc(&mut ctx, 1, "DefaultExplore", Some("explore\\"));
        musc(&mut ctx, 2, "DefaultDungeon", Some("dungeon\\"));
        musc(&mut ctx, 3, "DefaultPublic", Some("public\\"));
        musc(&mut ctx, 4, "DefaultBattle", Some("battle\\"));
        musc(&mut ctx, 5, "TranquilityLaneLP", Some("tranquilitylane\\"));
        musc(&mut ctx, 6, "1NoMusic", None);
        ctx
    }

    fn cell(flags: u16, music: Option<FormId>) -> CellRecord {
        CellRecord {
            form_id: FormId(0x100),
            edid: "TestCell".into(),
            full_name: None,
            cell_flags: flags,
            grid: None,
            lighting: None,
            lighting_template: None,
            lighting_template_flags: None,
            force_hide_land: 0,
            water_height: None,
            water_noise_texture: None,
            regions: Vec::new(),
            climate: None,
            water_type: None,
            image_space: None,
            music_type: music,
            acoustic_space: None,
        }
    }

    #[test]
    fn defaults_by_context() {
        let ctx = ctx();
        // 屋外セル → Explore
        let c = cell(0, None);
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), false), Some(FormId(1)));
        // 内装 → Dungeon
        let c = cell(0x0001, None);
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), false), Some(FormId(2)));
        // 内装+公共 → Public
        let c = cell(0x0001 | 0x0020, None);
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), false), Some(FormId(3)));
        // セル不明 → Explore
        assert_eq!(resolve_desired_musc(&ctx, None, false), Some(FormId(1)));
    }

    #[test]
    fn xcmo_override_and_combat() {
        let ctx = ctx();
        // XCMO 明示指定が最優先
        let c = cell(0x0001, Some(FormId(5)));
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), false), Some(FormId(5)));
        // 特殊セットは戦闘でも維持
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), true), Some(FormId(5)));
        // 探索系は戦闘で Battle へ
        let c = cell(0, None);
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), true), Some(FormId(4)));
        // 無音指定は戦闘でも維持 (探索系でないため)
        let c = cell(0, Some(FormId(6)));
        assert_eq!(resolve_desired_musc(&ctx, Some(&c), true), Some(FormId(6)));
    }
}
