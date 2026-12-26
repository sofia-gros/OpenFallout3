//! プレイヤーのロコモーション状態と、各状態が出荷データの
//! どの KF ファイルに対応するかを示す経路表。
//!
//! 経路表は 2026-12-17 に出荷 Meshes BSA の実レイアウトを
//! 全数センサスして確定した (S-PLR-1 / S-PLR-3 の修正)。
//! 実在レイアウトの要点:
//! - 三人称の方向系 8 件は `_male\locomotion\male\` 配下にのみ
//!   存在する (旧表の `locomotion\mt*.kf` は実在しない)。
//! - 三人称のジャンプは `_male` ルートの mtjumploop.kf /
//!   mtjumpland.kf のみで、jumpstart 相当のファイルは出荷
//!   データに存在しない (JumpStart は mtjumploop を使う)。
//! - 子供系は `_male\locomotion\child\` の方向 8 件のみ
//!   (待機・旋回・スニーク・ジャンプは成人表へフォールバック)。
//! - 幼児系は一人称ツリー `_1stperson\locomotion\toddler\`
//!   の方向 8 件のみで、これは一人称腕アクターの表である
//!   (三人称体へは子供系を使う。S-PLR-3 の経路修正)。
//! - 一人称の方向系はクラス接頭辞 mt / 1hm / 1hp の 3 系統
//!   のみが `locomotion\` 配下に存在する。それ以外のクラス
//!   (2hm / 2hr 等) の方向セットは出荷データに無く、唯一
//!   全クラス共通の mt 系統へフォールバックする。
//! - 一人称の旋回・スニークは素手セットのみが実在する
//!   (旋回は _1stperson ルート、スニークは sneakmt* 系統)。

/// ロコモーションの状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocomotionState {
    /// 待機。
    Idle,
    /// 前進 (歩行)。
    WalkForward,
    /// 前進 (走行)。
    RunForward,
    /// 後退 (歩行)。
    WalkBackward,
    /// 後退 (走行)。
    RunBackward,
    /// 左移動 (歩行)。
    WalkLeft,
    /// 左移動 (走行)。
    RunLeft,
    /// 右移動 (歩行)。
    WalkRight,
    /// 右移動 (走行)。
    RunRight,
    /// 左旋回 (静止中)。
    TurnLeft,
    /// 右旋回 (静止中)。
    TurnRight,
    /// ジャンプ開始。
    JumpStart,
    /// ジャンプ中 (滞空ループ)。
    JumpLoop,
    /// 着地。
    JumpLand,
    /// スニーク待機。
    SneakIdle,
    /// スニーク前進 (歩行)。
    SneakWalkForward,
    /// スニーク前進 (走行)。
    SneakRunForward,
    /// スニーク後退。
    SneakBackward,
    /// スニーク左移動。
    SneakLeft,
    /// スニーク右移動。
    SneakRight,
}

impl LocomotionState {
    /// 全状態の一覧 (クリップ読み込みの走査用)。
    pub const ALL: [LocomotionState; 20] = [
        LocomotionState::Idle,
        LocomotionState::WalkForward,
        LocomotionState::RunForward,
        LocomotionState::WalkBackward,
        LocomotionState::RunBackward,
        LocomotionState::WalkLeft,
        LocomotionState::RunLeft,
        LocomotionState::WalkRight,
        LocomotionState::RunRight,
        LocomotionState::TurnLeft,
        LocomotionState::TurnRight,
        LocomotionState::JumpStart,
        LocomotionState::JumpLoop,
        LocomotionState::JumpLand,
        LocomotionState::SneakIdle,
        LocomotionState::SneakWalkForward,
        LocomotionState::SneakRunForward,
        LocomotionState::SneakBackward,
        LocomotionState::SneakLeft,
        LocomotionState::SneakRight,
    ];

    /// 方向系 8 状態かどうか (年齢バリアントが存在するのは
    /// この 8 状態のみ)。
    pub fn is_directional(self) -> bool {
        matches!(
            self,
            LocomotionState::WalkForward
                | LocomotionState::RunForward
                | LocomotionState::WalkBackward
                | LocomotionState::RunBackward
                | LocomotionState::WalkLeft
                | LocomotionState::RunLeft
                | LocomotionState::WalkRight
                | LocomotionState::RunRight
        )
    }

    /// 三人称・成人の KF 相対パス (meshes\ からの相対)。
    ///
    /// 方向系は `locomotion\male\` 配下、ジャンプ系は `_male`
    /// ルートが実在レイアウト (S-PLR-1 修正、2026-12-17 実測)。
    /// jumpstart 相当のファイルは出荷データに存在しないため、
    /// JumpStart は滞空ループの mtjumploop.kf を使う。
    pub fn kf_relative_path(&self) -> &'static str {
        match self {
            LocomotionState::Idle => "characters\\_male\\locomotion\\mtidle.kf",
            LocomotionState::WalkForward => "characters\\_male\\locomotion\\male\\mtforward.kf",
            LocomotionState::RunForward => {
                "characters\\_male\\locomotion\\male\\mtfastforward.kf"
            }
            LocomotionState::WalkBackward => {
                "characters\\_male\\locomotion\\male\\mtbackward.kf"
            }
            LocomotionState::RunBackward => {
                "characters\\_male\\locomotion\\male\\mtfastbackward.kf"
            }
            LocomotionState::WalkLeft => "characters\\_male\\locomotion\\male\\mtleft.kf",
            LocomotionState::RunLeft => "characters\\_male\\locomotion\\male\\mtfastleft.kf",
            LocomotionState::WalkRight => "characters\\_male\\locomotion\\male\\mtright.kf",
            LocomotionState::RunRight => "characters\\_male\\locomotion\\male\\mtfastright.kf",
            LocomotionState::TurnLeft => "characters\\_male\\locomotion\\mtturnleft.kf",
            LocomotionState::TurnRight => "characters\\_male\\locomotion\\mtturnright.kf",
            LocomotionState::JumpStart => "characters\\_male\\mtjumploop.kf",
            LocomotionState::JumpLoop => "characters\\_male\\mtjumploop.kf",
            LocomotionState::JumpLand => "characters\\_male\\mtjumpland.kf",
            LocomotionState::SneakIdle => "characters\\_male\\sneakmtidle.kf",
            LocomotionState::SneakWalkForward => "characters\\_male\\sneakmtforward.kf",
            LocomotionState::SneakRunForward => "characters\\_male\\sneakmtfastforward.kf",
            LocomotionState::SneakBackward => "characters\\_male\\sneakmtbackward.kf",
            LocomotionState::SneakLeft => "characters\\_male\\sneakmtleft.kf",
            LocomotionState::SneakRight => "characters\\_male\\sneakmtright.kf",
        }
    }

    /// 三人称・子供 (CG02 の 10 歳体) の KF 相対パス。
    ///
    /// 出荷データに子供系が存在するのは方向 8 件のみで、
    /// それ以外は None (呼び出し側が成人表へフォールバック
    /// する)。S-PLR-3 で新設した表。
    pub fn kf_relative_path_child(&self) -> Option<&'static str> {
        Some(match self {
            LocomotionState::WalkForward => "characters\\_male\\locomotion\\child\\mtforward.kf",
            LocomotionState::RunForward => {
                "characters\\_male\\locomotion\\child\\mtfastforward.kf"
            }
            LocomotionState::WalkBackward => {
                "characters\\_male\\locomotion\\child\\mtbackward.kf"
            }
            LocomotionState::RunBackward => {
                "characters\\_male\\locomotion\\child\\mtfastbackward.kf"
            }
            LocomotionState::WalkLeft => "characters\\_male\\locomotion\\child\\mtleft.kf",
            LocomotionState::RunLeft => "characters\\_male\\locomotion\\child\\mtfastleft.kf",
            LocomotionState::WalkRight => "characters\\_male\\locomotion\\child\\mtright.kf",
            LocomotionState::RunRight => "characters\\_male\\locomotion\\child\\mtfastright.kf",
            _ => return None,
        })
    }

    /// 一人称腕・幼児の KF 相対パス。
    ///
    /// 幼児セットは一人称ツリー
    /// (`_1stperson\locomotion\toddler\`) にのみ存在する
    /// ため、本表は一人称腕アクター専用である (S-PLR-3 の
    /// 経路修正: 旧実装は三人称体の状態機械がこの表を消費
    /// していた)。存在するのは方向 8 件のみで、それ以外は
    /// None (呼び出し側が一人称・成人の表へフォールバック)。
    /// 幼児のジャンプは方向別変種しか無く、中立のジャンプは
    /// 成人表の mt 系統を使う。
    pub fn kf_relative_path_toddler(&self) -> Option<&'static str> {
        Some(match self {
            LocomotionState::WalkForward => {
                "characters\\_1stperson\\locomotion\\toddler\\mtforward_toddler.kf"
            }
            LocomotionState::RunForward => {
                "characters\\_1stperson\\locomotion\\toddler\\mtfastforward_toddler.kf"
            }
            LocomotionState::WalkBackward => {
                "characters\\_1stperson\\locomotion\\toddler\\mtbackward_toddler.kf"
            }
            LocomotionState::RunBackward => {
                "characters\\_1stperson\\locomotion\\toddler\\mtfastbackward_toddler.kf"
            }
            LocomotionState::WalkLeft => {
                "characters\\_1stperson\\locomotion\\toddler\\mtleft_toddler.kf"
            }
            LocomotionState::RunLeft => {
                "characters\\_1stperson\\locomotion\\toddler\\mtfastleft_toddler.kf"
            }
            LocomotionState::WalkRight => {
                "characters\\_1stperson\\locomotion\\toddler\\mtright_toddler.kf"
            }
            LocomotionState::RunRight => {
                "characters\\_1stperson\\locomotion\\toddler\\mtfastright_toddler.kf"
            }
            _ => return None,
        })
    }

    /// 一人称腕・成人の KF 相対パス。`weapon_class` は WEAP
    /// レコード DNAM のアニメーション種別 (0=素手, 1=1HM,
    /// 3=1HP, ...)。
    ///
    /// 方向系のクラス別セットが `locomotion\` 配下に実在
    /// するのは接頭辞 mt (素手) / 1hm (クラス 1) / 1hp
    /// (クラス 3) のみ。それ以外のクラスは全クラス共通の
    /// mt 系統へフォールバックする (出荷データに当該
    /// クラスの方向セット自体が無いため)。ジャンプも同じ
    /// 接頭辞規則で _1stperson ルートのファイルを指す。
    /// 旋回とスニークは素手セットのみが実在するため全
    /// クラス共通。jumpstart 相当は一人称にも存在せず、
    /// JumpStart は jumploop を使う (三人称表と同じ規則)。
    pub fn kf_relative_path_first_person(&self, weapon_class: u32) -> String {
        // 原典 EWeaponType (modelloader_weapon_declarations.h:107-122):
        // 0=h2h, 1=1hm, 2=2hm, 3/4=1hp, 5/7=2hr, 6=2ha, 8=2hh, 9=2hl。
        let prefix = match weapon_class {
            1 => "1hm",
            3 | 4 => "1hp",
            _ => "mt",
        };
        // 原典 _1stperson: 武器構え時の待機姿勢は武器種別ごとの aim クリップを使用
        // (BB ガン = 2hr (5/7) -> 2hraim.kf、ピストル = 1hp (3/4) -> 1hpaim.kf 等)。
        // mtidle.kf のままだと素手の腕が画面下へ下がり指先しか映らない。
        let idle_kf = match weapon_class {
            1 => "1hmaim.kf",
            2 => "2hmaim.kf",
            3 | 4 => "1hpaim.kf",
            5 | 7 => "2hraim.kf",
            6 => "2haaim.kf",
            8 => "2hhaim.kf",
            9 => "2hlaim.kf",
            _ => "mtidle.kf",
        };
        let rel = match self {
            LocomotionState::Idle => idle_kf.to_string(),
            LocomotionState::WalkForward => format!("locomotion\\{prefix}forward.kf"),
            LocomotionState::RunForward => format!("locomotion\\{prefix}fastforward.kf"),
            LocomotionState::WalkBackward => format!("locomotion\\{prefix}backward.kf"),
            LocomotionState::RunBackward => format!("locomotion\\{prefix}fastbackward.kf"),
            LocomotionState::WalkLeft => format!("locomotion\\{prefix}left.kf"),
            LocomotionState::RunLeft => format!("locomotion\\{prefix}fastleft.kf"),
            LocomotionState::WalkRight => format!("locomotion\\{prefix}right.kf"),
            LocomotionState::RunRight => format!("locomotion\\{prefix}fastright.kf"),
            LocomotionState::TurnLeft => "mtturnleft.kf".to_string(),
            LocomotionState::TurnRight => "mtturnright.kf".to_string(),
            LocomotionState::JumpStart => format!("{prefix}jumploop.kf"),
            LocomotionState::JumpLoop => format!("{prefix}jumploop.kf"),
            LocomotionState::JumpLand => format!("{prefix}jumpland.kf"),
            LocomotionState::SneakIdle => "sneakmtidle.kf".to_string(),
            LocomotionState::SneakWalkForward => "sneakmtforward.kf".to_string(),
            LocomotionState::SneakRunForward => "sneakmtfastforward.kf".to_string(),
            LocomotionState::SneakBackward => "sneakmtbackward.kf".to_string(),
            LocomotionState::SneakLeft => "sneakmtleft.kf".to_string(),
            LocomotionState::SneakRight => "sneakmtright.kf".to_string(),
        };
        format!("characters\\_1stperson\\{rel}")
    }
}
