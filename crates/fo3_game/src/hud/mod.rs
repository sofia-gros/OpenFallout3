//! # HUD (ヘッドアップディスプレイ) モジュール
//!
//! Fallout 3 実機アーカイブ (`Fallout - Textures.bsa`) 内の本物 UI スプライト
//! (`interface/hud/crosshair.dds`, `interface/hud/glow_crosshair.dds`) をロードし、
//! 実機仕様（フォスファーグリーン `[0.18, 1.0, 0.48]`、呼吸パルス周期 3.2秒）に基づき描画する。
//!
//! 参照元:
//! - `references/bevyout/src/vsa/prepare/interface.rs:21-24`
//! - `references/bevyout/src/viewer/hud.rs:253-287`, `references/bevyout/src/viewer/fallout_ui.rs:6-12`

mod crosshair;
mod overlay;
mod pipeline;
mod types;
mod video;

pub use types::{HudUniform, HudVertex, CROSSHAIR_PULSE_SECONDS, HUD_PHOSPHOR_COLOR};

use fo3_vfs::VfsManager;

use self::pipeline::init_hud_pipelines;

/// クロスヘア（レティクル）の表示可否を決める正典ルール。
///
/// 根拠:
/// - 出荷メニュー定義 `menus\main\hud_main_menu.xml`: HUDMainMenu の
///   `_CrosshairVisible` trait は既定 `&false;` で、エンジン側の状態駆動で
///   立てる前提の値。レティクル実体は `ReticleCenter` rect と
///   `menus\prefabs\hudtemplates.xml` の `template_reticle_center`
///   (`Interface\HUD\glow_crosshair.dds`)。
/// - HUDMainMenu はメニューの一種であり、別のモーダルメニュー
///   （メッセージ / キャラメイク等）が開いている間は HUD ごと隠れる。
/// - スクリプトがプレイヤー操作を無効化している演出区間では表示されない。
///   CG00 出生シーンは `DisablePlayerControls 1 1 1 1 0 0 1`（Looking のみ
///   有効）で進行し、原典実機の同シーンにクロスヘアは無い（オーナー提供の
///   原典スクリーンショットで確認）。操作カテゴリの意味論は
///   `fo3_script::functions::control` の正典実装（FUN_00510c60 系）に従い、
///   ここでは「移動可能 = 通常のゲームプレイ中」の代表フラグとして
///   Movement カテゴリを見る。
/// - 全画面フェード中（出生フラッシュ等）は従来どおり出さない。
pub fn crosshair_visible(
    exploring: bool,
    menu_open: bool,
    movement_enabled: bool,
    screen_faded: bool,
) -> bool {
    exploring && !menu_open && movement_enabled && !screen_faded
}

/// HUD の装飾分岐（体力 / AP メーターとコーナー通知）の表示可否を決める
/// 正典ルール。クロスヘアと同じ「通常のゲームプレイ中」条件で判定する。
///
/// 根拠:
/// - 出荷 `menus\main\hud_main_menu.xml`: HUDMainMenu はルート
///   `<visible>&false;</visible>` の単一メニューで、HitPoints /
///   ActionPoints / Messages の各分岐はルートに従う子である。
///   `_CrosshairVisible` のような分岐固有の表示 trait はクロスヘアと
///   スニーク (`_SneakVisible`) にしか無く、メーターと通知には無い
///   —— つまりエンジン側コードがルートごと出し分ける対象であり、
///   分岐単独で残ることはない。
/// - テンプレート側も裏付ける: `menus\prefabs\hudtemplates.xml` の
///   template_meter / template_left_bracket / template_right_bracket は
///   `<visible>&false;</visible>` を持たず、実体化されれば描かれる
///   定義である。表示可否は実体化側（= 本ルールの適用側）が握る。
/// - 別メニューが開いている間は HUD ごと隠れる（HUD 忠実度レポート
///   §1 の確立済み規則）。会話・ターミナル等の全画面メニュー中
///   （本シェルの非探索モード）も同様。
/// - 操作無効の演出区間では出ない: 出生シーンでは字幕は出るが
///   メーター類は出ない（オーナー提供の原典スクリーンショット）。
///   字幕との非対称は [`hud_subtitles_visible`] 側に分離した。
/// - ムービー再生中は映像のみが画面を占める（原典のイントロ提示）。
///   全画面フェード中はクロスヘア規則と同じ閾値で隠す。
pub fn hud_chrome_visible(
    exploring: bool,
    menu_open: bool,
    movement_enabled: bool,
    screen_faded: bool,
    movie_playing: bool,
) -> bool {
    exploring && !menu_open && movement_enabled && !screen_faded && !movie_playing
}

/// 字幕分岐の表示可否を決める正典ルール。
///
/// 根拠:
/// - 字幕も HUDMainMenu の子分岐 (Subtitles rect) でありルートに
///   従う: 別メニュー表示中・会話等の全画面メニュー中・ムービー中・
///   全画面フェード中は出ない。会話中の台詞は会話メニュー側
///   (`menus\dialog\dialog_menu.xml`) が提示するもので、HUD 字幕と
///   二重に出ることはない。
/// - 一方で操作可否には従わない: CG00 出生シーンは
///   `DisablePlayerControls` で進行するが、原典実機では字幕が出る
///   （HUD 忠実度レポート §2、オーナー提供の原典スクリーンショット
///   で確認）。メーター類との非対称がここにある。
pub fn hud_subtitles_visible(
    exploring: bool,
    menu_open: bool,
    screen_faded: bool,
    movie_playing: bool,
) -> bool {
    exploring && !menu_open && !screen_faded && !movie_playing
}

#[cfg(test)]
mod tests {
    use super::{crosshair_visible, hud_chrome_visible, hud_subtitles_visible};

    /// 自由探索（全操作有効・メニュー無し・ムービー無し）では
    /// メーター/通知も字幕も出る。
    #[test]
    fn chrome_and_subtitles_show_in_free_gameplay() {
        assert!(hud_chrome_visible(true, false, true, false, false));
        assert!(hud_subtitles_visible(true, false, false, false));
    }

    /// モーダルメニュー（キャラメイク含む MenuMode）表示中は
    /// HUD ごと隠れる: メーター/通知も字幕も出ない。
    #[test]
    fn chrome_and_subtitles_hidden_with_menu_open() {
        assert!(!hud_chrome_visible(true, true, true, false, false));
        assert!(!hud_subtitles_visible(true, true, false, false));
    }

    /// 出生シーン相当（操作無効・メニュー無し）: メーター/通知は
    /// 出ないが、字幕は出る（原典実機の非対称）。
    #[test]
    fn chrome_hidden_but_subtitles_shown_when_controls_disabled() {
        assert!(!hud_chrome_visible(true, false, false, false, false));
        assert!(hud_subtitles_visible(true, false, false, false));
    }

    /// 会話・ターミナル等の非探索モードではどちらも出ない。
    #[test]
    fn chrome_and_subtitles_hidden_outside_exploring() {
        assert!(!hud_chrome_visible(false, false, true, false, false));
        assert!(!hud_subtitles_visible(false, false, false, false));
    }

    /// 全画面フェード中・ムービー中はどちらも出ない。
    #[test]
    fn chrome_and_subtitles_hidden_during_fade_and_movie() {
        assert!(!hud_chrome_visible(true, false, true, true, false));
        assert!(!hud_chrome_visible(true, false, true, false, true));
        assert!(!hud_subtitles_visible(true, false, true, false));
        assert!(!hud_subtitles_visible(true, false, false, true));
    }

    /// 通常の自由探索（全操作有効・メニュー無し）では表示する。
    #[test]
    fn crosshair_shows_in_free_gameplay() {
        assert!(crosshair_visible(true, false, true, false));
    }

    /// CG00 出生シーン相当: 探索モードでも Movement 無効なら出さない。
    #[test]
    fn crosshair_hidden_when_controls_disabled() {
        assert!(!crosshair_visible(true, false, false, false));
    }

    /// モーダルメニュー表示中は HUD ごと隠れる。
    #[test]
    fn crosshair_hidden_with_menu_open() {
        assert!(!crosshair_visible(true, true, true, false));
    }

    /// 会話・ターミナル等の非探索モードでは出さない。
    #[test]
    fn crosshair_hidden_outside_exploring() {
        assert!(!crosshair_visible(false, false, true, false));
    }

    /// 全画面フェード中は出さない。
    #[test]
    fn crosshair_hidden_during_full_fade() {
        assert!(!crosshair_visible(true, false, true, true));
    }
}

/// HUD レンダラー。
pub struct HudRenderer {
    pub(crate) pipeline: wgpu::RenderPipeline,
    pub(crate) uniform_buffer: wgpu::Buffer,
    pub(crate) vertex_buffer: wgpu::Buffer,
    pub(crate) crosshair_bind_group: Option<wgpu::BindGroup>,
    pub(crate) glow_bind_group: Option<wgpu::BindGroup>,
    pub(crate) white_bind_group: wgpu::BindGroup,
    /// Bink 動画フレーム描画用パイプライン (テクスチャ RGB をそのまま出力する専用シェーダー)
    pub(crate) video_pipeline: wgpu::RenderPipeline,
    /// 動画テクスチャ用バインドグループ生成のために保持するレイアウト
    pub bind_group_layout: wgpu::BindGroupLayout,
}

impl HudRenderer {
    /// HUD レンダラーを初期化し、VFS から本物のクロスヘアテクスチャをロードする。
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_format: wgpu::TextureFormat,
        vfs: &mut VfsManager,
    ) -> Self {
        let res = init_hud_pipelines(device, queue, surface_format, vfs);
        Self {
            pipeline: res.pipeline,
            uniform_buffer: res.uniform_buffer,
            vertex_buffer: res.vertex_buffer,
            crosshair_bind_group: res.crosshair_bind_group,
            glow_bind_group: res.glow_bind_group,
            white_bind_group: res.white_bind_group,
            video_pipeline: res.video_pipeline,
            bind_group_layout: res.bind_group_layout,
        }
    }
}
