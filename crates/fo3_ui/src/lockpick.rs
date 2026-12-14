//! ロックピック (LockPickMenu) の挙動モデル。
//!
//! 根拠 (Fallout3.exe v1.7.0.3):
//! - バンド判定 / 逆引き (iLockLevelMax* GMST との比較)
//! - メニュー生成全体 (スキルゲート、Force Lock 表示、ラベル群、
//!   生成副作用の順序)
//! - Force Lock 確率 (リスティングで確定)
//! - 甘い位置の抽選 (バンド補間と区間タイル構築)、ピック移動と
//!   停止角 (入力 delta + タイル特性 + 区間走査)
//! - 毎フレーム処理 (tick 差分を時間源とする状態機械: 回転 90 度/秒、
//!   角度減衰、閾値音、拘束時のピック体力ドレイン、破損、リセット)
//!
//! タイル空間が正本。正規化 [0, 1] 表現はビューア表示用の鏡像として
//! 併せて保持する。

use crate::conv;
use crate::rng::UiRng;
use crate::settings::UiSettings;

/// 錠前レベル (0..=255) から難易度バンド (0=Very Easy .. 5=Impossible) を引く。
/// 各バンドの上限 GMST との比較。
pub fn lock_band(level: i32, settings: &UiSettings) -> u8 {
    if level <= settings.get_int("iLockLevelMaxVeryEasy") {
        0
    } else if level <= settings.get_int("iLockLevelMaxEasy") {
        1
    } else if level <= settings.get_int("iLockLevelMaxAverage") {
        2
    } else if level <= settings.get_int("iLockLevelMaxHard") {
        3
    } else if level > settings.get_int("iLockLevelMaxVeryHard") {
        5
    } else {
        4
    }
}

/// バンドからそのバンドの最大レベルを引く。
/// 範囲外のバンドは 0。
pub fn band_max_level(band: u8, settings: &UiSettings) -> i32 {
    match band {
        0 => settings.get_int("iLockLevelMaxVeryEasy"),
        1 => settings.get_int("iLockLevelMaxEasy"),
        2 => settings.get_int("iLockLevelMaxAverage"),
        3 => settings.get_int("iLockLevelMaxHard"),
        4 => settings.get_int("iLockLevelMaxVeryHard"),
        5 => settings.get_int("iLockLevelMaxImpossible"),
        _ => 0,
    }
}

/// メニューが使うバンド。メニュー生成のクランプ:
/// 1 未満は 0、3 超は 4 (Impossible も Very Hard バンドで開く)。
pub fn menu_band(band: u8) -> u8 {
    if band < 1 {
        0
    } else if band > 3 {
        4
    } else {
        band
    }
}

/// バンドに必要な Lockpick スキル。原典は実行時テーブル
/// (バンド別必要スキル表) を引く。表のバイナリ値そのものは未確定の
/// ため seam 供給とし、既定ではバンド最大レベル {0, 25, 50, 75, 100}
/// (band 0..=4) と一致するという従来対応付けを使う (**未証明**)。
/// 確定した表を使う場合は `LockMenuTables::required_skill` を渡すこと。
pub fn required_skill(band: u8, settings: &UiSettings) -> i32 {
    band_max_level(menu_band(band), settings)
}

/// スキルゲートの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockGate {
    /// メニューを開ける。band は錠前のバンド、menu_band は表示バンド。
    Allowed { band: u8, menu_band: u8 },
    /// スキル不足。原典は "You need a lockpick skill of %d to pick this
    /// lock." を表示してメニューを開かない。
    SkillTooLow { band: u8, required: i32 },
}

/// 錠前レベルとプレイヤーの Lockpick スキルからゲートを判定する。
/// これは対象参照がある場合の判定 (対象参照が無い場合は原典では
/// ゲート自体が無い。生成全体は `open_lock_menu` を参照)。
pub fn gate(level: i32, skill: i32, settings: &UiSettings) -> LockGate {
    let band = lock_band(level, settings);
    let required = required_skill(band, settings);
    if skill < required {
        LockGate::SkillTooLow { band, required }
    } else {
        LockGate::Allowed {
            band,
            menu_band: menu_band(band),
        }
    }
}

/// メニュー生成で使う表と文字列の供給口 (seam)。
/// 必要スキル表とレベル名表は実行時テーブルの値で、バイナリ値の
/// 確定までは供給側が渡す。既定値は従来対応付け (バンド最大レベル)
/// で、**未証明**。
#[derive(Clone, Debug)]
pub struct LockMenuTables {
    /// バンド別必要スキル (band 0..=4)。
    pub required_skill: [i32; 5],
    /// バンド別レベル名 (null 相当は None)。
    pub level_names: [Option<String>; 5],
    /// スキルラベルの接頭文字列。
    pub skill_name: String,
    /// ゲート通知の書式 (%d が必要スキルに置換される)。
    pub gate_message_format: String,
}

impl LockMenuTables {
    /// 設定 (GMST) から既定の表を組む。
    pub fn from_settings(settings: &UiSettings) -> Self {
        Self {
            required_skill: [
                band_max_level(0, settings),
                band_max_level(1, settings),
                band_max_level(2, settings),
                band_max_level(3, settings),
                band_max_level(4, settings),
            ],
            level_names: [None, None, None, None, None],
            skill_name: String::new(),
            gate_message_format:
                "You need a lockpick skill of %d to pick this lock.".to_string(),
        }
    }
}

/// メニュー読み込みの結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockMenuLoad {
    /// XML を読み、メニュー種別が一致した。
    Ready,
    /// メニューは作られたが種別が違う (破棄対象になり得る)。
    WrongKind { created: bool },
    /// メニューが得られなかった。
    Missing,
}

/// ロックピックメニュー生成のホスト側操作 (seam)。
pub trait LockMenuHost {
    /// 既存メニュー (同種) が存在するか。
    fn existing_menu_present(&mut self) -> bool;
    /// 既存メニューを削除する。
    fn delete_existing_menu(&mut self);
    /// lockpick_menu.xml を読み、メニュー種別を確認する。
    fn load_menu(&mut self) -> LockMenuLoad;
    /// 種別不一致のメニューを破棄する。
    fn delete_menu(&mut self);
    /// 16 タイル全てが非 null か。
    fn tiles_all_present(&mut self) -> bool;
    /// ルートタイルの不透明度特性値。
    fn root_opacity_trait(&mut self) -> f32;
    /// ルートタイルへ不透明度を設定する。
    fn set_root_opacity(&mut self, opacity: f32);
    /// 大域の不透明度。
    fn global_opacity(&mut self) -> f32;
    /// デバッグ特性を設定する。
    fn set_debug_trait(&mut self, debug: bool);
    /// ピック数ラベルを設定する。
    fn set_pick_count_label(&mut self, text: &str);
    /// スキルラベルを設定する。
    fn set_skill_label(&mut self, text: &str);
    /// レベル名ラベルを設定する (None は null 相当)。
    fn set_level_name_label(&mut self, text: Option<&str>);
    /// 体力ラベルを設定する。
    fn set_pick_health_label(&mut self, text: &str);
    /// タイル[1] へ float 値と int 値を設定する。
    fn set_tile1_values(&mut self, float_value: f32, int_value: i32);
    /// 非 ENGLISH 時のラベル差し替えを行う。
    fn set_localized_labels(&mut self);
    /// ピック初期化手続きを呼ぶ。
    fn setup_pick(&mut self);
    /// 甘い位置の初期化手続きを呼ぶ。
    fn setup_sweet(&mut self);
    /// 仕上げ手続きを呼ぶ。
    fn finish(&mut self);
    /// ゲートで弾かれた通知 (メッセージ + アイコン + 音) を出す。
    fn notify_gate_blocked(&mut self, message: &str);
}

/// メニュー生成の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenOutcome {
    /// スキル不足で弾かれた (対象参照がある場合のみ)。
    Blocked { required: i32 },
    /// 生成に失敗した。
    Failed,
    /// 生成された。level は 0..4 にクランプされたバンド。
    Opened { level: u8 },
}

/// ロックピックメニュー生成全体。原典の文順:
///
/// レベル決定 (対象参照があればその値をバンド変換、無ければ引数を
/// そのまま) → 0..4 クランプ → スキルゲート (対象参照がある場合のみ。
/// 不足なら通知を出して失敗) → 既存メニュー削除 → XML 読込と種別確認
/// → 16 タイル検査 (1 つでも欠ければ失敗。破棄はしない) →
/// 不透明度特性が 6006.0 または 102.0 (double) のときだけ不透明度設定
/// → デバッグ特性 → ピック数ラベル → スキルラベル
/// ("%s [%d" に "%]" を連結) → レベル名 → "PICK HEALTH: 100%" →
/// タイル[1] へ float 1.0 と int (参照があればその値、無ければ 0) →
/// 非 ENGLISH 時のラベル差し替え → ピック初期化 → 甘い位置初期化 →
/// 仕上げ の順で呼び、ルートを返す。
/// 種別不一致でメニューが作られていれば破棄して失敗。
#[allow(clippy::too_many_arguments)]
pub fn open_lock_menu(
    host: &mut impl LockMenuHost,
    has_ref: bool,
    ref_level_value: Option<i32>,
    ai_lock_level: i32,
    player_skill: i32,
    debug: bool,
    tables: &LockMenuTables,
    english: bool,
    pick_count: i32,
    ref_pick_value: i32,
    settings: &UiSettings,
) -> OpenOutcome {
    let existing = host.existing_menu_present();
    let raw_level = if has_ref {
        lock_band(ref_level_value.unwrap_or(0), settings) as i32
    } else {
        ai_lock_level
    };
    let level = raw_level.max(0).min(4);
    let required = tables.required_skill[level as usize];
    if has_ref && player_skill < required {
        let message = tables
            .gate_message_format
            .replacen("%d", &required.to_string(), 1);
        host.notify_gate_blocked(&message);
        return OpenOutcome::Blocked { required };
    }
    if existing {
        host.delete_existing_menu();
    }
    match host.load_menu() {
        LockMenuLoad::Ready => {}
        LockMenuLoad::WrongKind { created } => {
            if created {
                host.delete_menu();
            }
            return OpenOutcome::Failed;
        }
        LockMenuLoad::Missing => return OpenOutcome::Failed,
    }
    if !host.tiles_all_present() {
        return OpenOutcome::Failed;
    }
    let trait_value = host.root_opacity_trait();
    if trait_value == 6006.0 || trait_value as f64 == 102.0 {
        let opacity = host.global_opacity();
        host.set_root_opacity(opacity);
    }
    host.set_debug_trait(debug);
    host.set_pick_count_label(&format!("{pick_count}"));
    let chance = force_lock_chance(player_skill, required, settings);
    host.set_skill_label(&format!("{} [{}%]", tables.skill_name, chance));
    let level_name = tables.level_names[level as usize].as_deref();
    host.set_level_name_label(level_name);
    host.set_pick_health_label("PICK HEALTH: 100%");
    host.set_tile1_values(1.0, if has_ref { ref_pick_value } else { 0 });
    if !english {
        host.set_localized_labels();
    }
    host.setup_pick();
    host.setup_sweet();
    host.finish();
    OpenOutcome::Opened {
        level: level as u8,
    }
}

/// Force Lock の成功率 (%)。原典のリスティングそのまま:
/// `clamp(trunc(fLockSkillBase) + skill - required, 0, 100)`。
pub fn force_lock_chance(skill: i32, required: i32, settings: &UiSettings) -> i32 {
    let v = conv::ftol_trunc(settings.get("fLockSkillBase")) + skill - required;
    if v >= 100 {
        100
    } else if v <= 0 {
        0
    } else {
        v
    }
}

/// Force Lock の成否ロール (百分率ロール。% 値そのものは原典確定、
/// ロールの実装はモデル側)。
pub fn force_lock_roll(chance_percent: i32, rng: &mut impl UiRng) -> bool {
    if chance_percent <= 0 {
        return false;
    }
    if chance_percent >= 100 {
        return true;
    }
    (rng.below(100) as i32) < chance_percent
}

/// 解錠時の経験値 (iXPRewardPickLock)。
pub fn xp_reward(settings: &UiSettings) -> i32 {
    settings.get_int("iXPRewardPickLock")
}

/// ロックピック中の状態。毎フレーム処理の状態機械の番号に対応する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockpickState {
    /// 導入アニメ 1 (状態 0)。
    Intro0,
    /// 導入アニメ 2 (状態 1)。
    Intro1,
    /// ピック位置の調整中 (状態 2)。
    Positioning,
    /// トルクを掛けてシリンダ回転中 (状態 3)。
    Turning,
    /// 拘束 (バインド) 状態 (状態 4)。
    Bound,
    /// ピック破損後のアニメ (状態 5)。
    Broken,
    /// リセット処理 (状態 6)。
    Resetting,
    /// 終了確認 (状態 7)。検査対象シーケンスが状態 2 でなくなると
    /// 終了シーケンス (ホスト側) が走る。
    ExitCheck,
    /// 解錠済み (ビューア側の終了表示用。原典では解錠シーケンスが
    /// 状態を進めずに副作用で完結する)。
    Opened,
}

/// セッションイベント。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LockpickEvent {
    /// 停止角が 90 度に達して解錠した。
    Opened,
    /// シリンダが拘束された。
    BoundStarted,
    /// ピック体力が尽きて破損した。
    PickBroke,
    /// トルクを離してピック位置調整に戻った。
    Released,
    /// リセットが完了し、次の試行へ移った。
    Reset,
    /// 甘い位置の引き直しが必要 (リセット時の再初期化)。
    NeedsSweetReset,
    /// 状態 7 の終了シーケンスが発火した (ホスト側で閉じる処理)。
    Exited,
}

/// 閾値音 (30 度 / 60 度を跨いだとき)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThresholdSound {
    /// 30 度の閾値。
    Deg30,
    /// 60 度の閾値。
    Deg60,
}

/// 1 フレーム分の入力 (tick ベース)。
#[derive(Clone, Copy, Debug)]
pub struct TickFrame {
    /// 現在のミリ秒ティック (時間源は tick 差分)。
    pub tick_ms: u32,
    /// ゲームパッド使用中か。
    pub pad_active: bool,
    /// パッド軸の生値 (軸 9)。パッド時のみ意味を持つ。
    pub axis_raw: i32,
    /// 非パッド時のトルクキー保持。
    pub key_held: bool,
    /// 強制トルクフラグ (保持扱いになり、アナログ量は 1.0 になる)。
    pub force_torque: bool,
    /// 導入/破損アニメが終了したか (状態 0/1/5 の遷移条件)。
    pub intro_seq_done: bool,
    /// 対象参照があるか (解錠副作用と状態 6 の分岐)。
    pub has_ref: bool,
    /// ピック残数タイルが 0 でないか (状態 6 の分岐)。
    pub picks_remaining: bool,
    /// メニュークラスが許可されるか (ゲート入力)。偽の間は導入
    /// スキップの早期 return が効き、状態 2 の本体・状態 5・状態 6 は
    /// 進まない。状態 3/4 では「離した」扱いで状態 2 へ戻る。
    pub class_allowed: bool,
    /// 導入スキップ解除キーのビットが立っているか (インタフェース
    /// 種別でキーが切り替わる判定の結果を供給側が渡す)。
    pub intro_skip_key: bool,
    /// 状態 2 の入力バインド判定が偽だった場合に導入スキップ
    /// フラグへ代入される値。None は判定が真で代入が無いこと。
    pub intro_binding: Option<bool>,
    /// 状態 7 で検査するシーケンスが状態 2 でなくなったか。
    pub exit_sequence_done: bool,
}

/// 1 フレームの更新結果。
#[derive(Clone, Debug, Default)]
pub struct TickOutcome {
    pub events: Vec<LockpickEvent>,
    /// 閾値を跨いだ音 (上下両方向)。
    pub threshold_sounds: Vec<ThresholdSound>,
    /// 解錠時の経験値授与・所有者/犯罪処理の副作用が発火したか
    /// (対象参照があり、錠前側の授与済みフラグが立っていない場合)。
    pub unlock_side_effects: bool,
}

/// パッド軸のアナログ量: |軸| <= 8689.0f で 0、そうでなければ
/// -軸 / 32767.0。
pub fn pad_analog(axis_raw: i32) -> f32 {
    let axis = if (axis_raw as f32).abs() <= 8689.0 {
        0
    } else {
        axis_raw
    };
    -(axis as f32) / 32767.0
}

/// バンド補間の入力 (甘い位置の初期化)。
#[derive(Clone, Copy, Debug)]
pub struct BandSetup {
    /// バンドの下限値 (必要スキル表側)。
    pub band_min: i32,
    /// バンドの上限値。
    pub band_max: i32,
    /// 対象のレベル値。
    pub level_value: i32,
    /// 設定値ペア 1 (下限側, 上限側)。
    pub pair_a: (i32, i32),
    /// 設定値ペア 2 (下限側, 上限側)。
    pub pair_b: (i32, i32),
    /// タイル幅 (甘い位置のスケール)。
    pub tile_width: f32,
}

/// 区間タイル 1 個 (甘い位置の初期化で構築される)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentTile {
    /// 種別特性 (i + 16)。
    pub kind: i32,
    /// 幅特性 ((甘い位置 - range) * 2)。
    pub width: f32,
    /// 開始位置特性 (range)。
    pub start_pos: f32,
    /// 段特性 (6 から減少)。
    pub step: f32,
    /// 色特性 (r, g, b) x 255。
    pub color: [f32; 3],
}

/// 甘い位置の初期化結果。
#[derive(Clone, Debug, PartialEq)]
pub struct SweetSpot {
    /// 補間された設定値 1 (int 切り捨て)。
    pub value_a: i32,
    /// 補間された設定値 2 (int 切り捨て)。
    pub value_b: i32,
    /// ラベル文字列 (設定値のテキスト化)。
    pub label_a: String,
    pub label_b: String,
    /// 中心値 (value_b + value_a / 2、int 演算)。
    pub centre: i32,
    /// 甘い位置 (タイル単位)。
    pub sweet: f32,
    /// 区間タイル 6 個。
    pub segments: Vec<SegmentTile>,
}

/// C 式の Min/Max (比較が偽なら第二引数側を返す素朴な形)。
fn c_min(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}
fn c_max(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

/// 甘い位置の初期化。原典の文順:
///
/// - fraction = clamp((level - min) / ((float)(max - min) * 2.0), 0, 1)
/// - 2 組の設定値ペアを fraction で線形補間し int へ切り捨て、
///   テキスト化してタイルへ設定する
/// - centre = value_b + value_a / 2 (int 演算)
/// - 甘い位置 = タイル幅 x (rand_u32 x 2^-32 の float 化) を
///   [centre, 幅 - centre] にクランプ (タイル単位)
/// - 区間タイル 6 個を構築: range 初期値は (int)(甘い位置 - value_a/2)、
///   各タイルは kind=i+16、幅=(甘い位置-range)*2、開始=range、段は
///   6 から減少、色は初回が純緑 (0,1,0) で以後
///   count = 緑 + (赤 - 緑) * (i / 5.0) を x255 で格納。
///   range は value_b / -5 (int 除算) ずつ進む。
pub fn setup_sweet_spot(rand_u32: u32, setup: &BandSetup) -> SweetSpot {
    let angle = setup.band_max - setup.band_min;
    let fraction = c_max(
        c_min(
            (setup.level_value - setup.band_min) as f32 / ((angle as f32) * 2.0),
            1.0,
        ),
        0.0,
    );
    let value_a = (setup.pair_a.0 as f32
        + (setup.pair_a.1 - setup.pair_a.0) as f32 * fraction) as i32;
    let value_b = (setup.pair_b.0 as f32
        + (setup.pair_b.1 - setup.pair_b.0) as f32 * fraction) as i32;
    let centre = value_b + value_a / 2;
    // 乱数の float 化は u32 を直接 double 化してから定数を掛ける
    // (バイナリ確認: 変換後に単精度へ落とす段は無く、積を 1 回だけ
    // f32 化する。先に f32 化すると 2^24 以上で低位ビットが落ちる)。
    let unit = ((rand_u32 as f64) * 2.3283064365386963e-10) as f32;
    let mut sweet = setup.tile_width * unit;
    sweet = c_min(c_max(sweet, centre as f32), setup.tile_width - centre as f32);
    let mut range = (sweet - (value_a / 2) as f32) as i32;
    let mut start = 6i32;
    let end = [0.0f32, 1.0, 0.0];
    let red = [1.0f32, 0.0, 0.0];
    let mut count = end;
    let mut segments = Vec::new();
    let mut i = 1i32;
    loop {
        segments.push(SegmentTile {
            kind: i + 16,
            width: (sweet - range as f32) * 2.0,
            start_pos: range as f32,
            step: start as f32,
            color: [count[0] * 255.0, count[1] * 255.0, count[2] * 255.0],
        });
        range += value_b / -5;
        start -= 1;
        count = [
            end[0] + (red[0] - end[0]) * (i as f32 / 5.0),
            end[1] + (red[1] - end[1]) * (i as f32 / 5.0),
            end[2] + (red[2] - end[2]) * (i as f32 / 5.0),
        ];
        i += 1;
        if i > 6 {
            break;
        }
    }
    SweetSpot {
        value_a,
        value_b,
        label_a: format!("{value_a}"),
        label_b: format!("{value_b}"),
        centre,
        sweet,
        segments,
    }
}

/// ピック移動の定数の供給口 (seam)。原典 `FUN_0065aef0` は
/// .rdata の double 定数群を読むため、本モデルも供給側から渡す形を
/// 保つ。既定値は Fallout3.exe v1.7.0.3 の .rdata 実測値 (2026-12-14
/// に PE パースで読み出し、`FUN_0065aef0` の機械語が各アドレスを
/// QWORD 演算で参照することも確認済み)。以前の既定値は未証明の
/// 仮置きだったが、全 9 定数が実値で確定した。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickMoveSeams {
    /// パッドのデッドゾーン閾値 (double、`DAT_00e06648` = 7849.0。
    /// 機械語は `fcomp` でカウント絶対値と比較する)。
    pub pad_deadzone: f64,
    /// パッド正規化の除数 (double、`DAT_00dc8dc8` = 32767.0)。
    pub pad_divisor: f64,
    /// パッドの冪指数 (double、`DAT_00dc8050` = 3.0)。
    pub pad_power: f64,
    /// パッド delta の倍率 (double、`DAT_00dbeb40` = 80.0)。
    pub pad_scale: f64,
    /// 区間の幅係数 (double、子タイル幅に掛かる。`DAT_00db7de8` = 0.5)。
    pub range_factor: f64,
    /// 区間中心の基準値 (double、`DAT_00dd2760` = 17.0)。
    pub seg_base: f64,
    /// 区間中心の幅 (double、`DAT_00dd27a0` = 6.0)。
    pub seg_span: f64,
    /// 区間内の停止角倍率 (double、`DAT_00dfd2e0` = 90.0)。
    pub seg_scale: f64,
    /// 区間外の停止角倍率 (double、`DAT_00dd2770` = 15.0)。
    pub outer_scale: f64,
}

impl Default for PickMoveSeams {
    /// 既定値は原典 .rdata の実測値 (各フィールドの DOC 参照)。
    fn default() -> Self {
        Self {
            pad_deadzone: 7849.0,
            pad_divisor: 32767.0,
            pad_power: 3.0,
            pad_scale: 80.0,
            range_factor: 0.5,
            seg_base: 17.0,
            seg_span: 6.0,
            seg_scale: 90.0,
            outer_scale: 15.0,
        }
    }
}

/// ピック移動の入力。
#[derive(Clone, Debug)]
pub struct PickMoveInput {
    /// ゲームパッド経路か (パッド接続かつ未切断)。
    pub pad_active: bool,
    /// パッド軸カウント (軸 7)。
    pub pad_count: i32,
    /// 非パッドのマウスカウント。
    pub mouse_count: f64,
    /// 非パッドのフレーム倍率 (時間関数の戻り)。
    pub frame_scale: f32,
    /// 非パッドの除数 (設定 int)。
    pub mouse_divisor: i32,
    /// 現在のピック特性値。
    pub current_value: f32,
    /// 最大値 (タイル幅特性)。
    pub max_value: f32,
    /// 甘い位置 (フィールド値)。
    pub sweet_value: f32,
    /// 甘い幅 (フィールド int)。
    pub sweet_width: i32,
    /// 子タイル群 (幅特性, 中心特性, 色)。
    pub segments: Vec<SegmentSpan>,
    /// 親タイルの色 (区間外でコピーされる)。
    pub base_color: [f32; 3],
    /// 前フレームの delta。
    pub prev_delta: f32,
    /// 巻き音の抽選が 0 だったか (rng 供給)。
    pub wrap_roll_zero: bool,
}

/// 子タイルの区間情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentSpan {
    /// 幅特性。
    pub width_trait: f32,
    /// 中心特性。
    pub centre_trait: f32,
    /// 色特性 (r, g, b)。
    pub color: [f32; 3],
}

/// ピック移動の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PickMoveResult {
    /// 書き戻されるピック特性値。
    pub value: f32,
    /// 今回の delta。
    pub delta: f32,
    /// 停止角 (区間内/外で計算された場合のみ)。
    pub stop_angle: Option<f32>,
    /// コピーされる色特性。
    pub color: Option<[f32; 3]>,
    /// 巻きクリック音が鳴るか。
    pub click_sound: bool,
}

/// ピック移動 + 停止角計算。原典の文順:
///
/// - delta: パッド時はカウントの絶対値がデッドゾーン以下なら 0、
///   正規化 (÷除数) → 冪 → 倍率。非パッド時は
///   マウスカウント x (フレーム倍率 / (float)除数)。
/// - value = 現在値 + delta。旧/新の (int)%100 で巻き判定の材料を作り、
///   value を !(value > 0) → 0、!(value < max) → max でクランプ。
/// - 巻き音: 剰余が巻いた方向と delta の符号が一致し抽選が 0、または
///   delta != 0 かつ前回 delta == 0 のとき。
/// - 書き戻しと前回 delta の更新の後、distance = |value - 甘い位置|、
///   width = (float)甘い幅。distance < width なら子タイルを走査し
///   range = 子.幅 x 係数 が最小で distance < range のものを選び、
///   停止角 = (1 - (best.中心 - 基準) / 幅) x 倍率、色は best から。
///   そうでなければ ratio = (width + distance - max) /
///   (甘い幅 x 2 - max)、停止角 = ratio x 倍率、色は親タイルから。
pub fn pick_move(input: &PickMoveInput, seams: &PickMoveSeams) -> PickMoveResult {
    let delta: f32 = if input.pad_active {
        let mut count = input.pad_count;
        if (count as f32).abs() as f64 <= seams.pad_deadzone {
            count = 0;
        }
        // 丸め位置: 正規化は (float)(count / 除数)、冪は
        // (float)pow((double)normalized, 冪) と段階ごとに f32 へ落とし、
        // 最後に倍率 (double) を掛けて f32 化する。
        let normalized = (count as f64 / seams.pad_divisor) as f32;
        let powered = ((normalized as f64).powf(seams.pad_power)) as f32;
        (powered as f64 * seams.pad_scale) as f32
    } else {
        (input.mouse_count * (input.frame_scale / input.mouse_divisor as f32) as f64) as f32
    };
    let mut value = input.current_value + delta;
    let old_remainder = (input.current_value as i32) % 100;
    let new_remainder = (value as i32) % 100;
    if !(value > 0.0) {
        value = 0.0;
    }
    if !(value < input.max_value) {
        value = input.max_value;
    }
    let click_sound = (((delta > 0.0 && old_remainder > new_remainder)
        || (delta < 0.0 && new_remainder > old_remainder))
        && input.wrap_roll_zero)
        || (delta != 0.0 && input.prev_delta == 0.0);
    let distance = (value - input.sweet_value).abs();
    let width = input.sweet_width as f32;
    let mut stop_angle = None;
    let mut color = None;
    if distance < width {
        let mut best_range = input.max_value;
        let mut best: Option<&SegmentSpan> = None;
        for seg in &input.segments {
            let range = (seg.width_trait as f64 * seams.range_factor) as f32;
            if range < best_range && distance < range {
                best_range = range;
                best = Some(seg);
            }
        }
        if let Some(best) = best {
            stop_angle = Some(
                ((1.0 - (best.centre_trait as f64 - seams.seg_base) / seams.seg_span)
                    * seams.seg_scale) as f32,
            );
            color = Some(best.color);
        }
    } else {
        let ratio = ((width as f64 + distance as f64 - input.max_value as f64)
            / (input.sweet_width as f64 * 2.0 - input.max_value as f64)) as f32;
        stop_angle = Some((ratio as f64 * seams.outer_scale) as f32);
        color = Some(input.base_color);
    }
    PickMoveResult {
        value,
        delta,
        stop_angle,
        color,
        click_sound,
    }
}

/// 1 回のロックピック試行。
///
/// タイル空間が正本で、正規化 [0, 1] の鏡像 (sweet_spot /
/// pick_position) はビューア表示用に併せて保持する。
#[derive(Clone, Debug)]
pub struct LockpickSession {
    /// 甘い位置 (正規化鏡像)。
    pub sweet_spot: f32,
    /// 甘い範囲の半幅 (正規化鏡像)。
    pub sweet_half_width: f32,
    /// 現在のピック位置 (正規化鏡像)。
    pub pick_position: f32,
    /// シリンダ回転角 (度、状態機械の角度フィールド)。
    pub cylinder_deg: f32,
    /// ピック体力 (1.0 = 100%)。
    pub pick_health: f32,
    /// 状態。
    pub state: LockpickState,
    /// 甘い位置 (タイル単位)。
    pub sweet_tile: f32,
    /// タイル幅。
    pub tile_width: f32,
    /// 現在のピック特性値 (タイル単位)。
    pub pick_tile_value: f32,
    /// 停止角 (ピック移動で計算されたフィールド値)。
    pub stop_angle: f32,
    /// 区間タイル群。
    pub segments: Vec<SegmentTile>,
    /// 前回 delta (巻き音判定用)。
    prev_delta: f32,
    /// 前フレームのティック (None は未初期化)。
    last_tick: Option<u32>,
    /// 状態が変わってからの蓄積秒 (静的蓄積のモデル)。
    state_elapsed: f32,
    /// 前フレーム開始時点の状態。
    prev_state: LockpickState,
    /// 拘束時の体力ドレイン除数 (float 設定への参照のモデル)。
    /// 値そのものは未確定のため seam 供給。None の間はドレインしない
    /// (未証明であることを明示するための既定)。
    break_divisor: Option<f32>,
    /// 解錠の経験値授与が済んだか (錠前側フラグのモデル)。
    unlock_awarded: bool,
    /// 導入スキップフラグ (状態 2 のバインド判定で代入される)。
    /// 立っている間はゲートが開くまで毎フレーム早期 return する。
    intro_skip_pending: bool,
    /// 停止角がピック移動で書かれたか。未供給の間は状態 3 の
    /// 回転と遷移判定を保留する (別式へのフォールバックはしない)。
    stop_angle_supplied: bool,
    /// 状態 2 で毎フレーム呼ばれるピック移動の入力テンプレート
    /// (供給側 seam)。None の間はピック移動を呼ばない。
    pick_move_template: Option<PickMoveInput>,
    /// ピック移動の定数 seam (テンプレートと対で供給される)。
    pick_move_seams: PickMoveSeams,
}

impl LockpickSession {
    /// 新しい試行を開始する (正規化鏡像モデル。甘い位置は
    /// rand_u32 x 2^-32 を [margin, 1-margin] にクランプ)。
    /// タイル空間の初期化は `new_in_tile_space` を使うこと。
    pub fn new(rng: &mut impl UiRng, margin: f32, sweet_half_width: f32, _settings: &UiSettings) -> Self {
        let raw = rng.next_unit();
        let margin = margin.clamp(0.0, 0.5);
        let sweet_spot = raw.clamp(margin, 1.0 - margin);
        Self {
            sweet_spot,
            sweet_half_width: sweet_half_width.max(0.0),
            pick_position: 0.5,
            cylinder_deg: 0.0,
            pick_health: 1.0,
            state: LockpickState::Positioning,
            sweet_tile: sweet_spot,
            tile_width: 1.0,
            pick_tile_value: 0.5,
            stop_angle: 0.0,
            segments: Vec::new(),
            prev_delta: 0.0,
            last_tick: None,
            state_elapsed: 0.0,
            prev_state: LockpickState::Positioning,
            break_divisor: None,
            unlock_awarded: false,
            intro_skip_pending: false,
            stop_angle_supplied: false,
            pick_move_template: None,
            pick_move_seams: PickMoveSeams::default(),
        }
    }

    /// タイル空間で新しい試行を開始する。甘い位置と区間タイルは
    /// `setup_sweet_spot` (バンド補間) で決まる。
    pub fn new_in_tile_space(rand_u32: u32, setup: &BandSetup) -> Self {
        let sweet = setup_sweet_spot(rand_u32, setup);
        let width = setup.tile_width.max(f32::EPSILON);
        Self {
            sweet_spot: sweet.sweet / width,
            sweet_half_width: (sweet.value_a as f32 * 0.5) / width,
            pick_position: 0.5,
            cylinder_deg: 0.0,
            pick_health: 1.0,
            state: LockpickState::Positioning,
            sweet_tile: sweet.sweet,
            tile_width: setup.tile_width,
            pick_tile_value: setup.tile_width / 2.0,
            stop_angle: 0.0,
            segments: sweet.segments,
            prev_delta: 0.0,
            last_tick: None,
            state_elapsed: 0.0,
            prev_state: LockpickState::Positioning,
            break_divisor: None,
            unlock_awarded: false,
            intro_skip_pending: false,
            stop_angle_supplied: false,
            pick_move_template: None,
            pick_move_seams: PickMoveSeams::default(),
        }
    }

    /// 拘束ドレインの除数を差し込む (seam)。値は未確定のため、
    /// 確定した float 設定値を供給側が渡すこと。
    pub fn set_break_divisor(&mut self, divisor: Option<f32>) {
        self.break_divisor = divisor;
    }

    /// 導入スキップフラグを差し込む (seam)。状態 2 のバインド判定
    /// 経路を使わず、ホスト側で直接立てる場合の供給口。
    pub fn set_intro_skip_pending(&mut self, pending: bool) {
        self.intro_skip_pending = pending;
    }

    /// 状態 2 で毎フレーム呼ばれるピック移動の入力テンプレートと
    /// 定数 seam を差し込む (seam)。
    pub fn set_pick_move_drive(&mut self, input: Option<PickMoveInput>, seams: PickMoveSeams) {
        self.pick_move_template = input;
        self.pick_move_seams = seams;
    }

    /// ピック移動を行い、停止角とピック位置を更新する。
    pub fn move_pick(&mut self, input: &PickMoveInput, seams: &PickMoveSeams) -> PickMoveResult {
        let mut input = input.clone();
        input.current_value = self.pick_tile_value;
        input.prev_delta = self.prev_delta;
        let result = pick_move(&input, seams);
        self.pick_tile_value = result.value;
        self.prev_delta = result.delta;
        if let Some(angle) = result.stop_angle {
            self.stop_angle = angle;
            self.stop_angle_supplied = true;
        }
        if input.max_value > 0.0 {
            self.pick_position = result.value / input.max_value;
        }
        result
    }

    /// 正規化鏡像での停止角 (表示専用の鏡像計算)。
    /// 状態機械 (`update`) は使わない: 停止角はピック移動が書いた
    /// 値のみが正典で、未供給なら遷移判定を保留する。
    /// 甘い範囲内では 90 度、外では距離に応じて線形に下がる。
    pub fn stop_angle_deg(&self) -> f32 {
        let dist = (self.pick_position - self.sweet_spot).abs();
        if dist <= self.sweet_half_width {
            return 90.0;
        }
        let span = 1.0 - self.sweet_half_width;
        if span <= 0.0 {
            return 0.0;
        }
        (90.0 * (1.0 - (dist - self.sweet_half_width) / span)).clamp(0.0, 90.0)
    }

    /// ピック位置を動かす (正規化鏡像)。
    pub fn set_pick_position(&mut self, pos: f32) {
        self.pick_position = pos.clamp(0.0, 1.0);
        self.pick_tile_value = self.pick_position * self.tile_width;
    }

    /// ピック体力の表示値 (%)。原典は丸め規則 (x, 1.0) で
    /// "PICK HEALTH: %d%%" と表示する。
    pub fn pick_health_percent(&self) -> i32 {
        conv::round_half_up(self.pick_health * 100.0)
    }

    /// 入力が保持されているか (パッドはアナログ量 > 0、
    /// 非パッドはキー保持)。強制フラグは含まない (強制は状態 3 の
    /// 解除阻止とアナログ量 1.0 固定にだけ効く)。
    fn held(frame: &TickFrame) -> bool {
        if frame.pad_active {
            pad_analog(frame.axis_raw) > 0.0
        } else {
            frame.key_held
        }
    }

    /// アナログ量 (パッド以外は 1.0、強制時は 1.0)。
    fn analog_amount(frame: &TickFrame) -> f32 {
        if frame.force_torque || !frame.pad_active {
            1.0
        } else {
            pad_analog(frame.axis_raw)
        }
    }

    /// 毎フレーム更新。時間源は tick 差分 (ms)。
    ///
    /// - 静的蓄積は状態が変わるとリセットされ、同状態では
    ///   tick 差分 / 1000 が積算される。
    /// - 導入スキップフラグが立っている間は、クラスゲートが開き
    ///   解除キーのビットが立つまで毎フレーム早期 return する
    ///   (蓄積と tick の更新だけは先に行われる)。
    /// - 状態 2 (位置調整): バインド判定が偽なら導入スキップ
    ///   フラグへ供給値を代入する。クラスゲートが開いている場合
    ///   のみ本体が動き、(対象参照なし || ピック残数あり) の
    ///   分岐内で入力保持なら状態 3 へ移り、ピック移動を毎
    ///   フレーム呼ぶ。角度の減衰 (90 度/秒、0 下限、即リセット
    ///   なし) もゲート内で、その分岐の外側にある。閾値音の
    ///   閾値は double 定数 30.0 / 60.0 (バイナリ実測)。
    /// - 状態 3 (回転): 強制時を除き、ゲートが閉じたか入力を
    ///   離すと状態 2 へ戻る。角度は停止角がピック移動で供給
    ///   されている場合のみ
    ///   min(角度 + tick差分 x 90 x アナログ量 / 1000, 停止角)
    ///   で進み、未供給なら回転も遷移判定も保留する。
    ///   角度 >= 停止角 かつ >= 90 で解錠: 対象参照があれば
    ///   状態は変えず副作用フラグのみ、無ければ状態 6 へ。
    ///   >= 停止角 で 90 未満なら拘束 (状態 4)。
    /// - 状態 4 (拘束): ゲートが閉じたか離すと状態 2 へ。保持中は
    ///   除数 (seam) が供給されていれば体力が
    ///   (tick差分/1000) / 除数 ずつ減り、0 以下で破損 (状態 5)。
    /// - 状態 5 → 6 はクラスゲートが開いていることが条件。
    /// - 状態 6: 蓄積 1.0 以上かつゲートが開いていれば 体力 1.0・
    ///   角度 0 に戻し、甘い位置の引き直しを要求して、対象参照が
    ///   ありピックが尽きていれば状態 2、そうでなければ状態 1 へ。
    /// - 状態 7 (終了確認): 検査対象シーケンスが状態 2 でなく
    ///   なると終了シーケンスの発火を返す。
    pub fn update(&mut self, frame: &TickFrame) -> TickOutcome {
        let mut out = TickOutcome::default();
        // tick 差分と静的蓄積
        let qsvm: u32 = match self.last_tick {
            None => {
                self.state_elapsed = 0.0;
                0
            }
            Some(prev) => {
                let diff = frame.tick_ms.wrapping_sub(prev);
                if self.prev_state != self.state {
                    self.state_elapsed = 0.0;
                } else {
                    self.state_elapsed += diff as f32 / 1000.0;
                }
                diff
            }
        };
        self.last_tick = Some(frame.tick_ms);
        self.prev_state = self.state;
        let dt = qsvm as f32 / 1000.0;
        // 導入スキップゲート: ゲートと解除キーの両方が揃うまで
        // 早期 return する。
        if self.intro_skip_pending {
            if !frame.class_allowed {
                return out;
            }
            if !frame.intro_skip_key {
                return out;
            }
            self.intro_skip_pending = false;
        }
        match self.state {
            LockpickState::Intro0 | LockpickState::Intro1 => {
                if frame.intro_seq_done {
                    self.state = LockpickState::Positioning;
                }
            }
            LockpickState::Positioning => {
                if let Some(binding) = frame.intro_binding {
                    self.intro_skip_pending = binding;
                } else if frame.class_allowed {
                    if !frame.has_ref || frame.picks_remaining {
                        if Self::held(frame) {
                            self.state = LockpickState::Turning;
                        }
                        // ピック移動は分岐内で毎フレーム呼ばれる。
                        if let Some(template) = self.pick_move_template.clone() {
                            let mut input = template;
                            input.pad_active = frame.pad_active;
                            let seams = self.pick_move_seams;
                            self.move_pick(&input, &seams);
                        }
                    }
                    if self.cylinder_deg > 0.0 {
                        let old = self.cylinder_deg;
                        self.cylinder_deg = (self.cylinder_deg - dt * 90.0).max(0.0);
                        // 閾値は double 定数 (実測 30.0 / 60.0)。
                        if (self.cylinder_deg as f64) < 30.0 && old as f64 > 30.0 {
                            out.threshold_sounds.push(ThresholdSound::Deg30);
                        }
                        if (self.cylinder_deg as f64) < 60.0 && old as f64 > 60.0 {
                            out.threshold_sounds.push(ThresholdSound::Deg60);
                        }
                    }
                }
            }
            LockpickState::Turning => {
                if !frame.force_torque && (!frame.class_allowed || !Self::held(frame)) {
                    self.state = LockpickState::Positioning;
                    out.events.push(LockpickEvent::Released);
                } else if self.stop_angle_supplied {
                    let old = self.cylinder_deg;
                    let stop = self.stop_angle;
                    if self.cylinder_deg <= stop {
                        self.cylinder_deg =
                            (self.cylinder_deg + dt * 90.0 * Self::analog_amount(frame)).min(stop);
                    }
                    if (old as f64) < 30.0 && self.cylinder_deg as f64 > 30.0 {
                        out.threshold_sounds.push(ThresholdSound::Deg30);
                    }
                    if (old as f64) < 60.0 && self.cylinder_deg as f64 > 60.0 {
                        out.threshold_sounds.push(ThresholdSound::Deg60);
                    }
                    if self.cylinder_deg >= stop {
                        if self.cylinder_deg >= 90.0 {
                            out.events.push(LockpickEvent::Opened);
                            if frame.has_ref {
                                // 参照ありでは状態を変えず、授与・犯罪
                                // 処理などの副作用だけが発火する。
                                if !self.unlock_awarded {
                                    out.unlock_side_effects = true;
                                    self.unlock_awarded = true;
                                }
                            } else {
                                self.state = LockpickState::Resetting;
                            }
                        } else {
                            self.state = LockpickState::Bound;
                            out.events.push(LockpickEvent::BoundStarted);
                        }
                    }
                }
            }
            LockpickState::Bound => {
                if !frame.class_allowed || !Self::held(frame) {
                    self.state = LockpickState::Positioning;
                    out.events.push(LockpickEvent::Released);
                } else if let Some(divisor) = self.break_divisor {
                    if divisor != 0.0 {
                        self.pick_health -= dt / divisor;
                    }
                    self.pick_health = self.pick_health.max(0.0);
                    if self.pick_health <= 0.0 {
                        self.state = LockpickState::Broken;
                        out.events.push(LockpickEvent::PickBroke);
                    }
                }
            }
            LockpickState::Broken => {
                if frame.intro_seq_done && frame.class_allowed {
                    self.state = LockpickState::Resetting;
                }
            }
            LockpickState::Resetting => {
                if self.state_elapsed >= 1.0 && frame.class_allowed {
                    self.pick_health = 1.0;
                    self.cylinder_deg = 0.0;
                    self.pick_position = 0.5;
                    self.pick_tile_value = self.tile_width / 2.0;
                    out.events.push(LockpickEvent::Reset);
                    out.events.push(LockpickEvent::NeedsSweetReset);
                    self.state = if frame.has_ref && !frame.picks_remaining {
                        LockpickState::Positioning
                    } else {
                        LockpickState::Intro1
                    };
                }
            }
            LockpickState::ExitCheck => {
                if frame.exit_sequence_done {
                    out.events.push(LockpickEvent::Exited);
                }
            }
            LockpickState::Opened => {}
        }
        out
    }

    /// 破損後のリセット (ビューア側の簡易経路)。
    /// 体力は 1.0 に戻り、甘い位置を引き直して位置調整へ戻る。
    pub fn reset_after_break(&mut self, rng: &mut impl UiRng, margin: f32) {
        let raw = rng.next_unit();
        let margin = margin.clamp(0.0, 0.5);
        self.sweet_spot = raw.clamp(margin, 1.0 - margin);
        self.sweet_tile = self.sweet_spot * self.tile_width;
        self.cylinder_deg = 0.0;
        self.pick_health = 1.0;
        self.state = LockpickState::Positioning;
        self.state_elapsed = 0.0;
        self.last_tick = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::ScriptedRng;

    fn settings() -> UiSettings {
        UiSettings::with_static_defaults()
    }

    #[test]
    fn band_boundaries() {
        let s = settings();
        assert_eq!(lock_band(0, &s), 0);
        assert_eq!(lock_band(1, &s), 1);
        assert_eq!(lock_band(25, &s), 1);
        assert_eq!(lock_band(26, &s), 2);
        assert_eq!(lock_band(50, &s), 2);
        assert_eq!(lock_band(51, &s), 3);
        assert_eq!(lock_band(75, &s), 3);
        assert_eq!(lock_band(76, &s), 4);
        assert_eq!(lock_band(100, &s), 4);
        assert_eq!(lock_band(101, &s), 5);
        assert_eq!(lock_band(255, &s), 5);
    }

    #[test]
    fn gate_uses_band_max_as_required() {
        let s = settings();
        assert_eq!(
            gate(30, 20, &s),
            LockGate::SkillTooLow {
                band: 2,
                required: 50
            }
        );
        assert!(matches!(gate(30, 50, &s), LockGate::Allowed { .. }));
        assert!(matches!(gate(0, 0, &s), LockGate::Allowed { .. }));
    }

    #[test]
    fn force_lock_formula() {
        let s = settings();
        // clamp(10 + skill - required, 0, 100)
        assert_eq!(force_lock_chance(0, 0, &s), 10);
        assert_eq!(force_lock_chance(50, 25, &s), 35);
        assert_eq!(force_lock_chance(100, 100, &s), 10);
        assert_eq!(force_lock_chance(100, 0, &s), 100);
        assert_eq!(force_lock_chance(0, 100, &s), 0);
    }

    fn frame(tick_ms: u32, key_held: bool) -> TickFrame {
        TickFrame {
            tick_ms,
            pad_active: false,
            axis_raw: 0,
            key_held,
            force_torque: false,
            intro_seq_done: false,
            has_ref: true,
            picks_remaining: true,
            class_allowed: true,
            intro_skip_key: false,
            intro_binding: None,
            exit_sequence_done: false,
        }
    }

    /// 停止角をピック移動で供給する (正典では停止角はピック移動の
    /// 手続きだけが書く)。区間内の式で目的の停止角を作る:
    /// 停止角 = (1 - (中心 - seg_base) / seg_span) x seg_scale を
    /// 逆算して中心特性を置き、距離 0 で区間内分岐へ入れる。
    fn supply_stop_angle(sess: &mut LockpickSession, target_angle: f32) {
        let centre = 17.0 + 6.0 * (1.0 - target_angle / 90.0);
        let input = PickMoveInput {
            pad_active: false,
            pad_count: 0,
            mouse_count: 0.0,
            frame_scale: 1.0,
            mouse_divisor: 1,
            current_value: sess.pick_tile_value,
            max_value: sess.tile_width,
            sweet_value: sess.pick_tile_value,
            sweet_width: 1,
            segments: vec![SegmentSpan {
                // range = 幅 x range_factor(0.5) = 0.5 が初期値の
                // best_range (= max_value = タイル幅 1.0) 未満で、
                // 距離 0 より大きいことが選択の条件。
                width_trait: 1.0,
                centre_trait: centre,
                color: [0.0; 3],
            }],
            base_color: [0.0; 3],
            prev_delta: 0.0,
            wrap_roll_zero: false,
        };
        let r = sess.move_pick(&input, &PickMoveSeams::default());
        assert!(r.stop_angle.is_some());
    }

    #[test]
    fn session_opens_at_sweet_spot() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]); // unit = 0.5
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        assert!((sess.sweet_spot - 0.5).abs() < 1e-6);
        sess.set_pick_position(0.5);
        // 停止角 90 はピック移動で供給する (区間内の式で
        // 中心 = 基準値 17 のとき最大角 90 になる)
        supply_stop_angle(&mut sess, 90.0);
        assert_eq!(sess.stop_angle, 90.0);
        // 状態 2 でトルク開始 -> 状態 3 へ (このフレームは回転しない)
        let out = sess.update(&frame(0, true));
        assert_eq!(sess.state, LockpickState::Turning);
        assert!(out.events.is_empty());
        // 1000ms の tick 差分で 90 度まで回転して解錠。
        // 対象参照があるため状態は変わらず副作用フラグのみ。
        let out = sess.update(&frame(1000, true));
        assert!(out.events.contains(&LockpickEvent::Opened));
        assert!(out.unlock_side_effects);
        assert_eq!(sess.state, LockpickState::Turning);
    }

    #[test]
    fn session_binds_and_breaks() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.set_pick_position(0.0); // 甘い位置から遠い
        sess.set_break_divisor(Some(1.0));
        // 停止角 45 をピック移動で供給 (区間内の式で
        // 中心 20 のとき (1 - 3/6) x 90 = 45 になる)
        supply_stop_angle(&mut sess, 45.0);
        assert_eq!(sess.stop_angle, 45.0);
        let _ = sess.update(&frame(0, true));
        let out = sess.update(&frame(1000, true));
        assert!(out.events.contains(&LockpickEvent::BoundStarted));
        assert_eq!(sess.state, LockpickState::Bound);
        // 除数 1.0 で 1 秒保持すると体力が尽きて破損する
        let out = sess.update(&frame(2000, true));
        assert!(out.events.contains(&LockpickEvent::PickBroke));
        assert_eq!(sess.pick_health_percent(), 0);
        sess.reset_after_break(&mut ScriptedRng::new(&[0]), 0.0);
        assert_eq!(sess.state, LockpickState::Positioning);
        assert_eq!(sess.pick_health, 1.0);
    }

    #[test]
    fn turning_holds_without_supplied_stop_angle() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.set_pick_position(0.5);
        // 停止角が未供給のまま状態 3 へ入っても回転も遷移も起きない
        // (旧来の正規化線形式へのフォールバックはしない)
        let _ = sess.update(&frame(0, true));
        assert_eq!(sess.state, LockpickState::Turning);
        let out = sess.update(&frame(1000, true));
        assert_eq!(sess.cylinder_deg, 0.0);
        assert!(out.events.is_empty());
        assert_eq!(sess.state, LockpickState::Turning);
    }

    #[test]
    fn intro_skip_gate_blocks_until_key() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.set_intro_skip_pending(true);
        // ゲートが開いていても解除キーが無ければ早期 return
        let _ = sess.update(&frame(0, true));
        assert_eq!(sess.state, LockpickState::Positioning);
        // 解除キーが立てば同フレームから通常処理に入る
        let mut f = frame(100, true);
        f.intro_skip_key = true;
        let _ = sess.update(&f);
        assert_eq!(sess.state, LockpickState::Turning);
    }

    #[test]
    fn class_gate_blocks_positioning_body() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.cylinder_deg = 45.0;
        // ゲートが閉じている間は減衰もトルク開始も起きない
        let mut f = frame(1000, true);
        f.class_allowed = false;
        let _ = sess.update(&f);
        assert_eq!(sess.state, LockpickState::Positioning);
        assert_eq!(sess.cylinder_deg, 45.0);
    }

    #[test]
    fn release_decays_cylinder_gradually() {
        let s = settings();
        let mut rng = ScriptedRng::new(&[0x8000_0000]);
        let mut sess = LockpickSession::new(&mut rng, 0.0, 0.05, &s);
        sess.set_pick_position(0.0);
        supply_stop_angle(&mut sess, 45.0);
        let _ = sess.update(&frame(0, true));
        let _ = sess.update(&frame(100, true));
        assert!(sess.cylinder_deg > 0.0);
        // 離すと状態 2 へ戻り、角度は即リセットされず 90 度/秒で減衰する
        let out = sess.update(&frame(200, false));
        assert!(out.events.contains(&LockpickEvent::Released));
        assert_eq!(sess.state, LockpickState::Positioning);
        let before = sess.cylinder_deg;
        let _ = sess.update(&frame(300, false));
        assert!(sess.cylinder_deg < before);
        assert!(sess.cylinder_deg >= 0.0);
    }

    #[test]
    fn pad_analog_deadzone() {
        assert_eq!(pad_analog(8689), 0.0);
        assert_eq!(pad_analog(-8689), 0.0);
        assert!((pad_analog(-32767) - 1.0).abs() < 1e-6);
        assert!((pad_analog(32767) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn sweet_spot_setup_interpolates() {
        let setup = BandSetup {
            band_min: 0,
            band_max: 25,
            level_value: 25,
            pair_a: (10, 20),
            pair_b: (30, 50),
            tile_width: 200.0,
        };
        // fraction = (25-0)/((25)*2) = 0.5
        let sweet = setup_sweet_spot(0x8000_0000, &setup);
        assert_eq!(sweet.value_a, 15);
        assert_eq!(sweet.value_b, 40);
        assert_eq!(sweet.centre, 40 + 15 / 2);
        // rand 0.5 x 幅 200 = 100、クランプ [47, 153] の内側
        assert!((sweet.sweet - 100.0).abs() < 0.01);
        assert_eq!(sweet.segments.len(), 6);
        // 初回は純緑、段は 6 から、kind は i+16
        assert_eq!(sweet.segments[0].color, [0.0, 255.0, 0.0]);
        assert_eq!(sweet.segments[0].step, 6.0);
        assert_eq!(sweet.segments[0].kind, 17);
        assert_eq!(sweet.segments[5].step, 1.0);
        // range 進行は value_b / -5 = -8
        assert_eq!(
            sweet.segments[1].start_pos - sweet.segments[0].start_pos,
            -8.0
        );
    }

    #[test]
    fn pick_move_seams_defaults_are_binary_values() {
        // 既定値は Fallout3.exe v1.7.0.3 の .rdata 実測値
        // (FUN_0065aef0 が読む double 定数群)。
        let s = PickMoveSeams::default();
        assert_eq!(s.pad_deadzone, 7849.0); // DAT_00e06648
        assert_eq!(s.pad_divisor, 32767.0); // DAT_00dc8dc8
        assert_eq!(s.pad_power, 3.0); // DAT_00dc8050
        assert_eq!(s.pad_scale, 80.0); // DAT_00dbeb40
        assert_eq!(s.range_factor, 0.5); // DAT_00db7de8
        assert_eq!(s.seg_base, 17.0); // DAT_00dd2760
        assert_eq!(s.seg_span, 6.0); // DAT_00dd27a0
        assert_eq!(s.seg_scale, 90.0); // DAT_00dfd2e0
        assert_eq!(s.outer_scale, 15.0); // DAT_00dd2770
    }

    #[test]
    fn pick_move_branches() {
        let seams = PickMoveSeams::default();
        let base = PickMoveInput {
            pad_active: false,
            pad_count: 0,
            mouse_count: 10.0,
            frame_scale: 1.0,
            mouse_divisor: 1,
            current_value: 50.0,
            max_value: 200.0,
            sweet_value: 55.0,
            sweet_width: 20,
            segments: vec![SegmentSpan {
                width_trait: 40.0,
                centre_trait: 20.0,
                color: [1.0, 2.0, 3.0],
            }],
            base_color: [9.0, 9.0, 9.0],
            prev_delta: 0.0,
            wrap_roll_zero: false,
        };
        // delta = 10 x (1/1) = 10 -> value 60、distance 5 < width 20 で区間内
        let r = pick_move(&base, &seams);
        assert_eq!(r.value, 60.0);
        assert_eq!(r.color, Some([1.0, 2.0, 3.0]));
        // 停止角 = (1 - (20-17)/6) x 90 = 45 (正典定数 seg_base=17,
        // seg_span=6, seg_scale=90 による)
        assert_eq!(r.stop_angle, Some(45.0));
        // delta != 0 かつ prev_delta == 0 でクリック音
        assert!(r.click_sound);
        // 区間外: distance >= width で ratio 式
        let mut far = base.clone();
        far.current_value = 150.0;
        far.mouse_count = 0.0;
        let r2 = pick_move(&far, &seams);
        assert_eq!(r2.color, Some([9.0, 9.0, 9.0]));
        assert!(r2.stop_angle.is_some());
    }

    #[test]
    fn pick_move_pad_rounding_positions() {
        // パッド分岐の丸め位置の判別: normalized と powered を
        // 段階ごとに f32 へ落とす正典形でのみ 27.7777767… になる
        // (f64 のまま保持する旧形では 27.7777786… になる)。
        let seams = PickMoveSeams {
            pad_deadzone: 0.0,
            pad_divisor: 3.0,
            pad_power: 2.0,
            pad_scale: 10.0,
            ..PickMoveSeams::default()
        };
        let input = PickMoveInput {
            pad_active: true,
            pad_count: 5,
            mouse_count: 0.0,
            frame_scale: 1.0,
            mouse_divisor: 1,
            current_value: 0.0,
            max_value: 1000.0,
            sweet_value: 0.0,
            sweet_width: 0,
            segments: Vec::new(),
            base_color: [0.0; 3],
            prev_delta: 1.0,
            wrap_roll_zero: false,
        };
        let r = pick_move(&input, &seams);
        assert_eq!(r.delta, 27.777777);
    }

    #[test]
    fn sweet_spot_rand_conversion_form() {
        // 乱数変換の形を固定する: u32 を直接 double 化して 2^-32 を
        // 掛け、f32 化する (定数がちょうど 2^-32 のため、先に f32 化
        // する旧形とは全入力で同値になることが別途確認済み。
        // ここでは正典形の値を固定する)。
        let setup = BandSetup {
            band_min: 0,
            band_max: 25,
            level_value: 0,
            pair_a: (0, 0),
            pair_b: (0, 0),
            tile_width: 4096.0,
        };
        // unit = f32(0x1000001 x 2^-32) = 0.00390625 (同点は偶数へ)
        let sweet = setup_sweet_spot(0x0100_0001, &setup);
        assert_eq!(sweet.sweet, 16.0);
        // unit = f32(0xffffffff x 2^-32) = 1.0
        let sweet = setup_sweet_spot(0xffff_ffff, &setup);
        assert_eq!(sweet.sweet, 4096.0);
    }

    #[derive(Default)]
    struct FakeLockHost {
        log: Vec<String>,
        load: Option<LockMenuLoad>,
        tiles_ok: bool,
        opacity_trait: f32,
    }

    impl LockMenuHost for FakeLockHost {
        fn existing_menu_present(&mut self) -> bool {
            true
        }
        fn delete_existing_menu(&mut self) {
            self.log.push("del_existing".into());
        }
        fn load_menu(&mut self) -> LockMenuLoad {
            self.load.unwrap_or(LockMenuLoad::Ready)
        }
        fn delete_menu(&mut self) {
            self.log.push("del_menu".into());
        }
        fn tiles_all_present(&mut self) -> bool {
            self.tiles_ok
        }
        fn root_opacity_trait(&mut self) -> f32 {
            self.opacity_trait
        }
        fn set_root_opacity(&mut self, _v: f32) {
            self.log.push("opacity".into());
        }
        fn global_opacity(&mut self) -> f32 {
            0.5
        }
        fn set_debug_trait(&mut self, _d: bool) {}
        fn set_pick_count_label(&mut self, t: &str) {
            self.log.push(format!("picks:{t}"));
        }
        fn set_skill_label(&mut self, t: &str) {
            self.log.push(format!("skill:{t}"));
        }
        fn set_level_name_label(&mut self, _t: Option<&str>) {}
        fn set_pick_health_label(&mut self, t: &str) {
            self.log.push(format!("health:{t}"));
        }
        fn set_tile1_values(&mut self, f: f32, i: i32) {
            self.log.push(format!("tile1:{f}:{i}"));
        }
        fn set_localized_labels(&mut self) {
            self.log.push("localized".into());
        }
        fn setup_pick(&mut self) {
            self.log.push("setup_pick".into());
        }
        fn setup_sweet(&mut self) {
            self.log.push("setup_sweet".into());
        }
        fn finish(&mut self) {
            self.log.push("finish".into());
        }
        fn notify_gate_blocked(&mut self, m: &str) {
            self.log.push(format!("blocked:{m}"));
        }
    }

    #[test]
    fn open_menu_gate_only_with_ref() {
        let s = settings();
        let tables = LockMenuTables::from_settings(&s);
        // 参照なし: スキル不足でもゲートなしで開く
        let mut host = FakeLockHost {
            tiles_ok: true,
            ..Default::default()
        };
        let out = open_lock_menu(
            &mut host, false, None, 2, 0, false, &tables, true, 3, 0, &s,
        );
        assert_eq!(out, OpenOutcome::Opened { level: 2 });
        // 呼出順: setup_pick -> setup_sweet -> finish
        let pos = |name: &str| host.log.iter().position(|l| l == name).unwrap();
        assert!(pos("setup_pick") < pos("setup_sweet"));
        assert!(pos("setup_sweet") < pos("finish"));
        assert!(host.log.iter().any(|l| l == "health:PICK HEALTH: 100%"));
        assert!(host.log.iter().any(|l| l == "tile1:1:0"));
        // 参照あり + スキル不足: 通知して弾く (既存メニューは消さない)
        let mut host2 = FakeLockHost {
            tiles_ok: true,
            ..Default::default()
        };
        let out2 = open_lock_menu(
            &mut host2, true, Some(30), 0, 10, false, &tables, true, 3, 0, &s,
        );
        assert_eq!(out2, OpenOutcome::Blocked { required: 50 });
        assert!(host2.log.iter().any(|l| l.starts_with("blocked:")));
        assert!(!host2.log.iter().any(|l| l == "del_existing"));
    }
}
