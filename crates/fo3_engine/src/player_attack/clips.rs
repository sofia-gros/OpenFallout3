//! プレイヤー攻撃クリップ表と NiTextKeyExtraData の復号。
//!
//! 正典の根拠:
//! - クリップ実在とテキストキーは出荷 Meshes BSA の実測
//!   (`~/workspace/openfallout3/probe-kf/probe-out.log`, 2026-12-17)。
//!   攻撃系 KF 645 件 (一人称根 `characters\_1stperson` と三人称根
//!   `characters\_male` で同一ステム) を数え、各クリップの
//!   NiTextKeyExtraData を読んだ。
//! - 全ての攻撃クリップは打撃瞬間に "Hit" テキストキーを持つ
//!   (例: `1hpattack3` = 0.5 s 中 0.0333 s、`1hmattackleft_a` =
//!   1.1 s 中 0.2 s、`2hrattack3` = 1.3333 s 中 0.0333 s)。
//!   抜刀/納刀クリップは "Attach"/"Detach" キーで武器メッシュの
//!   表示切替時刻を持つ (`1hpequip` Attach 0.1667 s 等)。
//!   リロードクリップは Sound キーのみで装填キーは無い。
//! - NiTextKeyExtraData のレイアウトは references/nifxml/nif.xml
//!   L5180-5184 (名前 + Num Text Keys + (Time, Value) の列)。
//!   fo3_nif はこのブロックを未解析 (Unknown) のまま返すため
//!   (シーム S-PD-2 と同じ欠落)、ここで生バイトから復号する。
//!   KF は NIF 20.2.0.7 で、NiControllerSequence.text_keys が
//!   このブロックへの参照である (nif.xml L4217)。
//! - 武器クラスは WEAP レコード DNAM の animation_type
//!   (実データ検証 `player_canon_census_test`: Fists 0 /
//!   WeapPoliceBaton 1 / WeapBaseballBat 2 / Weap10mmPistol 3 /
//!   CG02WeapBBGun 5 / WeapBBGun 5)。接頭辞は出荷 KF の実測
//!   (0→h2h, 1→1hm, 2→2hm, 3→1hp, 5→2hr)。
//!   型 4/6/7/8/9 のクラスは Vault 導線に現れず実測していないため
//!   表を持たない (呼び出し側が従来の即時解決へ落とす)。

use std::io::Cursor;
use std::sync::Arc;

use fo3_nif::{NifBlock, NifFile};
use fo3_render::AnimationClip;
use fo3_vfs::VfsManager;

/// DNAM animation_type (`EWeaponType`) から決まるプレイヤーのアニメーションクラス。
/// 根拠: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:107-122`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimClass {
    /// 素手 (0)。
    HandToHand,
    /// 片手近接 (1、警棒等)。
    OneHandMelee,
    /// 両手近接 (2、バット等)。
    TwoHandMelee,
    /// 片手ピストル・エネルギー拳銃 (3 / 4)。
    OneHandPistol,
    /// 両手ライフル・エネルギーライフル (5 / 7)。
    TwoHandRifle,
    /// 両手自動火器 (6)。
    TwoHandAutomatic,
    /// 両手ハンドル重火器 (8)。
    TwoHandHandle,
    /// 両手ランチャー (9)。
    TwoHandLauncher,
    /// 片手手榴弾・投擲物 (10 / 13)。
    OneHandGrenade,
    /// 片手地雷・弁当箱地雷 (11 / 12)。
    OneHandMine,
}

impl AnimClass {
    /// DNAM animation_type (`EWeaponType` 0..=13) → クラス。
    pub fn from_anim_type(anim_type: u32) -> Option<Self> {
        match anim_type {
            0 => Some(Self::HandToHand),
            1 => Some(Self::OneHandMelee),
            2 => Some(Self::TwoHandMelee),
            3 | 4 => Some(Self::OneHandPistol),
            5 | 7 => Some(Self::TwoHandRifle),
            6 => Some(Self::TwoHandAutomatic),
            8 => Some(Self::TwoHandHandle),
            9 => Some(Self::TwoHandLauncher),
            10 | 13 => Some(Self::OneHandGrenade),
            11 | 12 => Some(Self::OneHandMine),
            _ => None,
        }
    }

    /// KF ファイル名の接頭辞。
    pub fn prefix(self) -> &'static str {
        match self {
            Self::HandToHand => "h2h",
            Self::OneHandMelee => "1hm",
            Self::TwoHandMelee => "2hm",
            Self::OneHandPistol => "1hp",
            Self::TwoHandRifle => "2hr",
            Self::TwoHandAutomatic => "2ha",
            Self::TwoHandHandle => "2hh",
            Self::TwoHandLauncher => "2hl",
            Self::OneHandGrenade => "1gt",
            Self::OneHandMine => "1gm",
        }
    }

    /// 銃クラスか (弾薬・装填・アイアンサイトの対象)。
    pub fn is_gun(self) -> bool {
        matches!(
            self,
            Self::OneHandPistol
                | Self::TwoHandRifle
                | Self::TwoHandAutomatic
                | Self::TwoHandHandle
                | Self::TwoHandLauncher
        )
    }

    /// ブロック可能なクラスか。出荷 KF にブロックセットがあるのは
    /// 近接 3 クラスのみ (銃クラスには block ファイルが存在しない)。
    /// 素手は接頭辞を持たない `mt` セットを使う (h2h 接頭辞の
    /// ブロックファイルは出荷データに存在しない)。
    pub fn block_stems(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::HandToHand => Some(("mtblockidle", "mtblockhit")),
            Self::OneHandMelee => Some(("1hmblockidle", "1hmblockhit")),
            Self::TwoHandMelee => Some(("2hmblockidle", "2hmblockhit")),
            _ => None,
        }
    }
}

/// 移動方向 (強攻撃のバリエーション選択用)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveDir {
    /// 静止。
    Still,
    /// 前進。
    Forward,
    /// 後退。
    Back,
    /// 左。
    Left,
    /// 右。
    Right,
}

/// 通常攻撃ステムの回転表 (接頭辞なしのサフィックス)。
/// 出荷 KF の実在を全て実測した (probe-out.log)。
/// 銃は attack3/attack4/attackleft/attackright (+2hr は attack5)、
/// 近接は attackleft_a/b と attackright_a/b、素手はそれに
/// attack3_a/b・attack4_a/b・attack5_a が加わる。
pub fn attack_suffixes(class: AnimClass) -> &'static [&'static str] {
    match class {
        AnimClass::HandToHand => &[
            "attackleft_a",
            "attackright_a",
            "attackleft_b",
            "attackright_b",
            "attack3_a",
            "attack4_a",
            "attack3_b",
            "attack4_b",
            "attack5_a",
        ],
        AnimClass::OneHandMelee | AnimClass::TwoHandMelee => {
            &["attackleft_a", "attackright_a", "attackleft_b", "attackright_b"]
        }
        AnimClass::OneHandPistol => &["attack3", "attack4", "attackleft", "attackright"],
        AnimClass::TwoHandRifle => {
            &["attack3", "attack4", "attackleft", "attackright", "attack5"]
        }
        AnimClass::TwoHandAutomatic | AnimClass::TwoHandHandle => {
            &["attackloop", "attack3", "attack4", "attackleft", "attackright"]
        }
        AnimClass::TwoHandLauncher => &["attack3", "attack4", "attackleft", "attackright"],
        AnimClass::OneHandGrenade => {
            &["attackthrow", "attackthrow2", "attackthrow3", "attackthrow4"]
        }
        AnimClass::OneHandMine => &["attackthrow", "attackthrow2"],
    }
}

/// 強攻撃ステムのサフィックス (移動方向別、出荷実測)。
/// 銃・投擲クラスには強攻撃が無い。
pub fn power_suffix(class: AnimClass, dir: MoveDir) -> Option<&'static str> {
    if !matches!(
        class,
        AnimClass::HandToHand | AnimClass::OneHandMelee | AnimClass::TwoHandMelee
    ) {
        return None;
    }
    Some(match dir {
        MoveDir::Still => "attackpower",
        MoveDir::Forward => "attackforwardpower",
        MoveDir::Back => "attackbackpower",
        MoveDir::Left => "attackleftpower",
        MoveDir::Right => "attackrightpower",
    })
}

/// 抜刀ステムのサフィックス (全クラス実在を実測)。
pub const EQUIP_SUFFIX: &str = "equip";
/// 納刀ステムのサフィックス。
pub const UNEQUIP_SUFFIX: &str = "unequip";
/// リロードステムのサフィックス (a〜k のうち a を使う)。
pub const RELOAD_SUFFIX: &str = "reloada";

/// 一人称/三人称の KF パスを組み立てる。
/// 一人称根は `characters\_1stperson`、三人称根は `characters\_male`
/// (出荷 BSA の実測。両根で同一ステムが揃う)。
pub fn clip_path(first_person: bool, stem: &str) -> String {
    if first_person {
        format!("meshes\\characters\\_1stperson\\{}.kf", stem)
    } else {
        format!("meshes\\characters\\_male\\{}.kf", stem)
    }
}

/// クラスとサフィックスから完全なステム名を作る。
pub fn stem_of(class: AnimClass, suffix: &str) -> String {
    format!("{}{}", class.prefix(), suffix)
}

/// 読み込んだクリップと、そのテキストキーから引いた要所時刻。
pub struct LoadedClip {
    /// KF 本体。
    pub kf: Arc<NifFile>,
    /// 再生クリップ (シーケンス名・区間・周波数)。
    pub clip: AnimationClip,
    /// "Hit" キーのクリップ時刻 (秒)。攻撃の打撃瞬間。
    pub hit_time: Option<f32>,
    /// "Attach" キーのクリップ時刻 (秒)。抜刀時の武器表示瞬間。
    pub attach_time: Option<f32>,
    /// "Detach" キーのクリップ時刻 (秒)。納刀時の武器消去瞬間。
    pub detach_time: Option<f32>,
}

/// KF の NiTextKeyExtraData からテキストキー列を抽出する。
///
/// `fo3_nif` の型付きブロック `NifBlock::NiTextKeyExtraData` を優先して読み、
/// 合成テスト等で `NifBlock::Unknown` として与えられた場合も互換復号する。
/// 戻り値は (クリップ時刻, キー文字列) の列。
pub fn extract_text_keys(kf: &NifFile) -> Vec<(f32, String)> {
    let mut keys_ref: i32 = -1;
    for block in &kf.blocks {
        if let NifBlock::NiControllerSequence(seq) = block {
            keys_ref = seq.text_keys;
            break;
        }
    }
    if keys_ref < 0 {
        return Vec::new();
    }
    let Some(block) = kf.blocks.get(keys_ref as usize) else {
        return Vec::new();
    };
    match block {
        NifBlock::NiTextKeyExtraData(tk) => tk
            .keys
            .iter()
            .filter_map(|k| kf.get_string(k.value_index).map(|v| (k.time, v.to_string())))
            .collect(),
        NifBlock::Unknown { type_name, data }
            if type_name == "NiTextKeyExtraData" && data.len() >= 8 =>
        {
            let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
            let mut out = Vec::with_capacity(count);
            for i in 0..count {
                let off = 8 + i * 8;
                if off + 8 > data.len() {
                    break;
                }
                let time = f32::from_le_bytes(data[off..off + 4].try_into().unwrap());
                let value_idx = u32::from_le_bytes(data[off + 4..off + 8].try_into().unwrap());
                if let Some(value) = kf.get_string(value_idx) {
                    out.push((time, value.to_string()));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// VFS から KF を読み、クリップと要所時刻を用意する。
pub fn load_clip(vfs: &mut VfsManager, path: &str) -> Option<LoadedClip> {
    let bytes = vfs.read(path).ok()?;
    let kf = NifFile::read(&mut Cursor::new(bytes)).ok()?;
    let clip = AnimationClip::from_kf(&kf)?;
    let keys = extract_text_keys(&kf);
    let find = |name: &str| {
        keys.iter()
            .find(|(_, v)| v.eq_ignore_ascii_case(name))
            .map(|(t, _)| *t)
    };
    Some(LoadedClip {
        kf: Arc::new(kf),
        clip,
        hit_time: find("Hit"),
        attach_time: find("Attach"),
        detach_time: find("Detach"),
    })
}

/// クリップの再生タイミング (武器速度倍率を適用した実時間換算)。
///
/// AnimationPlayer は `elapsed × frequency` をクリップ時刻として
/// 進める。武器の DNAM speed は周波数への倍率として適用する
/// (適用は呼び出し側が clip.frequency を書き換えて行う)。
/// キー時刻 τ の発火実時間は (τ − start) / (frequency × speed)。
pub struct ClipTiming {
    /// クリップ全体の実時間長 (秒)。
    pub total: f32,
    /// Hit キーの発火実時間 (秒)。
    pub hit_at: Option<f32>,
    /// Attach キーの発火実時間 (秒)。
    pub attach_at: Option<f32>,
    /// Detach キーの発火実時間 (秒)。
    pub detach_at: Option<f32>,
}

/// クリップと速度倍率からタイミングを計算する。
pub fn timing(loaded: &LoadedClip, speed_mult: f32) -> ClipTiming {
    let rate = loaded.clip.frequency * if speed_mult > 0.0 { speed_mult } else { 1.0 };
    let rate = if rate > 0.0 { rate } else { 1.0 };
    let start = loaded.clip.start_time;
    let conv = |t: Option<f32>| t.map(|v| ((v - start) / rate).max(0.0));
    ClipTiming {
        total: (loaded.clip.duration / rate).max(0.0),
        hit_at: conv(loaded.hit_time),
        attach_at: conv(loaded.attach_time),
        detach_at: conv(loaded.detach_time),
    }
}
