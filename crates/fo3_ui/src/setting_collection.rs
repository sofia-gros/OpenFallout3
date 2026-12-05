//! INI / ゲーム設定オブジェクトの登録簿 (設定コレクション)。
//!
//! 原典では、名前と既定値を持つ設定オブジェクトが静的オブジェクトとして
//! `.data` に並び、起動時の初期化関数がそれぞれを単一の設定コレクションへ
//! 登録する。本モジュールはその登録機構と、アドレス順で最初の 1,882 件の
//! 初期化関数を再現する (S026 系統の 1,360 件と G-A 系統の 522 件の統合)。
//! 加えて、値コンストラクタで構築される名前付き設定 139 件の全件
//! (系統別コレクションへの登録) と、メッセージハンドラ単一
//! オブジェクト 1 件の初期化を再現する。
//! 加えて、静的配列の全要素を一括構築する初期化関数 2 件 (要素を
//! 順に構築し、終了時に逆順で破棄する) を再現する。
//! 加えて、機械生成できない個別実装 3 件 (計算で求まる既定値の
//! 登録、呼び出し結果バイトの格納、記述子表のパラメータ配線) を
//! 再現する。
//!
//! 設定オブジェクトのレイアウト (12 バイト、実測):
//! - +0x00 vtable
//! - +0x04 値スロット (32 ビット共用体。名前が `s` で始まる設定では
//!   既定文字列へのポインタ、`i` / `f` で始まる設定では int / float の
//!   ビットパターンが入る)
//! - +0x08 名前 (文字列へのポインタ)
//!
//! コレクション内部の名前マップは、キー = 名前文字列へのポインタそのもの
//! であり、バケット番号は `ポインタ % バケット数`、キーの等価判定は
//! ポインタ同一性である (文字列内容の比較ではない)。実測に基づき、
//! 本モデルでもキーは文字列のデータポインタで識別する。

use std::sync::Mutex;

/// コレクション生成時に渡されるバケット数 (原典のグローバル実測値 401)。
pub const SETTING_COLLECTION_BUCKET_COUNT: usize = 401;

/// 重複登録時に原典がログへ出す診断文の書式 (%s は設定名)。
const DUPLICATE_KEY_MESSAGE_FORMAT: &str =
    "DEFAULT: Setting key '%s' already used in map.\nSetting keys must be unique.\n";

/// 系統コレクションで重複登録時に原典がログへ出す診断文の書式
/// (%s は設定名)。単一コレクションの文面とは "list" の一語が違う。
const DUPLICATE_KEY_MESSAGE_FORMAT_LIST: &str =
    "DEFAULT: Setting key '%s' already used in list.\nSetting keys must be unique.\n";

/// 名前と既定値を持つ設定オブジェクト (原典レイアウト +0x04 / +0x08)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameSetting {
    value_bits: u32,
    default_string: Option<&'static str>,
    name: Option<&'static str>,
}

impl GameSetting {
    /// 数値設定としての構築 (値スロットのビットパターンと名前)。
    pub const fn new(value_bits: u32, name: &'static str) -> Self {
        Self {
            value_bits,
            default_string: None,
            name: Some(name),
        }
    }

    /// 文字列設定としての構築 (既定文字列と名前)。原典の値スロットには
    /// 既定文字列へのポインタが入る。
    pub const fn new_string(default: &'static str, name: &'static str) -> Self {
        Self {
            value_bits: 0,
            default_string: Some(default),
            name: Some(name),
        }
    }

    /// 名前を持たない設定 (原典の登録関数の null 名前分岐を表すために使う)。
    #[cfg(test)]
    const fn without_name(value_bits: u32) -> Self {
        Self {
            value_bits,
            default_string: None,
            name: None,
        }
    }

    /// 値スロットの生ビット (文字列設定では 0。既定値は
    /// [`GameSetting::default_string`] を参照)。
    pub fn value_bits(&self) -> u32 {
        self.value_bits
    }

    /// 値スロットを int として読む。
    pub fn value_as_i32(&self) -> i32 {
        self.value_bits as i32
    }

    /// 値スロットを float として読む。
    pub fn value_as_f32(&self) -> f32 {
        f32::from_bits(self.value_bits)
    }

    /// 文字列設定の既定文字列。数値設定では None。
    pub fn default_string(&self) -> Option<&'static str> {
        self.default_string
    }

    /// 名前 (原典 +0x08)。無い場合は None (原典では null ポインタ)。
    pub fn name(&self) -> Option<&'static str> {
        self.name
    }
}

/// 名前マップのエントリ (原典: +0x00 次エントリ / +0x04 キー / +0x08 値)。
struct SettingMapEntry {
    key: &'static str,
    setting: &'static GameSetting,
}

/// ポインタ同一性でキーを引く名前マップ (コレクション +0x10c の実体)。
///
/// バケットはキーのデータポインタをバケット数で割った剰余。新規エントリは
/// バケットチェーンの先頭へ連結される。エントリ総数を数える。
struct SettingMap {
    buckets: Vec<Vec<SettingMapEntry>>,
    entry_count: usize,
    /// キーの所有形態フラグ (原典マップ +0x10)。このコレクションでは 0 =
    /// キーをコピーしないため、既存キーへの再設定では保存キーも差し替わる。
    copy_keys: bool,
}

impl SettingMap {
    fn new(bucket_count: usize) -> Self {
        let mut buckets = Vec::with_capacity(bucket_count);
        buckets.resize_with(bucket_count, Vec::new);
        Self {
            buckets,
            entry_count: 0,
            copy_keys: false,
        }
    }

    fn bucket_index(&self, key: &str) -> usize {
        (key.as_ptr() as usize) % self.buckets.len()
    }

    /// ポインタ同一性による検索。ヒットすれば登録済み設定を返す。
    fn find(&self, key: &str) -> Option<&'static GameSetting> {
        let bucket = &self.buckets[self.bucket_index(key)];
        for entry in bucket {
            if std::ptr::eq(entry.key.as_ptr(), key.as_ptr()) {
                return Some(entry.setting);
            }
        }
        None
    }

    /// 原典の set 意味論: 既存キーがあれば (copy_keys = 0 のため保存キーも
    /// 差し替えて) 値を差し替え、無ければチェーン先頭へ新規エントリを
    /// 連結して総数を 1 増やす。
    fn set(&mut self, key: &'static str, setting: &'static GameSetting) {
        let index = self.bucket_index(key);
        let bucket = &mut self.buckets[index];
        for entry in bucket.iter_mut() {
            if std::ptr::eq(entry.key.as_ptr(), key.as_ptr()) {
                if !self.copy_keys {
                    entry.key = key;
                }
                entry.setting = setting;
                return;
            }
        }
        bucket.insert(0, SettingMapEntry { key, setting });
        self.entry_count += 1;
    }

    /// 原典の erase 意味論: 既存キーを外して総数を 1 減らし true、
    /// 無ければ false。
    fn erase(&mut self, key: &str) -> bool {
        let index = self.bucket_index(key);
        let bucket = &mut self.buckets[index];
        for position in 0..bucket.len() {
            if std::ptr::eq(bucket[position].key.as_ptr(), key.as_ptr()) {
                bucket.remove(position);
                self.entry_count -= 1;
                return true;
            }
        }
        false
    }

    fn len(&self) -> usize {
        self.entry_count
    }
}

/// 設定コレクション本体。名前マップと、重複登録の診断ログを持つ。
pub struct SettingCollection {
    map: SettingMap,
    diagnostics: Vec<String>,
    /// 重複登録の診断文の書式 (コレクションごとに文面が違う)。
    duplicate_message_format: &'static str,
}

impl Default for SettingCollection {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingCollection {
    /// バケット数 401 で生成する (原典コンストラクタの引数実測値)。
    pub fn new() -> Self {
        Self {
            map: SettingMap::new(SETTING_COLLECTION_BUCKET_COUNT),
            diagnostics: Vec::new(),
            duplicate_message_format: DUPLICATE_KEY_MESSAGE_FORMAT,
        }
    }

    /// 系統コレクション用に生成する。重複登録の診断文が系統側の
    /// 文面 ("list") になる以外は [`SettingCollection::new`] と同じ。
    pub fn new_family() -> Self {
        Self {
            map: SettingMap::new(SETTING_COLLECTION_BUCKET_COUNT),
            diagnostics: Vec::new(),
            duplicate_message_format: DUPLICATE_KEY_MESSAGE_FORMAT_LIST,
        }
    }

    /// 設定の登録 (原典アドレス 0x00402ef0)。
    ///
    /// 設定が null、または名前が null なら何もしない。名前が登録済みなら
    /// 診断文を記録して登録は行わない。無ければ名前マップへ挿入する。
    pub fn register(&mut self, setting: Option<&'static GameSetting>) {
        if let Some(setting) = setting {
            if let Some(name) = setting.name() {
                if self.map.find(name).is_some() {
                    self.diagnostics
                        .push(self.duplicate_message_format.replace("%s", name));
                } else {
                    self.map.set(name, setting);
                }
            }
        }
    }

    /// 設定の登録解除 (原典アドレス 0x00402ba0)。
    ///
    /// 設定が null、または名前が null なら何もしない。そうでなければ
    /// 名前をキーにマップから外す。
    pub fn remove(&mut self, setting: Option<&'static GameSetting>) {
        if let Some(setting) = setting {
            if let Some(name) = setting.name() {
                self.map.erase(name);
            }
        }
    }

    /// 名前ポインタ同一性による登録済み設定の検索。
    pub fn lookup(&self, name: &'static str) -> Option<&'static GameSetting> {
        self.map.find(name)
    }

    /// 登録済み設定の総数。
    pub fn registered_count(&self) -> usize {
        self.map.len()
    }

    /// 重複登録で記録された診断文。
    pub fn diagnostics(&self) -> &[String] {
        &self.diagnostics
    }
}

/// コレクションの単一インスタンス (原典のグローバル 0x010701a8)。
static SETTING_COLLECTION: Mutex<Option<SettingCollection>> = Mutex::new(None);

/// 終了時クリーンアップの登録表 (原典の atexit 登録を表す)。
static SETTING_EXIT_CLEANUPS: Mutex<Vec<&'static GameSetting>> = Mutex::new(Vec::new());

/// 単一インスタンスの遅延生成 (原典アドレス 0x00403080)。
///
/// インスタンスが無ければバケット数 401 で生成して格納する。
/// 既にあれば何もしない。
pub fn ensure_setting_collection() {
    let mut guard = SETTING_COLLECTION.lock().unwrap();
    if guard.is_none() {
        *guard = Some(SettingCollection::new());
    }
}

/// 生成済み単一インスタンスへのアクセス。原典は ensure の後に無条件で
/// 参照するため、欠けていれば panic する (原典の null 参照クラッシュ相当)。
fn with_setting_collection<R>(body: impl FnOnce(&mut SettingCollection) -> R) -> R {
    let mut guard = SETTING_COLLECTION.lock().unwrap();
    let collection = guard
        .as_mut()
        .expect("setting collection must exist after ensure");
    body(collection)
}

/// 終了時クリーンアップを 1 件登録する (原典の atexit 登録)。
fn register_setting_exit_cleanup(setting: &'static GameSetting) {
    SETTING_EXIT_CLEANUPS.lock().unwrap().push(setting);
}

/// 登録済みの終了時クリーンアップを、登録と逆順 (atexit の LIFO 順) に
/// 実行する。各クリーンアップは、設定オブジェクトの破棄要素のうち
/// ゲームに見える部分 — ensure の後にコレクションから登録解除する —
/// を行う (原典アドレス 0x00403170 の本体要素)。
pub fn run_setting_exit_cleanups() {
    let cleanups = std::mem::take(&mut *SETTING_EXIT_CLEANUPS.lock().unwrap());
    for setting in cleanups.iter().rev() {
        ensure_setting_collection();
        with_setting_collection(|collection| collection.remove(Some(setting)));
    }
}

/// 単一インスタンス経由の名前検索。インスタンスが無ければ None。
pub fn lookup_registered_setting(name: &'static str) -> Option<&'static GameSetting> {
    let guard = SETTING_COLLECTION.lock().unwrap();
    guard.as_ref().and_then(|collection| collection.lookup(name))
}

/// 1 件の静的設定に対する初期化関数の本体 (原典アドレス 0x00ca0030 以降の
/// 各初期化関数の共通要素): ensure → 登録 → 終了時クリーンアップ登録、
/// の順で行う。
fn initialize_setting(setting: &'static GameSetting) {
    ensure_setting_collection();
    with_setting_collection(|collection| collection.register(Some(setting)));
    register_setting_exit_cleanup(setting);
}

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、最初の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static SOUND_LEVEL_NORMAL: GameSetting = GameSetting::new(0x0000_0032, "iSoundLevelNormal");
static SOUND_LEVEL_LOUD: GameSetting = GameSetting::new(0x0000_0064, "iSoundLevelLoud");
static PICK_UP_WEAPON_DELAY: GameSetting = GameSetting::new(0x3f4c_cccd, "fPickUpWeaponDelay");
static CRIME_SOUND_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fCrimeSoundBase");
static CRIME_SOUND_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fCrimeSoundMult");
static SNEAK_NOTICED_MIN: GameSetting = GameSetting::new(0xc1a0_0000, "fSneakNoticedMin");
static SNEAK_SEEN_MIN: GameSetting = GameSetting::new(0x0000_0000, "fSneakSeenMin");
static SNEAK_UNSEEN_MIN: GameSetting = GameSetting::new(0x0000_0000, "fSneakUnseenMin");
static SNEAK_LOST_MIN: GameSetting = GameSetting::new(0xc1a0_0000, "fSneakLostMin");
static SNEAK_SKILL_USE_DISTANCE: GameSetting =
    GameSetting::new(0x0000_03e8, "iSneakSkillUseDistance");
static SPEAK_SOUND_LIP_DISTANCE: GameSetting =
    GameSetting::new(0x0000_02ee, "iSpeakSoundLipDistance");
static BONE_LOD_DIST_MULT: GameSetting = GameSetting::new(0x0000_03e8, "iBoneLODDistMult");
static ACTOR_TELEPORT_FADE_SECONDS: GameSetting =
    GameSetting::new(0x3f00_0000, "fActorTeleportFadeSeconds");
static PLAYER_TELEPORT_FADE_SECONDS: GameSetting =
    GameSetting::new(0x3a83_126f, "fPlayerTeleportFadeSeconds");
static DRINK_REPEAT_RATE: GameSetting = GameSetting::new(0x3f80_0000, "fDrinkRepeatRate");
static DISP_ACTOR_CHAR_BASE: GameSetting = GameSetting::new(0xc1f0_0000, "fDispActorCharBase");
static DISP_ACTOR_CHAR_MULT: GameSetting = GameSetting::new(0x4120_0000, "fDispActorCharMult");
static DISP_TARGET_CHAR_BASE: GameSetting = GameSetting::new(0x0000_0000, "fDispTargetCharBase");
static DISP_TARGET_CHAR_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fDispTargetCharMult");
static DISP_TARGET_KARMA_MULT: GameSetting =
    GameSetting::new(0x3b03_126f, "fDispTargetKarmaMult");
static DISP_ACTOR_RESP_BASE: GameSetting = GameSetting::new(0xc248_0000, "fDispActorRespBase");
static DISP_ACTOR_RESP_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDispActorRespMult");
static DISP_TARGET_RACE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDispTargetRaceMult");
static DISP_TARGET_FACTION_MULT: GameSetting =
    GameSetting::new(0x3f80_0000, "fDispTargetFactionMult");
static DISP_TARGET_FACTION_RANK_BASE: GameSetting =
    GameSetting::new(0x3f80_0000, "fDispTargetFactionRankBase");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、次の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static DISP_TARGET_FACTION_RANK_MULT: GameSetting =
    GameSetting::new(0x3f00_0000, "fDispTargetFactionRankMult");
static DISP_TARGET_WEAPON_BASE: GameSetting =
    GameSetting::new(0xc120_0000, "fDispTargetWeaponBase");
static DISP_TARGET_DISEASE_BASE: GameSetting =
    GameSetting::new(0x0000_0000, "fDispTargetDiseaseBase");
static DISP_TARGET_CHAR_OFFSET: GameSetting =
    GameSetting::new(0x40a0_0000, "fDispTargetCharOffset");
static FIGHT_DISP_BASE: GameSetting = GameSetting::new(0x4248_0000, "fFightDispBase");
static FIGHT_DISP_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fFightDispMult");
static FIGHT_AGGR_BASE: GameSetting = GameSetting::new(0xc2a0_0000, "fFightAggrBase");
static FIGHT_AGGR_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fFightAggrMult");
static FIGHT_DISTANCE_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fFightDistanceBase");
static FIGHT_DISTANCE_MULT: GameSetting = GameSetting::new(0xbba3_d70a, "fFightDistanceMult");
static FIGHT_FRIEND_DISP_BASE: GameSetting =
    GameSetting::new(0xc248_0000, "fFightFriendDispBase");
static FIGHT_FRIEND_DISP_MULT: GameSetting =
    GameSetting::new(0x3f80_0000, "fFightFriendDispMult");
static FIGHT_ABLE_TO_DETECT_TIMER: GameSetting =
    GameSetting::new(0x4040_0000, "fFightAbleToDetectTimer");
static AI_FRIENDLY_HIT_MIN_DISPOSITION: GameSetting =
    GameSetting::new(0x0000_000f, "iAIFriendlyHitMinDisposition");
static SEARCH_PACKAGE_TIMER: GameSetting = GameSetting::new(0x4120_0000, "fSearchPackageTimer");
static SEARCH_PACKAGE_DISTANCE_TO_TARGET: GameSetting =
    GameSetting::new(0x43af_0000, "fSearchPackageDistanceToTarget");
static AI_ACQUIRE_STEAL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fAiAcquireStealBase");
static AI_ACQUIRE_STEAL_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fAiAcquireStealMult");
static AI_ACQUIRE_PICK_BASE: GameSetting = GameSetting::new(0x0000_0000, "fAiAcquirePickBase");
static AI_ACQUIRE_PICK_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fAiAcquirePickMult");
static AI_ACQUIRE_KILL_BASE: GameSetting = GameSetting::new(0x4248_0000, "fAiAcquireKillBase");
static AI_ACQUIRE_KILL_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fAiAcquireKillMult");
static FRIEND_HIT_TIMER: GameSetting = GameSetting::new(0x4120_0000, "fFriendHitTimer");
static FRIEND_MINIMUM_LAST_HIT_TIME: GameSetting =
    GameSetting::new(0x3f00_0000, "fFriendMinimumLastHitTime");
static FRIEND_HIT_COMBAT_ALLOWED: GameSetting =
    GameSetting::new(0x0000_0003, "iFriendHitCombatAllowed");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、3 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FRIEND_HIT_NON_COMBAT_ALLOWED: GameSetting =
    GameSetting::new(0x0000_0000, "iFriendHitNonCombatAllowed");
static ALLY_HIT_COMBAT_ALLOWED: GameSetting =
    GameSetting::new(0x0000_03e8, "iAllyHitCombatAllowed");
static ALLY_HIT_NON_COMBAT_ALLOWED: GameSetting =
    GameSetting::new(0x0000_0003, "iAllyHitNonCombatAllowed");
static AI_ACQUIRE_OBJECT_DISTANCE: GameSetting =
    GameSetting::new(0x457a_0000, "fAIAcquireObjectDistance");
static AI_FIND_BED_CHAIRS_DISTANCE: GameSetting =
    GameSetting::new(0x45fa_0000, "fAIFindBedChairsDistance");
static AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION: GameSetting =
    GameSetting::new(0x44fa_0000, "fAISocialRadiusToTriggerConversation");
static AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION_INTERIOR: GameSetting =
    GameSetting::new(0x43fa_0000, "fAISocialRadiusToTriggerConversationInterior");
static AI_SOCIAL_CHANCE_FOR_CONVERSATION: GameSetting =
    GameSetting::new(0x4270_0000, "fAISocialchanceForConversation");
static AI_SOCIAL_CHANCE_FOR_CONVERSATION_INTERIOR: GameSetting =
    GameSetting::new(0x41c8_0000, "fAISocialchanceForConversationInterior");
static AI_SOCIAL_TIMER_FOR_CONVERSATIONS_MAX: GameSetting =
    GameSetting::new(0x41f0_0000, "fAISocialTimerForConversationsMax");
static AI_SOCIAL_TIMER_FOR_CONVERSATIONS_MIN: GameSetting =
    GameSetting::new(0x40a0_0000, "fAISocialTimerForConversationsMin");
static AI_FURNITURE_DESTINATION_RADIUS: GameSetting =
    GameSetting::new(0x40a0_0000, "fAIFurnitureDestinationRadius");
static AI_RADIUS_TO_RUN_DETECTION_EXTERIOR: GameSetting =
    GameSetting::new(0x44fa_0000, "fAIRadiusToRunDetectionExterior");
static AI_RADIUS_TO_RUN_DETECTION_INTERIOR: GameSetting =
    GameSetting::new(0x4448_0000, "fAIRadiusToRunDetectionInterior");
static AI_SPECTATOR_COMMENT_TIMER: GameSetting =
    GameSetting::new(0x41a0_0000, "fAISpectatorCommentTimer");
static AI_SPECTATOR_REMEMBER_THREAT_TIMER: GameSetting =
    GameSetting::new(0x41a0_0000, "fAISpectatorRememberThreatTimer");
static DETECTION_COMMENT_TIMER: GameSetting =
    GameSetting::new(0x41a0_0000, "fDetectionCommentTimer");
static DISTANCE_TO_PLAYER_FOR_CONVERSATIONS: GameSetting =
    GameSetting::new(0x453b_8000, "fDistancetoPlayerforConversations");
static DISTANCE_TO_ATTACKED_TARGET: GameSetting =
    GameSetting::new(0x0000_0180, "iDistancetoAttackedTarget");
static IDLE_CHATTER_COMMENT_TIMER: GameSetting =
    GameSetting::new(0x40a0_0000, "fIdleChatterCommentTimer");
static IDLE_CHATTER_COMMENT_TIMER_MAX: GameSetting =
    GameSetting::new(0x41f0_0000, "fIdleChatterCommentTimerMax");
static DISTANCE_PROJECTILE_EXPLOSION_DETECTION: GameSetting =
    GameSetting::new(0x43c8_0000, "fDistanceProjectileExplosionDetection");
static SNEAK_COMBAT_MOD: GameSetting = GameSetting::new(0xbecc_cccd, "fSneakCombatMod");
static SNEAK_AMBUSH_TARGET_MOD: GameSetting =
    GameSetting::new(0x4020_0000, "fSneakAmbushTargetMod");
static SNEAK_AMBUSH_NON_TARGET_MOD: GameSetting =
    GameSetting::new(0xbe80_0000, "fSneakAmbushNonTargetMod");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、4 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static CHANCE_FLEE_DIALOG: GameSetting = GameSetting::new(0x0000_0019, "iChanceFleeDialog");
static PICK_POCKET_ACTOR_SKILL_BASE: GameSetting =
    GameSetting::new(0x0000_0000, "fPickPocketActorSkillBase");
static PICK_POCKET_ACTOR_SKILL_MULT: GameSetting =
    GameSetting::new(0x3f80_0000, "fPickPocketActorSkillMult");
static PICK_POCKET_TARGET_SKILL_BASE: GameSetting =
    GameSetting::new(0x0000_0000, "fPickPocketTargetSkillBase");
static PICK_POCKET_TARGET_SKILL_MULT: GameSetting =
    GameSetting::new(0xbf80_0000, "fPickPocketTargetSkillMult");
static PICK_POCKET_AMOUNT_BASE: GameSetting =
    GameSetting::new(0x0000_0000, "fPickPocketAmountBase");
static PICK_POCKET_AMOUNT_MULT: GameSetting =
    GameSetting::new(0xc040_0000, "fPickPocketAmountMult");
static AI_ENERGY_LEVEL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fAIEnergyLevelBase");
static AI_ENERGY_LEVEL_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAIEngergyLevelMult");
static AI_MAX_WANDER_TIME: GameSetting = GameSetting::new(0x42c8_0000, "fAIMaxWanderTime");
static AI_IDLE_WAIT_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fAIIdleWaitTime");
static PICK_POCKET_MIN_CHANCE: GameSetting = GameSetting::new(0x40a0_0000, "fPickPocketMinChance");
static PICK_POCKET_MAX_CHANCE: GameSetting = GameSetting::new(0x4296_0000, "fPickPocketMaxChance");
static PICK_NUM_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fPickNumBase");
static PICK_NUM_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fPickNumMult");
static PICK_SPRING1: GameSetting = GameSetting::new(0x40a0_0000, "fPickSpring1");
static PICK_SPRING2: GameSetting = GameSetting::new(0x4080_0000, "fPickSpring2");
static PICK_SPRING3: GameSetting = GameSetting::new(0x4040_0000, "fPickSpring3");
static PICK_SPRING4: GameSetting = GameSetting::new(0x4000_0000, "fPickSpring4");
static PICK_SPRING5: GameSetting = GameSetting::new(0x3f80_0000, "fPickSpring5");
static PICK_LEVEL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fPickLevelBase");
static PICK_LEVEL_MULT: GameSetting = GameSetting::new(0x0000_0000, "fPickLevelMult");
static LOCK_SKILL_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fLockSkillMult");
static LOCK_LEVEL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fLockLevelBase");
static LOCK_LEVEL_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fLockLevelMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、5 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static LOCK_PICK_QUALITY_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fLockPickQualityBase");
static LOCK_PICK_QUALITY_MULT: GameSetting = GameSetting::new(0x3ca3_d70a, "fLockPickQualityMult");
static LOCK_PICK_BREAK_BASE: GameSetting = GameSetting::new(0x3d4c_cccd, "fLockPickBreakBase");
static LOCK_PICK_BREAK_MULT: GameSetting = GameSetting::new(0xba83_126f, "fLockPickBreakMult");
static LOCK_TRAP_GO_OFF_BASE: GameSetting = GameSetting::new(0x3ca3_d70a, "fLockTrapGoOffBase");
static LOCK_TRAP_GO_OFF_MULT: GameSetting = GameSetting::new(0xbb03_126f, "fLockTrapGoOffMult");
static ALERT_AGGRESSION_MIN: GameSetting = GameSetting::new(0x0000_0032, "iAlertAgressionMin");
static CRIME_ALARM_REC_DISTANCE: GameSetting = GameSetting::new(0x0000_2710, "iCrimeAlarmRecDistance");
static CRIME_ALARM_RESP_MULT: GameSetting = GameSetting::new(0x3fd9_999a, "fCrimeAlarmRespMult");
static NUMBER_GUARDS_CRIME_RESPONSE: GameSetting = GameSetting::new(0x0000_0004, "iNumberGuardsCrimeResponse");
static NUMBER_ACTORS_IN_COMBAT_PLAYER: GameSetting = GameSetting::new(0x0000_0014, "iNumberActorsInCombatPlayer");
static NUMBER_ACTORS_ALLOWED_TO_FOLLOW_PLAYER: GameSetting = GameSetting::new(0x0000_0006, "iNumberActorsAllowedToFollowPlayer");
static AI_MOVE_DISTANCE_TO_RECALC_FOLLOW_PATH: GameSetting = GameSetting::new(0x4396_0000, "fAIMoveDistanceToRecalcFollowPath");
static AI_PURSUE_DISTANCE_LINE_OF_SIGHT: GameSetting = GameSetting::new(0x451c_4000, "fAIPursueDistanceLineOfSight");
static AI_ESCORT_WAIT_DISTANCE_EXTERIOR: GameSetting = GameSetting::new(0x4000_0000, "fAIEscortWaitDistanceExterior");
static AI_ESCORT_WAIT_DISTANCE_INTERIOR: GameSetting = GameSetting::new(0x4400_0000, "fAIEscortWaitDistanceInterior");
static AI_ESCORT_HYSTERESIS_WIDTH: GameSetting = GameSetting::new(0x4248_0000, "fAIEscortHysteresisWidth");
static AI_TALK_TO_SAME_NPC_TIMER: GameSetting = GameSetting::new(0x42f0_0000, "fAItalktosameNPCtimer");
static AI_TALK_TO_NPC_TIMER: GameSetting = GameSetting::new(0x4270_0000, "fAItalktoNPCtimer");
static AI_MAX_HEAD_TRACK_DISTANCE_FROM_PC: GameSetting = GameSetting::new(0x44fa_0000, "fAIMaxHeadTrackDistanceFromPC");
static AI_MAX_HEAD_TRACK_DISTANCE: GameSetting = GameSetting::new(0x43c8_0000, "fAIMaxHeadTrackDistance");
static AI_BEST_HEAD_TRACK_DISTANCE: GameSetting = GameSetting::new(0x43fa_0000, "fAIBestHeadTrackDistance");
static AI_INTERIOR_HEAD_TRACK_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fAIInteriorHeadTrackMult");
static AI_MIN_GREETING_DISTANCE: GameSetting = GameSetting::new(0x4316_0000, "fAIMinGreetingDistance");
static AI_MAX_SMILE_DISTANCE: GameSetting = GameSetting::new(0x4348_0000, "fAIMaxSmileDistance");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、6 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static AI_GREETING_TIMER: GameSetting = GameSetting::new(0x41a0_0000, "fAIGreetingTimer");
static AI_DEFAULT_SPEECH_MULT: GameSetting = GameSetting::new(0x3d4c_cccd, "fAIDefaultSpeechMult");
static AI_HOLD_DEFAULT_HEAD_TRACK_TIMER: GameSetting = GameSetting::new(0x4120_0000, "fAIHoldDefaultHeadTrackTimer");
static AI_EXTERIOR_SPECTATOR_DETECTION: GameSetting = GameSetting::new(0x447a_0000, "fAIExteriorSpectatorDetection");
static AI_EXTERIOR_SPECTATOR_DISTANCE: GameSetting = GameSetting::new(0x43e1_0000, "fAIExteriorSpectatorDistance");
static AI_INTERIOR_SPECTATOR_DETECTION: GameSetting = GameSetting::new(0x4416_0000, "fAIInteriorSpectatorDetection");
static AI_INTERIOR_SPECTATOR_DISTANCE: GameSetting = GameSetting::new(0x4348_0000, "fAIInteriorSpectatorDistance");
static AI_DISTANCE_RADIUS_MIN_LOCATION: GameSetting = GameSetting::new(0x0000_0064, "iAIDistanceRadiusMinLocation");
static AI_TRESPASS_WARNING_TIMER: GameSetting = GameSetting::new(0x4120_0000, "fAITrespassWarningTimer");
static AI_AWARE_OF_PLAYER_TIMER: GameSetting = GameSetting::new(0x40a0_0000, "fAIAwareofPlayerTimer");
static AI_CONVERSATION_EXPLORE_TIME: GameSetting = GameSetting::new(0x3e80_0000, "fAIConversationExploreTime");
static POWER_ATTACK_DELAY: GameSetting = GameSetting::new(0x3e99_999a, "fPowerAttackDelay");
static VANITY_MODE_DELAY: GameSetting = GameSetting::new(0x3e80_0000, "fVanityModeDelay");
static VANITY_MODE_WHEEL_IN_MULT: GameSetting = GameSetting::new(0x3d4c_cccd, "fVanityModeWheelInMult");
static VANITY_MODE_WHEEL_OUT_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fVanityModeWheelOutMult");
static VANITY_MODE_WHEEL_MIN: GameSetting = GameSetting::new(0x41f0_0000, "fVanityModeWheelMin");
static VANITY_MODE_WHEEL_MAX: GameSetting = GameSetting::new(0x4416_0000, "fVanityModeWheelMax");
static VANITY_MODE_WHEEL_DEFAULT: GameSetting = GameSetting::new(0x4270_0000, "fVanityModeWheelDefault");
static VANITY_MODE_FORCE_DEFAULT: GameSetting = GameSetting::new(0x4396_0000, "fVanityModeForceDefault");
static VANITY_MODE_WHEEL_DEAD_MIN: GameSetting = GameSetting::new(0x4296_0000, "fVanityModeWheelDeadMin");
static VANITY_MODE_X_MULT: GameSetting = GameSetting::new(0x41f0_0000, "fVanityModeXMult");
static VANITY_MODE_Y_MULT: GameSetting = GameSetting::new(0x4120_0000, "fVanityModeYMult");
static VANITY_MODE_XBOX_X_MULT: GameSetting = GameSetting::new(0x4080_0000, "fVanityModeXBoxXMult");
static VANITY_MODE_AUTO_DELAY: GameSetting = GameSetting::new(0x41f0_0000, "fVanityModeAutoDelay");
static VANITY_MODE_AUTO_X_SPEED: GameSetting = GameSetting::new(0x40e0_0000, "fVanityModeAutoXSpeed");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、7 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// sFirstPersonSkeleton の値スロットは、文字列
// "Characters\_1stPerson\Skeleton.NIF" へのポインタ (実測アドレス) である。
// ---------------------------------------------------------------------------

static VANITY_MODE_AUTO_Y_SPEED: GameSetting = GameSetting::new(0x4000_0000, "fVanityModeAutoYSpeed");
static VANITY_MODE_AUTO_Y_DEGREES: GameSetting = GameSetting::new(0x41b0_0000, "fVanityModeAutoYDegrees");
static FIRST_PERSON_SKELETON: GameSetting = GameSetting::new(0x00de_9180, "sFirstPersonSkeleton");
static FIRST_PERSON_ZOOM_MIN_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fFirstPersonZoomMinMult");
static FIRST_PERSON_ZOOM_MAX_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fFirstPersonZoomMaxMult");
static FIRST_PERSON_HAND_FOLLOW_MULT: GameSetting = GameSetting::new(0x3f59_999a, "fFirstPersonHandFollowMult");
static FIRST_PERSON_HAND_CHASE_SECONDS: GameSetting = GameSetting::new(0x4000_0000, "fFirstPersonHandChaseSeconds");
static FIRST_PERSON_HAND_CHASE_SECONDS_ATTACK: GameSetting = GameSetting::new(0x3d4c_cccd, "fFirstPersonHandChaseSecondsAttack");
static FIRST_PERSON_CAMERA_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fFirstPersonCameraMult");
static CHASE_3RD_PERSON_VANITY_XY_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fChase3rdPersonVanityXYMult");
static CHASE_3RD_PERSON_Z_UNITS_PER_SECOND: GameSetting = GameSetting::new(0x4396_0000, "fChase3rdPersonZUnitsPerSecond");
static INVENTORY_MENU_IDLE_DELAY: GameSetting = GameSetting::new(0x0000_000a, "iInventoryMenuIdleDelay");
static CHARACTER_DEFAULT_TURNING_SPEED: GameSetting = GameSetting::new(0x42b4_0000, "fCharacterDefaultTurningSpeed");
static PC_TURN_ANIM_DELTA_THRESHOLD: GameSetting = GameSetting::new(0x3e19_999a, "fPCTurnAnimDeltaThreshold");
static PC_TURN_ANIM_MIN_TIME: GameSetting = GameSetting::new(0x3dcc_cccd, "fPCTurnAnimMinTime");
static ACTOR_TURN_ANIM_MIN_TIME: GameSetting = GameSetting::new(0x3e99_999a, "fActorTurnAnimMinTime");
static ACTOR_TURN_DEGREE: GameSetting = GameSetting::new(0x0000_0064, "iActorTurnDegree");
static ACTOR_KEEP_TURN_DEGREE: GameSetting = GameSetting::new(0x0000_000a, "iActorKeepTurnDegree");
static ACTOR_TORSO_MAX_ROTATION: GameSetting = GameSetting::new(0x0000_002d, "iActorTorsoMaxRotation");
static OVER_SHOULDER_START_BLEND_DIST: GameSetting = GameSetting::new(0x0000_0000, "fOverShoulderStartBlendDist");
static OVER_SHOULDER_POS_X: GameSetting = GameSetting::new(0x4220_0000, "fOverShoulderPosX");
static OVER_SHOULDER_POS_Z: GameSetting = GameSetting::new(0xc120_0000, "fOverShoulderPosZ");
static OVER_SHOULDER_ROT_MULT: GameSetting = GameSetting::new(0x3f19_999a, "fOverShoulderRotMult");
static OVER_SHOULDER_OFFSET_POINT_ZOOMING_X: GameSetting = GameSetting::new(0x0000_0000, "fOverShoulderOffsetPointZoomingX");
static OVER_SHOULDER_OFFSET_POINT_ZOOMING_Y: GameSetting = GameSetting::new(0x461c_4000, "fOverShoulderOffsetPointZoomingY");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、8 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// iLowResponsiblityLevel / iMediumResponsiblityLevel の綴りは原典の
// 名前バイトそのまま (Responsibility の綴り違いを含む)。
// ---------------------------------------------------------------------------

static OVER_SHOULDER_OFFSET_POINT_ZOOMING_Z: GameSetting = GameSetting::new(0xc120_0000, "fOverShoulderOffsetPointZoomingZ");
static OVER_SHOULDER_OFFSET_POINT_X: GameSetting = GameSetting::new(0x42c4_cccd, "fOverShoulderOffsetPointX");
static OVER_SHOULDER_OFFSET_POINT_Y: GameSetting = GameSetting::new(0x4180_0000, "fOverShoulderOffsetPointY");
static OVER_SHOULDER_OFFSET_POINT_Z: GameSetting = GameSetting::new(0xc1c6_6666, "fOverShoulderOffsetPointZ");
static MOUNTED_MAX_LOOKING_DOWN: GameSetting = GameSetting::new(0x4220_0000, "fMountedMaxLookingDown");
static SITTING_MAX_LOOKING_DOWN: GameSetting = GameSetting::new(0x4220_0000, "fSittingMaxLookingDown");
static LOW_RESPONSIBLITY_LEVEL: GameSetting = GameSetting::new(0x0000_0024, "iLowResponsiblityLevel");
static MEDIUM_RESPONSIBLITY_LEVEL: GameSetting = GameSetting::new(0x0000_0032, "iMediumResponsiblityLevel");
static HIGH_RESPONSIBILITY: GameSetting = GameSetting::new(0x0000_005a, "iHighResponsibility");
static DISTANCE_EXTERIOR_REACT_COMBAT: GameSetting = GameSetting::new(0x4416_0000, "fDistanceExteriorReactCombat");
static DISTANCE_INTERIOR_REACT_COMBAT: GameSetting = GameSetting::new(0x4396_0000, "fDistanceInteriorReactCombat");
static FLEE_IS_SAFE_TIMER: GameSetting = GameSetting::new(0x41f0_0000, "fFleeIsSafeTimer");
static BOW_HOLD_TIMER: GameSetting = GameSetting::new(0x3f4c_cccd, "fBowHoldTimer");
static COMBAT_ROUND_AMOUNT: GameSetting = GameSetting::new(0x4040_0000, "fCombatRoundAmount");
static CURRENT_TARGET_BONUS: GameSetting = GameSetting::new(0x0000_0032, "iCurrentTargetBonus");
static REMOTE_COMBAT_MISSED_ATTACK: GameSetting = GameSetting::new(0x4080_0000, "fRemoteCombatMissedAttack");
static DYING_TIMER: GameSetting = GameSetting::new(0x4000_0000, "fDyingTimer");
static RE_EQUIP_ARMOR_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fReEquipArmorTime");
static PLAYER_DEATH_RELOAD_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fPlayerDeathReloadTime");
static PLAYER_WEAPON_RELOAD_TIMER: GameSetting = GameSetting::new(0x3f00_0000, "fPlayerWeaponReloadTimer");
static PLAYER_PIP_BOY_LIGHT_TIMER: GameSetting = GameSetting::new(0x3f4c_cccd, "fPlayerPipBoyLightTimer");
static OBJECT_WEIGHT_PICKUP_DETECTION_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fObjectWeightPickupDetectionMult");
static SPELL_CASTING_DETECTION_MOD: GameSetting = GameSetting::new(0x4120_0000, "fSpellCastingDetectionMod");
static SPELL_CASTING_DETECTION_HIT_ACTOR_MOD: GameSetting = GameSetting::new(0x4220_0000, "fSpellCastingDetectionHitActorMod");
static DETECTION_ACTION_TIMER: GameSetting = GameSetting::new(0x3f99_999a, "fDetectionActionTimer");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、9 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// iDispKaramMax の綴りは原典の名前バイトそのまま (Karma の綴り違いを含む)。
// fAmbushOverRideRadiusforPlayerDetection の綴りも原典の名前バイトそのまま。
// ---------------------------------------------------------------------------

static CHECK_DEAD_BODY_TIMER: GameSetting = GameSetting::new(0x41a0_0000, "fCheckDeadBodyTimer");
static AI_IDLE_ANIMATION_DISTANCE: GameSetting = GameSetting::new(0x44fa_0000, "fAIIdleAnimationDistance");
static AI_USE_WEAPON_DISTANCE: GameSetting = GameSetting::new(0x459c_4000, "fAIUseWeaponDistance");
static AI_NUMBER_ACTORS_COMPLEX_SCENE: GameSetting = GameSetting::new(0x0000_0014, "iAINumberActorsComplexScene");
static SHADER_SHADOW_UPDATE_DISTANCE: GameSetting = GameSetting::new(0x453b_8000, "fShaderShadowUpdateDistance");
static SORT_ACTOR_DISTANCE_LIST_TIMER: GameSetting = GameSetting::new(0x4040_0000, "fSortActorDistanceListTimer");
static DISP_KARAM_MAX: GameSetting = GameSetting::new(0x0000_0014, "iDispKaramMax");
static STEAL_WARNINGS: GameSetting = GameSetting::new(0x0000_0002, "iStealWarnings");
static PICK_POCKET_WARNINGS: GameSetting = GameSetting::new(0x0000_0002, "iPickPocketWarnings");
static GUARD_WARNINGS: GameSetting = GameSetting::new(0x0000_0002, "iGuardWarnings");
static WARNING_TIMER: GameSetting = GameSetting::new(0x40a0_0000, "fWarningTimer");
static TAKE_BACK_TIMER_SETTING: GameSetting = GameSetting::new(0x41a0_0000, "fTakeBackTimerSetting");
static COOL_DOWN_TIMER_SETTING: GameSetting = GameSetting::new(0x0000_0003, "iCoolDownTimerSetting");
static PERCEPTION_MULT: GameSetting = GameSetting::new(0x43c8_0000, "fPerceptionMult");
static GUARD_PACKAGE_ATTACK_RADIUS_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fGuardPackageAttackRadiusMult");
static AMBUSH_OVER_RIDE_RADIUS_FOR_PLAYER_DETECTION: GameSetting = GameSetting::new(0x447a_0000, "fAmbushOverRideRadiusforPlayerDetection");
static SAND_BOX_SEARCH_RADIUS: GameSetting = GameSetting::new(0x45bb_8000, "fSandBoxSearchRadius");
static SAND_BOX_EXTRA_DIALOGUE_RANGE: GameSetting = GameSetting::new(0x43c0_0000, "fSandBoxExtraDialogueRange");
static SAND_BOX_PREVENT_REPEATED_ACTION_TIME: GameSetting = GameSetting::new(0x0000_001e, "iSandBoxPreventRepeatedActionTime");
static MIN_SANDBOX_RESCAN_SECONDS: GameSetting = GameSetting::new(0x0000_0003, "iMinSandboxRescanSeconds");
static MAX_SANDBOX_RESCAN_SECONDS: GameSetting = GameSetting::new(0x0000_0006, "iMaxSandboxRescanSeconds");
static SANDBOX_SLEEP_START_MIN: GameSetting = GameSetting::new(0x4198_0000, "fSandboxSleepStartMin");
static SANDBOX_SLEEP_START_MAX: GameSetting = GameSetting::new(0x3f80_0000, "fSandboxSleepStartMax");
static SANDBOX_SLEEP_DURATION_MIN: GameSetting = GameSetting::new(0x40c0_0000, "fSandboxSleepDurationMin");
static SANDBOX_SLEEP_DURATION_MAX: GameSetting = GameSetting::new(0x4120_0000, "fSandboxSleepDurationMax");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、10 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static SANDBOX_BREAKFAST_MIN: GameSetting = GameSetting::new(0x40c0_0000, "fSandboxBreakfastMin");
static SANDBOX_BREAKFAST_MAX: GameSetting = GameSetting::new(0x4110_0000, "fSandboxBreakfastMax");
static SANDBOX_LUNCH_MIN: GameSetting = GameSetting::new(0x4130_0000, "fSandboxLunchMin");
static SANDBOX_LUNCH_MAX: GameSetting = GameSetting::new(0x4160_0000, "fSandboxLunchMax");
static SANDBOX_DINNER_MIN: GameSetting = GameSetting::new(0x4188_0000, "fSandboxDinnerMin");
static SANDBOX_DINNER_MAX: GameSetting = GameSetting::new(0x41a0_0000, "fSandboxDinnerMax");
static SANDBOX_MEAL_DURATION_MIN: GameSetting = GameSetting::new(0x3f00_0000, "fSandboxMealDurationMin");
static SANDBOX_MEAL_DURATION_MAX: GameSetting = GameSetting::new(0x4000_0000, "fSandboxMealDurationMax");
static SANDBOX_DURATION_BASE: GameSetting = GameSetting::new(0x4120_0000, "fSandboxDurationBase");
static SANDBOX_DURATION_MULT_FURNITURE: GameSetting = GameSetting::new(0x4000_0000, "fSandboxDurationMultFurniture");
static SANDBOX_DURATION_MULT_IDLE_MARKER: GameSetting = GameSetting::new(0x3f80_0000, "fSandboxDurationMultIdleMarker");
static SANDBOX_DURATION_MULT_EATING: GameSetting = GameSetting::new(0x3f40_0000, "fSandboxDurationMultEating");
static SANDBOX_DURATION_MULT_WANDERING: GameSetting = GameSetting::new(0x3f00_0000, "fSandboxDurationMultWandering");
static SANDBOX_ENERGY_MULT: GameSetting = GameSetting::new(0x3d4c_cccd, "fSandboxEnergyMult");
static SANDBOX_ENERGY_MULT_FURNITURE: GameSetting = GameSetting::new(0xbdcc_cccd, "fSandboxEnergyMultFurniture");
static SANDBOX_ENERGY_MULT_IDLE_MARKER: GameSetting = GameSetting::new(0x3d4c_cccd, "fSandboxEnergyMultIdleMarker");
static SANDBOX_ENERGY_MULT_EATING: GameSetting = GameSetting::new(0xbd4c_cccd, "fSandboxEnergyMultEating");
static SANDBOX_ENERGY_MULT_WANDERING: GameSetting = GameSetting::new(0x3e4c_cccd, "fSandboxEnergyMultWandering");
static SANDBOX_DURATION_RANGE_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fSandboxDurationRangeMult");
static RADIATION_RESISTANCE_AVOID_LEVEL: GameSetting = GameSetting::new(0x4120_0000, "fRadiationResistanceAvoidLevel");
static SKILL_POINTS_TAG_SKILL_MULT: GameSetting = GameSetting::new(0x0000_0001, "iSkillPointsTagSkillMult");
static KARMA_MOD_KILLING_EVIL_ACTOR: GameSetting = GameSetting::new(0x3f80_0000, "fKarmaModKillingEvilActor");
static KARMA_MOD_MURDERING_NON_EVIL_NPC: GameSetting = GameSetting::new(0xc2c8_0000, "fKarmaModMurderingNonEvilNPC");
static KARMA_MOD_MURDERING_NON_EVIL_CREATURE: GameSetting = GameSetting::new(0xc1c8_0000, "fKarmaModMurderingNonEvilCreature");
static KARMA_MOD_STEALING: GameSetting = GameSetting::new(0xc0a0_0000, "fKarmaModStealing");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、11 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static KARMA_MIN: GameSetting = GameSetting::new(0xffff_fc18, "iKarmaMin");
static KARMA_MAX: GameSetting = GameSetting::new(0x0000_03e8, "iKarmaMax");
static FOLLOW_WALK_MAX_SPEEDUP_MULTIPLIER: GameSetting = GameSetting::new(0x3fc0_0000, "fFollowWalkMaxSpeedupMultiplier");
static FOLLOW_WALK_MIN_SLOWDOWN_MULTIPLIER: GameSetting = GameSetting::new(0x3f40_0000, "fFollowWalkMinSlowdownMultiplier");
static FOLLOW_RUN_MAX_SPEEDUP_MULTIPLIER: GameSetting = GameSetting::new(0x3fa0_0000, "fFollowRunMaxSpeedupMultiplier");
static FOLLOW_RUN_MIN_SLOWDOWN_MULTIPLIER: GameSetting = GameSetting::new(0x3f66_6666, "fFollowRunMinSlowdownMultiplier");
static FOLLOW_SLOWDOWN_ZONE_WIDTH: GameSetting = GameSetting::new(0x4316_0000, "fFollowSlowdownZoneWidth");
static FOLLOW_STOP_ZONE_MIN_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fFollowStopZoneMinMult");
static FOLLOW_WALK_ZONE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fFollowWalkZoneMult");
static FOLLOW_MATCH_SPEED_ZONE_WIDTH: GameSetting = GameSetting::new(0x4300_0000, "fFollowMatchSpeedZoneWidth");
static FOLLOW_EXTRA_CATCH_UP_SPEED_MULT: GameSetting = GameSetting::new(0x3e4c_cccd, "fFollowExtraCatchUpSpeedMult");
static FOLLOW_SPACE_BETWEEN_FOLLOWERS: GameSetting = GameSetting::new(0x42c8_0000, "fFollowSpaceBetweenFollowers");
static RADIATION_AVOID_THRESHOLD: GameSetting = GameSetting::new(0x4248_0000, "fRadiationAvoidThreshold");
static DETECTION_LARGE_ACTOR_THRESHOLD: GameSetting = GameSetting::new(0x4307_0000, "fDetectionLargeActorThreshold");
static DETECTION_LARGE_ACTOR_SIZE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDetectionLargeActorSizeMult");
static AVD_HEALTH_ENDURANCE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fAVDHealthEnduranceMult");
static AVD_HEALTH_ENDURANCE_OFFSET: GameSetting = GameSetting::new(0xbf80_0000, "fAVDHealthEnduranceOffset");
static AVD_HEALTH_LEVEL_MULT: GameSetting = GameSetting::new(0x41a0_0000, "fAVDHealthLevelMult");
static AVD_NPC_HEALTH_ENDURANCE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fAVDNPCHealthEnduranceMult");
static AVD_NPC_HEALTH_ENDURANCE_OFFSET: GameSetting = GameSetting::new(0xbf80_0000, "fAVDNPCHealthEnduranceOffset");
static AVD_NPC_HEALTH_LEVEL_MULT: GameSetting = GameSetting::new(0x41a0_0000, "fAVDNPCHealthLevelMult");
static AVD_ACTION_POINTS_MULT: GameSetting = GameSetting::new(0x4000_0000, "fAVDActionPointsMult");
static AVD_ACTION_POINTS_BASE: GameSetting = GameSetting::new(0x4282_0000, "fAVDActionPointsBase");
static AVD_CARRY_WEIGHT_MULT: GameSetting = GameSetting::new(0x41c8_0000, "fAVDCarryWeightMult");
static AVD_CARRY_WEIGHTS_BASE: GameSetting = GameSetting::new(0x4316_0000, "fAVDCarryWeightsBase");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、12 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static AVD_DEFAULT_BODY_PART_CONDITION: GameSetting = GameSetting::new(0x42c8_0000, "fAVDDefaultBodyPartCondition");
static AVD_HEAL_RATE_ENDURANCE_6_BONUS: GameSetting = GameSetting::new(0x3f80_0000, "fAVDHealRateEndurance6Bonus");
static AVD_HEAL_RATE_ENDURANCE_7_BONUS: GameSetting = GameSetting::new(0x3f80_0000, "fAVDHealRateEndurance7Bonus");
static AVD_HEAL_RATE_ENDURANCE_8_BONUS: GameSetting = GameSetting::new(0x3f80_0000, "fAVDHealRateEndurance8Bonus");
static AVD_HEAL_RATE_ENDURANCE_9_BONUS: GameSetting = GameSetting::new(0x4000_0000, "fAVDHealRateEndurance9Bonus");
static AVD_HEAL_RATE_ENDURANCE_10_BONUS: GameSetting = GameSetting::new(0x4000_0000, "fAVDHealRateEndurance10Bonus");
static AVD_CRIT_LUCK_BASE: GameSetting = GameSetting::new(0x0000_0000, "fAVDCritLuckBase");
static AVD_CRIT_LUCK_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAVDCritLuckMult");
static AVD_MELEE_DAMAGE_STRENGTH_OFFSET: GameSetting = GameSetting::new(0xc0c0_0000, "fAVDMeleeDamageStrengthOffset");
static AVD_MELEE_DAMAGE_STRENGTH_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAVDMeleeDamageStrengthMult");
static AVD_SKILL_LUCK_BONUS_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fAVDSkillLuckBonusMult");
static AVD_SKILL_BARTER_BASE: GameSetting = GameSetting::new(0x4040_0000, "fAVDSkillBarterBase");
static AVD_SKILL_BIG_GUNS_BASE: GameSetting = GameSetting::new(0x0000_0000, "fAVDSkillBigGunsBase");
static AVD_SKILL_ENERGY_WEAPONS_BASE: GameSetting = GameSetting::new(0x0000_0000, "fAVDSkillEnergyWeaponsBase");
static AVD_SKILL_EXPLOSIVES_BASE: GameSetting = GameSetting::new(0x4040_0000, "fAVDSkillExplosivesBase");
static AVD_SKILL_LOCKPICK_BASE: GameSetting = GameSetting::new(0x4040_0000, "fAVDSkillLockpickBase");
static AVD_SKILL_MEDICINE_BASE: GameSetting = GameSetting::new(0x4080_0000, "fAVDSkillMedicineBase");
static AVD_SKILL_MELEE_WEAPONS_BASE: GameSetting = GameSetting::new(0x4140_0000, "fAVDSkillMeleeWeaponsBase");
static AVD_SKILL_REPAIR_BASE: GameSetting = GameSetting::new(0x4040_0000, "fAVDSkillRepairBase");
static AVD_SKILL_SCIENCE_BASE: GameSetting = GameSetting::new(0x4080_0000, "fAVDSkillScienceBase");
static AVD_SKILL_SMALL_GUNS_BASE: GameSetting = GameSetting::new(0x40e0_0000, "fAVDSkillSmallGunsBase");
static AVD_SKILL_SNEAK_BASE: GameSetting = GameSetting::new(0x4080_0000, "fAVDSkillSneakBase");
static AVD_SKILL_SPEECH_BASE: GameSetting = GameSetting::new(0x4080_0000, "fAVDSkillSpeechBase");
static AVD_SKILL_UNARMED_BASE: GameSetting = GameSetting::new(0x4170_0000, "fAVDSkillUnarmedBase");
static AVD_SKILL_PRIMARY_BONUS_MULT: GameSetting = GameSetting::new(0x4000_0000, "fAVDSkillPrimaryBonusMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、13 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static AVD_TAG_SKILL_BONUS: GameSetting = GameSetting::new(0x4120_0000, "fAVDTagSkillBonus");
static AVD_POISON_RESIST_ENDURANCE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fAVDPoisonResistEnduranceMult");
static AVD_POISON_RESIST_ENDURANCE_OFFSET: GameSetting = GameSetting::new(0xbf80_0000, "fAVDPoisonResistEnduranceOffset");
static AVD_RAD_RESIST_ENDURANCE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fAVDRadResistEnduranceMult");
static AVD_RAD_RESIST_ENDURANCE_OFFSET: GameSetting = GameSetting::new(0xbf80_0000, "fAVDRadResistEnduranceOffset");
static AVD_UNARMED_DAMAGE_MULT: GameSetting = GameSetting::new(0x3e19_999a, "fAVDUnarmedDamageMult");
static AVD_UNARMED_DAMAGE_BASE: GameSetting = GameSetting::new(0x4000_0000, "fAVDUnarmedDamageBase");
static AI_MELEE_WEAPON_MULT: GameSetting = GameSetting::new(0x4000_0000, "fAIMeleeWeaponMult");
static AI_MELEE_ARMOR_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAIMeleeArmorMult");
static AI_MELEE_HAND_MULT: GameSetting = GameSetting::new(0x3fa6_6666, "fAIMeleeHandMult");
static AI_RANGED_WEAPON_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fAIRangedWeaponMult");
static AI_MAGIC_SPELL_MULT: GameSetting = GameSetting::new(0x4040_0000, "fAIMagicSpellMult");
static AI_RANG_MAGIC_SPELL_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fAIRangMagicSpellMult");
static AI_FLEE_HEALTH_MULT: GameSetting = GameSetting::new(0x41a0_0000, "fAIFleeHealthMult");
static AI_FLEE_CONF_BASE: GameSetting = GameSetting::new(0x4220_0000, "fAIFleeConfBase");
static AI_FLEE_CONF_MULT: GameSetting = GameSetting::new(0xbf00_0000, "fAIFleeConfMult");
static AI_FLEE_MAX_HIT_COUNT: GameSetting = GameSetting::new(0x0000_0003, "iAIFleeMaxHitCount");
static AI_FLEE_SUCCESS_TIMEOUT: GameSetting = GameSetting::new(0x42f0_0000, "fAIFleeSuccessTimeout");
static AI_DODGE_FAVOR_LEFT_RIGHT_MULT: GameSetting = GameSetting::new(0x4000_0000, "fAIDodgeFavorLeftRightMult");
static AI_DODGE_DECISION_BASE: GameSetting = GameSetting::new(0x4120_0000, "fAIDodgeDecisionBase");
static AI_DODGE_WALK_CHANCE: GameSetting = GameSetting::new(0x4296_0000, "fAIDodgeWalkChance");
static AI_DODGE_VERTICAL_RANGED_ATTACK_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fAIDodgeVerticalRangedAttackMult");
static DETECTION_EVENT_EXPIRE_TIME: GameSetting = GameSetting::new(0x4120_0000, "fDetectionEventExpireTime");
static AI_FACE_TARGET_ANIMATION_ANGLE: GameSetting = GameSetting::new(0x420c_0000, "fAIFaceTargetAnimationAngle");
static PLAYER_TARGET_COMBAT_DISTANCE: GameSetting = GameSetting::new(0x453b_8000, "fPlayerTargetCombatDistance");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、14 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_TARGET_PLAYER_SOFT_CAP: GameSetting = GameSetting::new(0x0000_000f, "iCombatTargetPlayerSoftCap");
static COMBAT_SPLASH_DAMAGE_MIN_RADIUS: GameSetting = GameSetting::new(0x4248_0000, "fCombatSplashDamageMinRadius");
static COMBAT_SPLASH_DAMAGE_MIN_DAMAGE: GameSetting = GameSetting::new(0x41a0_0000, "fCombatSplashDamageMinDamage");
static COMBAT_SPLASH_DAMAGE_MAX_SPEED: GameSetting = GameSetting::new(0x453b_8000, "fCombatSplashDamageMaxSpeed");
static AVOID_HURTING_NON_TARGETS_RESPONSIBILITY: GameSetting = GameSetting::new(0x0000_0032, "iAvoidHurtingNonTargetsResponsibility");
static DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE: GameSetting = GameSetting::new(0x40a0_0000, "fDangerousProjectileExplosionDamage");
static DANGEROUS_PROJECTILE_EXPLOSION_RADIUS: GameSetting = GameSetting::new(0x41f0_0000, "fDangerousProjectileExplosionRadius");
static DANGEROUS_OBJECT_EXPLOSION_DAMAGE: GameSetting = GameSetting::new(0x41c8_0000, "fDangerousObjectExplosionDamage");
static DANGEROUS_OBJECT_EXPLOSION_RADIUS: GameSetting = GameSetting::new(0x42c8_0000, "fDangerousObjectExplosionRadius");
static COMBAT_AVOID_THREATS_CHANCE: GameSetting = GameSetting::new(0x3f00_0000, "fCombatAvoidThreatsChance");
static EXPLOSIVE_PROJECTILE_BLOCKED_WAIT_TIME: GameSetting = GameSetting::new(0x4020_0000, "fExplosiveProjectileBlockedWaitTime");
static EXPLOSIVE_PROJECTILE_BLOCKED_RESET_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fExplosiveProjectileBlockedResetTime");
static COMBAT_FIND_BETTER_WEAPON_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatFindBetterWeaponTime");
static COMBAT_DISARMED_FIND_BETTER_WEAPON_TIME: GameSetting = GameSetting::new(0x4020_0000, "fCombatDisarmedFindBetterWeaponTime");
static COMBAT_DISARMED_FIND_BETTER_WEAPON_INITIAL_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatDisarmedFindBetterWeaponInitialTime");
static PICKUP_WEAPON_MIN_DPS_IMPROVEMENT_PERCENT: GameSetting = GameSetting::new(0x3f00_0000, "fPickupWeaponMinDPSImprovementPercent");
static PICKUP_WEAPON_UNARMED_DISTANCE_MIN: GameSetting = GameSetting::new(0x4380_0000, "fPickupWeaponUnarmedDistanceMin");
static PICKUP_WEAPON_UNARMED_DISTANCE_MAX: GameSetting = GameSetting::new(0x4500_0000, "fPickupWeaponUnarmedDistanceMax");
static PICKUP_WEAPON_MELEE_DISTANCE_MIN: GameSetting = GameSetting::new(0x4380_0000, "fPickupWeaponMeleeDistanceMin");
static PICKUP_WEAPON_MELEE_DISTANCE_MAX: GameSetting = GameSetting::new(0x4480_0000, "fPickupWeaponMeleeDistanceMax");
static PICKUP_WEAPON_RANGED_DISTANCE_MIN: GameSetting = GameSetting::new(0x4400_0000, "fPickupWeaponRangedDistanceMin");
static PICKUP_WEAPON_RANGED_DISTANCE_MAX: GameSetting = GameSetting::new(0x4500_0000, "fPickupWeaponRangedDistanceMax");
static DISARMED_PICKUP_WEAPON_DISTANCE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fDisarmedPickupWeaponDistanceMult");
static PICKUP_WEAPON_TARGET_UNREACHABLE_DISTANCE_MULT: GameSetting = GameSetting::new(0x4080_0000, "fPickupWeaponTargetUnreachableDistanceMult");
static PICKUP_WEAPON_RANGED_MELEE_DPS_RATIO_THRESHOLD: GameSetting = GameSetting::new(0x3f00_0000, "fPickupWeaponRangedMeleeDPSRatioThreshold");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、15 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PICKUP_WEAPON_DISTANCE_MIN_MAX_DPS_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fPickupWeaponDistanceMinMaxDPSMult");
static PICKUP_WEAPON_MELEE_WEAPON_DPS_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPickupWeaponMeleeWeaponDPSMult");
static PICKUP_ITEM_DISTANCE_FUDGE: GameSetting = GameSetting::new(0x4200_0000, "fPickupItemDistanceFudge");
static GRENADE_HIGH_ARC_SPEED_PERCENTAGE: GameSetting = GameSetting::new(0x3f2b_851f, "fGrenadeHighArcSpeedPercentage");
static COVER_EVALUATION_LAST_SEEN_EXPIRE_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCoverEvaluationLastSeenExpireTime");
static COVER_FIRED_PROJECTILE_EXPIRE_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCoverFiredProjectileExpireTime");
static COVER_WAIT_RELOAD_CLIP_PERCENT: GameSetting = GameSetting::new(0x3ea8_f5c3, "fCoverWaitReloadClipPercent");
static COVER_FIRING_RELOAD_CLIP_PERCENT: GameSetting = GameSetting::new(0x3e80_0000, "fCoverFiringReloadClipPercent");
static EMBEDDED_WEAPON_SWITCH_CHANCE: GameSetting = GameSetting::new(0x3f00_0000, "fEmbeddedWeaponSwitchChance");
static EMBEDDED_WEAPON_SWITCH_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fEmbeddedWeaponSwitchTime");
static MOVEMENT_TARGET_AVOID_RADIUS_MULT: GameSetting = GameSetting::new(0x3fa0_0000, "fMovementTargetAvoidRadiusMult");
static MOVEMENT_TARGET_AVOID_RADIUS: GameSetting = GameSetting::new(0x4400_0000, "fMovementTargetAvoidRadius");
static MOVEMENT_TARGET_AVOID_COST: GameSetting = GameSetting::new(0x41c8_0000, "fMovementTargetAvoidCost");
static MOVEMENT_NEAR_TARGET_AVOID_RADIUS: GameSetting = GameSetting::new(0x4280_0000, "fMovementNearTargetAvoidRadius");
static MOVEMENT_NEAR_TARGET_AVOID_COST: GameSetting = GameSetting::new(0x41c8_0000, "fMovementNearTargetAvoidCost");
static COMBAT_IRON_SIGHTS_DISTANCE: GameSetting = GameSetting::new(0x4400_0000, "fCombatIronSightsDistance");
static COMBAT_IRON_SIGHTS_RANGE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fCombatIronSightsRangeMult");
static TARGET_MOVED_REPATH_LENGTH: GameSetting = GameSetting::new(0x4280_0000, "fTargetMovedRepathLength");
static TARGET_MOVED_COVERED_MOVE_REPATH_LENGTH: GameSetting = GameSetting::new(0x4380_0000, "fTargetMovedCoveredMoveRepathLength");
static TARGET_MOVED_REPATH_LENGTH_LOW: GameSetting = GameSetting::new(0x4500_0000, "fTargetMovedRepathLengthLow");
static BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS: GameSetting = GameSetting::new(0x0000_0004, "iBallisticProjectilePathPickSegments");
static GRENADE_THROW_HIT_FRACTION_THRESHOLD: GameSetting = GameSetting::new(0x3f4c_cccd, "fGrenadeThrowHitFractionThreshold");
static NPC_MAX_GUN_WOBBLE_ANGLE: GameSetting = GameSetting::new(0x40a0_0000, "fNPCMaxGunWobbleAngle");
static MELEE_MOVEMENT_RESTRICTIONS_UPDATE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fMeleeMovementRestrictionsUpdateTime");
static AUTOMATIC_WEAPON_BURST_FIRE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fAutomaticWeaponBurstFireTime");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、16 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static AUTOMATIC_WEAPON_BURST_COOLDOWN_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fAutomaticWeaponBurstCooldownTime");
static COMBAT_ABSOLUTE_MAX_RANGE_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fCombatAbsoluteMaxRangeMult");
static COMBAT_CURRENT_WEAPON_ABSOLUTE_MAX_RANGE_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fCombatCurrentWeaponAbsoluteMaxRangeMult");
static COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT: GameSetting = GameSetting::new(0x3f59_999a, "fCombatProjectileMaxRangeOptimalMult");
static COMBAT_COVER_MAX_RANGE_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fCombatCoverMaxRangeMult");
static COMBAT_MISSILE_STICK_DEPTH: GameSetting = GameSetting::new(0x4120_0000, "fCombatMissileStickDepth");
static COMBAT_MISSILE_IMPALE_DEPTH: GameSetting = GameSetting::new(0x4140_0000, "fCombatMissileImpaleDepth");
static COMBAT_PATHING_LOOK_AHEAD_DELTA: GameSetting = GameSetting::new(0x3f00_0000, "fCombatPathingLookAheadDelta");
static COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MIN: GameSetting = GameSetting::new(0x4380_0000, "fCoveredAdvanceMinAdvanceDistanceMin");
static COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MAX: GameSetting = GameSetting::new(0x4400_0000, "fCoveredAdvanceMinAdvanceDistanceMax");
static COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_TIME: GameSetting = GameSetting::new(0x41f0_0000, "fCombatGroupFleeingTargetLostRemoveTime");
static COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE_TIME: GameSetting = GameSetting::new(0x4170_0000, "fCombatGroupFleeingTargetLostRemoveDistanceTime");
static COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE: GameSetting = GameSetting::new(0x4540_0000, "fCombatGroupFleeingTargetLostRemoveDistance");
static COMBAT_TARGET_LOST_REMOVE_TIME: GameSetting = GameSetting::new(0x41f0_0000, "fCombatTargetLostRemoveTime");
static COMBAT_TARGET_LOST_REMOVE_DISTANCE_TIME: GameSetting = GameSetting::new(0x4270_0000, "fCombatTargetLostRemoveDistanceTime");
static COMBAT_TARGET_LOST_REMOVE_DISTANCE: GameSetting = GameSetting::new(0x4580_0000, "fCombatTargetLostRemoveDistance");
static COMBAT_TARGET_LOST_REMOVE_SEARCH_COUNT: GameSetting = GameSetting::new(0x0000_0002, "iCombatTargetLostRemoveSearchCount");
static COMBAT_SEARCH_TARGET_HIDDEN_REMOVE_TIME: GameSetting = GameSetting::new(0x4120_0000, "fCombatSearchTargetHiddenRemoveTime");
static COMBAT_SEARCH_TARGET_HIDDEN_MAX_TIME: GameSetting = GameSetting::new(0x41a0_0000, "fCombatSearchTargetHiddenMaxTime");
static COMBAT_LOS_BUFFER_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatLOSBufferTime");
static COMBAT_DETECTION_BUFFER_TIME: GameSetting = GameSetting::new(0x4120_0000, "fCombatDetectionBufferTime");
static COMBAT_DETECTION_LOST_TIME: GameSetting = GameSetting::new(0x4170_0000, "fCombatDetectionLostTime");
static COMBAT_FOLLOW_SNEAK_FOLLOW_RADIUS: GameSetting = GameSetting::new(0x4400_0000, "fCombatFollowSneakFollowRadius");
static COMBAT_FOLLOW_RADIUS_MULT: GameSetting = GameSetting::new(0x4040_0000, "fCombatFollowRadiusMult");
static COMBAT_FOLLOW_RADIUS_MIN: GameSetting = GameSetting::new(0x4400_0000, "fCombatFollowRadiusMin");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、17 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_FOLLOW_RADIUS_BASE: GameSetting = GameSetting::new(0x4400_0000, "fCombatFollowRadiusBase");
static COMBAT_TEAMMATE_FOLLOW_RADIUS_MULT: GameSetting = GameSetting::new(0x4040_0000, "fCombatTeammateFollowRadiusMult");
static COMBAT_TEAMMATE_FOLLOW_RADIUS_MIN: GameSetting = GameSetting::new(0x4400_0000, "fCombatTeammateFollowRadiusMin");
static COMBAT_TEAMMATE_FOLLOW_RADIUS_BASE: GameSetting = GameSetting::new(0x4400_0000, "fCombatTeammateFollowRadiusBase");
static COMBAT_GUARD_RADIUS_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fCombatGuardRadiusMult");
static COMBAT_GUARD_RADIUS_MIN: GameSetting = GameSetting::new(0x43c0_0000, "fCombatGuardRadiusMin");
static COMBAT_LOCATION_TARGET_RADIUS_MIN: GameSetting = GameSetting::new(0x4120_0000, "fCombatLocationTargetRadiusMin");
static COMBAT_GUARD_FOLLOW_BUFFER_DISTANCE: GameSetting = GameSetting::new(0x43c0_0000, "fCombatGuardFollowBufferDistance");
static COMBAT_ITEM_RESTORE_TIMER: GameSetting = GameSetting::new(0x41f0_0000, "fCombatItemRestoreTimer");
static COMBAT_ITEM_BUFF_TIMER: GameSetting = GameSetting::new(0x4234_0000, "fCombatItemBuffTimer");
static COMBAT_INVENTORY_UPDATE_TIMER: GameSetting = GameSetting::new(0x40a0_0000, "fCombatInventoryUpdateTimer");
static COMBAT_FIRING_ARC_STATIONARY_TURN_MULT: GameSetting = GameSetting::new(0x3f40_0000, "fCombatFiringArcStationaryTurnMult");
static COMBAT_RADIUS_MIN_MULT: GameSetting = GameSetting::new(0x3f66_6666, "fCombatRadiusMinMult");
static COMBAT_MOVE_TO_ACTOR_BUFFER_DISTANCE: GameSetting = GameSetting::new(0x4280_0000, "fCombatMoveToActorBufferDistance");
static COMBAT_HIDE_FAILED_TARGET_DISTANCE: GameSetting = GameSetting::new(0x43c0_0000, "fCombatHideFailedTargetDistance");
static COMBAT_FLEE_WAIT_TIME: GameSetting = GameSetting::new(0x4270_0000, "fCombatFleeWaitTime");
static COMBAT_FLEE_MIN_ALLY_DISTANCE: GameSetting = GameSetting::new(0x44c0_0000, "fCombatFleeMinAllyDistance");
static COMBAT_FLEE_MAX_ALLY_DISTANCE: GameSetting = GameSetting::new(0x4580_0000, "fCombatFleeMaxAllyDistance");
static COMBAT_FLEE_MAX_DOOR_DISTANCE: GameSetting = GameSetting::new(0x4480_0000, "fCombatFleeMaxDoorDistance");
static COMBAT_FLEE_MIN_COVER_DISTANCE: GameSetting = GameSetting::new(0x44c0_0000, "fCombatFleeMinCoverDistance");
static COMBAT_FLEE_MAX_COVER_DISTANCE: GameSetting = GameSetting::new(0x4540_0000, "fCombatFleeMaxCoverDistance");
static COMBAT_FLEE_NORMAL_DISTANCE: GameSetting = GameSetting::new(0x4500_0000, "fCombatFleeNormalDistance");
static COMBAT_FLEE_BOOST_CONFIDENCE_TARGET_RADIUS: GameSetting = GameSetting::new(0x4400_0000, "fCombatFleeBoostConfidenceTargetRadius");
static COMBAT_FLEE_TARGET_AVOID_RADIUS: GameSetting = GameSetting::new(0x4500_0000, "fCombatFleeTargetAvoidRadius");
static COMBAT_FLEE_TARGET_GATHER_RADIUS: GameSetting = GameSetting::new(0x4540_0000, "fCombatFleeTargetGatherRadius");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、18 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_FLEE_TARGET_AVOID_COST: GameSetting = GameSetting::new(0x40a0_0000, "fCombatFleeTargetAvoidCost");
static COMBAT_FLEE_LAST_DOOR_RESTRICT_TIME: GameSetting = GameSetting::new(0x41f0_0000, "fCombatFleeLastDoorRestrictTime");
static COMBAT_FLEE_USE_DOOR_RESTRICT_TIME: GameSetting = GameSetting::new(0x4170_0000, "fCombatFleeUseDoorRestrictTime");
static COMBAT_FLEE_INITIAL_DOOR_RESTRICT_CHANCE: GameSetting = GameSetting::new(0x3f40_0000, "fCombatFleeInitialDoorRestrictChance");
static COMBAT_FLEE_DOOR_TARGET_CHECK_DISTANCE: GameSetting = GameSetting::new(0x4300_0000, "fCombatFleeDoorTargetCheckDistance");
static COMBAT_SEARCH_UPDATE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatSearchUpdateTime");
static COMBAT_SEARCH_AREA_UPDATE_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatSearchAreaUpdateTime");
static COMBAT_SEARCH_SIGHT_RADIUS: GameSetting = GameSetting::new(0x44c0_0000, "fCombatSearchSightRadius");
static COMBAT_SEARCH_EXTERIOR_MIN_RADIUS: GameSetting = GameSetting::new(0x4480_0000, "fCombatSearchExteriorMinRadius");
static COMBAT_SEARCH_EXTERIOR_MEDIUM_RADIUS: GameSetting = GameSetting::new(0x4500_0000, "fCombatSearchExteriorMediumRadius");
static COMBAT_SEARCH_EXTERIOR_MAX_RADIUS: GameSetting = GameSetting::new(0x4580_0000, "fCombatSearchExteriorMaxRadius");
static COMBAT_SEARCH_INTERIOR_MIN_RADIUS: GameSetting = GameSetting::new(0x4400_0000, "fCombatSearchInteriorMinRadius");
static COMBAT_SEARCH_INTERIOR_MEDIUM_RADIUS: GameSetting = GameSetting::new(0x4480_0000, "fCombatSearchInteriorMediumRadius");
static COMBAT_SEARCH_INTERIOR_MAX_RADIUS: GameSetting = GameSetting::new(0x4500_0000, "fCombatSearchInteriorMaxRadius");
static COMBAT_SEARCH_BUFFER_DISTANCE: GameSetting = GameSetting::new(0x4380_0000, "fCombatSearchBufferDistance");
static COMBAT_SEARCH_LOCATION_REMOVE_DISTANCE: GameSetting = GameSetting::new(0x4380_0000, "fCombatSearchLocationRemoveDistance");
static COMBAT_SEARCH_MAX_SEARCH_DOOR_FAILURE: GameSetting = GameSetting::new(0x0000_0005, "iCombatSearchMaxSearchDoorFailure");
static COMBAT_SEARCH_LOOK_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatSearchLookTime");
static COMBAT_SEARCH_CHECK_DESTINATION_MAX_DISTANCE: GameSetting = GameSetting::new(0x4400_0000, "fCombatSearchCheckDestinationMaxDistance");
static COMBAT_SEARCH_CHECK_DESTINATION_MID_DISTANCE: GameSetting = GameSetting::new(0x43c0_0000, "fCombatSearchCheckDestinationMidDistance");
static COMBAT_SEARCH_CHECK_DESTINATION_MIN_DISTANCE: GameSetting = GameSetting::new(0x4380_0000, "fCombatSearchCheckDestinationMinDistance");
static COMBAT_SEARCH_CHECK_DESTINATION_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatSearchCheckDestinationTime");
static COMBAT_SEARCH_CHECK_INVESTIGATE_MAX_DISTANCE: GameSetting = GameSetting::new(0x4400_0000, "fCombatSearchCheckInvestigateMaxDistance");
static COMBAT_SEARCH_CHECK_INVESTIGATE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatSearchCheckInvestigateTime");
static COMBAT_SEARCH_CHECK_INVESTIGATE_INITIAL_TIME: GameSetting = GameSetting::new(0x4000_0000, "fCombatSearchCheckInvestigateInitialTime");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、19 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_SEARCH_CHECK_DOOR_DISTANCE: GameSetting = GameSetting::new(0x44c0_0000, "fCombatSearchCheckDoorDistance");
static COMBAT_SEARCH_CHECK_DOOR_MOVING_DISTANCE: GameSetting = GameSetting::new(0x4480_0000, "fCombatSearchCheckDoorMovingDistance");
static COMBAT_SEARCH_CHECK_DOOR_LOW_DISTANCE: GameSetting = GameSetting::new(0x4580_0000, "fCombatSearchCheckDoorLowDistance");
static COMBAT_SEARCH_CHECK_DOOR_MOVING_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatSearchCheckDoorMovingTime");
static COMBAT_DIALOGUE_ATTACK_MIN_ELAPSED_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatDialogueAttackMinElapsedTime");
static COMBAT_DIALOGUE_ATTACK_MAX_ELAPSED_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatDialogueAttackMaxElapsedTime");
static COMBAT_DIALOGUE_FIRE_EXPLOSIVE_MIN_ELAPSED_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatDialogueFireExplosiveMinElapsedTime");
static COMBAT_DIALOGUE_FIRE_EXPLOSIVE_MAX_ELAPSED_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatDialogueFireExplosiveMaxElapsedTime");
static COMBAT_DIALOGUE_AVOID_THREAT_MIN_ELAPSED_TIME: GameSetting = GameSetting::new(0x4040_0000, "fCombatDialogueAvoidThreatMinElapsedTime");
static COMBAT_DIALOGUE_AVOID_THREAT_MAX_ELAPSED_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatDialogueAvoidThreatMaxElapsedTime");
static COMBAT_DIALOGUE_FLEE_MIN_ELAPSED_TIME: GameSetting = GameSetting::new(0x4040_0000, "fCombatDialogueFleeMinElapsedTime");
static COMBAT_DIALOGUE_FLEE_MAX_ELAPSED_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatDialogueFleeMaxElapsedTime");
static COMBAT_DETECTION_DIALOGUE_MIN_ELAPSED_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatDetectionDialogueMinElapsedTime");
static COMBAT_DETECTION_DIALOGUE_MAX_ELAPSED_TIME: GameSetting = GameSetting::new(0x4040_0000, "fCombatDetectionDialogueMaxElapsedTime");
static COMBAT_DETECTION_DIALOGUE_IDLE_MIN_ELAPSED_TIME: GameSetting = GameSetting::new(0x4040_0000, "fCombatDetectionDialogueIdleMinElapsedTime");
static COMBAT_DETECTION_DIALOGUE_IDLE_MAX_ELAPSED_TIME: GameSetting = GameSetting::new(0x4120_0000, "fCombatDetectionDialogueIdleMaxElapsedTime");
static COMBAT_THREAT_EXTRUDE_VELOCITY_THRESHOLD: GameSetting = GameSetting::new(0x4000_0000, "fCombatThreatExtrudeVelocityThreshold");
static COMBAT_THREAT_EXTRUDE_TIME: GameSetting = GameSetting::new(0x4000_0000, "fCombatThreatExtrudeTime");
static COMBAT_THREAT_NEGATIVE_EXTRUDE_TIME: GameSetting = GameSetting::new(0x3f00_0000, "fCombatThreatNegativeExtrudeTime");
static COMBAT_THREAT_TIMED_EXPLOSION_LENGTH: GameSetting = GameSetting::new(0x40a0_0000, "fCombatThreatTimedExplosionLength");
static COMBAT_THREAT_EXPLOSIVE_OBJECT_THREAT_TIME: GameSetting = GameSetting::new(0x4040_0000, "fCombatThreatExplosiveObjectThreatTime");
static COMBAT_THREAT_DANGEROUS_OBJECT_HEALTH: GameSetting = GameSetting::new(0x41f0_0000, "fCombatThreatDangerousObjectHealth");
static COMBAT_THREAT_SIGNIFICANT_SCORE: GameSetting = GameSetting::new(0x3d4c_cccd, "fCombatThreatSignificantScore");
static COMBAT_THREAT_AVOID_COST: GameSetting = GameSetting::new(0x3f80_0000, "fCombatThreatAvoidCost");
static COMBAT_THREAT_PROXIMITY_EXPLOSION_AVOID_TIME: GameSetting = GameSetting::new(0x4120_0000, "fCombatThreatProximityExplosionAvoidTime");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、20 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_MUSIC_UPDATE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatMusicUpdateTime");
static COMBAT_MUSIC_STOP_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatMusicStopTime");
static COMBAT_MUSIC_NEAR_COMBAT_INNER_RADIUS: GameSetting = GameSetting::new(0x451c_4000, "fCombatMusicNearCombatInnerRadius");
static COMBAT_MUSIC_NEAR_COMBAT_OUTER_RADIUS: GameSetting = GameSetting::new(0x455a_c000, "fCombatMusicNearCombatOuterRadius");
static COMBAT_MUSIC_PLAYER_TARGETED_THREAT_RATIO: GameSetting = GameSetting::new(0x4000_0000, "fCombatMusicPlayerTargetedThreatRatio");
static COMBAT_MUSIC_GROUP_THREAT_RATIO_TIMER: GameSetting = GameSetting::new(0x3f80_0000, "fCombatMusicGroupThreatRatioTimer");
static COMBAT_MUSIC_GROUP_THREAT_RATIO_MIN: GameSetting = GameSetting::new(0x3f00_0000, "fCombatMusicGroupThreatRatioMin");
static COMBAT_MUSIC_GROUP_THREAT_RATIO_MAX: GameSetting = GameSetting::new(0x4000_0000, "fCombatMusicGroupThreatRatioMax");
static COMBAT_MUSIC_PLAYER_NEAR_STRENGTH_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fCombatMusicPlayerNearStrengthMult");
static COMBAT_MUSIC_PLAYER_COMBAT_STRENGTH_CAP: GameSetting = GameSetting::new(0x4708_b800, "fCombatMusicPlayerCombatStrengthCap");
static COMBAT_CLUSTER_UPDATE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatClusterUpdateTime");
static COMBAT_YIELD_TIME: GameSetting = GameSetting::new(0x4120_0000, "fCombatYieldTime");
static COMBAT_YIELD_RETRY_TIME: GameSetting = GameSetting::new(0x4416_0000, "fCombatYieldRetryTime");
static COMBAT_STRENGTH_UPDATE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fCombatStrengthUpdateTime");
static COMBAT_THREAT_RATIO_UPDATE_TIME: GameSetting = GameSetting::new(0x40a0_0000, "fCombatThreatRatioUpdateTime");
static COMBAT_GROUP_COMBAT_STRENGTH_UPDATE_TIME: GameSetting = GameSetting::new(0x4000_0000, "fCombatGroupCombatStrengthUpdateTime");
static COMBAT_CONFIDENCE_MODIFIER_MIN: GameSetting = GameSetting::new(0xbf00_0000, "fCombatConfidenceModifierMin");
static COMBAT_CONFIDENCE_MODIFIER_MAX: GameSetting = GameSetting::new(0x3f00_0000, "fCombatConfidenceModifierMax");
static COMBAT_LOW_TARGET_HIT_PERCENT: GameSetting = GameSetting::new(0x3f00_0000, "fCombatLowTargetHitPercent");
static COMBAT_LOW_FLEEING_TARGET_HIT_PERCENT: GameSetting = GameSetting::new(0x3e80_0000, "fCombatLowFleeingTargetHitPercent");
static COMBAT_LOW_MAX_ATTACK_DISTANCE: GameSetting = GameSetting::new(0x4500_0000, "fCombatLowMaxAttackDistance");
static AI_POWER_ATTACK_CREATURE_CHANCE: GameSetting = GameSetting::new(0x4296_0000, "fAIPowerAttackCreatureChance");
static AI_POWER_ATTACK_NPC_CHANCE: GameSetting = GameSetting::new(0x41a0_0000, "fAIPowerAttackNPCChance");
static AI_POWER_ATTACK_RECOIL_BONUS: GameSetting = GameSetting::new(0x4120_0000, "fAIPowerAttackRecoilBonus");
static AI_POWER_ATTACK_KNOCKDOWN_BONUS: GameSetting = GameSetting::new(0x4170_0000, "fAIPowerAttackKnockdownBonus");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、21 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static AI_POWER_ATTACK_FATIGUE_BASE: GameSetting = GameSetting::new(0x4170_0000, "fAIPowerAttackFatigueBase");
static AI_POWER_ATTACK_FATIGUE_MULT: GameSetting = GameSetting::new(0xc170_0000, "fAIPowerAttackFatigueMult");
static DAMAGE_WEAPON_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDamageWeaponMult");
static DAMAGE_SKILL_BASE: GameSetting = GameSetting::new(0x3e4c_cccd, "fDamageSkillBase");
static DAMAGE_SKILL_MULT: GameSetting = GameSetting::new(0x3fe6_6666, "fDamageSkillMult");
static DAMAGE_GUN_WEAP_COND_BASE: GameSetting = GameSetting::new(0x0000_0000, "fDamageGunWeapCondBase");
static DAMAGE_GUN_WEAP_COND_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDamageGunWeapCondMult");
static DAMAGE_MELEE_WEAP_COND_BASE: GameSetting = GameSetting::new(0x0000_0000, "fDamageMeleeWeapCondBase");
static DAMAGE_MELEE_WEAP_COND_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDamageMeleeWeapCondMult");
static DAMAGE_STRENGTH_BASE: GameSetting = GameSetting::new(0x3f00_0000, "fDamageStrengthBase");
static DAMAGE_STRENGTH_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fDamageStrengthMult");
static DAMAGE_TO_ARMOR_PERCENTAGE: GameSetting = GameSetting::new(0x3f00_0000, "fDamageToArmorPercentage");
static DAMAGE_POWER_ATTACK_BONUS: GameSetting = GameSetting::new(0x4040_0000, "fDamagePowerAttackBonus");
static DAMAGE_POWER_ATTACK_STAND_BONUS: GameSetting = GameSetting::new(0x4080_0000, "fDamagePowerAttackStandBonus");
static DAMAGE_POWER_ATTACK_SIDE_BONUS: GameSetting = GameSetting::new(0x4040_0000, "fDamagePowerAttackSideBonus");
static DAMAGE_POWER_ATTACK_BACK_BONUS: GameSetting = GameSetting::new(0x4040_0000, "fDamagePowerAttackBackBonus");
static DAMAGE_POWER_ATTACK_FORWARD_BONUS: GameSetting = GameSetting::new(0x4040_0000, "fDamagePowerAttackForwardBonus");
static DAMAGE_SNEAK_ATTACK_MULT: GameSetting = GameSetting::new(0x4080_0000, "fDamageSneakAttackMult");
static AUTO_AIM_MAX_DISTANCE: GameSetting = GameSetting::new(0x4480_0000, "fAutoAimMaxDistance");
static AUTO_AIM_SCREEN_PERCENTAGE: GameSetting = GameSetting::new(0x4040_0000, "fAutoAimScreenPercentage");
static AUTO_AIM_MAX_DEGREES: GameSetting = GameSetting::new(0x4120_0000, "fAutoAimMaxDegrees");
static AUTO_AIM_MAX_DEGREES_3RD_PERSON: GameSetting = GameSetting::new(0x4120_0000, "fAutoAimMaxDegrees3rdPerson");
static AUTO_AIM_MAX_DEGREES_VATS: GameSetting = GameSetting::new(0x4170_0000, "fAutoAimMaxDegreesVATS");
static AUTO_AIM_MAX_DEGREES_MELEE: GameSetting = GameSetting::new(0x42b4_0000, "fAutoAimMaxDegreesMelee");
static AUTO_AIM_MAX_DEGREES_MISS: GameSetting = GameSetting::new(0x4040_0000, "fAutoAimMaxDegreesMiss");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、22 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static AUTO_AIM_MELEE_CHASE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAutoAimMeleeChaseMult");
static AUTO_AIM_MISS_RATIO_LOW: GameSetting = GameSetting::new(0x3f5c_28f6, "fAutoAimMissRatioLow");
static AUTO_AIM_MISS_RATIO_HIGH: GameSetting = GameSetting::new(0x3f93_3333, "fAutoAimMissRatioHigh");
static DOF_DISTANCE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fDOFDistanceMult");
static IRON_SIGHTS_DOF_SWITCH_SECONDS: GameSetting = GameSetting::new(0x3e19_999a, "fIronSightsDOFSwitchSeconds");
static IRON_SIGHTS_DOF_STRENGTH_CAP: GameSetting = GameSetting::new(0x3fd9_999a, "fIronSightsDOFStrengthCap");
static IRON_SIGHTS_DOF_DISTANCE: GameSetting = GameSetting::new(0x439b_0000, "fIronSightsDOFDistance");
static IRON_SIGHTS_DOF_RANGE: GameSetting = GameSetting::new(0x4416_0000, "fIronSightsDOFRange");
static VATS_DOF_SWITCH_SECONDS: GameSetting = GameSetting::new(0x3e19_999a, "fVATSDOFSwitchSeconds");
static VATS_DOF_STRENGTH_CAP: GameSetting = GameSetting::new(0x3f80_0000, "fVATSDOFStrengthCap");
static VATS_DOF_RANGE: GameSetting = GameSetting::new(0x4396_0000, "fVATSDOFRange");
static VATS_RADIAL_STRENGTH: GameSetting = GameSetting::new(0x3e80_0000, "fVATSRadialStrength");
static VATS_RADIAL_RAMPUP: GameSetting = GameSetting::new(0x40a0_0000, "fVATSRadialRampup");
static VATS_RADIAL_START: GameSetting = GameSetting::new(0x3e99_999a, "fVATSRadialStart");
static IRON_SIGHTS_MOTION_BLUR: GameSetting = GameSetting::new(0x3e19_999a, "fIronSightsMotionBlur");
static IRON_SIGHTS_GUN_MOTION_BLUR: GameSetting = GameSetting::new(0x3dcc_cccd, "fIronSightsGunMotionBlur");
static MOTION_BLUR: GameSetting = GameSetting::new(0x0000_0000, "fMotionBlur");
static OBJECT_MOTION_BLUR: GameSetting = GameSetting::new(0x42c8_0000, "fObjectMotionBlur");
static VATS_PLAYER_TIME_UPDATE_MULT: GameSetting = GameSetting::new(0x4040_0000, "fVATSPlayerTimeUpdateMult");
static VATS_TARGET_TIME_UPDATE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fVATSTargetTimeUpdateMult");
static VATS_SHOT_BURST_TIME: GameSetting = GameSetting::new(0x3edc_28f6, "fVATSShotBurstTime");
static VATS_SHOT_LONG_BURST_TIME: GameSetting = GameSetting::new(0x3f40_0000, "fVATSShotLongBurstTime");
static VATS_CAMERA_HIT_DIST: GameSetting = GameSetting::new(0x0000_0064, "iVATSCameraHitDist");
static VATS_CAMERA_MAX_TIME: GameSetting = GameSetting::new(0x41a0_0000, "fVATSCameraMaxTime");
static VATS_CAMERA_MIN_TIME: GameSetting = GameSetting::new(0x0000_0000, "fVATSCameraMinTime");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、23 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static VATS_GRENADE_DIST_AIM_Z_MULT: GameSetting = GameSetting::new(0x3ecc_cccd, "fVATSGrenadeDistAimZMult");
static VATS_IMAGE_SPACE_TRANSITION_TIME: GameSetting = GameSetting::new(0x3e19_999a, "fVATSImageSpaceTransitionTime");
static VATS_PLAYBACK_DELAY: GameSetting = GameSetting::new(0x4040_0000, "fVATSPlaybackDelay");
static VATS_CAM_TRANS_RB_STRENGTH_CAP: GameSetting = GameSetting::new(0x3f00_0000, "fVATSCamTransRBStrengthCap");
static VATS_CAM_TRANS_RB_RAMPUP: GameSetting = GameSetting::new(0x4000_0000, "fVATSCamTransRBRampup");
static VATS_CAM_TRANS_RB_START: GameSetting = GameSetting::new(0x0000_0000, "fVATSCamTransRBStart");
static VATS_CAM_TRANS_RB_RAMP_DOWN: GameSetting = GameSetting::new(0x0000_0000, "fVATSCamTransRBRampDown");
static VATS_CAM_TRANS_RB_DOWN_START: GameSetting = GameSetting::new(0x0000_0000, "fVATSCamTransRBDownStart");
static VATS_PLAYER_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fVATSPlayerDamageMult");
static VATS_MELEE_MAX_DISTANCE: GameSetting = GameSetting::new(0x4396_0000, "fVATSMeleeMaxDistance");
static VATS_MELEE_REACH_MULT: GameSetting = GameSetting::new(0x4000_0000, "fVATSMeleeReachMult");
static VATS_STRANGER_DISTANCE: GameSetting = GameSetting::new(0x4340_0000, "fVATSStrangerDistance");
static VATS_STRANGER_ODDS: GameSetting = GameSetting::new(0x3dcc_cccd, "fVATSStrangerOdds");
static VATS_STRANGER_MAX_HP: GameSetting = GameSetting::new(0x0000_0032, "iVATSStrangerMaxHP");
static VATS_SHOTGUN_SPREAD_RATIO: GameSetting = GameSetting::new(0x3f80_0000, "fVatsShotgunSpreadRatio");
static VATS_PARALYZE_PALM_CHANCE: GameSetting = GameSetting::new(0x3dcc_cccd, "fVATSParalyzePalmChance");
static VATS_GRENADE_SUCCESS_EXPLODE_TIMER: GameSetting = GameSetting::new(0x0000_0000, "fVATSGrenadeSuccessExplodeTimer");
static VATS_GRENADE_SUCCESS_MAX_DISTANCE: GameSetting = GameSetting::new(0x4296_0000, "fVATSGrenadeSuccessMaxDistance");
static VATS_CRITICAL_CHANCE_BONUS: GameSetting = GameSetting::new(0x4170_0000, "fVATSCriticalChanceBonus");
static VATS_H2H_WARP_DISTANCE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fVATSH2HWarpDistanceMult");
static VATS_MELEE_WARP_DISTANCE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fVATSMeleeWarpDistanceMult");
static VATS_AUTOMATIC_MELEE_DAMAGE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fVATSAutomaticMeleeDamageMult");
static WEAPON_CONDITION_JAM1: GameSetting = GameSetting::new(0x3ecc_cccd, "fWeaponConditionJam1");
static WEAPON_CONDITION_JAM2: GameSetting = GameSetting::new(0x3e4c_cccd, "fWeaponConditionJam2");
static WEAPON_CONDITION_JAM3: GameSetting = GameSetting::new(0x3dcc_cccd, "fWeaponConditionJam3");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、24 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static WEAPON_CONDITION_JAM4: GameSetting = GameSetting::new(0x3d4c_cccd, "fWeaponConditionJam4");
static WEAPON_CONDITION_JAM5: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionJam5");
static WEAPON_CONDITION_JAM6: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionJam6");
static WEAPON_CONDITION_JAM7: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionJam7");
static WEAPON_CONDITION_JAM8: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionJam8");
static WEAPON_CONDITION_JAM9: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionJam9");
static WEAPON_CONDITION_JAM10: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionJam10");
static WEAPON_CONDITION_RATE_OF_FIRE1: GameSetting = GameSetting::new(0x3f00_0000, "fWeaponConditionRateOfFire1");
static WEAPON_CONDITION_RATE_OF_FIRE2: GameSetting = GameSetting::new(0x3f0c_cccd, "fWeaponConditionRateOfFire2");
static WEAPON_CONDITION_RATE_OF_FIRE3: GameSetting = GameSetting::new(0x3f19_999a, "fWeaponConditionRateOfFire3");
static WEAPON_CONDITION_RATE_OF_FIRE4: GameSetting = GameSetting::new(0x3f26_6666, "fWeaponConditionRateOfFire4");
static WEAPON_CONDITION_RATE_OF_FIRE5: GameSetting = GameSetting::new(0x3f33_3333, "fWeaponConditionRateOfFire5");
static WEAPON_CONDITION_RATE_OF_FIRE6: GameSetting = GameSetting::new(0x3f40_0000, "fWeaponConditionRateOfFire6");
static WEAPON_CONDITION_RATE_OF_FIRE7: GameSetting = GameSetting::new(0x3f4c_cccd, "fWeaponConditionRateOfFire7");
static WEAPON_CONDITION_RATE_OF_FIRE8: GameSetting = GameSetting::new(0x3f59_999a, "fWeaponConditionRateOfFire8");
static WEAPON_CONDITION_RATE_OF_FIRE9: GameSetting = GameSetting::new(0x3f66_6666, "fWeaponConditionRateOfFire9");
static WEAPON_CONDITION_RATE_OF_FIRE10: GameSetting = GameSetting::new(0x3f80_0000, "fWeaponConditionRateOfFire10");
static WEAPON_CONDITION_RELOAD_JAM1: GameSetting = GameSetting::new(0x3f80_0000, "fWeaponConditionReloadJam1");
static WEAPON_CONDITION_RELOAD_JAM2: GameSetting = GameSetting::new(0x3f40_0000, "fWeaponConditionReloadJam2");
static WEAPON_CONDITION_RELOAD_JAM3: GameSetting = GameSetting::new(0x3f00_0000, "fWeaponConditionReloadJam3");
static WEAPON_CONDITION_RELOAD_JAM4: GameSetting = GameSetting::new(0x3e80_0000, "fWeaponConditionReloadJam4");
static WEAPON_CONDITION_RELOAD_JAM5: GameSetting = GameSetting::new(0x3dcc_cccd, "fWeaponConditionReloadJam5");
static WEAPON_CONDITION_RELOAD_JAM6: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionReloadJam6");
static WEAPON_CONDITION_RELOAD_JAM7: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionReloadJam7");
static WEAPON_CONDITION_RELOAD_JAM8: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionReloadJam8");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、25 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static WEAPON_CONDITION_RELOAD_JAM9: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionReloadJam9");
static WEAPON_CONDITION_RELOAD_JAM10: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionReloadJam10");
static WEAPON_CONDITION_CRITICAL_CHANCE_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fWeaponConditionCriticalChanceMult");
static WEAPON_CONDITION_SPREAD1: GameSetting = GameSetting::new(0x3f80_0000, "fWeaponConditionSpread1");
static WEAPON_CONDITION_SPREAD2: GameSetting = GameSetting::new(0x3f4c_cccd, "fWeaponConditionSpread2");
static WEAPON_CONDITION_SPREAD3: GameSetting = GameSetting::new(0x3f33_3333, "fWeaponConditionSpread3");
static WEAPON_CONDITION_SPREAD4: GameSetting = GameSetting::new(0x3f19_999a, "fWeaponConditionSpread4");
static WEAPON_CONDITION_SPREAD5: GameSetting = GameSetting::new(0x3f00_0000, "fWeaponConditionSpread5");
static WEAPON_CONDITION_SPREAD6: GameSetting = GameSetting::new(0x3ecc_cccd, "fWeaponConditionSpread6");
static WEAPON_CONDITION_SPREAD7: GameSetting = GameSetting::new(0x3e99_999a, "fWeaponConditionSpread7");
static WEAPON_CONDITION_SPREAD8: GameSetting = GameSetting::new(0x3e4c_cccd, "fWeaponConditionSpread8");
static WEAPON_CONDITION_SPREAD9: GameSetting = GameSetting::new(0x3dcc_cccd, "fWeaponConditionSpread9");
static WEAPON_CONDITION_SPREAD10: GameSetting = GameSetting::new(0x0000_0000, "fWeaponConditionSpread10");
static HAND_DAMAGE_SKILL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fHandDamageSkillBase");
static HAND_DAMAGE_SKILL_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fHandDamageSkillMult");
static HAND_DAMAGE_STRENGTH_BASE: GameSetting = GameSetting::new(0x0000_0000, "fHandDamageStrengthBase");
static HAND_DAMAGE_STRENGTH_MULT: GameSetting = GameSetting::new(0x3f40_0000, "fHandDamageStrengthMult");
static HAND_HEALTH_MIN: GameSetting = GameSetting::new(0x3f80_0000, "fHandHealthMin");
static HAND_HEALTH_MAX: GameSetting = GameSetting::new(0x41a0_0000, "fHandHealthMax");
static HAND_FATIGUE_DAMAGE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fHandFatigueDamageMult");
static HAND_FATIGUE_DAMAGE_BASE: GameSetting = GameSetting::new(0x0000_0000, "fHandFatigueDamageBase");
static HAND_REACH_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fHandReachMult");
static ARMOR_DAMAGE_CUIRASS_CHANCE: GameSetting = GameSetting::new(0x0000_0019, "iArmorDamageCuirassChance");
static ARMOR_DAMAGE_GREAVES_CHANCE: GameSetting = GameSetting::new(0x0000_000f, "iArmorDamageGreavesChance");
static ARMOR_DAMAGE_HELM_CHANCE: GameSetting = GameSetting::new(0x0000_000a, "iArmorDamageHelmChance");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、26 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static ARMOR_DAMAGE_GAUNTLETS_CHANCE: GameSetting = GameSetting::new(0x0000_000a, "iArmorDamageGauntletsChance");
static ARMOR_DAMAGE_BOOTS_CHANCE: GameSetting = GameSetting::new(0x0000_000a, "iArmorDamageBootsChance");
static ARMOR_DAMAGE_SHIELD_CHANCE: GameSetting = GameSetting::new(0x0000_001e, "iArmorDamageShieldChance");
static BLOCK_SKILL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fBlockSkillBase");
static BLOCK_SKILL_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fBlockSkillMult");
static BLOCK_MAX: GameSetting = GameSetting::new(0x3f40_0000, "fBlockMax");
static BLOCK_AMOUNT_WEAPON_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fBlockAmountWeaponMult");
static BLOCK_AMOUNT_HAND_TO_HAND_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fBlockAmountHandToHandMult");
static BLOCK_SCORE_NO_SHIELD_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fBlockScoreNoShieldMult");
static COMBAT_MIN_ENGAGE_DISTANCE: GameSetting = GameSetting::new(0x4280_0000, "fCombatMinEngageDistance");
static COMBAT_DISTANCE: GameSetting = GameSetting::new(0x4300_0000, "fCombatDistance");
static COMBAT_HIT_CONE_ANGLE: GameSetting = GameSetting::new(0x420c_0000, "fCombatHitConeAngle");
static COMBAT_DEAD_ACTOR_HIT_CONE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fCombatDeadActorHitConeMult");
static COMBAT_STEP_ADVANCE_DISTANCE: GameSetting = GameSetting::new(0x4300_0000, "fCombatStepAdvanceDistance");
static COMBAT_SPEAK_ATTACK_CHANCE: GameSetting = GameSetting::new(0x3dcc_cccd, "fCombatSpeakAttackChance");
static COMBAT_SPEAK_POWER_ATTACK_CHANCE: GameSetting = GameSetting::new(0x3f00_0000, "fCombatSpeakPowerAttackChance");
static COMBAT_SPEAK_TAUNT_CHANCE: GameSetting = GameSetting::new(0x3c23_d70a, "fCombatSpeakTauntChance");
static COMBAT_SPEAK_HIT_CHANCE: GameSetting = GameSetting::new(0x3eb3_3333, "fCombatSpeakHitChance");
static COMBAT_SPEAK_HIT_THRESHOLD: GameSetting = GameSetting::new(0x3dcc_cccd, "fCombatSpeakHitThreshold");
static COMBAT_FORWARD_ATTACK_CHANCE: GameSetting = GameSetting::new(0x3e80_0000, "fCombatForwardAttackChance");
static COMBAT_ADVANCE_NORMAL_ATTACK_CHANCE: GameSetting = GameSetting::new(0x0000_0000, "fCombatAdvanceNormalAttackChance");
static COMBAT_BETWEEN_ADVANCE_TIMER: GameSetting = GameSetting::new(0x4000_0000, "fCombatBetweenAdvanceTimer");
static COMBAT_STAFF_TIMER: GameSetting = GameSetting::new(0x4000_0000, "fCombatStaffTimer");
static KNOCKDOWN_AGIL_BASE: GameSetting = GameSetting::new(0x0000_0000, "fKnockdownAgilBase");
static KNOCKDOWN_AGIL_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fKnockdownAgilMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、27 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static KNOCKDOWN_DAMAGE_BASE: GameSetting = GameSetting::new(0x0000_0000, "fKnockdownDamageBase");
static KNOCKDOWN_DAMAGE_MULT: GameSetting = GameSetting::new(0x3e99_999a, "fKnockdownDamageMult");
static KNOCKDOWN_CHANCE: GameSetting = GameSetting::new(0x3e80_0000, "fKnockdownChance");
static KNOCKBACK_AGIL_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fKnockbackAgilBase");
static KNOCKBACK_AGIL_MULT: GameSetting = GameSetting::new(0xbc03_126f, "fKnockbackAgilMult");
static KNOCKBACK_DAMAGE_BASE: GameSetting = GameSetting::new(0x4248_0000, "fKnockbackDamageBase");
static KNOCKBACK_DAMAGE_MULT: GameSetting = GameSetting::new(0x4120_0000, "fKnockbackDamageMult");
static KNOCKBACK_FORCE_MAX: GameSetting = GameSetting::new(0x4400_0000, "fKnockbackForceMax");
static KNOCKBACK_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fKnockbackTime");
static FATIGUE_ATTACK_WEAPON_BASE: GameSetting = GameSetting::new(0x4100_0000, "fFatigueAttackWeaponBase");
static FATIGUE_ATTACK_WEAPON_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fFatigueAttackWeaponMult");
static POWER_ATTACK_FATIGUE_PENALTY: GameSetting = GameSetting::new(0x40a0_0000, "fPowerAttackFatiguePenalty");
static FATIGUE_BLOCK_BASE: GameSetting = GameSetting::new(0x0000_0000, "fFatigueBlockBase");
static FATIGUE_BLOCK_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fFatigueBlockMult");
static FATIGUE_BLOCK_SKILL_BASE: GameSetting = GameSetting::new(0x40a0_0000, "fFatigueBlockSkillBase");
static FATIGUE_BLOCK_SKILL_MULT: GameSetting = GameSetting::new(0xbd23_d70a, "fFatigueBlockSkillMult");
static MARKSMAN_FATIGUE_BURN_PER_SECOND: GameSetting = GameSetting::new(0x4170_0000, "fMarksmanFatigueBurnPerSecond");
static MARKSMAN_FATIGUE_BURN_PER_SECOND_SKILL: GameSetting = GameSetting::new(0x0000_0014, "iMarksmanFatigueBurnPerSecondSkill");
static MARKSMAN_FATIGUE_BURN_PER_SHOT: GameSetting = GameSetting::new(0x40a0_0000, "fMarksmanFatigueBurnPerShot");
static FLEE_DISTANCE_EXTERIOR: GameSetting = GameSetting::new(0x44fa_0000, "fFleeDistanceExterior");
static FLEE_DISTANCE_INTERIOR: GameSetting = GameSetting::new(0x4396_0000, "fFleeDistanceInterior");
static FLEE_DONE_DISTANCE_EXTERIOR: GameSetting = GameSetting::new(0x451c_4000, "fFleeDoneDistanceExterior");
static FLEE_DONE_DISTANCE_INTERIOR: GameSetting = GameSetting::new(0x4416_0000, "fFleeDoneDistanceInterior");
static AI_COMBAT_FLEE_SCORE_THRESHOLD: GameSetting = GameSetting::new(0x4120_0000, "fAICombatFleeScoreThreshold");
static GUN_SPREAD_COND_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadCondBase");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、28 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static GUN_SPREAD_COND_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fGunSpreadCondMult");
static GUN_SPREAD_SKILL_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadSkillBase");
static GUN_SPREAD_SKILL_MULT: GameSetting = GameSetting::new(0xbc23_d70a, "fGunSpreadSkillMult");
static GUN_SPREAD_ARM_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadArmBase");
static GUN_SPREAD_ARM_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fGunSpreadArmMult");
static GUN_SPREAD_NPC_ARM_BASE: GameSetting = GameSetting::new(0x3f00_0000, "fGunSpreadNPCArmBase");
static GUN_SPREAD_NPC_ARM_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadNPCArmMult");
static GUN_SPREAD_HEAD_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadHeadBase");
static GUN_SPREAD_HEAD_MULT: GameSetting = GameSetting::new(0xbf80_0000, "fGunSpreadHeadMult");
static GUN_SPREAD_DRIFT_BASE: GameSetting = GameSetting::new(0x0000_0000, "fGunSpreadDriftBase");
static GUN_SPREAD_DRIFT_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fGunSpreadDriftMult");
static GUN_SPREAD_IRON_SIGHTS_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadIronSightsBase");
static GUN_SPREAD_IRON_SIGHTS_MULT: GameSetting = GameSetting::new(0xbf26_6666, "fGunSpreadIronSightsMult");
static GUN_SPREAD_CROUCH_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadCrouchBase");
static GUN_SPREAD_CROUCH_MULT: GameSetting = GameSetting::new(0xbecc_cccd, "fGunSpreadCrouchMult");
static GUN_SPREAD_WALK_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadWalkBase");
static GUN_SPREAD_WALK_MULT: GameSetting = GameSetting::new(0x0000_0000, "fGunSpreadWalkMult");
static GUN_SPREAD_RUN_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadRunBase");
static GUN_SPREAD_RUN_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fGunSpreadRunMult");
static GUN_SHELL_ROTATE_SPEED: GameSetting = GameSetting::new(0x4396_0000, "fGunShellRotateSpeed");
static GUN_SHELL_EJECT_SPEED: GameSetting = GameSetting::new(0x42c8_0000, "fGunShellEjectSpeed");
static GUN_SHELL_LIFETIME: GameSetting = GameSetting::new(0x40a0_0000, "fGunShellLifetime");
static GUN_SHELL_DIRECTION_RANDOMIZE: GameSetting = GameSetting::new(0x3dcc_cccd, "fGunShellDirectionRandomize");
static GUN_SHELL_ROTATE_RANDOMIZE: GameSetting = GameSetting::new(0x3dcc_cccd, "fGunShellRotateRandomize");
static GUN_SHELL_CAMERA_DISTANCE: GameSetting = GameSetting::new(0x4400_0000, "fGunShellCameraDistance");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、29 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static GUN_DECAL_CAMERA_DISTANCE: GameSetting = GameSetting::new(0x4500_0000, "fGunDecalCameraDistance");
static GUN_PARTICLE_CAMERA_DISTANCE: GameSetting = GameSetting::new(0x4480_0000, "fGunParticleCameraDistance");
static GUN_REFERENCE_SKILL: GameSetting = GameSetting::new(0x0000_0000, "fGunReferenceSkill");
static DEBRIS_FADE_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fDebrisFadeTime");
static DEBRIS_MAX_COUNT: GameSetting = GameSetting::new(0x0000_0019, "iDebrisMaxCount");
static NON_ATTACK_GUN_WOBBLE_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fNonAttackGunWobbleMult");
static GUN_WOBBLE_MULT_SCOPE: GameSetting = GameSetting::new(0x3e4c_cccd, "fGunWobbleMultScope");
static GUN_WOBBLE_CHASE_DRIFT_TIME: GameSetting = GameSetting::new(0x3f40_0000, "fGunWobbleChaseDriftTime");
static GRENADE_AGE_MAX: GameSetting = GameSetting::new(0x42b4_0000, "fGrenadeAgeMax");
static MINE_AGE_MAX: GameSetting = GameSetting::new(0x0000_0000, "fMineAgeMax");
static ARROW_SPEED_MULT: GameSetting = GameSetting::new(0x44bb_8000, "fArrowSpeedMult");
static ARROW_AGE_MAX: GameSetting = GameSetting::new(0x42b4_0000, "fArrowAgeMax");
static ARROW_BOUNCE_ROTATE_SPEED: GameSetting = GameSetting::new(0x40f0_0000, "fArrowBounceRotateSpeed");
static ARROW_BOUNCE_LINEAR_SPEED: GameSetting = GameSetting::new(0x3dcc_cccd, "fArrowBounceLinearSpeed");
static ARROW_BOUNCE_BLOCK_PERCENTAGE: GameSetting = GameSetting::new(0x3f73_3333, "fArrowBounceBlockPercentage");
static ARROW_GRAVITY_BASE: GameSetting = GameSetting::new(0x3e99_999a, "fArrowGravityBase");
static ARROW_GRAVITY_MULT: GameSetting = GameSetting::new(0x3b03_126f, "fArrowGravityMult");
static ARROW_GRAVITY_MIN: GameSetting = GameSetting::new(0x3d4c_cccd, "fArrowGravityMin");
static ARROW_BOW_TIMER_BASE: GameSetting = GameSetting::new(0x3e80_0000, "fArrowBowTimerBase");
static ARROW_BOW_TIMER_MULT: GameSetting = GameSetting::new(0x3ecc_cccd, "fArrowBowTimerMult");
static ARROW_WEAK_SPEED: GameSetting = GameSetting::new(0x3c23_d70a, "fArrowWeakSpeed");
static ARROW_WEAK_GRAVITY: GameSetting = GameSetting::new(0x3fe0_0000, "fArrowWeakGravity");
static IRON_SIGHTS_FOV_TIME_CHANGE: GameSetting = GameSetting::new(0x3e80_0000, "fIronSightsFOVTimeChange");
static VATS_TARGET_FOV_MULT_NEAR: GameSetting = GameSetting::new(0x4238_0000, "fVATSTargetFOVMultNear");
static VATS_TARGET_FOV_MULT_FAR: GameSetting = GameSetting::new(0x41f0_0000, "fVATSTargetFOVMultFar");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、30 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static VATS_TARGET_FOV_MULT_FAR_DIST: GameSetting = GameSetting::new(0x44da_c000, "fVATSTargetFOVMultFarDist");
static VATS_TARGET_FOV_MIN_DIST: GameSetting = GameSetting::new(0x4316_0000, "fVATSTargetFOVMinDist");
static VATS_TARGET_FOV_MIN_FOV: GameSetting = GameSetting::new(0x3fc0_0000, "fVATSTargetFOVMinFOV");
static VATS_TARGET_ROTATE_MULT: GameSetting = GameSetting::new(0x3ecc_cccd, "fVATSTargetRotateMult");
static VATS_TARGET_SCAN_ROTATE_MULT: GameSetting = GameSetting::new(0x3f33_3333, "fVATSTargetScanRotateMult");
static VATS_TARGET_ACTOR_Z_MULT_NEAR: GameSetting = GameSetting::new(0x3f4c_cccd, "fVATSTargetActorZMultNear");
static VATS_TARGET_ACTOR_Z_MULT_FAR: GameSetting = GameSetting::new(0x3e4c_cccd, "fVATSTargetActorZMultFar");
static VATS_TARGET_ACTOR_Z_MULT_FAR_DIST: GameSetting = GameSetting::new(0x432f_0000, "fVATSTargetActorZMultFarDist");
static VATS_TARGET_ACTOR_HEIGHT_PAN_MULT: GameSetting = GameSetting::new(0x3e4c_cccd, "fVATSTargetActorHeightPanMult");
static VATS_MOVE_CAMERA_X_PERCENT: GameSetting = GameSetting::new(0x0000_0000, "fVATSMoveCameraXPercent");
static VATS_MOVE_CAMERA_Y_PERCENT: GameSetting = GameSetting::new(0x3e19_999a, "fVATSMoveCameraYPercent");
static VATS_MOVE_CAMERA_MAX_SPEED: GameSetting = GameSetting::new(0x469c_4000, "fVATSMoveCameraMaxSpeed");
static VATS_MOVE_CAMERA_LIMB_PERCENT: GameSetting = GameSetting::new(0x3dcc_cccd, "fVATSMoveCameraLimbPercent");
static VATS_MOVE_CAMERA_LIMB_MULT: GameSetting = GameSetting::new(0x3eb3_3333, "fVATSMoveCameraLimbMult");
static PROJECTILE_MAX_DISTANCE: GameSetting = GameSetting::new(0x4700_0000, "fProjectileMaxDistance");
static AIMING_NUM_ITERATIONS: GameSetting = GameSetting::new(0x0000_000a, "iAimingNumIterations");
static ARROW_INVENTORY_CHANCE: GameSetting = GameSetting::new(0x0000_0032, "iArrowInventoryChance");
static ARROW_MAX_REF_COUNT: GameSetting = GameSetting::new(0x0000_000f, "iArrowMaxRefCount");
static ARROW_FAKE_MASS: GameSetting = GameSetting::new(0x3e80_0000, "fArrowFakeMass");
static PROJECTILE_COLLISION_IMPULSE_SCALE: GameSetting = GameSetting::new(0x3f80_0000, "fProjectileCollisionImpulseScale");
static PROJECTILE_KNOCK_MULT_CLUTTER: GameSetting = GameSetting::new(0x3e19_999a, "fProjectileKnockMultClutter");
static PROJECTILE_KNOCK_MULT_PROP: GameSetting = GameSetting::new(0x3f80_0000, "fProjectileKnockMultProp");
static PROJECTILE_KNOCK_MULT_BIPED: GameSetting = GameSetting::new(0x3fe0_0000, "fProjectileKnockMultBiped");
static PROJECTILE_KNOCK_MULT_TRAP: GameSetting = GameSetting::new(0x3d4c_cccd, "fProjectileKnockMultTrap");
static PROJECTILE_KNOCK_MIN_MASS: GameSetting = GameSetting::new(0x40a0_0000, "fProjectileKnockMinMass");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、31 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static MINE_EXTERIOR_RADIUS_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fMineExteriorRadiusMult");
static MINE_DISARM_EXPERIENCE: GameSetting = GameSetting::new(0x0000_0000, "iMineDisarmExperience");
static ARROW_OPTIMAL_DISTANCE: GameSetting = GameSetting::new(0x447a_0000, "fArrowOptimalDistance");
static ARROW_MAX_DISTANCE: GameSetting = GameSetting::new(0x44fa_0000, "fArrowMaxDistance");
static GRENADE_RESTITUTION: GameSetting = GameSetting::new(0x0000_0000, "fGrenadeRestitution");
static GRENADE_FRICTION: GameSetting = GameSetting::new(0x0000_0000, "fGrenadeFriction");
static PROJECTILE_INVENTORY_GRENADE_TIMER: GameSetting = GameSetting::new(0x4000_0000, "fProjectileInventoryGrenadeTimer");
static PROJECTILE_INVENTORY_GRENADE_FREAKOUT_TIME: GameSetting = GameSetting::new(0x3f00_0000, "fProjectileInventoryGrenadeFreakoutTime");
static PROJECTILE_MINE_SHOOTER_CAN_TRIGGER: GameSetting = GameSetting::new(0x0000_0000, "iProjectileMineShooterCanTrigger");
static ROCKIT_DAMAGE_BONUS_WEIGHT_MULT: GameSetting = GameSetting::new(0x0000_0000, "fRockitDamageBonusWeightMult");
static ROCKIT_DAMAGE_BONUS_WEIGHT_MIN: GameSetting = GameSetting::new(0x0000_0000, "fRockitDamageBonusWeightMin");
static MINES_DELAY_MIN: GameSetting = GameSetting::new(0x3dcc_cccd, "fMinesDelayMin");
static MINES_BLINK_MAX: GameSetting = GameSetting::new(0x4000_0000, "fMinesBlinkMax");
static MINES_BLINK_SLOW: GameSetting = GameSetting::new(0x3e80_0000, "fMinesBlinkSlow");
static MINES_BLINK_FAST: GameSetting = GameSetting::new(0x3dcc_cccd, "fMinesBlinkFast");
static ENEMY_HEALTH_BAR_TIMER: GameSetting = GameSetting::new(0x40b0_0000, "fEnemyHealthBarTimer");
static COMBAT_MAX_HOLD_SCORE: GameSetting = GameSetting::new(0x41f0_0000, "fCombatMaxHoldScore");
static WEAPON_CLUTTER_KNOCK_MULT: GameSetting = GameSetting::new(0x443b_8000, "fWeaponClutterKnockMult");
static WEAPON_CLUTTER_KNOCK_MAX_WEAPON_MASS: GameSetting = GameSetting::new(0x40a0_0000, "fWeaponClutterKnockMaxWeaponMass");
static WEAPON_CLUTTER_KNOCK_MIN_CLUTTER_MASS: GameSetting = GameSetting::new(0x4170_0000, "fWeaponClutterKnockMinClutterMass");
static WEAPON_CLUTTER_KNOCK_BIPED_SCALE: GameSetting = GameSetting::new(0x40a0_0000, "fWeaponClutterKnockBipedScale");
static BLOOD_PARTICLE_DEFAULT: GameSetting = GameSetting::new(0x00de_d580, "sBloodParticleDefault");
static DISMEMBER_PARTICLE_DEFAULT: GameSetting = GameSetting::new(0x00de_d5b0, "sDismemberParticleDefault");
static DISMEMBER_ROBOT_PARTICLE_DEFAULT: GameSetting = GameSetting::new(0x00de_d5e8, "sDismemberRobotParticleDefault");
static BLOOD_TEXTURE_DEFAULT: GameSetting = GameSetting::new(0x00de_d624, "sBloodTextureDefault");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、32 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static BLOOD_PARTICLE_MELEE_DEFAULT: GameSetting = GameSetting::new(0x00de_d654, "sBloodParticleMeleeDefault");
static IMPACT_PARTICLE_METAL_DEFAULT: GameSetting = GameSetting::new(0x00de_d694, "sImpactParticleMetalDefault");
static IMPACT_PARTICLE_CONCRETE_DEFAULT: GameSetting = GameSetting::new(0x00de_d6d4, "sImpactParticleConcreteDefault");
static IMPACT_PARTICLE_WOOD_DEFAULT: GameSetting = GameSetting::new(0x00de_d71c, "sImpactParticleWoodDefault");
static DEATH_FORCE_FORCE_MIN: GameSetting = GameSetting::new(0x420c_0000, "fDeathForceForceMin");
static DEATH_FORCE_FORCE_MAX: GameSetting = GameSetting::new(0x42aa_0000, "fDeathForceForceMax");
static DEATH_FORCE_DAMAGE_MIN: GameSetting = GameSetting::new(0x0000_0000, "fDeathForceDamageMin");
static DEATH_FORCE_DAMAGE_MAX: GameSetting = GameSetting::new(0x4248_0000, "fDeathForceDamageMax");
static DEATH_FORCE_RANGED_FORCE_MIN: GameSetting = GameSetting::new(0x41a0_0000, "fDeathForceRangedForceMin");
static DEATH_FORCE_RANGED_FORCE_MAX: GameSetting = GameSetting::new(0x4220_0000, "fDeathForceRangedForceMax");
static DEATH_FORCE_RANGED_DAMAGE_MIN: GameSetting = GameSetting::new(0x3dcc_cccd, "fDeathForceRangedDamageMin");
static DEATH_FORCE_RANGED_DAMAGE_MAX: GameSetting = GameSetting::new(0x4120_0000, "fDeathForceRangedDamageMax");
static AINPC_RACE_POWER_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iAINPCRacePowerChance");
static NORMAL_WEAPONS_RESISTED: GameSetting = GameSetting::new(0x00de_d83c, "sNormalWeaponsResisted");
static COMBAT_HIGH_PRIORITY_MODIFIER: GameSetting = GameSetting::new(0x0000_0064, "iCombatHighPriorityModifier");
static AI_COMBAT_UNREACHABLE_TARGET_PRIORITY_MULT: GameSetting = GameSetting::new(0x3f66_6666, "fAICombatUnreachableTargetPriorityMult");
static AI_COMBAT_NO_TARGET_LOS_PRIORITY_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAICombatNoTargetLOSPriorityMult");
static PERK_ATTACK_DISARM_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iPerkAttackDisarmChance");
static PERK_BLOCK_DISARM_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iPerkBlockDisarmChance");
static PERK_BLOCK_STAGGER_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iPerkBlockStaggerChance");
static PERK_MARKSMAN_KNOCKDOWN_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iPerkMarksmanKnockdownChance");
static PERK_MARKSMAN_PARALYZE_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iPerkMarksmanParalyzeChance");
static PERK_HAND_TO_HAND_BLOCK_RECOIL_CHANCE: GameSetting = GameSetting::new(0x0000_0019, "iPerkHandToHandBlockRecoilChance");
static PERK_LIGHT_ARMOR_MASTER_RATING_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fPerkLightArmorMasterRatingMult");
static PERK_LIGHT_ARMOR_MASTER_MIN_SUM: GameSetting = GameSetting::new(0x0000_0005, "iPerkLightArmorMasterMinSum");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、33 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_GIANT_CREATURE_REACH_MULT: GameSetting = GameSetting::new(0x4000_0000, "fCombatGiantCreatureReachMult");
static CREATURE_DEFAULT_TURNING_SPEED: GameSetting = GameSetting::new(0x4234_0000, "fCreatureDefaultTurningSpeed");
static COMBAT_CAST_DRAIN_MINIMUM_VALUE: GameSetting = GameSetting::new(0x0000_0001, "iCombatCastDrainMinimumValue");
static COMBAT_LINE_OF_SIGHT_TIMER: GameSetting = GameSetting::new(0x3e80_0000, "fCombatLineOfSightTimer");
static COMBAT_COLLECT_ALLIES_TIMER: GameSetting = GameSetting::new(0x3f80_0000, "fCombatCollectAlliesTimer");
static COMBAT_MONITOR_BUFFS_TIMER: GameSetting = GameSetting::new(0x4040_0000, "fCombatMonitorBuffsTimer");
static COMBAT_IN_THE_WAY_TIMER: GameSetting = GameSetting::new(0x3f80_0000, "fCombatInTheWayTimer");
static COMBAT_BUFF_STANDOFF_TIMER: GameSetting = GameSetting::new(0x4040_0000, "fCombatBuffStandoffTimer");
static COMBAT_BUFF_MAX_TIMER: GameSetting = GameSetting::new(0x40c0_0000, "fCombatBuffMaxTimer");
static COMBAT_RANGED_STANDOFF_TIMER: GameSetting = GameSetting::new(0x40c0_0000, "fCombatRangedStandoffTimer");
static AI_COMBAT_MAX_ALLY_SUMMON_COUNT: GameSetting = GameSetting::new(0x0000_0003, "iAICombatMaxAllySummonCount");
static AI_COMBAT_NO_AREA_EFFECT_ALLY_DISTANCE: GameSetting = GameSetting::new(0x43af_0000, "fAICombatNoAreaEffectAllyDistance");
static AI_COMBAT_TARGET_UNREACHABLE_PRIORITY_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fAICombatTargetUnreachablePriorityMult");
static AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE: GameSetting = GameSetting::new(0x4240_0000, "fAIUpdateMovementRestrictionsDistance");
static AI_COMBAT_RESTORE_HEALTH_PERCENTAGE: GameSetting = GameSetting::new(0x0000_001e, "iAICombatRestoreHealthPercentage");
static AI_COMBAT_RESTORE_MAGICKA_PERCENTAGE: GameSetting = GameSetting::new(0x0000_001e, "iAICombatRestoreMagickaPercentage");
static AI_COMBAT_RESTORE_FATIGUE_PERCENTAGE: GameSetting = GameSetting::new(0x0000_001e, "iAICombatRestoreFatiguePercentage");
static AI_MAGIC_TIMER: GameSetting = GameSetting::new(0x4040_0000, "fAIMagicTimer");
static AI_COMBAT_MIN_DETECTION: GameSetting = GameSetting::new(0xffff_ffce, "iAICombatMinDetection");
static ACTIVATE_NPC_CALMED: GameSetting = GameSetting::new(0x00de_dbf4, "sActivateNPCCalmed");
static ACTIVATE_CREATURE_CALMED: GameSetting = GameSetting::new(0x00de_dc28, "sActivateCreatureCalmed");
static COMBAT_VULNERABILITY_MOD: GameSetting = GameSetting::new(0x3dcc_cccd, "fCombatVulnerabilityMod");
static COMBAT_RELATIVE_DAMAGE_MOD: GameSetting = GameSetting::new(0x42c8_0000, "fCombatRelativeDamageMod");
static COMBAT_DAMAGE_SCALE: GameSetting = GameSetting::new(0x3f00_0000, "fCombatDamageScale");
static COMBAT_DISTANCE_MIN: GameSetting = GameSetting::new(0x43c8_0000, "fCombatDistanceMin");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、34 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static CHECK_POSITION_FALL_DISTANCE: GameSetting = GameSetting::new(0x4290_0000, "fCheckPositionFallDistance");
static AI_COMBAT_SLOPE_DIFFERENCE: GameSetting = GameSetting::new(0x4240_0000, "fAICombatSlopeDifference");
static PHYSICS_DAMAGE1_MASS: GameSetting = GameSetting::new(0x4120_0000, "fPhysicsDamage1Mass");
static PHYSICS_DAMAGE2_MASS: GameSetting = GameSetting::new(0x4248_0000, "fPhysicsDamage2Mass");
static PHYSICS_DAMAGE3_MASS: GameSetting = GameSetting::new(0x42c8_0000, "fPhysicsDamage3Mass");
static PHYSICS_DAMAGE1_DAMAGE: GameSetting = GameSetting::new(0x3f80_0000, "fPhysicsDamage1Damage");
static PHYSICS_DAMAGE2_DAMAGE: GameSetting = GameSetting::new(0x40a0_0000, "fPhysicsDamage2Damage");
static PHYSICS_DAMAGE3_DAMAGE: GameSetting = GameSetting::new(0x4120_0000, "fPhysicsDamage3Damage");
static PHYSICS_DAMAGE_SPEED_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fPhysicsDamageSpeedBase");
static PHYSICS_DAMAGE_SPEED_MULT: GameSetting = GameSetting::new(0x38d1_b717, "fPhysicsDamageSpeedMult");
static PHYSICS_DAMAGE_SPEED_MIN: GameSetting = GameSetting::new(0x43fa_0000, "fPhysicsDamageSpeedMin");
static GET_HIT_PAIN_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fGetHitPainMult");
static BEAM_WIDTH_DEFAULT: GameSetting = GameSetting::new(0x40a0_0000, "fBeamWidthDefault");
static MESS_INTACT_LIMB_DISMEMBER_CHANCE: GameSetting = GameSetting::new(0x0000_004b, "iMessIntactLimbDismemberChance");
static MESS_INTACT_LIMB_EXPLODE_BONUS: GameSetting = GameSetting::new(0x0000_0032, "iMessIntactLimbExplodeBonus");
static MESS_CRIPPLED_LIMB_EXPLODE_BONUS: GameSetting = GameSetting::new(0x0000_0032, "iMessCrippledLimbExplodeBonus");
static MESS_TARGETED_LIMB_EXPLODE_BONUS: GameSetting = GameSetting::new(0x0000_0032, "iMessTargetedLimbExplodeBonus");
static MESS_TORSO_EXPLODE_CHANCE: GameSetting = GameSetting::new(0x0000_0032, "iMessTorsoExplodeChance");
static COMBAT_CRIPPLED_TORSO_HIT_STAGGER_CHANCE: GameSetting = GameSetting::new(0x0000_0032, "iCombatCrippledTorsoHitStaggerChance");
static DISMEMBER_BLOOD_DECAL_COUNT: GameSetting = GameSetting::new(0x0000_000a, "iDismemberBloodDecalCount");
static EXPLODE_LIMB_REMOVAL_DELAY: GameSetting = GameSetting::new(0x3e80_0000, "fExplodeLimbRemovalDelay");
static EXPLODE_LIMB_REMOVAL_DELAY_VATS: GameSetting = GameSetting::new(0x3e80_0000, "fExplodeLimbRemovalDelayVATS");
static BLOOD_SPLATTER_DURATION: GameSetting = GameSetting::new(0x40a0_0000, "fBloodSplatterDuration");
static BLOOD_SPLATTER_FADE_START: GameSetting = GameSetting::new(0x3f4c_cccd, "fBloodSplatterFadeStart");
static BLOOD_SPLATTER_MIN_SIZE: GameSetting = GameSetting::new(0x3ccc_cccd, "fBloodSplatterMinSize");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、35 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static BLOOD_SPLATTER_MAX_SIZE: GameSetting = GameSetting::new(0x3e00_0000, "fBloodSplatterMaxSize");
static BLOOD_SPLATTER_MIN_OPACITY: GameSetting = GameSetting::new(0x3dcc_cccd, "fBloodSplatterMinOpacity");
static BLOOD_SPLATTER_MAX_OPACITY: GameSetting = GameSetting::new(0x3f80_0000, "fBloodSplatterMaxOpacity");
static BLOOD_SPLATTER_MIN_OPACITY2: GameSetting = GameSetting::new(0x3dcc_cccd, "fBloodSplatterMinOpacity2");
static BLOOD_SPLATTER_MAX_OPACITY2: GameSetting = GameSetting::new(0x3f80_0000, "fBloodSplatterMaxOpacity2");
static BLOOD_SPLATTER_OPACITY_CHANCE: GameSetting = GameSetting::new(0x3f4c_cccd, "fBloodSplatterOpacityChance");
static BLOOD_SPLATTER_FLARE_OFFSET_SCALE: GameSetting = GameSetting::new(0x3edc_28f6, "fBloodSplatterFlareOffsetScale");
static BLOOD_SPLATTER_FLARE_SIZE: GameSetting = GameSetting::new(0x3d85_1eb8, "fBloodSplatterFlareSize");
static BLOOD_SPLATTER_FLARE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fBloodSplatterFlareMult");
static BLOOD_SPLATTER_MAX_COUNT: GameSetting = GameSetting::new(0x0000_000a, "iBloodSplatterMaxCount");
static BLOOD_SPLATTER_ALPHA01_OPT_FILENAME: GameSetting = GameSetting::new(0x00de_e058, "sBloodSplatterAlpha01OPTFilename");
static BLOOD_SPLATTER_COLOR01_OPT_FILENAME: GameSetting = GameSetting::new(0x00de_e0a4, "sBloodSplatterColor01OPTFilename");
static BLOOD_SPLATTER_FLARE01_FILENAME: GameSetting = GameSetting::new(0x00de_e0f0, "sBloodSplatterFlare01Filename");
static BLOOD_SPLATTER_COUNT_BASE: GameSetting = GameSetting::new(0x4000_0000, "fBloodSplatterCountBase");
static BLOOD_SPLATTER_COUNT_DAMAGE_BASE: GameSetting = GameSetting::new(0x0000_0000, "fBloodSplatterCountDamageBase");
static BLOOD_SPLATTER_COUNT_DAMAGE_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fBloodSplatterCountDamageMult");
static BLOOD_SPLATTER_COUNT_RANDOM_MARGIN: GameSetting = GameSetting::new(0x3f80_0000, "fBloodSplatterCountRandomMargin");
static COMBAT_ENVIRONMENT_BLOOD_CHANCE: GameSetting = GameSetting::new(0x3f40_0000, "fCombatEnvironmentBloodChance");
static COMBAT_SNEAK_ATTACK_BONUS_MULT: GameSetting = GameSetting::new(0x4040_0000, "fCombatSneakAttackBonusMult");
static COMBAT_DAMAGE_BONUS_SNEAKING_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fCombatDamageBonusSneakingMult");
static COMBAT_DAMAGE_BONUS_MELEE_SNEAKING_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fCombatDamageBonusMeleeSneakingMult");
static MINIMUM_FATIGUE: GameSetting = GameSetting::new(0xc1c8_0000, "fMinimumFatigue");
static WEAPON_CRITICAL_HIT_DROP_CHANCE: GameSetting = GameSetting::new(0x0000_0064, "iWeaponCriticalHitDropChance");
static COMBAT_PLAYER_LIMB_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fCombatPlayerLimbDamageMult");
static COMBAT_DISMEMBERED_LIMB_VELOCITY: GameSetting = GameSetting::new(0x4120_0000, "fCombatDismemberedLimbVelocity");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、36 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static COMBAT_UNARMED_CRIT_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fCombatUnarmedCritDamageMult");
static AI_EXPLOSIVE_WEAPON_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAIExplosiveWeaponDamageMult");
static AI_EXPLOSIVE_WEAPON_RANGE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fAIExplosiveWeaponRangeMult");
static DAMAGE_ARM_CONDITION_MULT: GameSetting = GameSetting::new(0x3f4c_cccd, "fDamageArmConditionMult");
static DAMAGE_ARM_CONDITION_BASE: GameSetting = GameSetting::new(0x3e4c_cccd, "fDamageArmConditionBase");
static MIN_CLIP_SIZE_TO_ADD_RELOAD_DELAY: GameSetting = GameSetting::new(0x0000_0002, "iMinClipSizeToAddReloadDelay");
static UNARMED_NPCDPS_MULT: GameSetting = GameSetting::new(0x3fc8_f5c3, "fUnarmedNPCDPSMult");
static UNARMED_CREATURE_DPS_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fUnarmedCreatureDPSMult");
static UNARMED_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fUnarmedDamageMult");
static VATS_DAMAGE_TO_WEAPON_MULT: GameSetting = GameSetting::new(0x4000_0000, "fVATSDamageToWeaponMult");
static DAMAGE_TO_WEAPON_GUN_MULT: GameSetting = GameSetting::new(0x3c23_d70a, "fDamageToWeaponGunMult");
static DAMAGE_TO_WEAPON_ENERGY_MULT: GameSetting = GameSetting::new(0x3c23_d70a, "fDamageToWeaponEnergyMult");
static DAMAGE_TO_WEAPON_LAUNCHER_MULT: GameSetting = GameSetting::new(0x3c23_d70a, "fDamageToWeaponLauncherMult");
static DAMAGE_TO_WEAPON_MELEE_MULT: GameSetting = GameSetting::new(0x3c23_d70a, "fDamageToWeaponMeleeMult");
static ARMOR_RATING_MAX: GameSetting = GameSetting::new(0x3f80_0000, "fArmorRatingMax");
static ARMOR_RATING_BASE: GameSetting = GameSetting::new(0x3eb3_3333, "fArmorRatingBase");
static ARMOR_RATING_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fArmorRatingMult");
static ARMOR_RATING_CONDITION_BASE: GameSetting = GameSetting::new(0x0000_0000, "fArmorRatingConditionBase");
static ARMOR_RATING_CONDITION_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fArmorRatingConditionMult");
static KNOCKDOWN_BASE_HEALTH_THRESHOLD: GameSetting = GameSetting::new(0x4296_0000, "fKnockdownBaseHealthThreshold");
static KNOCKDOWN_CURRENT_HEALTH_THRESHOLD: GameSetting = GameSetting::new(0x41c8_0000, "fKnockdownCurrentHealthThreshold");
static PERK_SNEAK_ATTACK_MELEE_NOVICE_MULT: GameSetting = GameSetting::new(0x4080_0000, "fPerkSneakAttackMeleeNoviceMult");
static PERK_SNEAK_ATTACK_MARKSMAN_NOVICE_MULT: GameSetting = GameSetting::new(0x40c0_0000, "fPerkSneakAttackMarksmanNoviceMult");
static PERK_SNEAK_ATTACK_MELEE_APPRENTICE_MULT: GameSetting = GameSetting::new(0x40c0_0000, "fPerkSneakAttackMeleeApprenticeMult");
static PERK_SNEAK_ATTACK_MARKSMAN_APPRENTICE_MULT: GameSetting = GameSetting::new(0x4100_0000, "fPerkSneakAttackMarksmanApprenticeMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、37 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PERK_SNEAK_ATTACK_MELEE_JOURNEYMAN_MULT: GameSetting = GameSetting::new(0x40c0_0000, "fPerkSneakAttackMeleeJourneymanMult");
static PERK_SNEAK_ATTACK_MARKSMAN_JOURNEYMAN_MULT: GameSetting = GameSetting::new(0x4100_0000, "fPerkSneakAttackMarksmanJourneymanMult");
static PERK_SNEAK_ATTACK_MELEE_EXPERT_MULT: GameSetting = GameSetting::new(0x40c0_0000, "fPerkSneakAttackMeleeExpertMult");
static PERK_SNEAK_ATTACK_MARKSMAN_EXPERT_MULT: GameSetting = GameSetting::new(0x4100_0000, "fPerkSneakAttackMarksmanExpertMult");
static PERK_SNEAK_ATTACK_MELEE_MASTER_MULT: GameSetting = GameSetting::new(0x40c0_0000, "fPerkSneakAttackMeleeMasterMult");
static PERK_SNEAK_ATTACK_MARKSMAN_MASTER_MULT: GameSetting = GameSetting::new(0x4100_0000, "fPerkSneakAttackMarksmanMasterMult");
static COMBAT_DISMEMBER_PART_CHANCE: GameSetting = GameSetting::new(0x0000_0019, "iCombatDismemberPartChance");
static COMBAT_EXPLODE_PART_CHANCE: GameSetting = GameSetting::new(0x0000_0005, "iCombatExplodePartChance");
static VATS_THROWN_WEAPON_RANGE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fVATSThrownWeaponRangeMult");
static VATS_MAX_CHANCE: GameSetting = GameSetting::new(0x42be_0000, "fVATSMaxChance");
static VATS_RANGE_SPREAD_MAX: GameSetting = GameSetting::new(0x4000_0000, "fVATSRangeSpreadMax");
static VATS_HIT_CHANCE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fVATSHitChanceMult");
static VATS_DISTANCE_FACTOR: GameSetting = GameSetting::new(0x4000_0000, "fVATSDistanceFactor");
static VATS_SPREAD_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fVATSSpreadMult");
static VATS_SCREEN_PERCENT_FACTOR: GameSetting = GameSetting::new(0x3f80_0000, "fVATSScreenPercentFactor");
static VATS_MELEE_CHANCE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fVATSMeleeChanceMult");
static VATS_SKILL_FACTOR: GameSetting = GameSetting::new(0x3f80_0000, "fVATSSkillFactor");
static VATS_MELEE_ARM_CONDITION_MULT: GameSetting = GameSetting::new(0x3f4c_cccd, "fVATSMeleeArmConditionMult");
static VATS_MELEE_ARM_CONDITION_BASE: GameSetting = GameSetting::new(0x3e4c_cccd, "fVATSMeleeArmConditionBase");
static VATS_STEALTH_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fVATSStealthMult");
static VATS_GRENADE_TARGET_AREA: GameSetting = GameSetting::new(0x41c8_0000, "fVATSGrenadeTargetArea");
static VATS_GRENADE_TARGET_MELEE: GameSetting = GameSetting::new(0x3f40_0000, "fVATSGrenadeTargetMelee");
static VATS_DESTRUCTIBLE_MULT: GameSetting = GameSetting::new(0x3fa0_0000, "fVATSDestructibleMult");
static VATS_GRENADE_CHANCE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fVATSGrenadeChanceMult");
static VATS_GRENADE_RANGE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fVATSGrenadeRangeMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、38 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static VATS_GRENADE_RANGE_MIN: GameSetting = GameSetting::new(0x4300_0000, "fVATSGrenadeRangeMin");
static VATS_GRENADE_SKILL_FACTOR: GameSetting = GameSetting::new(0x3ecc_cccd, "fVATSGrenadeSkillFactor");
static VATS_RANGE_SPREAD_UNCERTAINTY: GameSetting = GameSetting::new(0x3e4c_cccd, "fVATSRangeSpreadUncertainty");
static COMBAT_GRENADE_BOUNCE_TIME_MIN: GameSetting = GameSetting::new(0x3f00_0000, "fCombatGrenadeBounceTimeMin");
static COMBAT_GRENADE_BOUNCE_TIME_MAX: GameSetting = GameSetting::new(0x40a0_0000, "fCombatGrenadeBounceTimeMax");
static BS_UNITS_PER_FOOT: GameSetting = GameSetting::new(0x41b0_0000, "fBSUnitsPerFoot");
static ACTOR_LUCK_SKILL_BASE: GameSetting = GameSetting::new(0xffff_ffec, "iActorLuckSkillBase");
static ACTOR_LUCK_SKILL_MULT: GameSetting = GameSetting::new(0x3ecc_cccd, "fActorLuckSkillMult");
static ARMOR_WEIGHT_LIGHT_MAX_MOD: GameSetting = GameSetting::new(0x3f19_999a, "fArmorWeightLightMaxMod");
static ARMOR_BASE_SKILL: GameSetting = GameSetting::new(0x0000_0032, "iArmorBaseSkill");
static ACTOR_WEAPON_DESIRABILITY_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fActorWeaponDesirabilityDamageMult");
static ACTOR_WEAPON_DESIRABILITY_SKILL_MULT: GameSetting = GameSetting::new(0x4120_0000, "fActorWeaponDesirabilitySkillMult");
static ACTOR_ARMOR_DESIRABILITY_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fActorArmorDesirabilityDamageMult");
static ACTOR_ARMOR_DESIRABILITY_SKILL_MULT: GameSetting = GameSetting::new(0x4120_0000, "fActorArmorDesirabilitySkillMult");
static VALUEOF_ITEM_FOR_NO_OWNERSHIP: GameSetting = GameSetting::new(0x4234_0000, "fValueofItemForNoOwnership");
static MOVE_ENCUM_EFFECT: GameSetting = GameSetting::new(0x3ecc_cccd, "fMoveEncumEffect");
static MOVE_ENCUM_EFFECT_NO_WEA: GameSetting = GameSetting::new(0x3e99_999a, "fMoveEncumEffectNoWea");
static MOVE_RUN_MULT: GameSetting = GameSetting::new(0x4080_0000, "fMoveRunMult");
static MOVE_WEIGHT_MIN: GameSetting = GameSetting::new(0x0000_0000, "fMoveWeightMin");
static MOVE_WEIGHT_MAX: GameSetting = GameSetting::new(0x4316_0000, "fMoveWeightMax");
static MOVE_NO_WEAPON_MULT: GameSetting = GameSetting::new(0x3f8c_cccd, "fMoveNoWeaponMult");
static MOVE_SNEAK_MULT: GameSetting = GameSetting::new(0x3f19_999a, "fMoveSneakMult");
static MOVE_BASE_SPEED: GameSetting = GameSetting::new(0x42aa_0000, "fMoveBaseSpeed");
static MOVE_LEG_CONDITION_MULT: GameSetting = GameSetting::new(0x3f66_6666, "fMoveLegConditionMult");
static MOVE_SWIM_WALK_BASE: GameSetting = GameSetting::new(0x3f00_0000, "fMoveSwimWalkBase");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、39 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static MOVE_SWIM_WALK_ATHLETICS_MULT: GameSetting = GameSetting::new(0x3ca3_d70a, "fMoveSwimWalkAthleticsMult");
static MOVE_SWIM_RUN_BASE: GameSetting = GameSetting::new(0x3f00_0000, "fMoveSwimRunBase");
static MOVE_SWIM_RUN_ATHLETICS_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fMoveSwimRunAthleticsMult");
static MOVE_MIN_FLY_SPEED: GameSetting = GameSetting::new(0x40a0_0000, "fMoveMinFlySpeed");
static MOVE_MAX_FLY_SPEED: GameSetting = GameSetting::new(0x4396_0000, "fMoveMaxFlySpeed");
static JUMP_FALL_HEIGHT_MIN: GameSetting = GameSetting::new(0x4380_0000, "fJumpFallHeightMin");
static JUMP_FALL_HEIGHT_EXPONENT: GameSetting = GameSetting::new(0x4000_0000, "fJumpFallHeightExponent");
static JUMP_FALL_HEIGHT_MULT: GameSetting = GameSetting::new(0x3ccc_cccd, "fJumpFallHeightMult");
static JUMP_FALL_VELOCITY_MIN: GameSetting = GameSetting::new(0x4416_0000, "fJumpFallVelocityMin");
static JUMP_FALL_SKILL_BASE: GameSetting = GameSetting::new(0x3fa0_0000, "fJumpFallSkillBase");
static JUMP_FALL_SKILL_MULT: GameSetting = GameSetting::new(0xbc23_d70a, "fJumpFallSkillMult");
static JUMP_FALL_RIDER_MULT: GameSetting = GameSetting::new(0x0000_0000, "fJumpFallRiderMult");
static JUMP_HEIGHT_MIN: GameSetting = GameSetting::new(0x4280_0000, "fJumpHeightMin");
static JUMP_SWIMMING_MULT: GameSetting = GameSetting::new(0x4000_0000, "fJumpSwimmingMult");
static JUMP_DOUBLE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fJumpDoubleMult");
static JUMP_MOVE_BASE: GameSetting = GameSetting::new(0x0000_0000, "fJumpMoveBase");
static JUMP_MOVE_MULT: GameSetting = GameSetting::new(0x3e99_999a, "fJumpMoveMult");
static PERK_HEAVY_ARMOR_JUMP_SUM: GameSetting = GameSetting::new(0x0000_0023, "iPerkHeavyArmorJumpSum");
static PERK_HEAVY_ARMOR_SINK_SUM: GameSetting = GameSetting::new(0x0000_0023, "iPerkHeavyArmorSinkSum");
static PERK_HEAVY_ARMOR_SINK_GRAVITY_MULT: GameSetting = GameSetting::new(0x4170_0000, "fPerkHeavyArmorSinkGravityMult");
static PERK_HEAVY_ARMOR_EXPERT_SPEED_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPerkHeavyArmorExpertSpeedMult");
static PERK_HEAVY_ARMOR_MASTER_SPEED_MULT: GameSetting = GameSetting::new(0x0000_0000, "fPerkHeavyArmorMasterSpeedMult");
static PERK_LIGHT_ARMOR_EXPERT_SPEED_MULT: GameSetting = GameSetting::new(0x0000_0000, "fPerkLightArmorExpertSpeedMult");
static PERK_LIGHT_ARMOR_NOVICE_DAMAGE_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fPerkLightArmorNoviceDamageMult");
static PERK_HEAVY_ARMOR_NOVICE_DAMAGE_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fPerkHeavyArmorNoviceDamageMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、40 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PERK_HEAVY_ARMOR_JOURNEYMAN_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPerkHeavyArmorJourneymanDamageMult");
static PERK_LIGHT_ARMOR_JOURNEYMAN_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPerkLightArmorJourneymanDamageMult");
static PERK_JUMP_FATIGUE_EXPERT_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPerkJumpFatigueExpertMult");
static HORSE_TURN_DEGREES_PER_SECOND: GameSetting = GameSetting::new(0x0000_002d, "iHorseTurnDegreesPerSecond");
static HORSE_TURN_DEGREES_RAMP_UP_PER_SECOND: GameSetting = GameSetting::new(0x0000_0050, "iHorseTurnDegreesRampUpPerSecond");
static MIN_DISTANCE_USE_HORSE: GameSetting = GameSetting::new(0x461c_4000, "fMinDistanceUseHorse");
static FALL_LEG_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fFallLegDamageMult");
static FALL_LEG_DAMAGE_CHANCE: GameSetting = GameSetting::new(0x0000_0032, "iFallLegDamageChance");
static FATIGUE_RETURN_BASE: GameSetting = GameSetting::new(0x3f80_0000, "fFatigueReturnBase");
static FATIGUE_RETURN_MULT: GameSetting = GameSetting::new(0x0000_0000, "fFatigueReturnMult");
static ACTOR_STRENGTH_ENCUMBRANCE_MULT: GameSetting = GameSetting::new(0x40a0_0000, "fActorStrengthEncumbranceMult");
static ACTOR_SWIM_BREATH_BASE: GameSetting = GameSetting::new(0x4120_0000, "fActorSwimBreathBase");
static ACTOR_SWIM_BREATH_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fActorSwimBreathMult");
static ACTOR_SWIM_BREATH_DAMAGE: GameSetting = GameSetting::new(0x3e4c_cccd, "fActorSwimBreathDamage");
static BARTER_BUY_BASE: GameSetting = GameSetting::new(0x3fc0_0000, "fBarterBuyBase");
static BARTER_SELL_BASE: GameSetting = GameSetting::new(0x3f00_0000, "fBarterSellBase");
static BARTER_BUY_MULT: GameSetting = GameSetting::new(0xbf00_0000, "fBarterBuyMult");
static BARTER_SELL_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fBarterSellMult");
static ITEM_CONDITION_VALUE_MULT: GameSetting = GameSetting::new(0x3d01_83f9, "fItemConditionValueMult");
static ITEM_CONDITION_VALUE_EXP: GameSetting = GameSetting::new(0x3fc0_0000, "fItemConditionValueExp");
static ITEM_CONDITION_VALUE_BASE: GameSetting = GameSetting::new(0x3e80_0000, "fItemConditionValueBase");
static BARTER_DISP_BASE: GameSetting = GameSetting::new(0x3fc0_0000, "fBarterDispBase");
static BARTER_HAGGLE_DISP_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fBarterHaggleDispMult");
static BARTER_HAGGLE_BASE: GameSetting = GameSetting::new(0x3f0c_cccd, "fBarterHaggleBase");
static BARTER_HAGGLE_MAX: GameSetting = GameSetting::new(0x4220_0000, "fBarterHaggleMax");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、41 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static BARTER_HAGGLE_CURVE: GameSetting = GameSetting::new(0x3f80_0000, "fBarterHaggleCurve");
static BARTER_DISPOSITION_MOD: GameSetting = GameSetting::new(0x3c23_d70a, "fBarterDispositionMod");
static BARTER_DISPOSITION_PENALTY: GameSetting = GameSetting::new(0xffff_ffff, "iBarterDispositionPenalty");
static PERK_EXTRA_BARTER_GOLD_MASTER: GameSetting = GameSetting::new(0x0000_00c8, "iPerkExtraBarterGoldMaster");
static PERK_ATHLETICS_NOVICE_FATIGUE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fPerkAthleticsNoviceFatigueMult");
static PERK_ATHLETICS_APPRENTICE_FATIGUE_MULT: GameSetting = GameSetting::new(0x3f40_0000, "fPerkAthleticsApprenticeFatigueMult");
static PERK_ATHLETICS_JOURNEYMAN_FATIGUE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPerkAthleticsJourneymanFatigueMult");
static PERK_ATHLETICS_EXPERT_FATIGUE_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fPerkAthleticsExpertFatigueMult");
static PERK_ATHLETICS_MASTER_FATIGUE_MULT: GameSetting = GameSetting::new(0x0000_0000, "fPerkAthleticsMasterFatigueMult");
static LEVEL_UP_SKILL_COUNT: GameSetting = GameSetting::new(0x0000_000a, "iLevelUpSkillCount");
static LEVEL_UP01_MULT: GameSetting = GameSetting::new(0x0000_0002, "iLevelUp01Mult");
static LEVEL_UP02_MULT: GameSetting = GameSetting::new(0x0000_0002, "iLevelUp02Mult");
static LEVEL_UP03_MULT: GameSetting = GameSetting::new(0x0000_0002, "iLevelUp03Mult");
static LEVEL_UP04_MULT: GameSetting = GameSetting::new(0x0000_0002, "iLevelUp04Mult");
static LEVEL_UP05_MULT: GameSetting = GameSetting::new(0x0000_0003, "iLevelUp05Mult");
static LEVEL_UP06_MULT: GameSetting = GameSetting::new(0x0000_0003, "iLevelUp06Mult");
static LEVEL_UP07_MULT: GameSetting = GameSetting::new(0x0000_0003, "iLevelUp07Mult");
static LEVEL_UP08_MULT: GameSetting = GameSetting::new(0x0000_0004, "iLevelUp08Mult");
static LEVEL_UP09_MULT: GameSetting = GameSetting::new(0x0000_0004, "iLevelUp09Mult");
static LEVEL_UP10_MULT: GameSetting = GameSetting::new(0x0000_0005, "iLevelUp10Mult");
static SKILL_USE_SPEC_MULT: GameSetting = GameSetting::new(0x3f40_0000, "fSkillUseSpecMult");
static SKILL_USE_MAJOR_MULT: GameSetting = GameSetting::new(0x3f40_0000, "fSkillUseMajorMult");
static SKILL_USE_MINOR_MULT: GameSetting = GameSetting::new(0x3fa0_0000, "fSkillUseMinorMult");
static CRIME_GOLD_ATTACK: GameSetting = GameSetting::new(0x0000_0028, "iCrimeGoldAttack");
static CRIME_GOLD_MURDER: GameSetting = GameSetting::new(0x0000_03e8, "iCrimeGoldMurder");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、42 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static CRIME_GOLD_STEAL: GameSetting = GameSetting::new(0x3f00_0000, "fCrimeGoldSteal");
static CRIME_GOLD_PICKPOCKET: GameSetting = GameSetting::new(0x0000_0019, "iCrimeGoldPickpocket");
static CRIME_GOLD_TRESSPASS: GameSetting = GameSetting::new(0x0000_0005, "iCrimeGoldTresspass");
static CRIME_GOLD_STEAL_HORSE: GameSetting = GameSetting::new(0x0000_0019, "iCrimeGoldStealHorse");
static CRIME_GOLD_MIN_VALUE: GameSetting = GameSetting::new(0x0000_000a, "iCrimeGoldMinValue");
static CRIME_DISP_ATTACK: GameSetting = GameSetting::new(0xc120_0000, "fCrimeDispAttack");
static CRIME_DISP_MURDER: GameSetting = GameSetting::new(0xc248_0000, "fCrimeDispMurder");
static CRIME_DISP_STEAL: GameSetting = GameSetting::new(0xbf00_0000, "fCrimeDispSteal");
static CRIME_DISP_PICKPOCKET: GameSetting = GameSetting::new(0xc1c8_0000, "fCrimeDispPickpocket");
static CRIME_DISP_TRESSPASS: GameSetting = GameSetting::new(0xc1a0_0000, "fCrimeDispTresspass");
static CRIME_DISP_PERSONAL: GameSetting = GameSetting::new(0x4000_0000, "fCrimeDispPersonal");
static CRIME_DAYS_IN_PRISON_MOD: GameSetting = GameSetting::new(0x0000_0064, "iCrimeDaysInPrisonMod");
static MAXIMUM_WIND: GameSetting = GameSetting::new(0x4380_0000, "fMaximumWind");
static STATS_HEALTH_START_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fStatsHealthStartMult");
static STATS_HEALTH_LEVEL_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fStatsHealthLevelMult");
static PC_BASE_MAGICKA_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fPCBaseMagickaMult");
static NPC_BASE_MAGICKA_MULT: GameSetting = GameSetting::new(0x3e4c_cccd, "fNPCBaseMagickaMult");
static PC_BASE_HEALTH_MULT: GameSetting = GameSetting::new(0x4000_0000, "fPCBaseHealthMult");
static TRAINING_SKILLS: GameSetting = GameSetting::new(0x0000_0005, "iTrainingSkills");
static TORCH_LIGHT_LEVEL_MORNING: GameSetting = GameSetting::new(0x3f19_999a, "fTorchLightLevelMorning");
static TORCH_LIGHT_LEVEL_NIGHT: GameSetting = GameSetting::new(0x3f99_999a, "fTorchLightLevelNight");
static TORCH_LIGHT_LEVEL_INTERIOR: GameSetting = GameSetting::new(0x4220_0000, "fTorchLightLevelInterior");
static TRAINING_COST_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fTrainingCostMult");
static PERS_ADMIRE_AGGR: GameSetting = GameSetting::new(0xc0a0_0000, "fPersAdmireAggr");
static PERS_ADMIRE_CONF: GameSetting = GameSetting::new(0x3f80_0000, "fPersAdmireConf");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、43 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PERS_ADMIRE_ENER: GameSetting = GameSetting::new(0xc000_0000, "fPersAdmireEner");
static PERS_ADMIRE_RESP: GameSetting = GameSetting::new(0x4000_0000, "fPersAdmireResp");
static PERS_ADMIRE_STRE: GameSetting = GameSetting::new(0x3f80_0000, "fPersAdmireStre");
static PERS_ADMIRE_INTEL: GameSetting = GameSetting::new(0xbf80_0000, "fPersAdmireIntel");
static PERS_ADMIRE_WILLP: GameSetting = GameSetting::new(0xc000_0000, "fPersAdmireWillp");
static PERS_ADMIRE_PERS: GameSetting = GameSetting::new(0xbf80_0000, "fPersAdmirePers");
static PERS_JOKE_AGGR: GameSetting = GameSetting::new(0x40a0_0000, "fPersJokeAggr");
static PERS_JOKE_CONF: GameSetting = GameSetting::new(0xbf80_0000, "fPersJokeConf");
static PERS_JOKE_ENER: GameSetting = GameSetting::new(0x4000_0000, "fPersJokeEner");
static PERS_JOKE_RESP: GameSetting = GameSetting::new(0xc000_0000, "fPersJokeResp");
static PERS_JOKE_STRE: GameSetting = GameSetting::new(0x3f80_0000, "fPersJokeStre");
static PERS_JOKE_INTEL: GameSetting = GameSetting::new(0xc000_0000, "fPersJokeIntel");
static PERS_JOKE_WILLP: GameSetting = GameSetting::new(0x4000_0000, "fPersJokeWillp");
static PERS_JOKE_PERS: GameSetting = GameSetting::new(0x3f80_0000, "fPersJokePers");
static PERS_BULLY_AGGR: GameSetting = GameSetting::new(0xc120_0000, "fPersBullyAggr");
static PERS_BULLY_CONF: GameSetting = GameSetting::new(0x4000_0000, "fPersBullyConf");
static PERS_BULLY_ENER: GameSetting = GameSetting::new(0x3f80_0000, "fPersBullyEner");
static PERS_BULLY_RESP: GameSetting = GameSetting::new(0xbf80_0000, "fPersBullyResp");
static PERS_BULLY_STRE: GameSetting = GameSetting::new(0x4000_0000, "fPersBullyStre");
static PERS_BULLY_INTEL: GameSetting = GameSetting::new(0xbf80_0000, "fPersBullyIntel");
static PERS_BULLY_WILLP: GameSetting = GameSetting::new(0x3f80_0000, "fPersBullyWillp");
static PERS_BULLY_PERS: GameSetting = GameSetting::new(0xc000_0000, "fPersBullyPers");
static PERS_BOAST_AGGR: GameSetting = GameSetting::new(0x4120_0000, "fPersBoastAggr");
static PERS_BOAST_CONF: GameSetting = GameSetting::new(0xc000_0000, "fPersBoastConf");
static PERS_BOAST_ENER: GameSetting = GameSetting::new(0xbf80_0000, "fPersBoastEner");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、44 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PERS_BOAST_RESP: GameSetting = GameSetting::new(0x3f80_0000, "fPersBoastResp");
static PERS_BOAST_STRE: GameSetting = GameSetting::new(0x3f80_0000, "fPersBoastStre");
static PERS_BOAST_INTEL: GameSetting = GameSetting::new(0x4000_0000, "fPersBoastIntel");
static PERS_BOAST_WILLP: GameSetting = GameSetting::new(0xbf80_0000, "fPersBoastWillp");
static PERS_BOAST_PERS: GameSetting = GameSetting::new(0xc000_0000, "fPersBoastPers");
static PERSUASION_POWER1: GameSetting = GameSetting::new(0x0000_0005, "iPersuasionPower1");
static PERSUASION_POWER2: GameSetting = GameSetting::new(0x0000_0014, "iPersuasionPower2");
static PERSUASION_POWER3: GameSetting = GameSetting::new(0x0000_0028, "iPersuasionPower3");
static PERSUASION_ANGLE_MIN: GameSetting = GameSetting::new(0x0000_000a, "iPersuasionAngleMin");
static PERSUASION_ANGLE_MAX: GameSetting = GameSetting::new(0x0000_005a, "iPersuasionAngleMax");
static PERSUASION_BRIBE_GOLD: GameSetting = GameSetting::new(0x0000_000a, "iPersuasionBribeGold");
static PERSUASION_DEMAND_GOLD: GameSetting = GameSetting::new(0x0000_000a, "iPersuasionDemandGold");
static PERSUASION_OUTER: GameSetting = GameSetting::new(0x0000_0032, "iPersuasionOuter");
static PERSUASION_MIDDLE: GameSetting = GameSetting::new(0x0000_0019, "iPersuasionMiddle");
static PERSUASION_INNER: GameSetting = GameSetting::new(0x0000_000f, "iPersuasionInner");
static PERSUASION_DEMAND_DISPOSITION: GameSetting = GameSetting::new(0xffff_fffe, "iPersuasionDemandDisposition");
static DETECTION_TIMER_SETTING: GameSetting = GameSetting::new(0x3e99_999a, "fDetectionTimerSetting");
static DEATH_DROP_WEAPON_CHANCE: GameSetting = GameSetting::new(0x0000_0000, "iDeathDropWeaponChance");
static SPEECH_CRAFT_BASE: GameSetting = GameSetting::new(0x42c8_0000, "fSpeechCraftBase");
static SPEECH_CRAFT_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fSpeechCraftMult");
static BRIBE_BASE: GameSetting = GameSetting::new(0x4120_0000, "fBribeBase");
static BRIBE_MULT: GameSetting = GameSetting::new(0x3e99_999a, "fBribeMult");
static DEMAND_BASE: GameSetting = GameSetting::new(0x4120_0000, "fDemandBase");
static DEMAND_MULT: GameSetting = GameSetting::new(0x3e99_999a, "fDemandMult");
static PERSUASION_SHAPE: GameSetting = GameSetting::new(0x4120_0000, "fPersuasionShape");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、45 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PERSUASION_MIN_DISPOSTION: GameSetting = GameSetting::new(0x40a0_0000, "fPersuasionMinDispostion");
static PERSUASION_MAX_DISPOSITION: GameSetting = GameSetting::new(0x4248_0000, "fPersuasionMaxDisposition");
static PERSUASION_BASE_VALUE_SHAPE: GameSetting = GameSetting::new(0x4168_0000, "fPersuasionBaseValueShape");
static PERSUASION_BASE_VALUE_MIN_DISPOSTION: GameSetting = GameSetting::new(0x3ecc_cccd, "fPersuasionBaseValueMinDispostion");
static PERSUASION_BASE_VALUE_MAX_DISPOSITION: GameSetting = GameSetting::new(0x40a0_0000, "fPersuasionBaseValueMaxDisposition");
static PERSUASION_ACCURACY_MIN_DISPOSTION: GameSetting = GameSetting::new(0x3d4c_cccd, "fPersuasionAccuracyMinDispostion");
static PERSUASION_ACCURACY_MAX_DISPOSITION: GameSetting = GameSetting::new(0x3f80_0000, "fPersuasionAccuracyMaxDisposition");
static PERSUASION_ACCURACY_MIN_SELECT: GameSetting = GameSetting::new(0x0000_0000, "fPersuasionAccuracyMinSelect");
static PERSUASION_ACCURACY_MAX_SELECT: GameSetting = GameSetting::new(0x42c8_0000, "fPersuasionAccuracyMaxSelect");
static PERSUASION_BASE_VALUE_MIN_SELECT: GameSetting = GameSetting::new(0x0000_0000, "fPersuasionBaseValueMinSelect");
static PERSUASION_BASE_VALUE_MAX_SELECT: GameSetting = GameSetting::new(0x42c8_0000, "fPersuasionBaseValueMaxSelect");
static PERSUASION_MIN_SELECT: GameSetting = GameSetting::new(0x0000_0000, "fPersuasionMinSelect");
static PERSUASION_MAX_SELECT: GameSetting = GameSetting::new(0x42c8_0000, "fPersuasionMaxSelect");
static PERSUASION_BRIBE_SCALE: GameSetting = GameSetting::new(0x0000_0005, "iPersuasionBribeScale");
static PERSUASION_BRIBE_REFUSE: GameSetting = GameSetting::new(0x0000_003c, "iPersuasionBribeRefuse");
static PERSUASION_BRIBE_CRIME: GameSetting = GameSetting::new(0x0000_005a, "iPersuasionBribeCrime");
static PERSUASION_DEMAND_SCALE: GameSetting = GameSetting::new(0x0000_0005, "iPersuasionDemandScale");
static PERSUASION_DEMAND_REFUSE: GameSetting = GameSetting::new(0x0000_004b, "iPersuasionDemandRefuse");
static PERSUASION_MAX_INPUT: GameSetting = GameSetting::new(0x42c8_0000, "fPersuasionMaxInput");
static PERSUASION_MIN_INPUT: GameSetting = GameSetting::new(0x0000_0000, "fPersuasionMinInput");
static PERSUASION_MIN_PERCENT_CIRCLE: GameSetting = GameSetting::new(0x41c8_0000, "fPersuasionMinPercentCircle");
static REPAIR_MIN: GameSetting = GameSetting::new(0x3f00_0000, "fRepairMin");
static REPAIR_MAX: GameSetting = GameSetting::new(0x4000_0000, "fRepairMax");
static REPAIR_SCAVENGE_MULT: GameSetting = GameSetting::new(0x3d4c_cccd, "fRepairScavengeMult");
static REPAIR_SKILL_BASE: GameSetting = GameSetting::new(0x4080_0000, "fRepairSkillBase");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、46 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static REPAIR_SKILL_MAX: GameSetting = GameSetting::new(0x4110_0000, "fRepairSkillMax");
static ITEM_REPAIR_COST_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fItemRepairCostMult");
static RECHARGE_GOLD_MULT: GameSetting = GameSetting::new(0x4000_0000, "fRechargeGoldMult");
static POTION_MORT_PESTLE_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fPotionMortPestleMult");
static POTION_T1_MAG_MULT: GameSetting = GameSetting::new(0x4020_0000, "fPotionT1MagMult");
static POTION_T1_RET_MAG_MULT: GameSetting = GameSetting::new(0x3ba3_d70a, "fPotionT1RetMagMult");
static POTION_T1_RET_DUR_MULT: GameSetting = GameSetting::new(0x3b44_9ba6, "fPotionT1RetDurMult");
static POTION_T1_CAL_MAG_MULT: GameSetting = GameSetting::new(0x3b65_6042, "fPotionT1CalMagMult");
static POTION_T1_CAL_DUR_MULT: GameSetting = GameSetting::new(0x3b23_d70a, "fPotionT1CalDurMult");
static POTION_T1_ALE_MAG_MULT: GameSetting = GameSetting::new(0xbc23_d70a, "fPotionT1AleMagMult");
static POTION_T1_ALE_DUR_MULT: GameSetting = GameSetting::new(0xbc23_d70a, "fPotionT1AleDurMult");
static POTION_T2_RET_DUR_MULT: GameSetting = GameSetting::new(0x3b65_6042, "fPotionT2RetDurMult");
static POTION_T2_CAL_DUR_MULT: GameSetting = GameSetting::new(0x3b23_d70a, "fPotionT2CalDurMult");
static POTION_T2_ALE_DUR_MULT: GameSetting = GameSetting::new(0xbca3_d70a, "fPotionT2AleDurMult");
static POTION_T3_RET_MAG_MULT: GameSetting = GameSetting::new(0x3ba3_d70a, "fPotionT3RetMagMult");
static POTION_T3_CAL_MAG_MULT: GameSetting = GameSetting::new(0x3b44_9ba6, "fPotionT3CalMagMult");
static POTION_T3_ALE_MAG_MULT: GameSetting = GameSetting::new(0xbc23_d70a, "fPotionT3AleMagMult");
static POTION_GOLD_VALUE_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fPotionGoldValueMult");
static DETECTION_NIGHT_EYE_BONUS: GameSetting = GameSetting::new(0x4040_0000, "fDetectionNightEyeBonus");
static TORCH_EVALUATION_TIMER: GameSetting = GameSetting::new(0x40a0_0000, "fTorchEvaluationTimer");
static ENCHANTMENT_POINTS_MULT: GameSetting = GameSetting::new(0x3ecc_cccd, "fEnchantmentPointsMult");
static ENCHANTMENT_EFFECT_POINTS_MULT: GameSetting = GameSetting::new(0x3ecc_cccd, "fEnchantmentEffectPointsMult");
static PC_START_SPELL_SKILL_LEVEL: GameSetting = GameSetting::new(0x0000_001e, "iPCStartSpellSkillLevel");
static BUOYANCY_STONE: GameSetting = GameSetting::new(0xbf40_0000, "fBuoyancyStone");
static BUOYANCY_SODA_CAN: GameSetting = GameSetting::new(0x3f40_0000, "fBuoyancySodaCan");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、47 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static BUOYANCY_BOTTLE: GameSetting = GameSetting::new(0x3f40_0000, "fBuoyancyBottle");
static BUOYANCY_CLOTH: GameSetting = GameSetting::new(0x3f40_0000, "fBuoyancyCloth");
static BUOYANCY_DIRT: GameSetting = GameSetting::new(0x3e80_0000, "fBuoyancyDirt");
static BUOYANCY_GLASS: GameSetting = GameSetting::new(0xbe4c_cccd, "fBuoyancyGlass");
static BUOYANCY_GRASS: GameSetting = GameSetting::new(0x3e80_0000, "fBuoyancyGrass");
static BUOYANCY_METAL: GameSetting = GameSetting::new(0xbf80_0000, "fBuoyancyMetal");
static BUOYANCY_ORGANIC: GameSetting = GameSetting::new(0x3f40_0000, "fBuoyancyOrganic");
static BUOYANCY_SKIN: GameSetting = GameSetting::new(0x3f40_0000, "fBuoyancySkin");
static BUOYANCY_WATER: GameSetting = GameSetting::new(0x0000_0000, "fBuoyancyWater");
static BUOYANCY_WOOD: GameSetting = GameSetting::new(0x3f80_0000, "fBuoyancyWood");
static BUOYANCY_MULT_BODY: GameSetting = GameSetting::new(0x3f80_0000, "fBuoyancyMultBody");
static BUOYANCY_MULT_EXTREMITY: GameSetting = GameSetting::new(0xbe99_999a, "fBuoyancyMultExtremity");
static SUBMERGED_MAX_SPEED: GameSetting = GameSetting::new(0x4000_0000, "fSubmergedMaxSpeed");
static SUBMERGED_LOD_DISTANCE: GameSetting = GameSetting::new(0x43c0_0000, "fSubmergedLODDistance");
static SUBMERGED_MAX_WATER_DISTANCE: GameSetting = GameSetting::new(0x4240_0000, "fSubmergedMaxWaterDistance");
static SUBMERGED_LINEAR_DAMPING_H: GameSetting = GameSetting::new(0x4000_0000, "fSubmergedLinearDampingH");
static SUBMERGED_LINEAR_DAMPING_V: GameSetting = GameSetting::new(0x4080_0000, "fSubmergedLinearDampingV");
static SUBMERGED_ANGULAR_DAMPING: GameSetting = GameSetting::new(0x3f40_0000, "fSubmergedAngularDamping");
static SPLASH_SOUND_HEAVY: GameSetting = GameSetting::new(0x4248_0000, "fSplashSoundHeavy");
static SPLASH_SOUND_MEDIUM: GameSetting = GameSetting::new(0x41c8_0000, "fSplashSoundMedium");
static SPLASH_SOUND_LIGHT: GameSetting = GameSetting::new(0x40a0_0000, "fSplashSoundLight");
static SPLASH_SOUND_TIMER: GameSetting = GameSetting::new(0x3e80_0000, "fSplashSoundTimer");
static SPLASH_SOUND_VELOCITY_MULT: GameSetting = GameSetting::new(0x3d4c_cccd, "fSplashSoundVelocityMult");
static SPLASH_SOUND_OUT_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fSplashSoundOutMult");
static SPLASH_PARTICLES: GameSetting = GameSetting::new(0x00de_fd04, "sSplashParticles");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、48 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static SPLASH_SCALE1: GameSetting = GameSetting::new(0x3f80_0000, "fSplashScale1");
static SPLASH_SCALE2: GameSetting = GameSetting::new(0x3f40_0000, "fSplashScale2");
static SPLASH_SCALE3: GameSetting = GameSetting::new(0x3ecc_cccd, "fSplashScale3");
static GRAB_MAX_WEIGHT_WALKING: GameSetting = GameSetting::new(0x42c8_0000, "fGrabMaxWeightWalking");
static GRAB_MAX_WEIGHT_RUNNING: GameSetting = GameSetting::new(0x4248_0000, "fGrabMaxWeightRunning");
static HOSTILE_ACTOR_INTERIOR_DISTANCE: GameSetting = GameSetting::new(0x44fa_0000, "fHostileActorInteriorDistance");
static HOSTILE_ACTOR_EXTERIOR_DISTANCE: GameSetting = GameSetting::new(0x453b_8000, "fHostileActorExteriorDistance");
static DIFFICULTY_MIN_VALUE: GameSetting = GameSetting::new(0xc000_0000, "fDifficultyMinValue");
static DIFFICULTY_MAX_VALUE: GameSetting = GameSetting::new(0x4000_0000, "fDifficultyMaxValue");
static DIFFICULTY_DEFAULT_VALUE: GameSetting = GameSetting::new(0x0000_0000, "fDifficultyDefaultValue");
static DIFFICULTY_DAMAGE_MULTIPLIER: GameSetting = GameSetting::new(0x4120_0000, "fDifficultyDamageMultiplier");
static CLOTHING_JEWELRY_BASE: GameSetting = GameSetting::new(0x40a0_0000, "fClothingJewelryBase");
static CLOTHING_JEWELRY_SCALE: GameSetting = GameSetting::new(0x3d4c_cccd, "fClothingJewelryScale");
static CLOTHING_BASE: GameSetting = GameSetting::new(0x0000_0000, "fClothingBase");
static CLOTHING_CLASS_SCALE: GameSetting = GameSetting::new(0x4000_0000, "fClothingClassScale");
static CLOTHING_ARMOR_SCALE: GameSetting = GameSetting::new(0x3e80_0000, "fClothingArmorScale");
static CLOTHING_ARMOR_BASE: GameSetting = GameSetting::new(0x0000_0000, "fClothingArmorBase");
static MAP_MARKER_REVEAL_DISTANCE: GameSetting = GameSetting::new(0x0000_03e8, "iMapMarkerRevealDistance");
static MAP_MARKER_VISIBLE_DISTANCE: GameSetting = GameSetting::new(0x0000_4e20, "iMapMarkerVisibleDistance");
static LOW_LEVEL_NPC_BASE_HEALTH_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fLowLevelNPCBaseHealthMult");
static LOW_LEVEL_NPC_MAX_LEVEL: GameSetting = GameSetting::new(0x0000_0003, "iLowLevelNPCMaxLevel");
static NPC_BASE_PER_LEVEL_HEALTH_MULT: GameSetting = GameSetting::new(0x0000_0004, "iNPCBasePerLevelHealthMult");
static NPC_ATTRIBUTE_HEALTH_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fNPCAttributeHealthMult");
static PLAYER_HEALTH_HEARTBEAT_SLOW: GameSetting = GameSetting::new(0x3e4c_cccd, "fPlayerHealthHeartbeatSlow");
static PLAYER_HEALTH_HEARTBEAT_FAST: GameSetting = GameSetting::new(0x3dcc_cccd, "fPlayerHealthHeartbeatFast");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、49 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PAIN_DELAY: GameSetting = GameSetting::new(0x3fc0_0000, "fPainDelay");
static RUMBLE_PAIN_TIME: GameSetting = GameSetting::new(0x3f00_0000, "fRumblePainTime");
static RUMBLE_PAIN_STRENGTH: GameSetting = GameSetting::new(0x3f40_0000, "fRumblePainStrength");
static RUMBLE_STRUCK_TIME: GameSetting = GameSetting::new(0x3e99_999a, "fRumbleStruckTime");
static RUMBLE_STRUCK_STRENGTH: GameSetting = GameSetting::new(0x3f40_0000, "fRumbleStruckStrength");
static RUMBLE_BLOCK_TIME: GameSetting = GameSetting::new(0x3e99_999a, "fRumbleBlockTime");
static RUMBLE_BLOCK_STRENGTH: GameSetting = GameSetting::new(0x3f00_0000, "fRumbleBlockStrength");
static RUMBLE_HIT_BLOCKED_TIME: GameSetting = GameSetting::new(0x3e99_999a, "fRumbleHitBlockedTime");
static RUMBLE_HIT_BLOCKED_STRENGTH: GameSetting = GameSetting::new(0x3f80_0000, "fRumbleHitBlockedStrength");
static RUMBLE_HIT_TIME: GameSetting = GameSetting::new(0x3e99_999a, "fRumbleHitTime");
static RUMBLE_HIT_STRENGTH: GameSetting = GameSetting::new(0x3f00_0000, "fRumbleHitStrength");
static RUMBLE_SHAKE_RADIUS_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fRumbleShakeRadiusMult");
static RUMBLE_SHAKE_TIME_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fRumbleShakeTimeMult");
static CLASS_ACROBAT: GameSetting = GameSetting::new(0x0002_37a8, "iClassAcrobat");
static CLASS_AGENT: GameSetting = GameSetting::new(0x0002_3792, "iClassAgent");
static CLASS_ASSASSIN: GameSetting = GameSetting::new(0x0002_3793, "iClassAssassin");
static CLASS_PILGRIM: GameSetting = GameSetting::new(0x0000_0832, "iClassPilgrim");
static CLASS_KNIGHT: GameSetting = GameSetting::new(0x0000_0836, "iClassKnight");
static CLASS_HEALER: GameSetting = GameSetting::new(0x0000_0910, "iClassHealer");
static CLASS_MAGE: GameSetting = GameSetting::new(0x0001_05d6, "iClassMage");
static CLASS_BARD: GameSetting = GameSetting::new(0x0001_c824, "iClassBard");
static PLAYER_CUSTOM_CLASS: GameSetting = GameSetting::new(0x0002_2843, "iPlayerCustomClass");
static CLASS_PRIEST: GameSetting = GameSetting::new(0x0002_3785, "iClassPriest");
static CLASS_WARRIOR: GameSetting = GameSetting::new(0x0002_3787, "iClassWarrior");
static CLASS_BARBARIAN: GameSetting = GameSetting::new(0x0002_3788, "iClassBarbarian");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、50 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static CLASS_CRUSADER: GameSetting = GameSetting::new(0x0002_3789, "iClassCrusader");
static CLASS_SCOUT: GameSetting = GameSetting::new(0x0002_378a, "iClassScout");
static CLASS_ARCHER: GameSetting = GameSetting::new(0x0002_378b, "iClassArcher");
static CLASS_ROGUE: GameSetting = GameSetting::new(0x0002_378c, "iClassRogue");
static CLASS_THIEF: GameSetting = GameSetting::new(0x0002_378f, "iClassThief");
static CLASS_MONK: GameSetting = GameSetting::new(0x0002_37a9, "iClassMonk");
static CLASS_SORCERER: GameSetting = GameSetting::new(0x0002_37ac, "iClassSorcerer");
static CLASS_BATTLEMAGE: GameSetting = GameSetting::new(0x0002_3997, "iClassBattlemage");
static CLASS_WITCHHUNTER: GameSetting = GameSetting::new(0x0002_3998, "iClassWitchhunter");
static CLASS_SPELLSWORD: GameSetting = GameSetting::new(0x0002_3c07, "iClassSpellsword");
static CLASS_NIGHTBLADE: GameSetting = GameSetting::new(0x0002_3c08, "iClassNightblade");
static CLASS_CHARACTERGEN_CLASS: GameSetting = GameSetting::new(0x0002_30e6, "iClassCharactergenClass");
static ESSENTIAL_DEATH_TIME: GameSetting = GameSetting::new(0x4120_0000, "fEssentialDeathTime");
static ESSENTIAL_HEALTH_PERCENT_RE_GAIN: GameSetting = GameSetting::new(0x3e99_999a, "fEssentialHealthPercentReGain");
static NUMBER_ACTORS_GO_THROUGH_LOAD_DOOR_IN_COMBAT: GameSetting = GameSetting::new(0x0000_0002, "iNumberActorsGoThroughLoadDoorInCombat");
static MAX_ARMOR_RATING: GameSetting = GameSetting::new(0x42b4_0000, "fMaxArmorRating");
static PLAYER_MAX_RESISTANCE: GameSetting = GameSetting::new(0x42aa_0000, "fPlayerMaxResistance");
static PLAYER_DROP_DISTANCE: GameSetting = GameSetting::new(0x42c8_0000, "fPlayerDropDistance");
static ACTIVATE_PICK_LENGTH: GameSetting = GameSetting::new(0x0000_0096, "iActivatePickLength");
static OBJECT_HIT_WEAPON_REACH: GameSetting = GameSetting::new(0x4316_0000, "fObjectHitWeaponReach");
static OBJECT_HIT_H2_H_REACH: GameSetting = GameSetting::new(0x4280_0000, "fObjectHitH2HReach");
static OBJECT_HIT_ONE_HAND_REACH: GameSetting = GameSetting::new(0x42a0_0000, "fObjectHitOneHandReach");
static OBJECT_HIT_TWO_HAND_REACH: GameSetting = GameSetting::new(0x42e0_0000, "fObjectHitTwoHandReach");
static REMOVE_EXCESS_DEAD_TIME: GameSetting = GameSetting::new(0x4120_0000, "fRemoveExcessDeadTime");
static REMOVE_EXCESS_DEAD_COUNT: GameSetting = GameSetting::new(0x0000_000f, "iRemoveExcessDeadCount");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、51 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static REMOVE_EXCESS_DEAD_TOTAL_ACTOR_COUNT: GameSetting = GameSetting::new(0x0000_0014, "iRemoveExcessDeadTotalActorCount");
static REMOVE_EXCESS_COMPLEX_DEAD_TIME: GameSetting = GameSetting::new(0x4020_0000, "fRemoveExcessComplexDeadTime");
static REMOVE_EXCESS_DEAD_COMPLEX_COUNT: GameSetting = GameSetting::new(0x0000_0003, "iRemoveExcessDeadComplexCount");
static REMOVE_EXCESS_DEAD_COMPLEX_TOTAL_ACTOR_COUNT: GameSetting = GameSetting::new(0x0000_0014, "iRemoveExcessDeadComplexTotalActorCount");
static ACTOR_ANIM_Z_ADJUST: GameSetting = GameSetting::new(0x3fe6_6666, "fActorAnimZAdjust");
static DEATH_SOUND_MAX_DISTANCE: GameSetting = GameSetting::new(0x447a_0000, "fDeathSoundMaxDistance");
static MERCHANT_RESPAWN_DAY1: GameSetting = GameSetting::new(0x0000_0000, "iMerchantRespawnDay1");
static MERCHANT_RESPAWN_DAY2: GameSetting = GameSetting::new(0x0000_0003, "iMerchantRespawnDay2");
static EXPLOSION_FORCE_KNOCKDOWN_MINIMUM: GameSetting = GameSetting::new(0x3e19_999a, "fExplosionForceKnockdownMinimum");
static EXPLOSION_FORCE_CLUTTER_UP_BIAS: GameSetting = GameSetting::new(0x3f00_0000, "fExplosionForceClutterUpBias");
static EXPLOSION_FORCE_MULT_LINEAR: GameSetting = GameSetting::new(0x3f80_0000, "fExplosionForceMultLinear");
static EXPLOSION_FORCE_MULT_ANGULAR: GameSetting = GameSetting::new(0x3f80_0000, "fExplosionForceMultAngular");
static EXPLOSION_LOS_BUFFER: GameSetting = GameSetting::new(0x4040_0000, "fExplosionLOSBuffer");
static EXPLOSION_IMAGE_SPACE_SWAP_POWER: GameSetting = GameSetting::new(0x3f19_999a, "fExplosionImageSpaceSwapPower");
static EXPLOSION_SPLASH_PARTICLES: GameSetting = GameSetting::new(0x00df_04dc, "sExplosionSplashParticles");
static EXPLOSION_SPLASH_RADIUS: GameSetting = GameSetting::new(0x3f80_0000, "fExplosionSplashRadius");
static EXPLOSION_MAX_IMPULSE: GameSetting = GameSetting::new(0x45fa_0000, "fExplosionMaxImpulse");
static EXPLOSION_LOS_BUFFER_DISTANCE: GameSetting = GameSetting::new(0x41c0_0000, "fExplosionLOSBufferDistance");
static EXPLOSION_WATER_RADIUS_RATIO: GameSetting = GameSetting::new(0x3f40_0000, "fExplosionWaterRadiusRatio");
static EXPLOSION_SOURCE_REF_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fExplosionSourceRefMult");
static NUM_EXPLOSION_DECAL_CD_POINT: GameSetting = GameSetting::new(0x0000_00fa, "iNumExplosionDecalCDPoint");
static GAMEPLAY_IMPULSE_SCALE: GameSetting = GameSetting::new(0x4316_0000, "fGameplayImpulseScale");
static GAMEPLAY_IMPULSE_MULT_TRAP: GameSetting = GameSetting::new(0x3e19_999a, "fGameplayImpulseMultTrap");
static GAMEPLAY_IMPULSE_MULT_BIPED: GameSetting = GameSetting::new(0x3e4c_cccd, "fGameplayImpulseMultBiped");
static GAMEPLAY_IMPULSE_MULT_PROP: GameSetting = GameSetting::new(0x3dcc_cccd, "fGameplayImpulseMultProp");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、52 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static GAMEPLAY_IMPULSE_MULT_CLUTTER: GameSetting = GameSetting::new(0x3f80_0000, "fGameplayImpulseMultClutter");
static GAMEPLAY_IMPULSE_MIN_MASS: GameSetting = GameSetting::new(0x40a0_0000, "fGameplayImpulseMinMass");
static GAMEPLAY_IMPULSE_MULT_DEBRIS_LARGE: GameSetting = GameSetting::new(0x3f80_0000, "fGameplayImpulseMultDebrisLarge");
static EXPLOSION_SHUDDER_POWER_MIN: GameSetting = GameSetting::new(0x3f00_0000, "fExplosionShudderPowerMin");
static EXPLOSION_SHUDDER_DURATION_X: GameSetting = GameSetting::new(0x43fa_0000, "fExplosionShudderDurationX");
static EXPLOSION_SHUDDER_DURATION_Y: GameSetting = GameSetting::new(0x443b_8000, "fExplosionShudderDurationY");
static EXPLOSION_SHUDDER_INTENSITY_X: GameSetting = GameSetting::new(0x3d4c_cccd, "fExplosionShudderIntensityX");
static EXPLOSION_SHUDDER_INTENSITY_Y: GameSetting = GameSetting::new(0x3dcc_cccd, "fExplosionShudderIntensityY");
static EXPLOSION_SHUDDER_FREQUENCY_X: GameSetting = GameSetting::new(0x3e99_999a, "fExplosionShudderFrequencyX");
static EXPLOSION_SHUDDER_FREQUENCY_Y: GameSetting = GameSetting::new(0x3f80_0000, "fExplosionShudderFrequencyY");
static RADIATION_REEVALUATION_RATE: GameSetting = GameSetting::new(0x4000_0000, "fRadiationReevaluationRate");
static RADIATION_ACCUMULATION_RATE: GameSetting = GameSetting::new(0x3c23_d70a, "fRadiationAccumulationRate");
static RADIATION_DECAY_RATE: GameSetting = GameSetting::new(0x3f80_0000, "fRadiationDecayRate");
static SWIM_RADIATION_DAMAGE_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fSwimRadiationDamageMult");
static WADE_RADIATION_DAMAGE_MULT: GameSetting = GameSetting::new(0x3dcc_cccd, "fWadeRadiationDamageMult");
static XP_REWARD_KILL_OPPONENT: GameSetting = GameSetting::new(0x0000_0014, "iXPRewardKillOpponent");
static XP_REWARD_PICK_LOCK: GameSetting = GameSetting::new(0x0000_000a, "iXPRewardPickLock");
static XP_REWARD_HACK_COMPUTER: GameSetting = GameSetting::new(0x0000_000a, "iXPRewardHackComputer");
static XP_REWARD_DISCOVER_MAP_MARKER: GameSetting = GameSetting::new(0x0000_000a, "iXPRewardDiscoverMapMarker");
static XP_REWARD_DISCOVER_SECRET_AREA: GameSetting = GameSetting::new(0x0000_000a, "iXPRewardDiscoverSecretArea");
static DIALOGUE_DISPOSITION_FRIEND_VALUE: GameSetting = GameSetting::new(0x0000_0032, "iDialogueDispositionFriendValue");
static Z_KEY_SPRING_DAMPING: GameSetting = GameSetting::new(0x3f00_0000, "fZKeySpringDamping");
static Z_KEY_SPRING_ELASTICITY: GameSetting = GameSetting::new(0x3e4c_cccd, "fZKeySpringElasticity");
static Z_KEY_OBJECT_DAMPING: GameSetting = GameSetting::new(0x3f40_0000, "fZKeyObjectDamping");
static Z_KEY_MAX_FORCE: GameSetting = GameSetting::new(0x443b_8000, "fZKeyMaxForce");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、53 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static Z_KEY_MAX_FORCE_SCALE_HIGH: GameSetting = GameSetting::new(0x3f80_0000, "fZKeyMaxForceScaleHigh");
static Z_KEY_MAX_FORCE_SCALE_LOW: GameSetting = GameSetting::new(0x3e4c_cccd, "fZKeyMaxForceScaleLow");
static Z_KEY_MAX_FORCE_WEIGHT_HIGH: GameSetting = GameSetting::new(0x443b_8000, "fZKeyMaxForceWeightHigh");
static Z_KEY_MAX_FORCE_WEIGHT_LOW: GameSetting = GameSetting::new(0x0000_0000, "fZKeyMaxForceWeightLow");
static Z_KEY_MAX_CONTACT_MASS_RATIO: GameSetting = GameSetting::new(0x4080_0000, "fZKeyMaxContactMassRatio");
static Z_KEY_MAX_CONTACT_DISTANCE: GameSetting = GameSetting::new(0x4120_0000, "fZKeyMaxContactDistance");
static Z_KEY_COMPLEX_HELPER_MIN_DISTANCE: GameSetting = GameSetting::new(0x40c0_0000, "fZKeyComplexHelperMinDistance");
static Z_KEY_COMPLEX_HELPER_SCALE: GameSetting = GameSetting::new(0x4000_0000, "fZKeyComplexHelperScale");
static Z_KEY_COMPLEX_HELPER_WEIGHT_MAX: GameSetting = GameSetting::new(0x42c8_0000, "fZKeyComplexHelperWeightMax");
static Z_KEY_COMPLEX_HELPER_WEIGHT_MIN: GameSetting = GameSetting::new(0x0000_0000, "fZKeyComplexHelperWeightMin");
static COMMENT_ON_PLAYER_ACTIONS_TIMER: GameSetting = GameSetting::new(0x4120_0000, "fCommentOnPlayerActionsTimer");
static SAY_ONCE_PER_DAY_INFO_TIMER: GameSetting = GameSetting::new(0x4140_0000, "fSayOncePerDayInfoTimer");
static COMMENT_ON_PLAYER_KNOCKING_THINGS: GameSetting = GameSetting::new(0x41a0_0000, "fCommentOnPlayerKnockingThings");
static RAGDOLL_DATA_DEFAULT: GameSetting = GameSetting::new(0x00df_0a00, "sRagdollDataDefault");
static CAMERA_SHAKE_TIME: GameSetting = GameSetting::new(0x3fa0_0000, "fCameraShakeTime");
static CAMERA_SHAKE_FADE_TIME: GameSetting = GameSetting::new(0x3e80_0000, "fCameraShakeFadeTime");
static CAMERA_SHAKE_MULT_MIN: GameSetting = GameSetting::new(0x0000_0000, "fCameraShakeMultMin");
static CAMERA_SHAKE_DIST_MIN: GameSetting = GameSetting::new(0x4396_0000, "fCameraShakeDistMin");
static CAMERA_SHAKE_DIST_FADE_START: GameSetting = GameSetting::new(0x44fa_0000, "fCameraShakeDistFadeStart");
static CAMERA_SHAKE_DIST_FADE_DELTA: GameSetting = GameSetting::new(0x451c_4000, "fCameraShakeDistFadeDelta");
static CAMERA_SHAKE_EXPLOSION_DIST_MULT: GameSetting = GameSetting::new(0x3a83_126f, "fCameraShakeExplosionDistMult");
static LOCK_SKILL_BASE: GameSetting = GameSetting::new(0x4120_0000, "fLockSkillBase");
static VATS_SMART_CAMERA_CHECK_STEP_DISTANCE: GameSetting = GameSetting::new(0x4300_0000, "fVATSSmartCameraCheckStepDistance");
static VATS_SMART_CAMERA_CHECK_STEP_COUNT: GameSetting = GameSetting::new(0x40a0_0000, "fVATSSmartCameraCheckStepCount");
static VATS_SMART_CAMERA_CHECK_HEIGHT: GameSetting = GameSetting::new(0x42c0_0000, "fVATSSmartCameraCheckHeight");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、54 番目の 25 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static PLAYER_DETECT_ACTOR_VALUE: GameSetting = GameSetting::new(0xc20c_0000, "fPlayerDetectActorValue");
static MOVE_ONE_CRIPPLED_LEG_SPEED_MULT: GameSetting = GameSetting::new(0x3f59_999a, "fMoveOneCrippledLegSpeedMult");
static MOVE_TWO_CRIPPLED_LEGS_SPEED_MULT: GameSetting = GameSetting::new(0x3f40_0000, "fMoveTwoCrippledLegsSpeedMult");
static SKILL_USE_EXP: GameSetting = GameSetting::new(0x3f80_0000, "fSkillUseExp");
static SKILL_USE_FACTOR: GameSetting = GameSetting::new(0x3f80_0000, "fSkillUseFactor");
static IMPACT_SHADER_MAX_DISTANCE: GameSetting = GameSetting::new(0x459c_4000, "fImpactShaderMaxDistance");
static IMPACT_SHADER_MIN_MAGNITUDE: GameSetting = GameSetting::new(0x3dcc_cccd, "fImpactShaderMinMagnitude");
static IMPACT_SHADER_MAX_MAGNITUDE: GameSetting = GameSetting::new(0x40a0_0000, "fImpactShaderMaxMagnitude");
static HEALING_RATE_SLEEPING_BASE: GameSetting = GameSetting::new(0x4000_0000, "fHealingRateSleepingBase");
static HEALING_RATE_SLEEPING_MULT: GameSetting = GameSetting::new(0x4000_0000, "fHealingRateSleepingMult");
static MAX_CHARACTER_LEVEL: GameSetting = GameSetting::new(0x0000_0014, "iMaxCharacterLevel");
static XP_BASE: GameSetting = GameSetting::new(0x0000_00c8, "iXPBase");
static XP_BUMP_BASE: GameSetting = GameSetting::new(0x0000_0064, "iXPBumpBase");
static LEVEL_UP_SKILL_POINTS_BASE: GameSetting = GameSetting::new(0x0000_0007, "iLevelUpSkillPointsBase");
static LEVEL_UP_SKILL_POINTS_INTERVAL: GameSetting = GameSetting::new(0x0000_0002, "iLevelUpSkillPointsInterval");
static DIFF_MULT_HP_TO_PCVE: GameSetting = GameSetting::new(0x3f00_0000, "fDiffMultHPToPCVE");
static DIFF_MULT_HP_TO_PCE: GameSetting = GameSetting::new(0x3f40_0000, "fDiffMultHPToPCE");
static DIFF_MULT_HP_TO_PCN: GameSetting = GameSetting::new(0x3f80_0000, "fDiffMultHPToPCN");
static DIFF_MULT_HP_TO_PCH: GameSetting = GameSetting::new(0x3fc0_0000, "fDiffMultHPToPCH");
static DIFF_MULT_HP_TO_PCVH: GameSetting = GameSetting::new(0x4000_0000, "fDiffMultHPToPCVH");
static DIFF_MULT_HP_BY_PCVE: GameSetting = GameSetting::new(0x4000_0000, "fDiffMultHPByPCVE");
static DIFF_MULT_HP_BY_PCE: GameSetting = GameSetting::new(0x3fc0_0000, "fDiffMultHPByPCE");
static DIFF_MULT_HP_BY_PCN: GameSetting = GameSetting::new(0x3f80_0000, "fDiffMultHPByPCN");
static DIFF_MULT_HP_BY_PCH: GameSetting = GameSetting::new(0x3f40_0000, "fDiffMultHPByPCH");
static DIFF_MULT_HP_BY_PCVH: GameSetting = GameSetting::new(0x3f00_0000, "fDiffMultHPByPCVH");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、55 番目の最終 10 件)。
// 値ビットと名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static DIFF_MULT_XPVE: GameSetting = GameSetting::new(0x3f00_0000, "fDiffMultXPVE");
static DIFF_MULT_XPE: GameSetting = GameSetting::new(0x3f40_0000, "fDiffMultXPE");
static DIFF_MULT_XPN: GameSetting = GameSetting::new(0x3f80_0000, "fDiffMultXPN");
static DIFF_MULT_XPH: GameSetting = GameSetting::new(0x3fc0_0000, "fDiffMultXPH");
static DIFF_MULT_XPVH: GameSetting = GameSetting::new(0x4000_0000, "fDiffMultXPVH");
static SPEECH_AUTO_SUCCESS_THRESHOLD: GameSetting = GameSetting::new(0x3f4c_cccd, "fSpeechAutoSuccessThreshold");
static SPEECH_CHALLENGE_MULTIPLIER: GameSetting = GameSetting::new(0x3f80_0000, "fSpeechChallengeMultiplier");
static SPEECH_CHALLENGE_DISPOSITION_MULTIPLIER: GameSetting = GameSetting::new(0x4000_0000, "fSpeechChallengeDispositionMultiplier");
static SPEECH_CHALLENGE_SPEECH_BASE: GameSetting = GameSetting::new(0x4248_0000, "fSpeechChallengeSpeechBase");
static SPEECH_CHALLENGE_DISPOSITION_BASE: GameSetting = GameSetting::new(0x4248_0000, "fSpeechChallengeDispositionBase");

/// 静的設定オブジェクトへの参照 (アドレス順、最初の 25 件)。
pub static FIRST_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &SOUND_LEVEL_NORMAL,
    &SOUND_LEVEL_LOUD,
    &PICK_UP_WEAPON_DELAY,
    &CRIME_SOUND_BASE,
    &CRIME_SOUND_MULT,
    &SNEAK_NOTICED_MIN,
    &SNEAK_SEEN_MIN,
    &SNEAK_UNSEEN_MIN,
    &SNEAK_LOST_MIN,
    &SNEAK_SKILL_USE_DISTANCE,
    &SPEAK_SOUND_LIP_DISTANCE,
    &BONE_LOD_DIST_MULT,
    &ACTOR_TELEPORT_FADE_SECONDS,
    &PLAYER_TELEPORT_FADE_SECONDS,
    &DRINK_REPEAT_RATE,
    &DISP_ACTOR_CHAR_BASE,
    &DISP_ACTOR_CHAR_MULT,
    &DISP_TARGET_CHAR_BASE,
    &DISP_TARGET_CHAR_MULT,
    &DISP_TARGET_KARMA_MULT,
    &DISP_ACTOR_RESP_BASE,
    &DISP_ACTOR_RESP_MULT,
    &DISP_TARGET_RACE_MULT,
    &DISP_TARGET_FACTION_MULT,
    &DISP_TARGET_FACTION_RANK_BASE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、次の 25 件)。
pub static SECOND_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &DISP_TARGET_FACTION_RANK_MULT,
    &DISP_TARGET_WEAPON_BASE,
    &DISP_TARGET_DISEASE_BASE,
    &DISP_TARGET_CHAR_OFFSET,
    &FIGHT_DISP_BASE,
    &FIGHT_DISP_MULT,
    &FIGHT_AGGR_BASE,
    &FIGHT_AGGR_MULT,
    &FIGHT_DISTANCE_BASE,
    &FIGHT_DISTANCE_MULT,
    &FIGHT_FRIEND_DISP_BASE,
    &FIGHT_FRIEND_DISP_MULT,
    &FIGHT_ABLE_TO_DETECT_TIMER,
    &AI_FRIENDLY_HIT_MIN_DISPOSITION,
    &SEARCH_PACKAGE_TIMER,
    &SEARCH_PACKAGE_DISTANCE_TO_TARGET,
    &AI_ACQUIRE_STEAL_BASE,
    &AI_ACQUIRE_STEAL_MULT,
    &AI_ACQUIRE_PICK_BASE,
    &AI_ACQUIRE_PICK_MULT,
    &AI_ACQUIRE_KILL_BASE,
    &AI_ACQUIRE_KILL_MULT,
    &FRIEND_HIT_TIMER,
    &FRIEND_MINIMUM_LAST_HIT_TIME,
    &FRIEND_HIT_COMBAT_ALLOWED,
];

/// 静的設定オブジェクトへの参照 (アドレス順、3 番目の 25 件)。
pub static THIRD_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &FRIEND_HIT_NON_COMBAT_ALLOWED,
    &ALLY_HIT_COMBAT_ALLOWED,
    &ALLY_HIT_NON_COMBAT_ALLOWED,
    &AI_ACQUIRE_OBJECT_DISTANCE,
    &AI_FIND_BED_CHAIRS_DISTANCE,
    &AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION,
    &AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION_INTERIOR,
    &AI_SOCIAL_CHANCE_FOR_CONVERSATION,
    &AI_SOCIAL_CHANCE_FOR_CONVERSATION_INTERIOR,
    &AI_SOCIAL_TIMER_FOR_CONVERSATIONS_MAX,
    &AI_SOCIAL_TIMER_FOR_CONVERSATIONS_MIN,
    &AI_FURNITURE_DESTINATION_RADIUS,
    &AI_RADIUS_TO_RUN_DETECTION_EXTERIOR,
    &AI_RADIUS_TO_RUN_DETECTION_INTERIOR,
    &AI_SPECTATOR_COMMENT_TIMER,
    &AI_SPECTATOR_REMEMBER_THREAT_TIMER,
    &DETECTION_COMMENT_TIMER,
    &DISTANCE_TO_PLAYER_FOR_CONVERSATIONS,
    &DISTANCE_TO_ATTACKED_TARGET,
    &IDLE_CHATTER_COMMENT_TIMER,
    &IDLE_CHATTER_COMMENT_TIMER_MAX,
    &DISTANCE_PROJECTILE_EXPLOSION_DETECTION,
    &SNEAK_COMBAT_MOD,
    &SNEAK_AMBUSH_TARGET_MOD,
    &SNEAK_AMBUSH_NON_TARGET_MOD,
];

/// 静的設定オブジェクトへの参照 (アドレス順、4 番目の 25 件)。
pub static FOURTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &CHANCE_FLEE_DIALOG,
    &PICK_POCKET_ACTOR_SKILL_BASE,
    &PICK_POCKET_ACTOR_SKILL_MULT,
    &PICK_POCKET_TARGET_SKILL_BASE,
    &PICK_POCKET_TARGET_SKILL_MULT,
    &PICK_POCKET_AMOUNT_BASE,
    &PICK_POCKET_AMOUNT_MULT,
    &AI_ENERGY_LEVEL_BASE,
    &AI_ENERGY_LEVEL_MULT,
    &AI_MAX_WANDER_TIME,
    &AI_IDLE_WAIT_TIME,
    &PICK_POCKET_MIN_CHANCE,
    &PICK_POCKET_MAX_CHANCE,
    &PICK_NUM_BASE,
    &PICK_NUM_MULT,
    &PICK_SPRING1,
    &PICK_SPRING2,
    &PICK_SPRING3,
    &PICK_SPRING4,
    &PICK_SPRING5,
    &PICK_LEVEL_BASE,
    &PICK_LEVEL_MULT,
    &LOCK_SKILL_MULT,
    &LOCK_LEVEL_BASE,
    &LOCK_LEVEL_MULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、5 番目の 25 件)。
pub static FIFTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &LOCK_PICK_QUALITY_BASE,
    &LOCK_PICK_QUALITY_MULT,
    &LOCK_PICK_BREAK_BASE,
    &LOCK_PICK_BREAK_MULT,
    &LOCK_TRAP_GO_OFF_BASE,
    &LOCK_TRAP_GO_OFF_MULT,
    &ALERT_AGGRESSION_MIN,
    &CRIME_ALARM_REC_DISTANCE,
    &CRIME_ALARM_RESP_MULT,
    &NUMBER_GUARDS_CRIME_RESPONSE,
    &NUMBER_ACTORS_IN_COMBAT_PLAYER,
    &NUMBER_ACTORS_ALLOWED_TO_FOLLOW_PLAYER,
    &AI_MOVE_DISTANCE_TO_RECALC_FOLLOW_PATH,
    &AI_PURSUE_DISTANCE_LINE_OF_SIGHT,
    &AI_ESCORT_WAIT_DISTANCE_EXTERIOR,
    &AI_ESCORT_WAIT_DISTANCE_INTERIOR,
    &AI_ESCORT_HYSTERESIS_WIDTH,
    &AI_TALK_TO_SAME_NPC_TIMER,
    &AI_TALK_TO_NPC_TIMER,
    &AI_MAX_HEAD_TRACK_DISTANCE_FROM_PC,
    &AI_MAX_HEAD_TRACK_DISTANCE,
    &AI_BEST_HEAD_TRACK_DISTANCE,
    &AI_INTERIOR_HEAD_TRACK_MULT,
    &AI_MIN_GREETING_DISTANCE,
    &AI_MAX_SMILE_DISTANCE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、6 番目の 25 件)。
pub static SIXTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &AI_GREETING_TIMER,
    &AI_DEFAULT_SPEECH_MULT,
    &AI_HOLD_DEFAULT_HEAD_TRACK_TIMER,
    &AI_EXTERIOR_SPECTATOR_DETECTION,
    &AI_EXTERIOR_SPECTATOR_DISTANCE,
    &AI_INTERIOR_SPECTATOR_DETECTION,
    &AI_INTERIOR_SPECTATOR_DISTANCE,
    &AI_DISTANCE_RADIUS_MIN_LOCATION,
    &AI_TRESPASS_WARNING_TIMER,
    &AI_AWARE_OF_PLAYER_TIMER,
    &AI_CONVERSATION_EXPLORE_TIME,
    &POWER_ATTACK_DELAY,
    &VANITY_MODE_DELAY,
    &VANITY_MODE_WHEEL_IN_MULT,
    &VANITY_MODE_WHEEL_OUT_MULT,
    &VANITY_MODE_WHEEL_MIN,
    &VANITY_MODE_WHEEL_MAX,
    &VANITY_MODE_WHEEL_DEFAULT,
    &VANITY_MODE_FORCE_DEFAULT,
    &VANITY_MODE_WHEEL_DEAD_MIN,
    &VANITY_MODE_X_MULT,
    &VANITY_MODE_Y_MULT,
    &VANITY_MODE_XBOX_X_MULT,
    &VANITY_MODE_AUTO_DELAY,
    &VANITY_MODE_AUTO_X_SPEED,
];

/// 静的設定オブジェクトへの参照 (アドレス順、7 番目の 25 件)。
pub static SEVENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &VANITY_MODE_AUTO_Y_SPEED,
    &VANITY_MODE_AUTO_Y_DEGREES,
    &FIRST_PERSON_SKELETON,
    &FIRST_PERSON_ZOOM_MIN_MULT,
    &FIRST_PERSON_ZOOM_MAX_MULT,
    &FIRST_PERSON_HAND_FOLLOW_MULT,
    &FIRST_PERSON_HAND_CHASE_SECONDS,
    &FIRST_PERSON_HAND_CHASE_SECONDS_ATTACK,
    &FIRST_PERSON_CAMERA_MULT,
    &CHASE_3RD_PERSON_VANITY_XY_MULT,
    &CHASE_3RD_PERSON_Z_UNITS_PER_SECOND,
    &INVENTORY_MENU_IDLE_DELAY,
    &CHARACTER_DEFAULT_TURNING_SPEED,
    &PC_TURN_ANIM_DELTA_THRESHOLD,
    &PC_TURN_ANIM_MIN_TIME,
    &ACTOR_TURN_ANIM_MIN_TIME,
    &ACTOR_TURN_DEGREE,
    &ACTOR_KEEP_TURN_DEGREE,
    &ACTOR_TORSO_MAX_ROTATION,
    &OVER_SHOULDER_START_BLEND_DIST,
    &OVER_SHOULDER_POS_X,
    &OVER_SHOULDER_POS_Z,
    &OVER_SHOULDER_ROT_MULT,
    &OVER_SHOULDER_OFFSET_POINT_ZOOMING_X,
    &OVER_SHOULDER_OFFSET_POINT_ZOOMING_Y,
];

/// 静的設定オブジェクトへの参照 (アドレス順、8 番目の 25 件)。
pub static EIGHTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &OVER_SHOULDER_OFFSET_POINT_ZOOMING_Z,
    &OVER_SHOULDER_OFFSET_POINT_X,
    &OVER_SHOULDER_OFFSET_POINT_Y,
    &OVER_SHOULDER_OFFSET_POINT_Z,
    &MOUNTED_MAX_LOOKING_DOWN,
    &SITTING_MAX_LOOKING_DOWN,
    &LOW_RESPONSIBLITY_LEVEL,
    &MEDIUM_RESPONSIBLITY_LEVEL,
    &HIGH_RESPONSIBILITY,
    &DISTANCE_EXTERIOR_REACT_COMBAT,
    &DISTANCE_INTERIOR_REACT_COMBAT,
    &FLEE_IS_SAFE_TIMER,
    &BOW_HOLD_TIMER,
    &COMBAT_ROUND_AMOUNT,
    &CURRENT_TARGET_BONUS,
    &REMOTE_COMBAT_MISSED_ATTACK,
    &DYING_TIMER,
    &RE_EQUIP_ARMOR_TIME,
    &PLAYER_DEATH_RELOAD_TIME,
    &PLAYER_WEAPON_RELOAD_TIMER,
    &PLAYER_PIP_BOY_LIGHT_TIMER,
    &OBJECT_WEIGHT_PICKUP_DETECTION_MULT,
    &SPELL_CASTING_DETECTION_MOD,
    &SPELL_CASTING_DETECTION_HIT_ACTOR_MOD,
    &DETECTION_ACTION_TIMER,
];

/// 静的設定オブジェクトへの参照 (アドレス順、9 番目の 25 件)。
pub static NINTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &CHECK_DEAD_BODY_TIMER,
    &AI_IDLE_ANIMATION_DISTANCE,
    &AI_USE_WEAPON_DISTANCE,
    &AI_NUMBER_ACTORS_COMPLEX_SCENE,
    &SHADER_SHADOW_UPDATE_DISTANCE,
    &SORT_ACTOR_DISTANCE_LIST_TIMER,
    &DISP_KARAM_MAX,
    &STEAL_WARNINGS,
    &PICK_POCKET_WARNINGS,
    &GUARD_WARNINGS,
    &WARNING_TIMER,
    &TAKE_BACK_TIMER_SETTING,
    &COOL_DOWN_TIMER_SETTING,
    &PERCEPTION_MULT,
    &GUARD_PACKAGE_ATTACK_RADIUS_MULT,
    &AMBUSH_OVER_RIDE_RADIUS_FOR_PLAYER_DETECTION,
    &SAND_BOX_SEARCH_RADIUS,
    &SAND_BOX_EXTRA_DIALOGUE_RANGE,
    &SAND_BOX_PREVENT_REPEATED_ACTION_TIME,
    &MIN_SANDBOX_RESCAN_SECONDS,
    &MAX_SANDBOX_RESCAN_SECONDS,
    &SANDBOX_SLEEP_START_MIN,
    &SANDBOX_SLEEP_START_MAX,
    &SANDBOX_SLEEP_DURATION_MIN,
    &SANDBOX_SLEEP_DURATION_MAX,
];

/// 静的設定オブジェクトへの参照 (アドレス順、10 番目の 25 件)。
pub static TENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &SANDBOX_BREAKFAST_MIN,
    &SANDBOX_BREAKFAST_MAX,
    &SANDBOX_LUNCH_MIN,
    &SANDBOX_LUNCH_MAX,
    &SANDBOX_DINNER_MIN,
    &SANDBOX_DINNER_MAX,
    &SANDBOX_MEAL_DURATION_MIN,
    &SANDBOX_MEAL_DURATION_MAX,
    &SANDBOX_DURATION_BASE,
    &SANDBOX_DURATION_MULT_FURNITURE,
    &SANDBOX_DURATION_MULT_IDLE_MARKER,
    &SANDBOX_DURATION_MULT_EATING,
    &SANDBOX_DURATION_MULT_WANDERING,
    &SANDBOX_ENERGY_MULT,
    &SANDBOX_ENERGY_MULT_FURNITURE,
    &SANDBOX_ENERGY_MULT_IDLE_MARKER,
    &SANDBOX_ENERGY_MULT_EATING,
    &SANDBOX_ENERGY_MULT_WANDERING,
    &SANDBOX_DURATION_RANGE_MULT,
    &RADIATION_RESISTANCE_AVOID_LEVEL,
    &SKILL_POINTS_TAG_SKILL_MULT,
    &KARMA_MOD_KILLING_EVIL_ACTOR,
    &KARMA_MOD_MURDERING_NON_EVIL_NPC,
    &KARMA_MOD_MURDERING_NON_EVIL_CREATURE,
    &KARMA_MOD_STEALING,
];

/// 静的設定オブジェクトへの参照 (アドレス順、11 番目の 25 件)。
pub static ELEVENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &KARMA_MIN,
    &KARMA_MAX,
    &FOLLOW_WALK_MAX_SPEEDUP_MULTIPLIER,
    &FOLLOW_WALK_MIN_SLOWDOWN_MULTIPLIER,
    &FOLLOW_RUN_MAX_SPEEDUP_MULTIPLIER,
    &FOLLOW_RUN_MIN_SLOWDOWN_MULTIPLIER,
    &FOLLOW_SLOWDOWN_ZONE_WIDTH,
    &FOLLOW_STOP_ZONE_MIN_MULT,
    &FOLLOW_WALK_ZONE_MULT,
    &FOLLOW_MATCH_SPEED_ZONE_WIDTH,
    &FOLLOW_EXTRA_CATCH_UP_SPEED_MULT,
    &FOLLOW_SPACE_BETWEEN_FOLLOWERS,
    &RADIATION_AVOID_THRESHOLD,
    &DETECTION_LARGE_ACTOR_THRESHOLD,
    &DETECTION_LARGE_ACTOR_SIZE_MULT,
    &AVD_HEALTH_ENDURANCE_MULT,
    &AVD_HEALTH_ENDURANCE_OFFSET,
    &AVD_HEALTH_LEVEL_MULT,
    &AVD_NPC_HEALTH_ENDURANCE_MULT,
    &AVD_NPC_HEALTH_ENDURANCE_OFFSET,
    &AVD_NPC_HEALTH_LEVEL_MULT,
    &AVD_ACTION_POINTS_MULT,
    &AVD_ACTION_POINTS_BASE,
    &AVD_CARRY_WEIGHT_MULT,
    &AVD_CARRY_WEIGHTS_BASE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、12 番目の 25 件)。
pub static TWELFTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &AVD_DEFAULT_BODY_PART_CONDITION,
    &AVD_HEAL_RATE_ENDURANCE_6_BONUS,
    &AVD_HEAL_RATE_ENDURANCE_7_BONUS,
    &AVD_HEAL_RATE_ENDURANCE_8_BONUS,
    &AVD_HEAL_RATE_ENDURANCE_9_BONUS,
    &AVD_HEAL_RATE_ENDURANCE_10_BONUS,
    &AVD_CRIT_LUCK_BASE,
    &AVD_CRIT_LUCK_MULT,
    &AVD_MELEE_DAMAGE_STRENGTH_OFFSET,
    &AVD_MELEE_DAMAGE_STRENGTH_MULT,
    &AVD_SKILL_LUCK_BONUS_MULT,
    &AVD_SKILL_BARTER_BASE,
    &AVD_SKILL_BIG_GUNS_BASE,
    &AVD_SKILL_ENERGY_WEAPONS_BASE,
    &AVD_SKILL_EXPLOSIVES_BASE,
    &AVD_SKILL_LOCKPICK_BASE,
    &AVD_SKILL_MEDICINE_BASE,
    &AVD_SKILL_MELEE_WEAPONS_BASE,
    &AVD_SKILL_REPAIR_BASE,
    &AVD_SKILL_SCIENCE_BASE,
    &AVD_SKILL_SMALL_GUNS_BASE,
    &AVD_SKILL_SNEAK_BASE,
    &AVD_SKILL_SPEECH_BASE,
    &AVD_SKILL_UNARMED_BASE,
    &AVD_SKILL_PRIMARY_BONUS_MULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、13 番目の 25 件)。
pub static THIRTEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &AVD_TAG_SKILL_BONUS,
    &AVD_POISON_RESIST_ENDURANCE_MULT,
    &AVD_POISON_RESIST_ENDURANCE_OFFSET,
    &AVD_RAD_RESIST_ENDURANCE_MULT,
    &AVD_RAD_RESIST_ENDURANCE_OFFSET,
    &AVD_UNARMED_DAMAGE_MULT,
    &AVD_UNARMED_DAMAGE_BASE,
    &AI_MELEE_WEAPON_MULT,
    &AI_MELEE_ARMOR_MULT,
    &AI_MELEE_HAND_MULT,
    &AI_RANGED_WEAPON_MULT,
    &AI_MAGIC_SPELL_MULT,
    &AI_RANG_MAGIC_SPELL_MULT,
    &AI_FLEE_HEALTH_MULT,
    &AI_FLEE_CONF_BASE,
    &AI_FLEE_CONF_MULT,
    &AI_FLEE_MAX_HIT_COUNT,
    &AI_FLEE_SUCCESS_TIMEOUT,
    &AI_DODGE_FAVOR_LEFT_RIGHT_MULT,
    &AI_DODGE_DECISION_BASE,
    &AI_DODGE_WALK_CHANCE,
    &AI_DODGE_VERTICAL_RANGED_ATTACK_MULT,
    &DETECTION_EVENT_EXPIRE_TIME,
    &AI_FACE_TARGET_ANIMATION_ANGLE,
    &PLAYER_TARGET_COMBAT_DISTANCE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、14 番目の 25 件)。
pub static FOURTEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_TARGET_PLAYER_SOFT_CAP,
    &COMBAT_SPLASH_DAMAGE_MIN_RADIUS,
    &COMBAT_SPLASH_DAMAGE_MIN_DAMAGE,
    &COMBAT_SPLASH_DAMAGE_MAX_SPEED,
    &AVOID_HURTING_NON_TARGETS_RESPONSIBILITY,
    &DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE,
    &DANGEROUS_PROJECTILE_EXPLOSION_RADIUS,
    &DANGEROUS_OBJECT_EXPLOSION_DAMAGE,
    &DANGEROUS_OBJECT_EXPLOSION_RADIUS,
    &COMBAT_AVOID_THREATS_CHANCE,
    &EXPLOSIVE_PROJECTILE_BLOCKED_WAIT_TIME,
    &EXPLOSIVE_PROJECTILE_BLOCKED_RESET_TIME,
    &COMBAT_FIND_BETTER_WEAPON_TIME,
    &COMBAT_DISARMED_FIND_BETTER_WEAPON_TIME,
    &COMBAT_DISARMED_FIND_BETTER_WEAPON_INITIAL_TIME,
    &PICKUP_WEAPON_MIN_DPS_IMPROVEMENT_PERCENT,
    &PICKUP_WEAPON_UNARMED_DISTANCE_MIN,
    &PICKUP_WEAPON_UNARMED_DISTANCE_MAX,
    &PICKUP_WEAPON_MELEE_DISTANCE_MIN,
    &PICKUP_WEAPON_MELEE_DISTANCE_MAX,
    &PICKUP_WEAPON_RANGED_DISTANCE_MIN,
    &PICKUP_WEAPON_RANGED_DISTANCE_MAX,
    &DISARMED_PICKUP_WEAPON_DISTANCE_MULT,
    &PICKUP_WEAPON_TARGET_UNREACHABLE_DISTANCE_MULT,
    &PICKUP_WEAPON_RANGED_MELEE_DPS_RATIO_THRESHOLD,
];

/// 静的設定オブジェクトへの参照 (アドレス順、15 番目の 25 件)。
pub static FIFTEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PICKUP_WEAPON_DISTANCE_MIN_MAX_DPS_MULT,
    &PICKUP_WEAPON_MELEE_WEAPON_DPS_MULT,
    &PICKUP_ITEM_DISTANCE_FUDGE,
    &GRENADE_HIGH_ARC_SPEED_PERCENTAGE,
    &COVER_EVALUATION_LAST_SEEN_EXPIRE_TIME,
    &COVER_FIRED_PROJECTILE_EXPIRE_TIME,
    &COVER_WAIT_RELOAD_CLIP_PERCENT,
    &COVER_FIRING_RELOAD_CLIP_PERCENT,
    &EMBEDDED_WEAPON_SWITCH_CHANCE,
    &EMBEDDED_WEAPON_SWITCH_TIME,
    &MOVEMENT_TARGET_AVOID_RADIUS_MULT,
    &MOVEMENT_TARGET_AVOID_RADIUS,
    &MOVEMENT_TARGET_AVOID_COST,
    &MOVEMENT_NEAR_TARGET_AVOID_RADIUS,
    &MOVEMENT_NEAR_TARGET_AVOID_COST,
    &COMBAT_IRON_SIGHTS_DISTANCE,
    &COMBAT_IRON_SIGHTS_RANGE_MULT,
    &TARGET_MOVED_REPATH_LENGTH,
    &TARGET_MOVED_COVERED_MOVE_REPATH_LENGTH,
    &TARGET_MOVED_REPATH_LENGTH_LOW,
    &BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS,
    &GRENADE_THROW_HIT_FRACTION_THRESHOLD,
    &NPC_MAX_GUN_WOBBLE_ANGLE,
    &MELEE_MOVEMENT_RESTRICTIONS_UPDATE_TIME,
    &AUTOMATIC_WEAPON_BURST_FIRE_TIME,
];

/// 静的設定オブジェクトへの参照 (アドレス順、16 番目の 25 件)。
pub static SIXTEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &AUTOMATIC_WEAPON_BURST_COOLDOWN_TIME,
    &COMBAT_ABSOLUTE_MAX_RANGE_MULT,
    &COMBAT_CURRENT_WEAPON_ABSOLUTE_MAX_RANGE_MULT,
    &COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT,
    &COMBAT_COVER_MAX_RANGE_MULT,
    &COMBAT_MISSILE_STICK_DEPTH,
    &COMBAT_MISSILE_IMPALE_DEPTH,
    &COMBAT_PATHING_LOOK_AHEAD_DELTA,
    &COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MIN,
    &COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MAX,
    &COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_TIME,
    &COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE_TIME,
    &COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE,
    &COMBAT_TARGET_LOST_REMOVE_TIME,
    &COMBAT_TARGET_LOST_REMOVE_DISTANCE_TIME,
    &COMBAT_TARGET_LOST_REMOVE_DISTANCE,
    &COMBAT_TARGET_LOST_REMOVE_SEARCH_COUNT,
    &COMBAT_SEARCH_TARGET_HIDDEN_REMOVE_TIME,
    &COMBAT_SEARCH_TARGET_HIDDEN_MAX_TIME,
    &COMBAT_LOS_BUFFER_TIME,
    &COMBAT_DETECTION_BUFFER_TIME,
    &COMBAT_DETECTION_LOST_TIME,
    &COMBAT_FOLLOW_SNEAK_FOLLOW_RADIUS,
    &COMBAT_FOLLOW_RADIUS_MULT,
    &COMBAT_FOLLOW_RADIUS_MIN,
];

/// 静的設定オブジェクトへの参照 (アドレス順、17 番目の 25 件)。
pub static SEVENTEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_FOLLOW_RADIUS_BASE,
    &COMBAT_TEAMMATE_FOLLOW_RADIUS_MULT,
    &COMBAT_TEAMMATE_FOLLOW_RADIUS_MIN,
    &COMBAT_TEAMMATE_FOLLOW_RADIUS_BASE,
    &COMBAT_GUARD_RADIUS_MULT,
    &COMBAT_GUARD_RADIUS_MIN,
    &COMBAT_LOCATION_TARGET_RADIUS_MIN,
    &COMBAT_GUARD_FOLLOW_BUFFER_DISTANCE,
    &COMBAT_ITEM_RESTORE_TIMER,
    &COMBAT_ITEM_BUFF_TIMER,
    &COMBAT_INVENTORY_UPDATE_TIMER,
    &COMBAT_FIRING_ARC_STATIONARY_TURN_MULT,
    &COMBAT_RADIUS_MIN_MULT,
    &COMBAT_MOVE_TO_ACTOR_BUFFER_DISTANCE,
    &COMBAT_HIDE_FAILED_TARGET_DISTANCE,
    &COMBAT_FLEE_WAIT_TIME,
    &COMBAT_FLEE_MIN_ALLY_DISTANCE,
    &COMBAT_FLEE_MAX_ALLY_DISTANCE,
    &COMBAT_FLEE_MAX_DOOR_DISTANCE,
    &COMBAT_FLEE_MIN_COVER_DISTANCE,
    &COMBAT_FLEE_MAX_COVER_DISTANCE,
    &COMBAT_FLEE_NORMAL_DISTANCE,
    &COMBAT_FLEE_BOOST_CONFIDENCE_TARGET_RADIUS,
    &COMBAT_FLEE_TARGET_AVOID_RADIUS,
    &COMBAT_FLEE_TARGET_GATHER_RADIUS,
];

/// 静的設定オブジェクトへの参照 (アドレス順、18 番目の 25 件)。
pub static EIGHTEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_FLEE_TARGET_AVOID_COST,
    &COMBAT_FLEE_LAST_DOOR_RESTRICT_TIME,
    &COMBAT_FLEE_USE_DOOR_RESTRICT_TIME,
    &COMBAT_FLEE_INITIAL_DOOR_RESTRICT_CHANCE,
    &COMBAT_FLEE_DOOR_TARGET_CHECK_DISTANCE,
    &COMBAT_SEARCH_UPDATE_TIME,
    &COMBAT_SEARCH_AREA_UPDATE_TIME,
    &COMBAT_SEARCH_SIGHT_RADIUS,
    &COMBAT_SEARCH_EXTERIOR_MIN_RADIUS,
    &COMBAT_SEARCH_EXTERIOR_MEDIUM_RADIUS,
    &COMBAT_SEARCH_EXTERIOR_MAX_RADIUS,
    &COMBAT_SEARCH_INTERIOR_MIN_RADIUS,
    &COMBAT_SEARCH_INTERIOR_MEDIUM_RADIUS,
    &COMBAT_SEARCH_INTERIOR_MAX_RADIUS,
    &COMBAT_SEARCH_BUFFER_DISTANCE,
    &COMBAT_SEARCH_LOCATION_REMOVE_DISTANCE,
    &COMBAT_SEARCH_MAX_SEARCH_DOOR_FAILURE,
    &COMBAT_SEARCH_LOOK_TIME,
    &COMBAT_SEARCH_CHECK_DESTINATION_MAX_DISTANCE,
    &COMBAT_SEARCH_CHECK_DESTINATION_MID_DISTANCE,
    &COMBAT_SEARCH_CHECK_DESTINATION_MIN_DISTANCE,
    &COMBAT_SEARCH_CHECK_DESTINATION_TIME,
    &COMBAT_SEARCH_CHECK_INVESTIGATE_MAX_DISTANCE,
    &COMBAT_SEARCH_CHECK_INVESTIGATE_TIME,
    &COMBAT_SEARCH_CHECK_INVESTIGATE_INITIAL_TIME,
];

/// 静的設定オブジェクトへの参照 (アドレス順、19 番目の 25 件)。
pub static NINETEENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_SEARCH_CHECK_DOOR_DISTANCE,
    &COMBAT_SEARCH_CHECK_DOOR_MOVING_DISTANCE,
    &COMBAT_SEARCH_CHECK_DOOR_LOW_DISTANCE,
    &COMBAT_SEARCH_CHECK_DOOR_MOVING_TIME,
    &COMBAT_DIALOGUE_ATTACK_MIN_ELAPSED_TIME,
    &COMBAT_DIALOGUE_ATTACK_MAX_ELAPSED_TIME,
    &COMBAT_DIALOGUE_FIRE_EXPLOSIVE_MIN_ELAPSED_TIME,
    &COMBAT_DIALOGUE_FIRE_EXPLOSIVE_MAX_ELAPSED_TIME,
    &COMBAT_DIALOGUE_AVOID_THREAT_MIN_ELAPSED_TIME,
    &COMBAT_DIALOGUE_AVOID_THREAT_MAX_ELAPSED_TIME,
    &COMBAT_DIALOGUE_FLEE_MIN_ELAPSED_TIME,
    &COMBAT_DIALOGUE_FLEE_MAX_ELAPSED_TIME,
    &COMBAT_DETECTION_DIALOGUE_MIN_ELAPSED_TIME,
    &COMBAT_DETECTION_DIALOGUE_MAX_ELAPSED_TIME,
    &COMBAT_DETECTION_DIALOGUE_IDLE_MIN_ELAPSED_TIME,
    &COMBAT_DETECTION_DIALOGUE_IDLE_MAX_ELAPSED_TIME,
    &COMBAT_THREAT_EXTRUDE_VELOCITY_THRESHOLD,
    &COMBAT_THREAT_EXTRUDE_TIME,
    &COMBAT_THREAT_NEGATIVE_EXTRUDE_TIME,
    &COMBAT_THREAT_TIMED_EXPLOSION_LENGTH,
    &COMBAT_THREAT_EXPLOSIVE_OBJECT_THREAT_TIME,
    &COMBAT_THREAT_DANGEROUS_OBJECT_HEALTH,
    &COMBAT_THREAT_SIGNIFICANT_SCORE,
    &COMBAT_THREAT_AVOID_COST,
    &COMBAT_THREAT_PROXIMITY_EXPLOSION_AVOID_TIME,
];

/// 静的設定オブジェクトへの参照 (アドレス順、20 番目の 25 件)。
pub static TWENTIETH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_MUSIC_UPDATE_TIME,
    &COMBAT_MUSIC_STOP_TIME,
    &COMBAT_MUSIC_NEAR_COMBAT_INNER_RADIUS,
    &COMBAT_MUSIC_NEAR_COMBAT_OUTER_RADIUS,
    &COMBAT_MUSIC_PLAYER_TARGETED_THREAT_RATIO,
    &COMBAT_MUSIC_GROUP_THREAT_RATIO_TIMER,
    &COMBAT_MUSIC_GROUP_THREAT_RATIO_MIN,
    &COMBAT_MUSIC_GROUP_THREAT_RATIO_MAX,
    &COMBAT_MUSIC_PLAYER_NEAR_STRENGTH_MULT,
    &COMBAT_MUSIC_PLAYER_COMBAT_STRENGTH_CAP,
    &COMBAT_CLUSTER_UPDATE_TIME,
    &COMBAT_YIELD_TIME,
    &COMBAT_YIELD_RETRY_TIME,
    &COMBAT_STRENGTH_UPDATE_TIME,
    &COMBAT_THREAT_RATIO_UPDATE_TIME,
    &COMBAT_GROUP_COMBAT_STRENGTH_UPDATE_TIME,
    &COMBAT_CONFIDENCE_MODIFIER_MIN,
    &COMBAT_CONFIDENCE_MODIFIER_MAX,
    &COMBAT_LOW_TARGET_HIT_PERCENT,
    &COMBAT_LOW_FLEEING_TARGET_HIT_PERCENT,
    &COMBAT_LOW_MAX_ATTACK_DISTANCE,
    &AI_POWER_ATTACK_CREATURE_CHANCE,
    &AI_POWER_ATTACK_NPC_CHANCE,
    &AI_POWER_ATTACK_RECOIL_BONUS,
    &AI_POWER_ATTACK_KNOCKDOWN_BONUS,
];

/// 静的設定オブジェクトへの参照 (アドレス順、21 番目の 25 件)。
pub static TWENTY_FIRST_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &AI_POWER_ATTACK_FATIGUE_BASE,
    &AI_POWER_ATTACK_FATIGUE_MULT,
    &DAMAGE_WEAPON_MULT,
    &DAMAGE_SKILL_BASE,
    &DAMAGE_SKILL_MULT,
    &DAMAGE_GUN_WEAP_COND_BASE,
    &DAMAGE_GUN_WEAP_COND_MULT,
    &DAMAGE_MELEE_WEAP_COND_BASE,
    &DAMAGE_MELEE_WEAP_COND_MULT,
    &DAMAGE_STRENGTH_BASE,
    &DAMAGE_STRENGTH_MULT,
    &DAMAGE_TO_ARMOR_PERCENTAGE,
    &DAMAGE_POWER_ATTACK_BONUS,
    &DAMAGE_POWER_ATTACK_STAND_BONUS,
    &DAMAGE_POWER_ATTACK_SIDE_BONUS,
    &DAMAGE_POWER_ATTACK_BACK_BONUS,
    &DAMAGE_POWER_ATTACK_FORWARD_BONUS,
    &DAMAGE_SNEAK_ATTACK_MULT,
    &AUTO_AIM_MAX_DISTANCE,
    &AUTO_AIM_SCREEN_PERCENTAGE,
    &AUTO_AIM_MAX_DEGREES,
    &AUTO_AIM_MAX_DEGREES_3RD_PERSON,
    &AUTO_AIM_MAX_DEGREES_VATS,
    &AUTO_AIM_MAX_DEGREES_MELEE,
    &AUTO_AIM_MAX_DEGREES_MISS,
];

/// 静的設定オブジェクトへの参照 (アドレス順、22 番目の 25 件)。
pub static TWENTY_SECOND_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &AUTO_AIM_MELEE_CHASE_MULT,
    &AUTO_AIM_MISS_RATIO_LOW,
    &AUTO_AIM_MISS_RATIO_HIGH,
    &DOF_DISTANCE_MULT,
    &IRON_SIGHTS_DOF_SWITCH_SECONDS,
    &IRON_SIGHTS_DOF_STRENGTH_CAP,
    &IRON_SIGHTS_DOF_DISTANCE,
    &IRON_SIGHTS_DOF_RANGE,
    &VATS_DOF_SWITCH_SECONDS,
    &VATS_DOF_STRENGTH_CAP,
    &VATS_DOF_RANGE,
    &VATS_RADIAL_STRENGTH,
    &VATS_RADIAL_RAMPUP,
    &VATS_RADIAL_START,
    &IRON_SIGHTS_MOTION_BLUR,
    &IRON_SIGHTS_GUN_MOTION_BLUR,
    &MOTION_BLUR,
    &OBJECT_MOTION_BLUR,
    &VATS_PLAYER_TIME_UPDATE_MULT,
    &VATS_TARGET_TIME_UPDATE_MULT,
    &VATS_SHOT_BURST_TIME,
    &VATS_SHOT_LONG_BURST_TIME,
    &VATS_CAMERA_HIT_DIST,
    &VATS_CAMERA_MAX_TIME,
    &VATS_CAMERA_MIN_TIME,
];

/// 静的設定オブジェクトへの参照 (アドレス順、23 番目の 25 件)。
pub static TWENTY_THIRD_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &VATS_GRENADE_DIST_AIM_Z_MULT,
    &VATS_IMAGE_SPACE_TRANSITION_TIME,
    &VATS_PLAYBACK_DELAY,
    &VATS_CAM_TRANS_RB_STRENGTH_CAP,
    &VATS_CAM_TRANS_RB_RAMPUP,
    &VATS_CAM_TRANS_RB_START,
    &VATS_CAM_TRANS_RB_RAMP_DOWN,
    &VATS_CAM_TRANS_RB_DOWN_START,
    &VATS_PLAYER_DAMAGE_MULT,
    &VATS_MELEE_MAX_DISTANCE,
    &VATS_MELEE_REACH_MULT,
    &VATS_STRANGER_DISTANCE,
    &VATS_STRANGER_ODDS,
    &VATS_STRANGER_MAX_HP,
    &VATS_SHOTGUN_SPREAD_RATIO,
    &VATS_PARALYZE_PALM_CHANCE,
    &VATS_GRENADE_SUCCESS_EXPLODE_TIMER,
    &VATS_GRENADE_SUCCESS_MAX_DISTANCE,
    &VATS_CRITICAL_CHANCE_BONUS,
    &VATS_H2H_WARP_DISTANCE_MULT,
    &VATS_MELEE_WARP_DISTANCE_MULT,
    &VATS_AUTOMATIC_MELEE_DAMAGE_MULT,
    &WEAPON_CONDITION_JAM1,
    &WEAPON_CONDITION_JAM2,
    &WEAPON_CONDITION_JAM3,
];

/// 静的設定オブジェクトへの参照 (アドレス順、24 番目の 25 件)。
pub static TWENTY_FOURTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &WEAPON_CONDITION_JAM4,
    &WEAPON_CONDITION_JAM5,
    &WEAPON_CONDITION_JAM6,
    &WEAPON_CONDITION_JAM7,
    &WEAPON_CONDITION_JAM8,
    &WEAPON_CONDITION_JAM9,
    &WEAPON_CONDITION_JAM10,
    &WEAPON_CONDITION_RATE_OF_FIRE1,
    &WEAPON_CONDITION_RATE_OF_FIRE2,
    &WEAPON_CONDITION_RATE_OF_FIRE3,
    &WEAPON_CONDITION_RATE_OF_FIRE4,
    &WEAPON_CONDITION_RATE_OF_FIRE5,
    &WEAPON_CONDITION_RATE_OF_FIRE6,
    &WEAPON_CONDITION_RATE_OF_FIRE7,
    &WEAPON_CONDITION_RATE_OF_FIRE8,
    &WEAPON_CONDITION_RATE_OF_FIRE9,
    &WEAPON_CONDITION_RATE_OF_FIRE10,
    &WEAPON_CONDITION_RELOAD_JAM1,
    &WEAPON_CONDITION_RELOAD_JAM2,
    &WEAPON_CONDITION_RELOAD_JAM3,
    &WEAPON_CONDITION_RELOAD_JAM4,
    &WEAPON_CONDITION_RELOAD_JAM5,
    &WEAPON_CONDITION_RELOAD_JAM6,
    &WEAPON_CONDITION_RELOAD_JAM7,
    &WEAPON_CONDITION_RELOAD_JAM8,
];

/// 静的設定オブジェクトへの参照 (アドレス順、25 番目の 25 件)。
pub static TWENTY_FIFTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &WEAPON_CONDITION_RELOAD_JAM9,
    &WEAPON_CONDITION_RELOAD_JAM10,
    &WEAPON_CONDITION_CRITICAL_CHANCE_MULT,
    &WEAPON_CONDITION_SPREAD1,
    &WEAPON_CONDITION_SPREAD2,
    &WEAPON_CONDITION_SPREAD3,
    &WEAPON_CONDITION_SPREAD4,
    &WEAPON_CONDITION_SPREAD5,
    &WEAPON_CONDITION_SPREAD6,
    &WEAPON_CONDITION_SPREAD7,
    &WEAPON_CONDITION_SPREAD8,
    &WEAPON_CONDITION_SPREAD9,
    &WEAPON_CONDITION_SPREAD10,
    &HAND_DAMAGE_SKILL_BASE,
    &HAND_DAMAGE_SKILL_MULT,
    &HAND_DAMAGE_STRENGTH_BASE,
    &HAND_DAMAGE_STRENGTH_MULT,
    &HAND_HEALTH_MIN,
    &HAND_HEALTH_MAX,
    &HAND_FATIGUE_DAMAGE_MULT,
    &HAND_FATIGUE_DAMAGE_BASE,
    &HAND_REACH_MULT,
    &ARMOR_DAMAGE_CUIRASS_CHANCE,
    &ARMOR_DAMAGE_GREAVES_CHANCE,
    &ARMOR_DAMAGE_HELM_CHANCE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、26 番目の 25 件)。
pub static TWENTY_SIXTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &ARMOR_DAMAGE_GAUNTLETS_CHANCE,
    &ARMOR_DAMAGE_BOOTS_CHANCE,
    &ARMOR_DAMAGE_SHIELD_CHANCE,
    &BLOCK_SKILL_BASE,
    &BLOCK_SKILL_MULT,
    &BLOCK_MAX,
    &BLOCK_AMOUNT_WEAPON_MULT,
    &BLOCK_AMOUNT_HAND_TO_HAND_MULT,
    &BLOCK_SCORE_NO_SHIELD_MULT,
    &COMBAT_MIN_ENGAGE_DISTANCE,
    &COMBAT_DISTANCE,
    &COMBAT_HIT_CONE_ANGLE,
    &COMBAT_DEAD_ACTOR_HIT_CONE_MULT,
    &COMBAT_STEP_ADVANCE_DISTANCE,
    &COMBAT_SPEAK_ATTACK_CHANCE,
    &COMBAT_SPEAK_POWER_ATTACK_CHANCE,
    &COMBAT_SPEAK_TAUNT_CHANCE,
    &COMBAT_SPEAK_HIT_CHANCE,
    &COMBAT_SPEAK_HIT_THRESHOLD,
    &COMBAT_FORWARD_ATTACK_CHANCE,
    &COMBAT_ADVANCE_NORMAL_ATTACK_CHANCE,
    &COMBAT_BETWEEN_ADVANCE_TIMER,
    &COMBAT_STAFF_TIMER,
    &KNOCKDOWN_AGIL_BASE,
    &KNOCKDOWN_AGIL_MULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、27 番目の 25 件)。
pub static TWENTY_SEVENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &KNOCKDOWN_DAMAGE_BASE,
    &KNOCKDOWN_DAMAGE_MULT,
    &KNOCKDOWN_CHANCE,
    &KNOCKBACK_AGIL_BASE,
    &KNOCKBACK_AGIL_MULT,
    &KNOCKBACK_DAMAGE_BASE,
    &KNOCKBACK_DAMAGE_MULT,
    &KNOCKBACK_FORCE_MAX,
    &KNOCKBACK_TIME,
    &FATIGUE_ATTACK_WEAPON_BASE,
    &FATIGUE_ATTACK_WEAPON_MULT,
    &POWER_ATTACK_FATIGUE_PENALTY,
    &FATIGUE_BLOCK_BASE,
    &FATIGUE_BLOCK_MULT,
    &FATIGUE_BLOCK_SKILL_BASE,
    &FATIGUE_BLOCK_SKILL_MULT,
    &MARKSMAN_FATIGUE_BURN_PER_SECOND,
    &MARKSMAN_FATIGUE_BURN_PER_SECOND_SKILL,
    &MARKSMAN_FATIGUE_BURN_PER_SHOT,
    &FLEE_DISTANCE_EXTERIOR,
    &FLEE_DISTANCE_INTERIOR,
    &FLEE_DONE_DISTANCE_EXTERIOR,
    &FLEE_DONE_DISTANCE_INTERIOR,
    &AI_COMBAT_FLEE_SCORE_THRESHOLD,
    &GUN_SPREAD_COND_BASE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、28 番目の 25 件)。
pub static TWENTY_EIGHTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &GUN_SPREAD_COND_MULT,
    &GUN_SPREAD_SKILL_BASE,
    &GUN_SPREAD_SKILL_MULT,
    &GUN_SPREAD_ARM_BASE,
    &GUN_SPREAD_ARM_MULT,
    &GUN_SPREAD_NPC_ARM_BASE,
    &GUN_SPREAD_NPC_ARM_MULT,
    &GUN_SPREAD_HEAD_BASE,
    &GUN_SPREAD_HEAD_MULT,
    &GUN_SPREAD_DRIFT_BASE,
    &GUN_SPREAD_DRIFT_MULT,
    &GUN_SPREAD_IRON_SIGHTS_BASE,
    &GUN_SPREAD_IRON_SIGHTS_MULT,
    &GUN_SPREAD_CROUCH_BASE,
    &GUN_SPREAD_CROUCH_MULT,
    &GUN_SPREAD_WALK_BASE,
    &GUN_SPREAD_WALK_MULT,
    &GUN_SPREAD_RUN_BASE,
    &GUN_SPREAD_RUN_MULT,
    &GUN_SHELL_ROTATE_SPEED,
    &GUN_SHELL_EJECT_SPEED,
    &GUN_SHELL_LIFETIME,
    &GUN_SHELL_DIRECTION_RANDOMIZE,
    &GUN_SHELL_ROTATE_RANDOMIZE,
    &GUN_SHELL_CAMERA_DISTANCE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、29 番目の 25 件)。
pub static TWENTY_NINTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &GUN_DECAL_CAMERA_DISTANCE,
    &GUN_PARTICLE_CAMERA_DISTANCE,
    &GUN_REFERENCE_SKILL,
    &DEBRIS_FADE_TIME,
    &DEBRIS_MAX_COUNT,
    &NON_ATTACK_GUN_WOBBLE_MULT,
    &GUN_WOBBLE_MULT_SCOPE,
    &GUN_WOBBLE_CHASE_DRIFT_TIME,
    &GRENADE_AGE_MAX,
    &MINE_AGE_MAX,
    &ARROW_SPEED_MULT,
    &ARROW_AGE_MAX,
    &ARROW_BOUNCE_ROTATE_SPEED,
    &ARROW_BOUNCE_LINEAR_SPEED,
    &ARROW_BOUNCE_BLOCK_PERCENTAGE,
    &ARROW_GRAVITY_BASE,
    &ARROW_GRAVITY_MULT,
    &ARROW_GRAVITY_MIN,
    &ARROW_BOW_TIMER_BASE,
    &ARROW_BOW_TIMER_MULT,
    &ARROW_WEAK_SPEED,
    &ARROW_WEAK_GRAVITY,
    &IRON_SIGHTS_FOV_TIME_CHANGE,
    &VATS_TARGET_FOV_MULT_NEAR,
    &VATS_TARGET_FOV_MULT_FAR,
];

/// 静的設定オブジェクトへの参照 (アドレス順、30 番目の 25 件)。
pub static THIRTIETH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &VATS_TARGET_FOV_MULT_FAR_DIST,
    &VATS_TARGET_FOV_MIN_DIST,
    &VATS_TARGET_FOV_MIN_FOV,
    &VATS_TARGET_ROTATE_MULT,
    &VATS_TARGET_SCAN_ROTATE_MULT,
    &VATS_TARGET_ACTOR_Z_MULT_NEAR,
    &VATS_TARGET_ACTOR_Z_MULT_FAR,
    &VATS_TARGET_ACTOR_Z_MULT_FAR_DIST,
    &VATS_TARGET_ACTOR_HEIGHT_PAN_MULT,
    &VATS_MOVE_CAMERA_X_PERCENT,
    &VATS_MOVE_CAMERA_Y_PERCENT,
    &VATS_MOVE_CAMERA_MAX_SPEED,
    &VATS_MOVE_CAMERA_LIMB_PERCENT,
    &VATS_MOVE_CAMERA_LIMB_MULT,
    &PROJECTILE_MAX_DISTANCE,
    &AIMING_NUM_ITERATIONS,
    &ARROW_INVENTORY_CHANCE,
    &ARROW_MAX_REF_COUNT,
    &ARROW_FAKE_MASS,
    &PROJECTILE_COLLISION_IMPULSE_SCALE,
    &PROJECTILE_KNOCK_MULT_CLUTTER,
    &PROJECTILE_KNOCK_MULT_PROP,
    &PROJECTILE_KNOCK_MULT_BIPED,
    &PROJECTILE_KNOCK_MULT_TRAP,
    &PROJECTILE_KNOCK_MIN_MASS,
];

/// 静的設定オブジェクトへの参照 (アドレス順、31 番目の 25 件)。
pub static THIRTY_FIRST_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &MINE_EXTERIOR_RADIUS_MULT,
    &MINE_DISARM_EXPERIENCE,
    &ARROW_OPTIMAL_DISTANCE,
    &ARROW_MAX_DISTANCE,
    &GRENADE_RESTITUTION,
    &GRENADE_FRICTION,
    &PROJECTILE_INVENTORY_GRENADE_TIMER,
    &PROJECTILE_INVENTORY_GRENADE_FREAKOUT_TIME,
    &PROJECTILE_MINE_SHOOTER_CAN_TRIGGER,
    &ROCKIT_DAMAGE_BONUS_WEIGHT_MULT,
    &ROCKIT_DAMAGE_BONUS_WEIGHT_MIN,
    &MINES_DELAY_MIN,
    &MINES_BLINK_MAX,
    &MINES_BLINK_SLOW,
    &MINES_BLINK_FAST,
    &ENEMY_HEALTH_BAR_TIMER,
    &COMBAT_MAX_HOLD_SCORE,
    &WEAPON_CLUTTER_KNOCK_MULT,
    &WEAPON_CLUTTER_KNOCK_MAX_WEAPON_MASS,
    &WEAPON_CLUTTER_KNOCK_MIN_CLUTTER_MASS,
    &WEAPON_CLUTTER_KNOCK_BIPED_SCALE,
    &BLOOD_PARTICLE_DEFAULT,
    &DISMEMBER_PARTICLE_DEFAULT,
    &DISMEMBER_ROBOT_PARTICLE_DEFAULT,
    &BLOOD_TEXTURE_DEFAULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、32 番目の 25 件)。
pub static THIRTY_SECOND_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &BLOOD_PARTICLE_MELEE_DEFAULT,
    &IMPACT_PARTICLE_METAL_DEFAULT,
    &IMPACT_PARTICLE_CONCRETE_DEFAULT,
    &IMPACT_PARTICLE_WOOD_DEFAULT,
    &DEATH_FORCE_FORCE_MIN,
    &DEATH_FORCE_FORCE_MAX,
    &DEATH_FORCE_DAMAGE_MIN,
    &DEATH_FORCE_DAMAGE_MAX,
    &DEATH_FORCE_RANGED_FORCE_MIN,
    &DEATH_FORCE_RANGED_FORCE_MAX,
    &DEATH_FORCE_RANGED_DAMAGE_MIN,
    &DEATH_FORCE_RANGED_DAMAGE_MAX,
    &AINPC_RACE_POWER_CHANCE,
    &NORMAL_WEAPONS_RESISTED,
    &COMBAT_HIGH_PRIORITY_MODIFIER,
    &AI_COMBAT_UNREACHABLE_TARGET_PRIORITY_MULT,
    &AI_COMBAT_NO_TARGET_LOS_PRIORITY_MULT,
    &PERK_ATTACK_DISARM_CHANCE,
    &PERK_BLOCK_DISARM_CHANCE,
    &PERK_BLOCK_STAGGER_CHANCE,
    &PERK_MARKSMAN_KNOCKDOWN_CHANCE,
    &PERK_MARKSMAN_PARALYZE_CHANCE,
    &PERK_HAND_TO_HAND_BLOCK_RECOIL_CHANCE,
    &PERK_LIGHT_ARMOR_MASTER_RATING_MULT,
    &PERK_LIGHT_ARMOR_MASTER_MIN_SUM,
];

/// 静的設定オブジェクトへの参照 (アドレス順、33 番目の 25 件)。
pub static THIRTY_THIRD_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_GIANT_CREATURE_REACH_MULT,
    &CREATURE_DEFAULT_TURNING_SPEED,
    &COMBAT_CAST_DRAIN_MINIMUM_VALUE,
    &COMBAT_LINE_OF_SIGHT_TIMER,
    &COMBAT_COLLECT_ALLIES_TIMER,
    &COMBAT_MONITOR_BUFFS_TIMER,
    &COMBAT_IN_THE_WAY_TIMER,
    &COMBAT_BUFF_STANDOFF_TIMER,
    &COMBAT_BUFF_MAX_TIMER,
    &COMBAT_RANGED_STANDOFF_TIMER,
    &AI_COMBAT_MAX_ALLY_SUMMON_COUNT,
    &AI_COMBAT_NO_AREA_EFFECT_ALLY_DISTANCE,
    &AI_COMBAT_TARGET_UNREACHABLE_PRIORITY_MULT,
    &AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE,
    &AI_COMBAT_RESTORE_HEALTH_PERCENTAGE,
    &AI_COMBAT_RESTORE_MAGICKA_PERCENTAGE,
    &AI_COMBAT_RESTORE_FATIGUE_PERCENTAGE,
    &AI_MAGIC_TIMER,
    &AI_COMBAT_MIN_DETECTION,
    &ACTIVATE_NPC_CALMED,
    &ACTIVATE_CREATURE_CALMED,
    &COMBAT_VULNERABILITY_MOD,
    &COMBAT_RELATIVE_DAMAGE_MOD,
    &COMBAT_DAMAGE_SCALE,
    &COMBAT_DISTANCE_MIN,
];

/// 静的設定オブジェクトへの参照 (アドレス順、34 番目の 25 件)。
pub static THIRTY_FOURTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &CHECK_POSITION_FALL_DISTANCE,
    &AI_COMBAT_SLOPE_DIFFERENCE,
    &PHYSICS_DAMAGE1_MASS,
    &PHYSICS_DAMAGE2_MASS,
    &PHYSICS_DAMAGE3_MASS,
    &PHYSICS_DAMAGE1_DAMAGE,
    &PHYSICS_DAMAGE2_DAMAGE,
    &PHYSICS_DAMAGE3_DAMAGE,
    &PHYSICS_DAMAGE_SPEED_BASE,
    &PHYSICS_DAMAGE_SPEED_MULT,
    &PHYSICS_DAMAGE_SPEED_MIN,
    &GET_HIT_PAIN_MULT,
    &BEAM_WIDTH_DEFAULT,
    &MESS_INTACT_LIMB_DISMEMBER_CHANCE,
    &MESS_INTACT_LIMB_EXPLODE_BONUS,
    &MESS_CRIPPLED_LIMB_EXPLODE_BONUS,
    &MESS_TARGETED_LIMB_EXPLODE_BONUS,
    &MESS_TORSO_EXPLODE_CHANCE,
    &COMBAT_CRIPPLED_TORSO_HIT_STAGGER_CHANCE,
    &DISMEMBER_BLOOD_DECAL_COUNT,
    &EXPLODE_LIMB_REMOVAL_DELAY,
    &EXPLODE_LIMB_REMOVAL_DELAY_VATS,
    &BLOOD_SPLATTER_DURATION,
    &BLOOD_SPLATTER_FADE_START,
    &BLOOD_SPLATTER_MIN_SIZE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、35 番目の 25 件)。
pub static THIRTY_FIFTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &BLOOD_SPLATTER_MAX_SIZE,
    &BLOOD_SPLATTER_MIN_OPACITY,
    &BLOOD_SPLATTER_MAX_OPACITY,
    &BLOOD_SPLATTER_MIN_OPACITY2,
    &BLOOD_SPLATTER_MAX_OPACITY2,
    &BLOOD_SPLATTER_OPACITY_CHANCE,
    &BLOOD_SPLATTER_FLARE_OFFSET_SCALE,
    &BLOOD_SPLATTER_FLARE_SIZE,
    &BLOOD_SPLATTER_FLARE_MULT,
    &BLOOD_SPLATTER_MAX_COUNT,
    &BLOOD_SPLATTER_ALPHA01_OPT_FILENAME,
    &BLOOD_SPLATTER_COLOR01_OPT_FILENAME,
    &BLOOD_SPLATTER_FLARE01_FILENAME,
    &BLOOD_SPLATTER_COUNT_BASE,
    &BLOOD_SPLATTER_COUNT_DAMAGE_BASE,
    &BLOOD_SPLATTER_COUNT_DAMAGE_MULT,
    &BLOOD_SPLATTER_COUNT_RANDOM_MARGIN,
    &COMBAT_ENVIRONMENT_BLOOD_CHANCE,
    &COMBAT_SNEAK_ATTACK_BONUS_MULT,
    &COMBAT_DAMAGE_BONUS_SNEAKING_MULT,
    &COMBAT_DAMAGE_BONUS_MELEE_SNEAKING_MULT,
    &MINIMUM_FATIGUE,
    &WEAPON_CRITICAL_HIT_DROP_CHANCE,
    &COMBAT_PLAYER_LIMB_DAMAGE_MULT,
    &COMBAT_DISMEMBERED_LIMB_VELOCITY,
];

/// 静的設定オブジェクトへの参照 (アドレス順、36 番目の 25 件)。
pub static THIRTY_SIXTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &COMBAT_UNARMED_CRIT_DAMAGE_MULT,
    &AI_EXPLOSIVE_WEAPON_DAMAGE_MULT,
    &AI_EXPLOSIVE_WEAPON_RANGE_MULT,
    &DAMAGE_ARM_CONDITION_MULT,
    &DAMAGE_ARM_CONDITION_BASE,
    &MIN_CLIP_SIZE_TO_ADD_RELOAD_DELAY,
    &UNARMED_NPCDPS_MULT,
    &UNARMED_CREATURE_DPS_MULT,
    &UNARMED_DAMAGE_MULT,
    &VATS_DAMAGE_TO_WEAPON_MULT,
    &DAMAGE_TO_WEAPON_GUN_MULT,
    &DAMAGE_TO_WEAPON_ENERGY_MULT,
    &DAMAGE_TO_WEAPON_LAUNCHER_MULT,
    &DAMAGE_TO_WEAPON_MELEE_MULT,
    &ARMOR_RATING_MAX,
    &ARMOR_RATING_BASE,
    &ARMOR_RATING_MULT,
    &ARMOR_RATING_CONDITION_BASE,
    &ARMOR_RATING_CONDITION_MULT,
    &KNOCKDOWN_BASE_HEALTH_THRESHOLD,
    &KNOCKDOWN_CURRENT_HEALTH_THRESHOLD,
    &PERK_SNEAK_ATTACK_MELEE_NOVICE_MULT,
    &PERK_SNEAK_ATTACK_MARKSMAN_NOVICE_MULT,
    &PERK_SNEAK_ATTACK_MELEE_APPRENTICE_MULT,
    &PERK_SNEAK_ATTACK_MARKSMAN_APPRENTICE_MULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、37 番目の 25 件)。
pub static THIRTY_SEVENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PERK_SNEAK_ATTACK_MELEE_JOURNEYMAN_MULT,
    &PERK_SNEAK_ATTACK_MARKSMAN_JOURNEYMAN_MULT,
    &PERK_SNEAK_ATTACK_MELEE_EXPERT_MULT,
    &PERK_SNEAK_ATTACK_MARKSMAN_EXPERT_MULT,
    &PERK_SNEAK_ATTACK_MELEE_MASTER_MULT,
    &PERK_SNEAK_ATTACK_MARKSMAN_MASTER_MULT,
    &COMBAT_DISMEMBER_PART_CHANCE,
    &COMBAT_EXPLODE_PART_CHANCE,
    &VATS_THROWN_WEAPON_RANGE_MULT,
    &VATS_MAX_CHANCE,
    &VATS_RANGE_SPREAD_MAX,
    &VATS_HIT_CHANCE_MULT,
    &VATS_DISTANCE_FACTOR,
    &VATS_SPREAD_MULT,
    &VATS_SCREEN_PERCENT_FACTOR,
    &VATS_MELEE_CHANCE_MULT,
    &VATS_SKILL_FACTOR,
    &VATS_MELEE_ARM_CONDITION_MULT,
    &VATS_MELEE_ARM_CONDITION_BASE,
    &VATS_STEALTH_MULT,
    &VATS_GRENADE_TARGET_AREA,
    &VATS_GRENADE_TARGET_MELEE,
    &VATS_DESTRUCTIBLE_MULT,
    &VATS_GRENADE_CHANCE_MULT,
    &VATS_GRENADE_RANGE_MULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、38 番目の 25 件)。
pub static THIRTY_EIGHTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &VATS_GRENADE_RANGE_MIN,
    &VATS_GRENADE_SKILL_FACTOR,
    &VATS_RANGE_SPREAD_UNCERTAINTY,
    &COMBAT_GRENADE_BOUNCE_TIME_MIN,
    &COMBAT_GRENADE_BOUNCE_TIME_MAX,
    &BS_UNITS_PER_FOOT,
    &ACTOR_LUCK_SKILL_BASE,
    &ACTOR_LUCK_SKILL_MULT,
    &ARMOR_WEIGHT_LIGHT_MAX_MOD,
    &ARMOR_BASE_SKILL,
    &ACTOR_WEAPON_DESIRABILITY_DAMAGE_MULT,
    &ACTOR_WEAPON_DESIRABILITY_SKILL_MULT,
    &ACTOR_ARMOR_DESIRABILITY_DAMAGE_MULT,
    &ACTOR_ARMOR_DESIRABILITY_SKILL_MULT,
    &VALUEOF_ITEM_FOR_NO_OWNERSHIP,
    &MOVE_ENCUM_EFFECT,
    &MOVE_ENCUM_EFFECT_NO_WEA,
    &MOVE_RUN_MULT,
    &MOVE_WEIGHT_MIN,
    &MOVE_WEIGHT_MAX,
    &MOVE_NO_WEAPON_MULT,
    &MOVE_SNEAK_MULT,
    &MOVE_BASE_SPEED,
    &MOVE_LEG_CONDITION_MULT,
    &MOVE_SWIM_WALK_BASE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、39 番目の 25 件)。
pub static THIRTY_NINTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &MOVE_SWIM_WALK_ATHLETICS_MULT,
    &MOVE_SWIM_RUN_BASE,
    &MOVE_SWIM_RUN_ATHLETICS_MULT,
    &MOVE_MIN_FLY_SPEED,
    &MOVE_MAX_FLY_SPEED,
    &JUMP_FALL_HEIGHT_MIN,
    &JUMP_FALL_HEIGHT_EXPONENT,
    &JUMP_FALL_HEIGHT_MULT,
    &JUMP_FALL_VELOCITY_MIN,
    &JUMP_FALL_SKILL_BASE,
    &JUMP_FALL_SKILL_MULT,
    &JUMP_FALL_RIDER_MULT,
    &JUMP_HEIGHT_MIN,
    &JUMP_SWIMMING_MULT,
    &JUMP_DOUBLE_MULT,
    &JUMP_MOVE_BASE,
    &JUMP_MOVE_MULT,
    &PERK_HEAVY_ARMOR_JUMP_SUM,
    &PERK_HEAVY_ARMOR_SINK_SUM,
    &PERK_HEAVY_ARMOR_SINK_GRAVITY_MULT,
    &PERK_HEAVY_ARMOR_EXPERT_SPEED_MULT,
    &PERK_HEAVY_ARMOR_MASTER_SPEED_MULT,
    &PERK_LIGHT_ARMOR_EXPERT_SPEED_MULT,
    &PERK_LIGHT_ARMOR_NOVICE_DAMAGE_MULT,
    &PERK_HEAVY_ARMOR_NOVICE_DAMAGE_MULT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、40 番目の 25 件)。
pub static FORTIETH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PERK_HEAVY_ARMOR_JOURNEYMAN_DAMAGE_MULT,
    &PERK_LIGHT_ARMOR_JOURNEYMAN_DAMAGE_MULT,
    &PERK_JUMP_FATIGUE_EXPERT_MULT,
    &HORSE_TURN_DEGREES_PER_SECOND,
    &HORSE_TURN_DEGREES_RAMP_UP_PER_SECOND,
    &MIN_DISTANCE_USE_HORSE,
    &FALL_LEG_DAMAGE_MULT,
    &FALL_LEG_DAMAGE_CHANCE,
    &FATIGUE_RETURN_BASE,
    &FATIGUE_RETURN_MULT,
    &ACTOR_STRENGTH_ENCUMBRANCE_MULT,
    &ACTOR_SWIM_BREATH_BASE,
    &ACTOR_SWIM_BREATH_MULT,
    &ACTOR_SWIM_BREATH_DAMAGE,
    &BARTER_BUY_BASE,
    &BARTER_SELL_BASE,
    &BARTER_BUY_MULT,
    &BARTER_SELL_MULT,
    &ITEM_CONDITION_VALUE_MULT,
    &ITEM_CONDITION_VALUE_EXP,
    &ITEM_CONDITION_VALUE_BASE,
    &BARTER_DISP_BASE,
    &BARTER_HAGGLE_DISP_MULT,
    &BARTER_HAGGLE_BASE,
    &BARTER_HAGGLE_MAX,
];

/// 静的設定オブジェクトへの参照 (アドレス順、41 番目の 25 件)。
pub static FORTY_FIRST_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &BARTER_HAGGLE_CURVE,
    &BARTER_DISPOSITION_MOD,
    &BARTER_DISPOSITION_PENALTY,
    &PERK_EXTRA_BARTER_GOLD_MASTER,
    &PERK_ATHLETICS_NOVICE_FATIGUE_MULT,
    &PERK_ATHLETICS_APPRENTICE_FATIGUE_MULT,
    &PERK_ATHLETICS_JOURNEYMAN_FATIGUE_MULT,
    &PERK_ATHLETICS_EXPERT_FATIGUE_MULT,
    &PERK_ATHLETICS_MASTER_FATIGUE_MULT,
    &LEVEL_UP_SKILL_COUNT,
    &LEVEL_UP01_MULT,
    &LEVEL_UP02_MULT,
    &LEVEL_UP03_MULT,
    &LEVEL_UP04_MULT,
    &LEVEL_UP05_MULT,
    &LEVEL_UP06_MULT,
    &LEVEL_UP07_MULT,
    &LEVEL_UP08_MULT,
    &LEVEL_UP09_MULT,
    &LEVEL_UP10_MULT,
    &SKILL_USE_SPEC_MULT,
    &SKILL_USE_MAJOR_MULT,
    &SKILL_USE_MINOR_MULT,
    &CRIME_GOLD_ATTACK,
    &CRIME_GOLD_MURDER,
];

/// 静的設定オブジェクトへの参照 (アドレス順、42 番目の 25 件)。
pub static FORTY_SECOND_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &CRIME_GOLD_STEAL,
    &CRIME_GOLD_PICKPOCKET,
    &CRIME_GOLD_TRESSPASS,
    &CRIME_GOLD_STEAL_HORSE,
    &CRIME_GOLD_MIN_VALUE,
    &CRIME_DISP_ATTACK,
    &CRIME_DISP_MURDER,
    &CRIME_DISP_STEAL,
    &CRIME_DISP_PICKPOCKET,
    &CRIME_DISP_TRESSPASS,
    &CRIME_DISP_PERSONAL,
    &CRIME_DAYS_IN_PRISON_MOD,
    &MAXIMUM_WIND,
    &STATS_HEALTH_START_MULT,
    &STATS_HEALTH_LEVEL_MULT,
    &PC_BASE_MAGICKA_MULT,
    &NPC_BASE_MAGICKA_MULT,
    &PC_BASE_HEALTH_MULT,
    &TRAINING_SKILLS,
    &TORCH_LIGHT_LEVEL_MORNING,
    &TORCH_LIGHT_LEVEL_NIGHT,
    &TORCH_LIGHT_LEVEL_INTERIOR,
    &TRAINING_COST_MULT,
    &PERS_ADMIRE_AGGR,
    &PERS_ADMIRE_CONF,
];

/// 静的設定オブジェクトへの参照 (アドレス順、43 番目の 25 件)。
pub static FORTY_THIRD_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PERS_ADMIRE_ENER,
    &PERS_ADMIRE_RESP,
    &PERS_ADMIRE_STRE,
    &PERS_ADMIRE_INTEL,
    &PERS_ADMIRE_WILLP,
    &PERS_ADMIRE_PERS,
    &PERS_JOKE_AGGR,
    &PERS_JOKE_CONF,
    &PERS_JOKE_ENER,
    &PERS_JOKE_RESP,
    &PERS_JOKE_STRE,
    &PERS_JOKE_INTEL,
    &PERS_JOKE_WILLP,
    &PERS_JOKE_PERS,
    &PERS_BULLY_AGGR,
    &PERS_BULLY_CONF,
    &PERS_BULLY_ENER,
    &PERS_BULLY_RESP,
    &PERS_BULLY_STRE,
    &PERS_BULLY_INTEL,
    &PERS_BULLY_WILLP,
    &PERS_BULLY_PERS,
    &PERS_BOAST_AGGR,
    &PERS_BOAST_CONF,
    &PERS_BOAST_ENER,
];

/// 静的設定オブジェクトへの参照 (アドレス順、44 番目の 25 件)。
pub static FORTY_FOURTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PERS_BOAST_RESP,
    &PERS_BOAST_STRE,
    &PERS_BOAST_INTEL,
    &PERS_BOAST_WILLP,
    &PERS_BOAST_PERS,
    &PERSUASION_POWER1,
    &PERSUASION_POWER2,
    &PERSUASION_POWER3,
    &PERSUASION_ANGLE_MIN,
    &PERSUASION_ANGLE_MAX,
    &PERSUASION_BRIBE_GOLD,
    &PERSUASION_DEMAND_GOLD,
    &PERSUASION_OUTER,
    &PERSUASION_MIDDLE,
    &PERSUASION_INNER,
    &PERSUASION_DEMAND_DISPOSITION,
    &DETECTION_TIMER_SETTING,
    &DEATH_DROP_WEAPON_CHANCE,
    &SPEECH_CRAFT_BASE,
    &SPEECH_CRAFT_MULT,
    &BRIBE_BASE,
    &BRIBE_MULT,
    &DEMAND_BASE,
    &DEMAND_MULT,
    &PERSUASION_SHAPE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、45 番目の 25 件)。
pub static FORTY_FIFTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PERSUASION_MIN_DISPOSTION,
    &PERSUASION_MAX_DISPOSITION,
    &PERSUASION_BASE_VALUE_SHAPE,
    &PERSUASION_BASE_VALUE_MIN_DISPOSTION,
    &PERSUASION_BASE_VALUE_MAX_DISPOSITION,
    &PERSUASION_ACCURACY_MIN_DISPOSTION,
    &PERSUASION_ACCURACY_MAX_DISPOSITION,
    &PERSUASION_ACCURACY_MIN_SELECT,
    &PERSUASION_ACCURACY_MAX_SELECT,
    &PERSUASION_BASE_VALUE_MIN_SELECT,
    &PERSUASION_BASE_VALUE_MAX_SELECT,
    &PERSUASION_MIN_SELECT,
    &PERSUASION_MAX_SELECT,
    &PERSUASION_BRIBE_SCALE,
    &PERSUASION_BRIBE_REFUSE,
    &PERSUASION_BRIBE_CRIME,
    &PERSUASION_DEMAND_SCALE,
    &PERSUASION_DEMAND_REFUSE,
    &PERSUASION_MAX_INPUT,
    &PERSUASION_MIN_INPUT,
    &PERSUASION_MIN_PERCENT_CIRCLE,
    &REPAIR_MIN,
    &REPAIR_MAX,
    &REPAIR_SCAVENGE_MULT,
    &REPAIR_SKILL_BASE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、46 番目の 25 件)。
pub static FORTY_SIXTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &REPAIR_SKILL_MAX,
    &ITEM_REPAIR_COST_MULT,
    &RECHARGE_GOLD_MULT,
    &POTION_MORT_PESTLE_MULT,
    &POTION_T1_MAG_MULT,
    &POTION_T1_RET_MAG_MULT,
    &POTION_T1_RET_DUR_MULT,
    &POTION_T1_CAL_MAG_MULT,
    &POTION_T1_CAL_DUR_MULT,
    &POTION_T1_ALE_MAG_MULT,
    &POTION_T1_ALE_DUR_MULT,
    &POTION_T2_RET_DUR_MULT,
    &POTION_T2_CAL_DUR_MULT,
    &POTION_T2_ALE_DUR_MULT,
    &POTION_T3_RET_MAG_MULT,
    &POTION_T3_CAL_MAG_MULT,
    &POTION_T3_ALE_MAG_MULT,
    &POTION_GOLD_VALUE_MULT,
    &DETECTION_NIGHT_EYE_BONUS,
    &TORCH_EVALUATION_TIMER,
    &ENCHANTMENT_POINTS_MULT,
    &ENCHANTMENT_EFFECT_POINTS_MULT,
    &PC_START_SPELL_SKILL_LEVEL,
    &BUOYANCY_STONE,
    &BUOYANCY_SODA_CAN,
];

/// 静的設定オブジェクトへの参照 (アドレス順、47 番目の 25 件)。
pub static FORTY_SEVENTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &BUOYANCY_BOTTLE,
    &BUOYANCY_CLOTH,
    &BUOYANCY_DIRT,
    &BUOYANCY_GLASS,
    &BUOYANCY_GRASS,
    &BUOYANCY_METAL,
    &BUOYANCY_ORGANIC,
    &BUOYANCY_SKIN,
    &BUOYANCY_WATER,
    &BUOYANCY_WOOD,
    &BUOYANCY_MULT_BODY,
    &BUOYANCY_MULT_EXTREMITY,
    &SUBMERGED_MAX_SPEED,
    &SUBMERGED_LOD_DISTANCE,
    &SUBMERGED_MAX_WATER_DISTANCE,
    &SUBMERGED_LINEAR_DAMPING_H,
    &SUBMERGED_LINEAR_DAMPING_V,
    &SUBMERGED_ANGULAR_DAMPING,
    &SPLASH_SOUND_HEAVY,
    &SPLASH_SOUND_MEDIUM,
    &SPLASH_SOUND_LIGHT,
    &SPLASH_SOUND_TIMER,
    &SPLASH_SOUND_VELOCITY_MULT,
    &SPLASH_SOUND_OUT_MULT,
    &SPLASH_PARTICLES,
];

/// 静的設定オブジェクトへの参照 (アドレス順、48 番目の 25 件)。
pub static FORTY_EIGHTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &SPLASH_SCALE1,
    &SPLASH_SCALE2,
    &SPLASH_SCALE3,
    &GRAB_MAX_WEIGHT_WALKING,
    &GRAB_MAX_WEIGHT_RUNNING,
    &HOSTILE_ACTOR_INTERIOR_DISTANCE,
    &HOSTILE_ACTOR_EXTERIOR_DISTANCE,
    &DIFFICULTY_MIN_VALUE,
    &DIFFICULTY_MAX_VALUE,
    &DIFFICULTY_DEFAULT_VALUE,
    &DIFFICULTY_DAMAGE_MULTIPLIER,
    &CLOTHING_JEWELRY_BASE,
    &CLOTHING_JEWELRY_SCALE,
    &CLOTHING_BASE,
    &CLOTHING_CLASS_SCALE,
    &CLOTHING_ARMOR_SCALE,
    &CLOTHING_ARMOR_BASE,
    &MAP_MARKER_REVEAL_DISTANCE,
    &MAP_MARKER_VISIBLE_DISTANCE,
    &LOW_LEVEL_NPC_BASE_HEALTH_MULT,
    &LOW_LEVEL_NPC_MAX_LEVEL,
    &NPC_BASE_PER_LEVEL_HEALTH_MULT,
    &NPC_ATTRIBUTE_HEALTH_MULT,
    &PLAYER_HEALTH_HEARTBEAT_SLOW,
    &PLAYER_HEALTH_HEARTBEAT_FAST,
];

/// 静的設定オブジェクトへの参照 (アドレス順、49 番目の 25 件)。
pub static FORTY_NINTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PAIN_DELAY,
    &RUMBLE_PAIN_TIME,
    &RUMBLE_PAIN_STRENGTH,
    &RUMBLE_STRUCK_TIME,
    &RUMBLE_STRUCK_STRENGTH,
    &RUMBLE_BLOCK_TIME,
    &RUMBLE_BLOCK_STRENGTH,
    &RUMBLE_HIT_BLOCKED_TIME,
    &RUMBLE_HIT_BLOCKED_STRENGTH,
    &RUMBLE_HIT_TIME,
    &RUMBLE_HIT_STRENGTH,
    &RUMBLE_SHAKE_RADIUS_MULT,
    &RUMBLE_SHAKE_TIME_MULT,
    &CLASS_ACROBAT,
    &CLASS_AGENT,
    &CLASS_ASSASSIN,
    &CLASS_PILGRIM,
    &CLASS_KNIGHT,
    &CLASS_HEALER,
    &CLASS_MAGE,
    &CLASS_BARD,
    &PLAYER_CUSTOM_CLASS,
    &CLASS_PRIEST,
    &CLASS_WARRIOR,
    &CLASS_BARBARIAN,
];

/// 静的設定オブジェクトへの参照 (アドレス順、50 番目の 25 件)。
pub static FIFTIETH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &CLASS_CRUSADER,
    &CLASS_SCOUT,
    &CLASS_ARCHER,
    &CLASS_ROGUE,
    &CLASS_THIEF,
    &CLASS_MONK,
    &CLASS_SORCERER,
    &CLASS_BATTLEMAGE,
    &CLASS_WITCHHUNTER,
    &CLASS_SPELLSWORD,
    &CLASS_NIGHTBLADE,
    &CLASS_CHARACTERGEN_CLASS,
    &ESSENTIAL_DEATH_TIME,
    &ESSENTIAL_HEALTH_PERCENT_RE_GAIN,
    &NUMBER_ACTORS_GO_THROUGH_LOAD_DOOR_IN_COMBAT,
    &MAX_ARMOR_RATING,
    &PLAYER_MAX_RESISTANCE,
    &PLAYER_DROP_DISTANCE,
    &ACTIVATE_PICK_LENGTH,
    &OBJECT_HIT_WEAPON_REACH,
    &OBJECT_HIT_H2_H_REACH,
    &OBJECT_HIT_ONE_HAND_REACH,
    &OBJECT_HIT_TWO_HAND_REACH,
    &REMOVE_EXCESS_DEAD_TIME,
    &REMOVE_EXCESS_DEAD_COUNT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、51 番目の 25 件)。
pub static FIFTY_FIRST_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &REMOVE_EXCESS_DEAD_TOTAL_ACTOR_COUNT,
    &REMOVE_EXCESS_COMPLEX_DEAD_TIME,
    &REMOVE_EXCESS_DEAD_COMPLEX_COUNT,
    &REMOVE_EXCESS_DEAD_COMPLEX_TOTAL_ACTOR_COUNT,
    &ACTOR_ANIM_Z_ADJUST,
    &DEATH_SOUND_MAX_DISTANCE,
    &MERCHANT_RESPAWN_DAY1,
    &MERCHANT_RESPAWN_DAY2,
    &EXPLOSION_FORCE_KNOCKDOWN_MINIMUM,
    &EXPLOSION_FORCE_CLUTTER_UP_BIAS,
    &EXPLOSION_FORCE_MULT_LINEAR,
    &EXPLOSION_FORCE_MULT_ANGULAR,
    &EXPLOSION_LOS_BUFFER,
    &EXPLOSION_IMAGE_SPACE_SWAP_POWER,
    &EXPLOSION_SPLASH_PARTICLES,
    &EXPLOSION_SPLASH_RADIUS,
    &EXPLOSION_MAX_IMPULSE,
    &EXPLOSION_LOS_BUFFER_DISTANCE,
    &EXPLOSION_WATER_RADIUS_RATIO,
    &EXPLOSION_SOURCE_REF_MULT,
    &NUM_EXPLOSION_DECAL_CD_POINT,
    &GAMEPLAY_IMPULSE_SCALE,
    &GAMEPLAY_IMPULSE_MULT_TRAP,
    &GAMEPLAY_IMPULSE_MULT_BIPED,
    &GAMEPLAY_IMPULSE_MULT_PROP,
];

/// 静的設定オブジェクトへの参照 (アドレス順、52 番目の 25 件)。
pub static FIFTY_SECOND_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &GAMEPLAY_IMPULSE_MULT_CLUTTER,
    &GAMEPLAY_IMPULSE_MIN_MASS,
    &GAMEPLAY_IMPULSE_MULT_DEBRIS_LARGE,
    &EXPLOSION_SHUDDER_POWER_MIN,
    &EXPLOSION_SHUDDER_DURATION_X,
    &EXPLOSION_SHUDDER_DURATION_Y,
    &EXPLOSION_SHUDDER_INTENSITY_X,
    &EXPLOSION_SHUDDER_INTENSITY_Y,
    &EXPLOSION_SHUDDER_FREQUENCY_X,
    &EXPLOSION_SHUDDER_FREQUENCY_Y,
    &RADIATION_REEVALUATION_RATE,
    &RADIATION_ACCUMULATION_RATE,
    &RADIATION_DECAY_RATE,
    &SWIM_RADIATION_DAMAGE_MULT,
    &WADE_RADIATION_DAMAGE_MULT,
    &XP_REWARD_KILL_OPPONENT,
    &XP_REWARD_PICK_LOCK,
    &XP_REWARD_HACK_COMPUTER,
    &XP_REWARD_DISCOVER_MAP_MARKER,
    &XP_REWARD_DISCOVER_SECRET_AREA,
    &DIALOGUE_DISPOSITION_FRIEND_VALUE,
    &Z_KEY_SPRING_DAMPING,
    &Z_KEY_SPRING_ELASTICITY,
    &Z_KEY_OBJECT_DAMPING,
    &Z_KEY_MAX_FORCE,
];

/// 静的設定オブジェクトへの参照 (アドレス順、53 番目の 25 件)。
pub static FIFTY_THIRD_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &Z_KEY_MAX_FORCE_SCALE_HIGH,
    &Z_KEY_MAX_FORCE_SCALE_LOW,
    &Z_KEY_MAX_FORCE_WEIGHT_HIGH,
    &Z_KEY_MAX_FORCE_WEIGHT_LOW,
    &Z_KEY_MAX_CONTACT_MASS_RATIO,
    &Z_KEY_MAX_CONTACT_DISTANCE,
    &Z_KEY_COMPLEX_HELPER_MIN_DISTANCE,
    &Z_KEY_COMPLEX_HELPER_SCALE,
    &Z_KEY_COMPLEX_HELPER_WEIGHT_MAX,
    &Z_KEY_COMPLEX_HELPER_WEIGHT_MIN,
    &COMMENT_ON_PLAYER_ACTIONS_TIMER,
    &SAY_ONCE_PER_DAY_INFO_TIMER,
    &COMMENT_ON_PLAYER_KNOCKING_THINGS,
    &RAGDOLL_DATA_DEFAULT,
    &CAMERA_SHAKE_TIME,
    &CAMERA_SHAKE_FADE_TIME,
    &CAMERA_SHAKE_MULT_MIN,
    &CAMERA_SHAKE_DIST_MIN,
    &CAMERA_SHAKE_DIST_FADE_START,
    &CAMERA_SHAKE_DIST_FADE_DELTA,
    &CAMERA_SHAKE_EXPLOSION_DIST_MULT,
    &LOCK_SKILL_BASE,
    &VATS_SMART_CAMERA_CHECK_STEP_DISTANCE,
    &VATS_SMART_CAMERA_CHECK_STEP_COUNT,
    &VATS_SMART_CAMERA_CHECK_HEIGHT,
];

/// 静的設定オブジェクトへの参照 (アドレス順、54 番目の 25 件)。
pub static FIFTY_FOURTH_BLOCK_SETTINGS: [&'static GameSetting; 25] = [
    &PLAYER_DETECT_ACTOR_VALUE,
    &MOVE_ONE_CRIPPLED_LEG_SPEED_MULT,
    &MOVE_TWO_CRIPPLED_LEGS_SPEED_MULT,
    &SKILL_USE_EXP,
    &SKILL_USE_FACTOR,
    &IMPACT_SHADER_MAX_DISTANCE,
    &IMPACT_SHADER_MIN_MAGNITUDE,
    &IMPACT_SHADER_MAX_MAGNITUDE,
    &HEALING_RATE_SLEEPING_BASE,
    &HEALING_RATE_SLEEPING_MULT,
    &MAX_CHARACTER_LEVEL,
    &XP_BASE,
    &XP_BUMP_BASE,
    &LEVEL_UP_SKILL_POINTS_BASE,
    &LEVEL_UP_SKILL_POINTS_INTERVAL,
    &DIFF_MULT_HP_TO_PCVE,
    &DIFF_MULT_HP_TO_PCE,
    &DIFF_MULT_HP_TO_PCN,
    &DIFF_MULT_HP_TO_PCH,
    &DIFF_MULT_HP_TO_PCVH,
    &DIFF_MULT_HP_BY_PCVE,
    &DIFF_MULT_HP_BY_PCE,
    &DIFF_MULT_HP_BY_PCN,
    &DIFF_MULT_HP_BY_PCH,
    &DIFF_MULT_HP_BY_PCVH,
];

/// 静的設定オブジェクトへの参照 (アドレス順、55 番目の最終 10 件)。
pub static FIFTY_FIFTH_BLOCK_SETTINGS: [&'static GameSetting; 10] = [
    &DIFF_MULT_XPVE,
    &DIFF_MULT_XPE,
    &DIFF_MULT_XPN,
    &DIFF_MULT_XPH,
    &DIFF_MULT_XPVH,
    &SPEECH_AUTO_SUCCESS_THRESHOLD,
    &SPEECH_CHALLENGE_MULTIPLIER,
    &SPEECH_CHALLENGE_DISPOSITION_MULTIPLIER,
    &SPEECH_CHALLENGE_SPEECH_BASE,
    &SPEECH_CHALLENGE_DISPOSITION_BASE,
];

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、最初の 25 件)。各関数は対応する静的設定を
// コレクションへ登録し、終了時クリーンアップを登録する。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca0030 の初期化関数 (iSoundLevelNormal)。
pub fn initialize_setting_sound_level_normal() {
    initialize_setting(&SOUND_LEVEL_NORMAL);
}

/// 原典アドレス 0x00ca0090 の初期化関数 (iSoundLevelLoud)。
pub fn initialize_setting_sound_level_loud() {
    initialize_setting(&SOUND_LEVEL_LOUD);
}

/// 原典アドレス 0x00ca00f0 の初期化関数 (fPickUpWeaponDelay)。
pub fn initialize_setting_pick_up_weapon_delay() {
    initialize_setting(&PICK_UP_WEAPON_DELAY);
}

/// 原典アドレス 0x00ca0150 の初期化関数 (fCrimeSoundBase)。
pub fn initialize_setting_crime_sound_base() {
    initialize_setting(&CRIME_SOUND_BASE);
}

/// 原典アドレス 0x00ca01b0 の初期化関数 (fCrimeSoundMult)。
pub fn initialize_setting_crime_sound_mult() {
    initialize_setting(&CRIME_SOUND_MULT);
}

/// 原典アドレス 0x00ca0210 の初期化関数 (fSneakNoticedMin)。
pub fn initialize_setting_sneak_noticed_min() {
    initialize_setting(&SNEAK_NOTICED_MIN);
}

/// 原典アドレス 0x00ca0270 の初期化関数 (fSneakSeenMin)。
pub fn initialize_setting_sneak_seen_min() {
    initialize_setting(&SNEAK_SEEN_MIN);
}

/// 原典アドレス 0x00ca02d0 の初期化関数 (fSneakUnseenMin)。
pub fn initialize_setting_sneak_unseen_min() {
    initialize_setting(&SNEAK_UNSEEN_MIN);
}

/// 原典アドレス 0x00ca0330 の初期化関数 (fSneakLostMin)。
pub fn initialize_setting_sneak_lost_min() {
    initialize_setting(&SNEAK_LOST_MIN);
}

/// 原典アドレス 0x00ca0390 の初期化関数 (iSneakSkillUseDistance)。
pub fn initialize_setting_sneak_skill_use_distance() {
    initialize_setting(&SNEAK_SKILL_USE_DISTANCE);
}

/// 原典アドレス 0x00ca03f0 の初期化関数 (iSpeakSoundLipDistance)。
pub fn initialize_setting_speak_sound_lip_distance() {
    initialize_setting(&SPEAK_SOUND_LIP_DISTANCE);
}

/// 原典アドレス 0x00ca0450 の初期化関数 (iBoneLODDistMult)。
pub fn initialize_setting_bone_lod_dist_mult() {
    initialize_setting(&BONE_LOD_DIST_MULT);
}

/// 原典アドレス 0x00ca04b0 の初期化関数 (fActorTeleportFadeSeconds)。
pub fn initialize_setting_actor_teleport_fade_seconds() {
    initialize_setting(&ACTOR_TELEPORT_FADE_SECONDS);
}

/// 原典アドレス 0x00ca0510 の初期化関数 (fPlayerTeleportFadeSeconds)。
pub fn initialize_setting_player_teleport_fade_seconds() {
    initialize_setting(&PLAYER_TELEPORT_FADE_SECONDS);
}

/// 原典アドレス 0x00ca0570 の初期化関数 (fDrinkRepeatRate)。
pub fn initialize_setting_drink_repeat_rate() {
    initialize_setting(&DRINK_REPEAT_RATE);
}

/// 原典アドレス 0x00ca05d0 の初期化関数 (fDispActorCharBase)。
pub fn initialize_setting_disp_actor_char_base() {
    initialize_setting(&DISP_ACTOR_CHAR_BASE);
}

/// 原典アドレス 0x00ca0630 の初期化関数 (fDispActorCharMult)。
pub fn initialize_setting_disp_actor_char_mult() {
    initialize_setting(&DISP_ACTOR_CHAR_MULT);
}

/// 原典アドレス 0x00ca0690 の初期化関数 (fDispTargetCharBase)。
pub fn initialize_setting_disp_target_char_base() {
    initialize_setting(&DISP_TARGET_CHAR_BASE);
}

/// 原典アドレス 0x00ca06f0 の初期化関数 (fDispTargetCharMult)。
pub fn initialize_setting_disp_target_char_mult() {
    initialize_setting(&DISP_TARGET_CHAR_MULT);
}

/// 原典アドレス 0x00ca0750 の初期化関数 (fDispTargetKarmaMult)。
pub fn initialize_setting_disp_target_karma_mult() {
    initialize_setting(&DISP_TARGET_KARMA_MULT);
}

/// 原典アドレス 0x00ca07b0 の初期化関数 (fDispActorRespBase)。
pub fn initialize_setting_disp_actor_resp_base() {
    initialize_setting(&DISP_ACTOR_RESP_BASE);
}

/// 原典アドレス 0x00ca0810 の初期化関数 (fDispActorRespMult)。
pub fn initialize_setting_disp_actor_resp_mult() {
    initialize_setting(&DISP_ACTOR_RESP_MULT);
}

/// 原典アドレス 0x00ca0870 の初期化関数 (fDispTargetRaceMult)。
pub fn initialize_setting_disp_target_race_mult() {
    initialize_setting(&DISP_TARGET_RACE_MULT);
}

/// 原典アドレス 0x00ca08d0 の初期化関数 (fDispTargetFactionMult)。
pub fn initialize_setting_disp_target_faction_mult() {
    initialize_setting(&DISP_TARGET_FACTION_MULT);
}

/// 原典アドレス 0x00ca0930 の初期化関数 (fDispTargetFactionRankBase)。
pub fn initialize_setting_disp_target_faction_rank_base() {
    initialize_setting(&DISP_TARGET_FACTION_RANK_BASE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、次の 25 件)。各関数は対応する静的設定を
// コレクションへ登録し、終了時クリーンアップを登録する。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca0990 の初期化関数 (fDispTargetFactionRankMult)。
pub fn initialize_setting_disp_target_faction_rank_mult() {
    initialize_setting(&DISP_TARGET_FACTION_RANK_MULT);
}

/// 原典アドレス 0x00ca09f0 の初期化関数 (fDispTargetWeaponBase)。
pub fn initialize_setting_disp_target_weapon_base() {
    initialize_setting(&DISP_TARGET_WEAPON_BASE);
}

/// 原典アドレス 0x00ca0a50 の初期化関数 (fDispTargetDiseaseBase)。
pub fn initialize_setting_disp_target_disease_base() {
    initialize_setting(&DISP_TARGET_DISEASE_BASE);
}

/// 原典アドレス 0x00ca0ab0 の初期化関数 (fDispTargetCharOffset)。
pub fn initialize_setting_disp_target_char_offset() {
    initialize_setting(&DISP_TARGET_CHAR_OFFSET);
}

/// 原典アドレス 0x00ca0b10 の初期化関数 (fFightDispBase)。
pub fn initialize_setting_fight_disp_base() {
    initialize_setting(&FIGHT_DISP_BASE);
}

/// 原典アドレス 0x00ca0b70 の初期化関数 (fFightDispMult)。
pub fn initialize_setting_fight_disp_mult() {
    initialize_setting(&FIGHT_DISP_MULT);
}

/// 原典アドレス 0x00ca0bd0 の初期化関数 (fFightAggrBase)。
pub fn initialize_setting_fight_aggr_base() {
    initialize_setting(&FIGHT_AGGR_BASE);
}

/// 原典アドレス 0x00ca0c30 の初期化関数 (fFightAggrMult)。
pub fn initialize_setting_fight_aggr_mult() {
    initialize_setting(&FIGHT_AGGR_MULT);
}

/// 原典アドレス 0x00ca0c90 の初期化関数 (fFightDistanceBase)。
pub fn initialize_setting_fight_distance_base() {
    initialize_setting(&FIGHT_DISTANCE_BASE);
}

/// 原典アドレス 0x00ca0cf0 の初期化関数 (fFightDistanceMult)。
pub fn initialize_setting_fight_distance_mult() {
    initialize_setting(&FIGHT_DISTANCE_MULT);
}

/// 原典アドレス 0x00ca0d50 の初期化関数 (fFightFriendDispBase)。
pub fn initialize_setting_fight_friend_disp_base() {
    initialize_setting(&FIGHT_FRIEND_DISP_BASE);
}

/// 原典アドレス 0x00ca0db0 の初期化関数 (fFightFriendDispMult)。
pub fn initialize_setting_fight_friend_disp_mult() {
    initialize_setting(&FIGHT_FRIEND_DISP_MULT);
}

/// 原典アドレス 0x00ca0e10 の初期化関数 (fFightAbleToDetectTimer)。
pub fn initialize_setting_fight_able_to_detect_timer() {
    initialize_setting(&FIGHT_ABLE_TO_DETECT_TIMER);
}

/// 原典アドレス 0x00ca0e70 の初期化関数 (iAIFriendlyHitMinDisposition)。
pub fn initialize_setting_ai_friendly_hit_min_disposition() {
    initialize_setting(&AI_FRIENDLY_HIT_MIN_DISPOSITION);
}

/// 原典アドレス 0x00ca0ed0 の初期化関数 (fSearchPackageTimer)。
pub fn initialize_setting_search_package_timer() {
    initialize_setting(&SEARCH_PACKAGE_TIMER);
}

/// 原典アドレス 0x00ca0f30 の初期化関数 (fSearchPackageDistanceToTarget)。
pub fn initialize_setting_search_package_distance_to_target() {
    initialize_setting(&SEARCH_PACKAGE_DISTANCE_TO_TARGET);
}

/// 原典アドレス 0x00ca0f90 の初期化関数 (fAiAcquireStealBase)。
pub fn initialize_setting_ai_acquire_steal_base() {
    initialize_setting(&AI_ACQUIRE_STEAL_BASE);
}

/// 原典アドレス 0x00ca0ff0 の初期化関数 (fAiAcquireStealMult)。
pub fn initialize_setting_ai_acquire_steal_mult() {
    initialize_setting(&AI_ACQUIRE_STEAL_MULT);
}

/// 原典アドレス 0x00ca1050 の初期化関数 (fAiAcquirePickBase)。
pub fn initialize_setting_ai_acquire_pick_base() {
    initialize_setting(&AI_ACQUIRE_PICK_BASE);
}

/// 原典アドレス 0x00ca10b0 の初期化関数 (fAiAcquirePickMult)。
pub fn initialize_setting_ai_acquire_pick_mult() {
    initialize_setting(&AI_ACQUIRE_PICK_MULT);
}

/// 原典アドレス 0x00ca1110 の初期化関数 (fAiAcquireKillBase)。
pub fn initialize_setting_ai_acquire_kill_base() {
    initialize_setting(&AI_ACQUIRE_KILL_BASE);
}

/// 原典アドレス 0x00ca1170 の初期化関数 (fAiAcquireKillMult)。
pub fn initialize_setting_ai_acquire_kill_mult() {
    initialize_setting(&AI_ACQUIRE_KILL_MULT);
}

/// 原典アドレス 0x00ca11d0 の初期化関数 (fFriendHitTimer)。
pub fn initialize_setting_friend_hit_timer() {
    initialize_setting(&FRIEND_HIT_TIMER);
}

/// 原典アドレス 0x00ca1230 の初期化関数 (fFriendMinimumLastHitTime)。
pub fn initialize_setting_friend_minimum_last_hit_time() {
    initialize_setting(&FRIEND_MINIMUM_LAST_HIT_TIME);
}

/// 原典アドレス 0x00ca1290 の初期化関数 (iFriendHitCombatAllowed)。
pub fn initialize_setting_friend_hit_combat_allowed() {
    initialize_setting(&FRIEND_HIT_COMBAT_ALLOWED);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、3 番目の 25 件)。各関数は対応する静的設定を
// コレクションへ登録し、終了時クリーンアップを登録する。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca12f0 の初期化関数 (iFriendHitNonCombatAllowed)。
pub fn initialize_setting_friend_hit_non_combat_allowed() {
    initialize_setting(&FRIEND_HIT_NON_COMBAT_ALLOWED);
}

/// 原典アドレス 0x00ca1350 の初期化関数 (iAllyHitCombatAllowed)。
pub fn initialize_setting_ally_hit_combat_allowed() {
    initialize_setting(&ALLY_HIT_COMBAT_ALLOWED);
}

/// 原典アドレス 0x00ca13b0 の初期化関数 (iAllyHitNonCombatAllowed)。
pub fn initialize_setting_ally_hit_non_combat_allowed() {
    initialize_setting(&ALLY_HIT_NON_COMBAT_ALLOWED);
}

/// 原典アドレス 0x00ca1410 の初期化関数 (fAIAcquireObjectDistance)。
pub fn initialize_setting_ai_acquire_object_distance() {
    initialize_setting(&AI_ACQUIRE_OBJECT_DISTANCE);
}

/// 原典アドレス 0x00ca1470 の初期化関数 (fAIFindBedChairsDistance)。
pub fn initialize_setting_ai_find_bed_chairs_distance() {
    initialize_setting(&AI_FIND_BED_CHAIRS_DISTANCE);
}

/// 原典アドレス 0x00ca14d0 の初期化関数 (fAISocialRadiusToTriggerConversation)。
pub fn initialize_setting_ai_social_radius_to_trigger_conversation() {
    initialize_setting(&AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION);
}

/// 原典アドレス 0x00ca1530 の初期化関数 (fAISocialRadiusToTriggerConversationInterior)。
pub fn initialize_setting_ai_social_radius_to_trigger_conversation_interior() {
    initialize_setting(&AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION_INTERIOR);
}

/// 原典アドレス 0x00ca1590 の初期化関数 (fAISocialchanceForConversation)。
pub fn initialize_setting_ai_social_chance_for_conversation() {
    initialize_setting(&AI_SOCIAL_CHANCE_FOR_CONVERSATION);
}

/// 原典アドレス 0x00ca15f0 の初期化関数 (fAISocialchanceForConversationInterior)。
pub fn initialize_setting_ai_social_chance_for_conversation_interior() {
    initialize_setting(&AI_SOCIAL_CHANCE_FOR_CONVERSATION_INTERIOR);
}

/// 原典アドレス 0x00ca1650 の初期化関数 (fAISocialTimerForConversationsMax)。
pub fn initialize_setting_ai_social_timer_for_conversations_max() {
    initialize_setting(&AI_SOCIAL_TIMER_FOR_CONVERSATIONS_MAX);
}

/// 原典アドレス 0x00ca16b0 の初期化関数 (fAISocialTimerForConversationsMin)。
pub fn initialize_setting_ai_social_timer_for_conversations_min() {
    initialize_setting(&AI_SOCIAL_TIMER_FOR_CONVERSATIONS_MIN);
}

/// 原典アドレス 0x00ca1710 の初期化関数 (fAIFurnitureDestinationRadius)。
pub fn initialize_setting_ai_furniture_destination_radius() {
    initialize_setting(&AI_FURNITURE_DESTINATION_RADIUS);
}

/// 原典アドレス 0x00ca1770 の初期化関数 (fAIRadiusToRunDetectionExterior)。
pub fn initialize_setting_ai_radius_to_run_detection_exterior() {
    initialize_setting(&AI_RADIUS_TO_RUN_DETECTION_EXTERIOR);
}

/// 原典アドレス 0x00ca17d0 の初期化関数 (fAIRadiusToRunDetectionInterior)。
pub fn initialize_setting_ai_radius_to_run_detection_interior() {
    initialize_setting(&AI_RADIUS_TO_RUN_DETECTION_INTERIOR);
}

/// 原典アドレス 0x00ca1830 の初期化関数 (fAISpectatorCommentTimer)。
pub fn initialize_setting_ai_spectator_comment_timer() {
    initialize_setting(&AI_SPECTATOR_COMMENT_TIMER);
}

/// 原典アドレス 0x00ca1890 の初期化関数 (fAISpectatorRememberThreatTimer)。
pub fn initialize_setting_ai_spectator_remember_threat_timer() {
    initialize_setting(&AI_SPECTATOR_REMEMBER_THREAT_TIMER);
}

/// 原典アドレス 0x00ca18f0 の初期化関数 (fDetectionCommentTimer)。
pub fn initialize_setting_detection_comment_timer() {
    initialize_setting(&DETECTION_COMMENT_TIMER);
}

/// 原典アドレス 0x00ca1950 の初期化関数 (fDistancetoPlayerforConversations)。
pub fn initialize_setting_distance_to_player_for_conversations() {
    initialize_setting(&DISTANCE_TO_PLAYER_FOR_CONVERSATIONS);
}

/// 原典アドレス 0x00ca19b0 の初期化関数 (iDistancetoAttackedTarget)。
pub fn initialize_setting_distance_to_attacked_target() {
    initialize_setting(&DISTANCE_TO_ATTACKED_TARGET);
}

/// 原典アドレス 0x00ca1a10 の初期化関数 (fIdleChatterCommentTimer)。
pub fn initialize_setting_idle_chatter_comment_timer() {
    initialize_setting(&IDLE_CHATTER_COMMENT_TIMER);
}

/// 原典アドレス 0x00ca1a70 の初期化関数 (fIdleChatterCommentTimerMax)。
pub fn initialize_setting_idle_chatter_comment_timer_max() {
    initialize_setting(&IDLE_CHATTER_COMMENT_TIMER_MAX);
}

/// 原典アドレス 0x00ca1ad0 の初期化関数 (fDistanceProjectileExplosionDetection)。
pub fn initialize_setting_distance_projectile_explosion_detection() {
    initialize_setting(&DISTANCE_PROJECTILE_EXPLOSION_DETECTION);
}

/// 原典アドレス 0x00ca1b30 の初期化関数 (fSneakCombatMod)。
pub fn initialize_setting_sneak_combat_mod() {
    initialize_setting(&SNEAK_COMBAT_MOD);
}

/// 原典アドレス 0x00ca1b90 の初期化関数 (fSneakAmbushTargetMod)。
pub fn initialize_setting_sneak_ambush_target_mod() {
    initialize_setting(&SNEAK_AMBUSH_TARGET_MOD);
}

/// 原典アドレス 0x00ca1bf0 の初期化関数 (fSneakAmbushNonTargetMod)。
pub fn initialize_setting_sneak_ambush_non_target_mod() {
    initialize_setting(&SNEAK_AMBUSH_NON_TARGET_MOD);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、4 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca1c50 の初期化関数 (iChanceFleeDialog)。
pub fn initialize_setting_chance_flee_dialog() {
    initialize_setting(&CHANCE_FLEE_DIALOG);
}

/// 原典アドレス 0x00ca1cb0 の初期化関数 (fPickPocketActorSkillBase)。
pub fn initialize_setting_pick_pocket_actor_skill_base() {
    initialize_setting(&PICK_POCKET_ACTOR_SKILL_BASE);
}

/// 原典アドレス 0x00ca1d10 の初期化関数 (fPickPocketActorSkillMult)。
pub fn initialize_setting_pick_pocket_actor_skill_mult() {
    initialize_setting(&PICK_POCKET_ACTOR_SKILL_MULT);
}

/// 原典アドレス 0x00ca1d70 の初期化関数 (fPickPocketTargetSkillBase)。
pub fn initialize_setting_pick_pocket_target_skill_base() {
    initialize_setting(&PICK_POCKET_TARGET_SKILL_BASE);
}

/// 原典アドレス 0x00ca1dd0 の初期化関数 (fPickPocketTargetSkillMult)。
pub fn initialize_setting_pick_pocket_target_skill_mult() {
    initialize_setting(&PICK_POCKET_TARGET_SKILL_MULT);
}

/// 原典アドレス 0x00ca1e30 の初期化関数 (fPickPocketAmountBase)。
pub fn initialize_setting_pick_pocket_amount_base() {
    initialize_setting(&PICK_POCKET_AMOUNT_BASE);
}

/// 原典アドレス 0x00ca1e90 の初期化関数 (fPickPocketAmountMult)。
pub fn initialize_setting_pick_pocket_amount_mult() {
    initialize_setting(&PICK_POCKET_AMOUNT_MULT);
}

/// 原典アドレス 0x00ca1ef0 の初期化関数 (fAIEnergyLevelBase)。
pub fn initialize_setting_ai_energy_level_base() {
    initialize_setting(&AI_ENERGY_LEVEL_BASE);
}

/// 原典アドレス 0x00ca1f50 の初期化関数 (fAIEngergyLevelMult)。
pub fn initialize_setting_ai_energy_level_mult() {
    initialize_setting(&AI_ENERGY_LEVEL_MULT);
}

/// 原典アドレス 0x00ca1fb0 の初期化関数 (fAIMaxWanderTime)。
pub fn initialize_setting_ai_max_wander_time() {
    initialize_setting(&AI_MAX_WANDER_TIME);
}

/// 原典アドレス 0x00ca2010 の初期化関数 (fAIIdleWaitTime)。
pub fn initialize_setting_ai_idle_wait_time() {
    initialize_setting(&AI_IDLE_WAIT_TIME);
}

/// 原典アドレス 0x00ca2070 の初期化関数 (fPickPocketMinChance)。
pub fn initialize_setting_pick_pocket_min_chance() {
    initialize_setting(&PICK_POCKET_MIN_CHANCE);
}

/// 原典アドレス 0x00ca20d0 の初期化関数 (fPickPocketMaxChance)。
pub fn initialize_setting_pick_pocket_max_chance() {
    initialize_setting(&PICK_POCKET_MAX_CHANCE);
}

/// 原典アドレス 0x00ca2130 の初期化関数 (fPickNumBase)。
pub fn initialize_setting_pick_num_base() {
    initialize_setting(&PICK_NUM_BASE);
}

/// 原典アドレス 0x00ca2190 の初期化関数 (fPickNumMult)。
pub fn initialize_setting_pick_num_mult() {
    initialize_setting(&PICK_NUM_MULT);
}

/// 原典アドレス 0x00ca21f0 の初期化関数 (fPickSpring1)。
pub fn initialize_setting_pick_spring1() {
    initialize_setting(&PICK_SPRING1);
}

/// 原典アドレス 0x00ca2250 の初期化関数 (fPickSpring2)。
pub fn initialize_setting_pick_spring2() {
    initialize_setting(&PICK_SPRING2);
}

/// 原典アドレス 0x00ca22b0 の初期化関数 (fPickSpring3)。
pub fn initialize_setting_pick_spring3() {
    initialize_setting(&PICK_SPRING3);
}

/// 原典アドレス 0x00ca2310 の初期化関数 (fPickSpring4)。
pub fn initialize_setting_pick_spring4() {
    initialize_setting(&PICK_SPRING4);
}

/// 原典アドレス 0x00ca2370 の初期化関数 (fPickSpring5)。
pub fn initialize_setting_pick_spring5() {
    initialize_setting(&PICK_SPRING5);
}

/// 原典アドレス 0x00ca23d0 の初期化関数 (fPickLevelBase)。
pub fn initialize_setting_pick_level_base() {
    initialize_setting(&PICK_LEVEL_BASE);
}

/// 原典アドレス 0x00ca2430 の初期化関数 (fPickLevelMult)。
pub fn initialize_setting_pick_level_mult() {
    initialize_setting(&PICK_LEVEL_MULT);
}

/// 原典アドレス 0x00ca2490 の初期化関数 (fLockSkillMult)。
pub fn initialize_setting_lock_skill_mult() {
    initialize_setting(&LOCK_SKILL_MULT);
}

/// 原典アドレス 0x00ca24f0 の初期化関数 (fLockLevelBase)。
pub fn initialize_setting_lock_level_base() {
    initialize_setting(&LOCK_LEVEL_BASE);
}

/// 原典アドレス 0x00ca2550 の初期化関数 (fLockLevelMult)。
pub fn initialize_setting_lock_level_mult() {
    initialize_setting(&LOCK_LEVEL_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、5 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca25b0 の初期化関数 (fLockPickQualityBase)。
pub fn initialize_setting_lock_pick_quality_base() {
    initialize_setting(&LOCK_PICK_QUALITY_BASE);
}

/// 原典アドレス 0x00ca2610 の初期化関数 (fLockPickQualityMult)。
pub fn initialize_setting_lock_pick_quality_mult() {
    initialize_setting(&LOCK_PICK_QUALITY_MULT);
}

/// 原典アドレス 0x00ca2670 の初期化関数 (fLockPickBreakBase)。
pub fn initialize_setting_lock_pick_break_base() {
    initialize_setting(&LOCK_PICK_BREAK_BASE);
}

/// 原典アドレス 0x00ca26d0 の初期化関数 (fLockPickBreakMult)。
pub fn initialize_setting_lock_pick_break_mult() {
    initialize_setting(&LOCK_PICK_BREAK_MULT);
}

/// 原典アドレス 0x00ca2730 の初期化関数 (fLockTrapGoOffBase)。
pub fn initialize_setting_lock_trap_go_off_base() {
    initialize_setting(&LOCK_TRAP_GO_OFF_BASE);
}

/// 原典アドレス 0x00ca2790 の初期化関数 (fLockTrapGoOffMult)。
pub fn initialize_setting_lock_trap_go_off_mult() {
    initialize_setting(&LOCK_TRAP_GO_OFF_MULT);
}

/// 原典アドレス 0x00ca27f0 の初期化関数 (iAlertAgressionMin)。
pub fn initialize_setting_alert_aggression_min() {
    initialize_setting(&ALERT_AGGRESSION_MIN);
}

/// 原典アドレス 0x00ca2850 の初期化関数 (iCrimeAlarmRecDistance)。
pub fn initialize_setting_crime_alarm_rec_distance() {
    initialize_setting(&CRIME_ALARM_REC_DISTANCE);
}

/// 原典アドレス 0x00ca28b0 の初期化関数 (fCrimeAlarmRespMult)。
pub fn initialize_setting_crime_alarm_resp_mult() {
    initialize_setting(&CRIME_ALARM_RESP_MULT);
}

/// 原典アドレス 0x00ca2910 の初期化関数 (iNumberGuardsCrimeResponse)。
pub fn initialize_setting_number_guards_crime_response() {
    initialize_setting(&NUMBER_GUARDS_CRIME_RESPONSE);
}

/// 原典アドレス 0x00ca2970 の初期化関数 (iNumberActorsInCombatPlayer)。
pub fn initialize_setting_number_actors_in_combat_player() {
    initialize_setting(&NUMBER_ACTORS_IN_COMBAT_PLAYER);
}

/// 原典アドレス 0x00ca29d0 の初期化関数 (iNumberActorsAllowedToFollowPlayer)。
pub fn initialize_setting_number_actors_allowed_to_follow_player() {
    initialize_setting(&NUMBER_ACTORS_ALLOWED_TO_FOLLOW_PLAYER);
}

/// 原典アドレス 0x00ca2a30 の初期化関数 (fAIMoveDistanceToRecalcFollowPath)。
pub fn initialize_setting_ai_move_distance_to_recalc_follow_path() {
    initialize_setting(&AI_MOVE_DISTANCE_TO_RECALC_FOLLOW_PATH);
}

/// 原典アドレス 0x00ca2a90 の初期化関数 (fAIPursueDistanceLineOfSight)。
pub fn initialize_setting_ai_pursue_distance_line_of_sight() {
    initialize_setting(&AI_PURSUE_DISTANCE_LINE_OF_SIGHT);
}

/// 原典アドレス 0x00ca2af0 の初期化関数 (fAIEscortWaitDistanceExterior)。
pub fn initialize_setting_ai_escort_wait_distance_exterior() {
    initialize_setting(&AI_ESCORT_WAIT_DISTANCE_EXTERIOR);
}

/// 原典アドレス 0x00ca2b50 の初期化関数 (fAIEscortWaitDistanceInterior)。
pub fn initialize_setting_ai_escort_wait_distance_interior() {
    initialize_setting(&AI_ESCORT_WAIT_DISTANCE_INTERIOR);
}

/// 原典アドレス 0x00ca2bb0 の初期化関数 (fAIEscortHysteresisWidth)。
pub fn initialize_setting_ai_escort_hysteresis_width() {
    initialize_setting(&AI_ESCORT_HYSTERESIS_WIDTH);
}

/// 原典アドレス 0x00ca2c10 の初期化関数 (fAItalktosameNPCtimer)。
pub fn initialize_setting_ai_talk_to_same_npc_timer() {
    initialize_setting(&AI_TALK_TO_SAME_NPC_TIMER);
}

/// 原典アドレス 0x00ca2c70 の初期化関数 (fAItalktoNPCtimer)。
pub fn initialize_setting_ai_talk_to_npc_timer() {
    initialize_setting(&AI_TALK_TO_NPC_TIMER);
}

/// 原典アドレス 0x00ca2cd0 の初期化関数 (fAIMaxHeadTrackDistanceFromPC)。
pub fn initialize_setting_ai_max_head_track_distance_from_pc() {
    initialize_setting(&AI_MAX_HEAD_TRACK_DISTANCE_FROM_PC);
}

/// 原典アドレス 0x00ca2d30 の初期化関数 (fAIMaxHeadTrackDistance)。
pub fn initialize_setting_ai_max_head_track_distance() {
    initialize_setting(&AI_MAX_HEAD_TRACK_DISTANCE);
}

/// 原典アドレス 0x00ca2d90 の初期化関数 (fAIBestHeadTrackDistance)。
pub fn initialize_setting_ai_best_head_track_distance() {
    initialize_setting(&AI_BEST_HEAD_TRACK_DISTANCE);
}

/// 原典アドレス 0x00ca2df0 の初期化関数 (fAIInteriorHeadTrackMult)。
pub fn initialize_setting_ai_interior_head_track_mult() {
    initialize_setting(&AI_INTERIOR_HEAD_TRACK_MULT);
}

/// 原典アドレス 0x00ca2e50 の初期化関数 (fAIMinGreetingDistance)。
pub fn initialize_setting_ai_min_greeting_distance() {
    initialize_setting(&AI_MIN_GREETING_DISTANCE);
}

/// 原典アドレス 0x00ca2eb0 の初期化関数 (fAIMaxSmileDistance)。
pub fn initialize_setting_ai_max_smile_distance() {
    initialize_setting(&AI_MAX_SMILE_DISTANCE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、6 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca2f10 の初期化関数 (fAIGreetingTimer)。
pub fn initialize_setting_ai_greeting_timer() {
    initialize_setting(&AI_GREETING_TIMER);
}

/// 原典アドレス 0x00ca2f70 の初期化関数 (fAIDefaultSpeechMult)。
pub fn initialize_setting_ai_default_speech_mult() {
    initialize_setting(&AI_DEFAULT_SPEECH_MULT);
}

/// 原典アドレス 0x00ca2fd0 の初期化関数 (fAIHoldDefaultHeadTrackTimer)。
pub fn initialize_setting_ai_hold_default_head_track_timer() {
    initialize_setting(&AI_HOLD_DEFAULT_HEAD_TRACK_TIMER);
}

/// 原典アドレス 0x00ca3030 の初期化関数 (fAIExteriorSpectatorDetection)。
pub fn initialize_setting_ai_exterior_spectator_detection() {
    initialize_setting(&AI_EXTERIOR_SPECTATOR_DETECTION);
}

/// 原典アドレス 0x00ca3090 の初期化関数 (fAIExteriorSpectatorDistance)。
pub fn initialize_setting_ai_exterior_spectator_distance() {
    initialize_setting(&AI_EXTERIOR_SPECTATOR_DISTANCE);
}

/// 原典アドレス 0x00ca30f0 の初期化関数 (fAIInteriorSpectatorDetection)。
pub fn initialize_setting_ai_interior_spectator_detection() {
    initialize_setting(&AI_INTERIOR_SPECTATOR_DETECTION);
}

/// 原典アドレス 0x00ca3150 の初期化関数 (fAIInteriorSpectatorDistance)。
pub fn initialize_setting_ai_interior_spectator_distance() {
    initialize_setting(&AI_INTERIOR_SPECTATOR_DISTANCE);
}

/// 原典アドレス 0x00ca31b0 の初期化関数 (iAIDistanceRadiusMinLocation)。
pub fn initialize_setting_ai_distance_radius_min_location() {
    initialize_setting(&AI_DISTANCE_RADIUS_MIN_LOCATION);
}

/// 原典アドレス 0x00ca3210 の初期化関数 (fAITrespassWarningTimer)。
pub fn initialize_setting_ai_trespass_warning_timer() {
    initialize_setting(&AI_TRESPASS_WARNING_TIMER);
}

/// 原典アドレス 0x00ca3270 の初期化関数 (fAIAwareofPlayerTimer)。
pub fn initialize_setting_ai_aware_of_player_timer() {
    initialize_setting(&AI_AWARE_OF_PLAYER_TIMER);
}

/// 原典アドレス 0x00ca32d0 の初期化関数 (fAIConversationExploreTime)。
pub fn initialize_setting_ai_conversation_explore_time() {
    initialize_setting(&AI_CONVERSATION_EXPLORE_TIME);
}

/// 原典アドレス 0x00ca3330 の初期化関数 (fPowerAttackDelay)。
pub fn initialize_setting_power_attack_delay() {
    initialize_setting(&POWER_ATTACK_DELAY);
}

/// 原典アドレス 0x00ca3390 の初期化関数 (fVanityModeDelay)。
pub fn initialize_setting_vanity_mode_delay() {
    initialize_setting(&VANITY_MODE_DELAY);
}

/// 原典アドレス 0x00ca33f0 の初期化関数 (fVanityModeWheelInMult)。
pub fn initialize_setting_vanity_mode_wheel_in_mult() {
    initialize_setting(&VANITY_MODE_WHEEL_IN_MULT);
}

/// 原典アドレス 0x00ca3450 の初期化関数 (fVanityModeWheelOutMult)。
pub fn initialize_setting_vanity_mode_wheel_out_mult() {
    initialize_setting(&VANITY_MODE_WHEEL_OUT_MULT);
}

/// 原典アドレス 0x00ca34b0 の初期化関数 (fVanityModeWheelMin)。
pub fn initialize_setting_vanity_mode_wheel_min() {
    initialize_setting(&VANITY_MODE_WHEEL_MIN);
}

/// 原典アドレス 0x00ca3510 の初期化関数 (fVanityModeWheelMax)。
pub fn initialize_setting_vanity_mode_wheel_max() {
    initialize_setting(&VANITY_MODE_WHEEL_MAX);
}

/// 原典アドレス 0x00ca3570 の初期化関数 (fVanityModeWheelDefault)。
pub fn initialize_setting_vanity_mode_wheel_default() {
    initialize_setting(&VANITY_MODE_WHEEL_DEFAULT);
}

/// 原典アドレス 0x00ca35d0 の初期化関数 (fVanityModeForceDefault)。
pub fn initialize_setting_vanity_mode_force_default() {
    initialize_setting(&VANITY_MODE_FORCE_DEFAULT);
}

/// 原典アドレス 0x00ca3630 の初期化関数 (fVanityModeWheelDeadMin)。
pub fn initialize_setting_vanity_mode_wheel_dead_min() {
    initialize_setting(&VANITY_MODE_WHEEL_DEAD_MIN);
}

/// 原典アドレス 0x00ca3690 の初期化関数 (fVanityModeXMult)。
pub fn initialize_setting_vanity_mode_x_mult() {
    initialize_setting(&VANITY_MODE_X_MULT);
}

/// 原典アドレス 0x00ca36f0 の初期化関数 (fVanityModeYMult)。
pub fn initialize_setting_vanity_mode_y_mult() {
    initialize_setting(&VANITY_MODE_Y_MULT);
}

/// 原典アドレス 0x00ca3750 の初期化関数 (fVanityModeXBoxXMult)。
pub fn initialize_setting_vanity_mode_xbox_x_mult() {
    initialize_setting(&VANITY_MODE_XBOX_X_MULT);
}

/// 原典アドレス 0x00ca37b0 の初期化関数 (fVanityModeAutoDelay)。
pub fn initialize_setting_vanity_mode_auto_delay() {
    initialize_setting(&VANITY_MODE_AUTO_DELAY);
}

/// 原典アドレス 0x00ca3810 の初期化関数 (fVanityModeAutoXSpeed)。
pub fn initialize_setting_vanity_mode_auto_x_speed() {
    initialize_setting(&VANITY_MODE_AUTO_X_SPEED);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、7 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca3870 の初期化関数 (fVanityModeAutoYSpeed)。
pub fn initialize_setting_vanity_mode_auto_y_speed() {
    initialize_setting(&VANITY_MODE_AUTO_Y_SPEED);
}

/// 原典アドレス 0x00ca38d0 の初期化関数 (fVanityModeAutoYDegrees)。
pub fn initialize_setting_vanity_mode_auto_y_degrees() {
    initialize_setting(&VANITY_MODE_AUTO_Y_DEGREES);
}

/// 原典アドレス 0x00ca3930 の初期化関数 (sFirstPersonSkeleton)。
pub fn initialize_setting_first_person_skeleton() {
    initialize_setting(&FIRST_PERSON_SKELETON);
}

/// 原典アドレス 0x00ca3990 の初期化関数 (fFirstPersonZoomMinMult)。
pub fn initialize_setting_first_person_zoom_min_mult() {
    initialize_setting(&FIRST_PERSON_ZOOM_MIN_MULT);
}

/// 原典アドレス 0x00ca39f0 の初期化関数 (fFirstPersonZoomMaxMult)。
pub fn initialize_setting_first_person_zoom_max_mult() {
    initialize_setting(&FIRST_PERSON_ZOOM_MAX_MULT);
}

/// 原典アドレス 0x00ca3a50 の初期化関数 (fFirstPersonHandFollowMult)。
pub fn initialize_setting_first_person_hand_follow_mult() {
    initialize_setting(&FIRST_PERSON_HAND_FOLLOW_MULT);
}

/// 原典アドレス 0x00ca3ab0 の初期化関数 (fFirstPersonHandChaseSeconds)。
pub fn initialize_setting_first_person_hand_chase_seconds() {
    initialize_setting(&FIRST_PERSON_HAND_CHASE_SECONDS);
}

/// 原典アドレス 0x00ca3b10 の初期化関数 (fFirstPersonHandChaseSecondsAttack)。
pub fn initialize_setting_first_person_hand_chase_seconds_attack() {
    initialize_setting(&FIRST_PERSON_HAND_CHASE_SECONDS_ATTACK);
}

/// 原典アドレス 0x00ca3b70 の初期化関数 (fFirstPersonCameraMult)。
pub fn initialize_setting_first_person_camera_mult() {
    initialize_setting(&FIRST_PERSON_CAMERA_MULT);
}

/// 原典アドレス 0x00ca3bd0 の初期化関数 (fChase3rdPersonVanityXYMult)。
pub fn initialize_setting_chase_3rd_person_vanity_xy_mult() {
    initialize_setting(&CHASE_3RD_PERSON_VANITY_XY_MULT);
}

/// 原典アドレス 0x00ca3c30 の初期化関数 (fChase3rdPersonZUnitsPerSecond)。
pub fn initialize_setting_chase_3rd_person_z_units_per_second() {
    initialize_setting(&CHASE_3RD_PERSON_Z_UNITS_PER_SECOND);
}

/// 原典アドレス 0x00ca3c90 の初期化関数 (iInventoryMenuIdleDelay)。
pub fn initialize_setting_inventory_menu_idle_delay() {
    initialize_setting(&INVENTORY_MENU_IDLE_DELAY);
}

/// 原典アドレス 0x00ca3cf0 の初期化関数 (fCharacterDefaultTurningSpeed)。
pub fn initialize_setting_character_default_turning_speed() {
    initialize_setting(&CHARACTER_DEFAULT_TURNING_SPEED);
}

/// 原典アドレス 0x00ca3d50 の初期化関数 (fPCTurnAnimDeltaThreshold)。
pub fn initialize_setting_pc_turn_anim_delta_threshold() {
    initialize_setting(&PC_TURN_ANIM_DELTA_THRESHOLD);
}

/// 原典アドレス 0x00ca3db0 の初期化関数 (fPCTurnAnimMinTime)。
pub fn initialize_setting_pc_turn_anim_min_time() {
    initialize_setting(&PC_TURN_ANIM_MIN_TIME);
}

/// 原典アドレス 0x00ca3e10 の初期化関数 (fActorTurnAnimMinTime)。
pub fn initialize_setting_actor_turn_anim_min_time() {
    initialize_setting(&ACTOR_TURN_ANIM_MIN_TIME);
}

/// 原典アドレス 0x00ca3e70 の初期化関数 (iActorTurnDegree)。
pub fn initialize_setting_actor_turn_degree() {
    initialize_setting(&ACTOR_TURN_DEGREE);
}

/// 原典アドレス 0x00ca3ed0 の初期化関数 (iActorKeepTurnDegree)。
pub fn initialize_setting_actor_keep_turn_degree() {
    initialize_setting(&ACTOR_KEEP_TURN_DEGREE);
}

/// 原典アドレス 0x00ca3f30 の初期化関数 (iActorTorsoMaxRotation)。
pub fn initialize_setting_actor_torso_max_rotation() {
    initialize_setting(&ACTOR_TORSO_MAX_ROTATION);
}

/// 原典アドレス 0x00ca3f90 の初期化関数 (fOverShoulderStartBlendDist)。
pub fn initialize_setting_over_shoulder_start_blend_dist() {
    initialize_setting(&OVER_SHOULDER_START_BLEND_DIST);
}

/// 原典アドレス 0x00ca3ff0 の初期化関数 (fOverShoulderPosX)。
pub fn initialize_setting_over_shoulder_pos_x() {
    initialize_setting(&OVER_SHOULDER_POS_X);
}

/// 原典アドレス 0x00ca4050 の初期化関数 (fOverShoulderPosZ)。
pub fn initialize_setting_over_shoulder_pos_z() {
    initialize_setting(&OVER_SHOULDER_POS_Z);
}

/// 原典アドレス 0x00ca40b0 の初期化関数 (fOverShoulderRotMult)。
pub fn initialize_setting_over_shoulder_rot_mult() {
    initialize_setting(&OVER_SHOULDER_ROT_MULT);
}

/// 原典アドレス 0x00ca4110 の初期化関数 (fOverShoulderOffsetPointZoomingX)。
pub fn initialize_setting_over_shoulder_offset_point_zooming_x() {
    initialize_setting(&OVER_SHOULDER_OFFSET_POINT_ZOOMING_X);
}

/// 原典アドレス 0x00ca4170 の初期化関数 (fOverShoulderOffsetPointZoomingY)。
pub fn initialize_setting_over_shoulder_offset_point_zooming_y() {
    initialize_setting(&OVER_SHOULDER_OFFSET_POINT_ZOOMING_Y);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、8 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca41d0 の初期化関数 (fOverShoulderOffsetPointZoomingZ)。
pub fn initialize_setting_over_shoulder_offset_point_zooming_z() {
    initialize_setting(&OVER_SHOULDER_OFFSET_POINT_ZOOMING_Z);
}

/// 原典アドレス 0x00ca4230 の初期化関数 (fOverShoulderOffsetPointX)。
pub fn initialize_setting_over_shoulder_offset_point_x() {
    initialize_setting(&OVER_SHOULDER_OFFSET_POINT_X);
}

/// 原典アドレス 0x00ca4290 の初期化関数 (fOverShoulderOffsetPointY)。
pub fn initialize_setting_over_shoulder_offset_point_y() {
    initialize_setting(&OVER_SHOULDER_OFFSET_POINT_Y);
}

/// 原典アドレス 0x00ca42f0 の初期化関数 (fOverShoulderOffsetPointZ)。
pub fn initialize_setting_over_shoulder_offset_point_z() {
    initialize_setting(&OVER_SHOULDER_OFFSET_POINT_Z);
}

/// 原典アドレス 0x00ca4350 の初期化関数 (fMountedMaxLookingDown)。
pub fn initialize_setting_mounted_max_looking_down() {
    initialize_setting(&MOUNTED_MAX_LOOKING_DOWN);
}

/// 原典アドレス 0x00ca43b0 の初期化関数 (fSittingMaxLookingDown)。
pub fn initialize_setting_sitting_max_looking_down() {
    initialize_setting(&SITTING_MAX_LOOKING_DOWN);
}

/// 原典アドレス 0x00ca4410 の初期化関数 (iLowResponsiblityLevel)。
pub fn initialize_setting_low_responsiblity_level() {
    initialize_setting(&LOW_RESPONSIBLITY_LEVEL);
}

/// 原典アドレス 0x00ca4470 の初期化関数 (iMediumResponsiblityLevel)。
pub fn initialize_setting_medium_responsiblity_level() {
    initialize_setting(&MEDIUM_RESPONSIBLITY_LEVEL);
}

/// 原典アドレス 0x00ca44d0 の初期化関数 (iHighResponsibility)。
pub fn initialize_setting_high_responsibility() {
    initialize_setting(&HIGH_RESPONSIBILITY);
}

/// 原典アドレス 0x00ca4530 の初期化関数 (fDistanceExteriorReactCombat)。
pub fn initialize_setting_distance_exterior_react_combat() {
    initialize_setting(&DISTANCE_EXTERIOR_REACT_COMBAT);
}

/// 原典アドレス 0x00ca4590 の初期化関数 (fDistanceInteriorReactCombat)。
pub fn initialize_setting_distance_interior_react_combat() {
    initialize_setting(&DISTANCE_INTERIOR_REACT_COMBAT);
}

/// 原典アドレス 0x00ca45f0 の初期化関数 (fFleeIsSafeTimer)。
pub fn initialize_setting_flee_is_safe_timer() {
    initialize_setting(&FLEE_IS_SAFE_TIMER);
}

/// 原典アドレス 0x00ca4650 の初期化関数 (fBowHoldTimer)。
pub fn initialize_setting_bow_hold_timer() {
    initialize_setting(&BOW_HOLD_TIMER);
}

/// 原典アドレス 0x00ca46b0 の初期化関数 (fCombatRoundAmount)。
pub fn initialize_setting_combat_round_amount() {
    initialize_setting(&COMBAT_ROUND_AMOUNT);
}

/// 原典アドレス 0x00ca4710 の初期化関数 (iCurrentTargetBonus)。
pub fn initialize_setting_current_target_bonus() {
    initialize_setting(&CURRENT_TARGET_BONUS);
}

/// 原典アドレス 0x00ca4770 の初期化関数 (fRemoteCombatMissedAttack)。
pub fn initialize_setting_remote_combat_missed_attack() {
    initialize_setting(&REMOTE_COMBAT_MISSED_ATTACK);
}

/// 原典アドレス 0x00ca47d0 の初期化関数 (fDyingTimer)。
pub fn initialize_setting_dying_timer() {
    initialize_setting(&DYING_TIMER);
}

/// 原典アドレス 0x00ca4830 の初期化関数 (fReEquipArmorTime)。
pub fn initialize_setting_re_equip_armor_time() {
    initialize_setting(&RE_EQUIP_ARMOR_TIME);
}

/// 原典アドレス 0x00ca4890 の初期化関数 (fPlayerDeathReloadTime)。
pub fn initialize_setting_player_death_reload_time() {
    initialize_setting(&PLAYER_DEATH_RELOAD_TIME);
}

/// 原典アドレス 0x00ca48f0 の初期化関数 (fPlayerWeaponReloadTimer)。
pub fn initialize_setting_player_weapon_reload_timer() {
    initialize_setting(&PLAYER_WEAPON_RELOAD_TIMER);
}

/// 原典アドレス 0x00ca4950 の初期化関数 (fPlayerPipBoyLightTimer)。
pub fn initialize_setting_player_pip_boy_light_timer() {
    initialize_setting(&PLAYER_PIP_BOY_LIGHT_TIMER);
}

/// 原典アドレス 0x00ca49b0 の初期化関数 (fObjectWeightPickupDetectionMult)。
pub fn initialize_setting_object_weight_pickup_detection_mult() {
    initialize_setting(&OBJECT_WEIGHT_PICKUP_DETECTION_MULT);
}

/// 原典アドレス 0x00ca4a10 の初期化関数 (fSpellCastingDetectionMod)。
pub fn initialize_setting_spell_casting_detection_mod() {
    initialize_setting(&SPELL_CASTING_DETECTION_MOD);
}

/// 原典アドレス 0x00ca4a70 の初期化関数 (fSpellCastingDetectionHitActorMod)。
pub fn initialize_setting_spell_casting_detection_hit_actor_mod() {
    initialize_setting(&SPELL_CASTING_DETECTION_HIT_ACTOR_MOD);
}

/// 原典アドレス 0x00ca4ad0 の初期化関数 (fDetectionActionTimer)。
pub fn initialize_setting_detection_action_timer() {
    initialize_setting(&DETECTION_ACTION_TIMER);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、9 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca4b30 の初期化関数 (fCheckDeadBodyTimer)。
pub fn initialize_setting_check_dead_body_timer() {
    initialize_setting(&CHECK_DEAD_BODY_TIMER);
}

/// 原典アドレス 0x00ca4b90 の初期化関数 (fAIIdleAnimationDistance)。
pub fn initialize_setting_ai_idle_animation_distance() {
    initialize_setting(&AI_IDLE_ANIMATION_DISTANCE);
}

/// 原典アドレス 0x00ca4bf0 の初期化関数 (fAIUseWeaponDistance)。
pub fn initialize_setting_ai_use_weapon_distance() {
    initialize_setting(&AI_USE_WEAPON_DISTANCE);
}

/// 原典アドレス 0x00ca4c50 の初期化関数 (iAINumberActorsComplexScene)。
pub fn initialize_setting_ai_number_actors_complex_scene() {
    initialize_setting(&AI_NUMBER_ACTORS_COMPLEX_SCENE);
}

/// 原典アドレス 0x00ca4cb0 の初期化関数 (fShaderShadowUpdateDistance)。
pub fn initialize_setting_shader_shadow_update_distance() {
    initialize_setting(&SHADER_SHADOW_UPDATE_DISTANCE);
}

/// 原典アドレス 0x00ca4d10 の初期化関数 (fSortActorDistanceListTimer)。
pub fn initialize_setting_sort_actor_distance_list_timer() {
    initialize_setting(&SORT_ACTOR_DISTANCE_LIST_TIMER);
}

/// 原典アドレス 0x00ca4d70 の初期化関数 (iDispKaramMax)。
pub fn initialize_setting_disp_karam_max() {
    initialize_setting(&DISP_KARAM_MAX);
}

/// 原典アドレス 0x00ca4dd0 の初期化関数 (iStealWarnings)。
pub fn initialize_setting_steal_warnings() {
    initialize_setting(&STEAL_WARNINGS);
}

/// 原典アドレス 0x00ca4e30 の初期化関数 (iPickPocketWarnings)。
pub fn initialize_setting_pick_pocket_warnings() {
    initialize_setting(&PICK_POCKET_WARNINGS);
}

/// 原典アドレス 0x00ca4e90 の初期化関数 (iGuardWarnings)。
pub fn initialize_setting_guard_warnings() {
    initialize_setting(&GUARD_WARNINGS);
}

/// 原典アドレス 0x00ca4ef0 の初期化関数 (fWarningTimer)。
pub fn initialize_setting_warning_timer() {
    initialize_setting(&WARNING_TIMER);
}

/// 原典アドレス 0x00ca4f50 の初期化関数 (fTakeBackTimerSetting)。
pub fn initialize_setting_take_back_timer_setting() {
    initialize_setting(&TAKE_BACK_TIMER_SETTING);
}

/// 原典アドレス 0x00ca4fb0 の初期化関数 (iCoolDownTimerSetting)。
pub fn initialize_setting_cool_down_timer_setting() {
    initialize_setting(&COOL_DOWN_TIMER_SETTING);
}

/// 原典アドレス 0x00ca5010 の初期化関数 (fPerceptionMult)。
pub fn initialize_setting_perception_mult() {
    initialize_setting(&PERCEPTION_MULT);
}

/// 原典アドレス 0x00ca5070 の初期化関数 (fGuardPackageAttackRadiusMult)。
pub fn initialize_setting_guard_package_attack_radius_mult() {
    initialize_setting(&GUARD_PACKAGE_ATTACK_RADIUS_MULT);
}

/// 原典アドレス 0x00ca50d0 の初期化関数 (fAmbushOverRideRadiusforPlayerDetection)。
pub fn initialize_setting_ambush_over_ride_radius_for_player_detection() {
    initialize_setting(&AMBUSH_OVER_RIDE_RADIUS_FOR_PLAYER_DETECTION);
}

/// 原典アドレス 0x00ca5130 の初期化関数 (fSandBoxSearchRadius)。
pub fn initialize_setting_sand_box_search_radius() {
    initialize_setting(&SAND_BOX_SEARCH_RADIUS);
}

/// 原典アドレス 0x00ca5190 の初期化関数 (fSandBoxExtraDialogueRange)。
pub fn initialize_setting_sand_box_extra_dialogue_range() {
    initialize_setting(&SAND_BOX_EXTRA_DIALOGUE_RANGE);
}

/// 原典アドレス 0x00ca51f0 の初期化関数 (iSandBoxPreventRepeatedActionTime)。
pub fn initialize_setting_sand_box_prevent_repeated_action_time() {
    initialize_setting(&SAND_BOX_PREVENT_REPEATED_ACTION_TIME);
}

/// 原典アドレス 0x00ca5250 の初期化関数 (iMinSandboxRescanSeconds)。
pub fn initialize_setting_min_sandbox_rescan_seconds() {
    initialize_setting(&MIN_SANDBOX_RESCAN_SECONDS);
}

/// 原典アドレス 0x00ca52b0 の初期化関数 (iMaxSandboxRescanSeconds)。
pub fn initialize_setting_max_sandbox_rescan_seconds() {
    initialize_setting(&MAX_SANDBOX_RESCAN_SECONDS);
}

/// 原典アドレス 0x00ca5310 の初期化関数 (fSandboxSleepStartMin)。
pub fn initialize_setting_sandbox_sleep_start_min() {
    initialize_setting(&SANDBOX_SLEEP_START_MIN);
}

/// 原典アドレス 0x00ca5370 の初期化関数 (fSandboxSleepStartMax)。
pub fn initialize_setting_sandbox_sleep_start_max() {
    initialize_setting(&SANDBOX_SLEEP_START_MAX);
}

/// 原典アドレス 0x00ca53d0 の初期化関数 (fSandboxSleepDurationMin)。
pub fn initialize_setting_sandbox_sleep_duration_min() {
    initialize_setting(&SANDBOX_SLEEP_DURATION_MIN);
}

/// 原典アドレス 0x00ca5430 の初期化関数 (fSandboxSleepDurationMax)。
pub fn initialize_setting_sandbox_sleep_duration_max() {
    initialize_setting(&SANDBOX_SLEEP_DURATION_MAX);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、10 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca5490 の初期化関数 (fSandboxBreakfastMin)。
pub fn initialize_setting_sandbox_breakfast_min() {
    initialize_setting(&SANDBOX_BREAKFAST_MIN);
}

/// 原典アドレス 0x00ca54f0 の初期化関数 (fSandboxBreakfastMax)。
pub fn initialize_setting_sandbox_breakfast_max() {
    initialize_setting(&SANDBOX_BREAKFAST_MAX);
}

/// 原典アドレス 0x00ca5550 の初期化関数 (fSandboxLunchMin)。
pub fn initialize_setting_sandbox_lunch_min() {
    initialize_setting(&SANDBOX_LUNCH_MIN);
}

/// 原典アドレス 0x00ca55b0 の初期化関数 (fSandboxLunchMax)。
pub fn initialize_setting_sandbox_lunch_max() {
    initialize_setting(&SANDBOX_LUNCH_MAX);
}

/// 原典アドレス 0x00ca5610 の初期化関数 (fSandboxDinnerMin)。
pub fn initialize_setting_sandbox_dinner_min() {
    initialize_setting(&SANDBOX_DINNER_MIN);
}

/// 原典アドレス 0x00ca5670 の初期化関数 (fSandboxDinnerMax)。
pub fn initialize_setting_sandbox_dinner_max() {
    initialize_setting(&SANDBOX_DINNER_MAX);
}

/// 原典アドレス 0x00ca56d0 の初期化関数 (fSandboxMealDurationMin)。
pub fn initialize_setting_sandbox_meal_duration_min() {
    initialize_setting(&SANDBOX_MEAL_DURATION_MIN);
}

/// 原典アドレス 0x00ca5730 の初期化関数 (fSandboxMealDurationMax)。
pub fn initialize_setting_sandbox_meal_duration_max() {
    initialize_setting(&SANDBOX_MEAL_DURATION_MAX);
}

/// 原典アドレス 0x00ca5790 の初期化関数 (fSandboxDurationBase)。
pub fn initialize_setting_sandbox_duration_base() {
    initialize_setting(&SANDBOX_DURATION_BASE);
}

/// 原典アドレス 0x00ca57f0 の初期化関数 (fSandboxDurationMultFurniture)。
pub fn initialize_setting_sandbox_duration_mult_furniture() {
    initialize_setting(&SANDBOX_DURATION_MULT_FURNITURE);
}

/// 原典アドレス 0x00ca5850 の初期化関数 (fSandboxDurationMultIdleMarker)。
pub fn initialize_setting_sandbox_duration_mult_idle_marker() {
    initialize_setting(&SANDBOX_DURATION_MULT_IDLE_MARKER);
}

/// 原典アドレス 0x00ca58b0 の初期化関数 (fSandboxDurationMultEating)。
pub fn initialize_setting_sandbox_duration_mult_eating() {
    initialize_setting(&SANDBOX_DURATION_MULT_EATING);
}

/// 原典アドレス 0x00ca5910 の初期化関数 (fSandboxDurationMultWandering)。
pub fn initialize_setting_sandbox_duration_mult_wandering() {
    initialize_setting(&SANDBOX_DURATION_MULT_WANDERING);
}

/// 原典アドレス 0x00ca5970 の初期化関数 (fSandboxEnergyMult)。
pub fn initialize_setting_sandbox_energy_mult() {
    initialize_setting(&SANDBOX_ENERGY_MULT);
}

/// 原典アドレス 0x00ca59d0 の初期化関数 (fSandboxEnergyMultFurniture)。
pub fn initialize_setting_sandbox_energy_mult_furniture() {
    initialize_setting(&SANDBOX_ENERGY_MULT_FURNITURE);
}

/// 原典アドレス 0x00ca5a30 の初期化関数 (fSandboxEnergyMultIdleMarker)。
pub fn initialize_setting_sandbox_energy_mult_idle_marker() {
    initialize_setting(&SANDBOX_ENERGY_MULT_IDLE_MARKER);
}

/// 原典アドレス 0x00ca5a90 の初期化関数 (fSandboxEnergyMultEating)。
pub fn initialize_setting_sandbox_energy_mult_eating() {
    initialize_setting(&SANDBOX_ENERGY_MULT_EATING);
}

/// 原典アドレス 0x00ca5af0 の初期化関数 (fSandboxEnergyMultWandering)。
pub fn initialize_setting_sandbox_energy_mult_wandering() {
    initialize_setting(&SANDBOX_ENERGY_MULT_WANDERING);
}

/// 原典アドレス 0x00ca5b50 の初期化関数 (fSandboxDurationRangeMult)。
pub fn initialize_setting_sandbox_duration_range_mult() {
    initialize_setting(&SANDBOX_DURATION_RANGE_MULT);
}

/// 原典アドレス 0x00ca5bb0 の初期化関数 (fRadiationResistanceAvoidLevel)。
pub fn initialize_setting_radiation_resistance_avoid_level() {
    initialize_setting(&RADIATION_RESISTANCE_AVOID_LEVEL);
}

/// 原典アドレス 0x00ca5c10 の初期化関数 (iSkillPointsTagSkillMult)。
pub fn initialize_setting_skill_points_tag_skill_mult() {
    initialize_setting(&SKILL_POINTS_TAG_SKILL_MULT);
}

/// 原典アドレス 0x00ca5c70 の初期化関数 (fKarmaModKillingEvilActor)。
pub fn initialize_setting_karma_mod_killing_evil_actor() {
    initialize_setting(&KARMA_MOD_KILLING_EVIL_ACTOR);
}

/// 原典アドレス 0x00ca5cd0 の初期化関数 (fKarmaModMurderingNonEvilNPC)。
pub fn initialize_setting_karma_mod_murdering_non_evil_npc() {
    initialize_setting(&KARMA_MOD_MURDERING_NON_EVIL_NPC);
}

/// 原典アドレス 0x00ca5d30 の初期化関数 (fKarmaModMurderingNonEvilCreature)。
pub fn initialize_setting_karma_mod_murdering_non_evil_creature() {
    initialize_setting(&KARMA_MOD_MURDERING_NON_EVIL_CREATURE);
}

/// 原典アドレス 0x00ca5d90 の初期化関数 (fKarmaModStealing)。
pub fn initialize_setting_karma_mod_stealing() {
    initialize_setting(&KARMA_MOD_STEALING);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、11 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca5df0 の初期化関数 (iKarmaMin)。
pub fn initialize_setting_karma_min() {
    initialize_setting(&KARMA_MIN);
}

/// 原典アドレス 0x00ca5e50 の初期化関数 (iKarmaMax)。
pub fn initialize_setting_karma_max() {
    initialize_setting(&KARMA_MAX);
}

/// 原典アドレス 0x00ca5eb0 の初期化関数 (fFollowWalkMaxSpeedupMultiplier)。
pub fn initialize_setting_follow_walk_max_speedup_multiplier() {
    initialize_setting(&FOLLOW_WALK_MAX_SPEEDUP_MULTIPLIER);
}

/// 原典アドレス 0x00ca5f10 の初期化関数 (fFollowWalkMinSlowdownMultiplier)。
pub fn initialize_setting_follow_walk_min_slowdown_multiplier() {
    initialize_setting(&FOLLOW_WALK_MIN_SLOWDOWN_MULTIPLIER);
}

/// 原典アドレス 0x00ca5f70 の初期化関数 (fFollowRunMaxSpeedupMultiplier)。
pub fn initialize_setting_follow_run_max_speedup_multiplier() {
    initialize_setting(&FOLLOW_RUN_MAX_SPEEDUP_MULTIPLIER);
}

/// 原典アドレス 0x00ca5fd0 の初期化関数 (fFollowRunMinSlowdownMultiplier)。
pub fn initialize_setting_follow_run_min_slowdown_multiplier() {
    initialize_setting(&FOLLOW_RUN_MIN_SLOWDOWN_MULTIPLIER);
}

/// 原典アドレス 0x00ca6030 の初期化関数 (fFollowSlowdownZoneWidth)。
pub fn initialize_setting_follow_slowdown_zone_width() {
    initialize_setting(&FOLLOW_SLOWDOWN_ZONE_WIDTH);
}

/// 原典アドレス 0x00ca6090 の初期化関数 (fFollowStopZoneMinMult)。
pub fn initialize_setting_follow_stop_zone_min_mult() {
    initialize_setting(&FOLLOW_STOP_ZONE_MIN_MULT);
}

/// 原典アドレス 0x00ca60f0 の初期化関数 (fFollowWalkZoneMult)。
pub fn initialize_setting_follow_walk_zone_mult() {
    initialize_setting(&FOLLOW_WALK_ZONE_MULT);
}

/// 原典アドレス 0x00ca6150 の初期化関数 (fFollowMatchSpeedZoneWidth)。
pub fn initialize_setting_follow_match_speed_zone_width() {
    initialize_setting(&FOLLOW_MATCH_SPEED_ZONE_WIDTH);
}

/// 原典アドレス 0x00ca61b0 の初期化関数 (fFollowExtraCatchUpSpeedMult)。
pub fn initialize_setting_follow_extra_catch_up_speed_mult() {
    initialize_setting(&FOLLOW_EXTRA_CATCH_UP_SPEED_MULT);
}

/// 原典アドレス 0x00ca6210 の初期化関数 (fFollowSpaceBetweenFollowers)。
pub fn initialize_setting_follow_space_between_followers() {
    initialize_setting(&FOLLOW_SPACE_BETWEEN_FOLLOWERS);
}

/// 原典アドレス 0x00ca6270 の初期化関数 (fRadiationAvoidThreshold)。
pub fn initialize_setting_radiation_avoid_threshold() {
    initialize_setting(&RADIATION_AVOID_THRESHOLD);
}

/// 原典アドレス 0x00ca62d0 の初期化関数 (fDetectionLargeActorThreshold)。
pub fn initialize_setting_detection_large_actor_threshold() {
    initialize_setting(&DETECTION_LARGE_ACTOR_THRESHOLD);
}

/// 原典アドレス 0x00ca6330 の初期化関数 (fDetectionLargeActorSizeMult)。
pub fn initialize_setting_detection_large_actor_size_mult() {
    initialize_setting(&DETECTION_LARGE_ACTOR_SIZE_MULT);
}

/// 原典アドレス 0x00ca6390 の初期化関数 (fAVDHealthEnduranceMult)。
pub fn initialize_setting_avd_health_endurance_mult() {
    initialize_setting(&AVD_HEALTH_ENDURANCE_MULT);
}

/// 原典アドレス 0x00ca63f0 の初期化関数 (fAVDHealthEnduranceOffset)。
pub fn initialize_setting_avd_health_endurance_offset() {
    initialize_setting(&AVD_HEALTH_ENDURANCE_OFFSET);
}

/// 原典アドレス 0x00ca6450 の初期化関数 (fAVDHealthLevelMult)。
pub fn initialize_setting_avd_health_level_mult() {
    initialize_setting(&AVD_HEALTH_LEVEL_MULT);
}

/// 原典アドレス 0x00ca64b0 の初期化関数 (fAVDNPCHealthEnduranceMult)。
pub fn initialize_setting_avd_npc_health_endurance_mult() {
    initialize_setting(&AVD_NPC_HEALTH_ENDURANCE_MULT);
}

/// 原典アドレス 0x00ca6510 の初期化関数 (fAVDNPCHealthEnduranceOffset)。
pub fn initialize_setting_avd_npc_health_endurance_offset() {
    initialize_setting(&AVD_NPC_HEALTH_ENDURANCE_OFFSET);
}

/// 原典アドレス 0x00ca6570 の初期化関数 (fAVDNPCHealthLevelMult)。
pub fn initialize_setting_avd_npc_health_level_mult() {
    initialize_setting(&AVD_NPC_HEALTH_LEVEL_MULT);
}

/// 原典アドレス 0x00ca65d0 の初期化関数 (fAVDActionPointsMult)。
pub fn initialize_setting_avd_action_points_mult() {
    initialize_setting(&AVD_ACTION_POINTS_MULT);
}

/// 原典アドレス 0x00ca6630 の初期化関数 (fAVDActionPointsBase)。
pub fn initialize_setting_avd_action_points_base() {
    initialize_setting(&AVD_ACTION_POINTS_BASE);
}

/// 原典アドレス 0x00ca6690 の初期化関数 (fAVDCarryWeightMult)。
pub fn initialize_setting_avd_carry_weight_mult() {
    initialize_setting(&AVD_CARRY_WEIGHT_MULT);
}

/// 原典アドレス 0x00ca66f0 の初期化関数 (fAVDCarryWeightsBase)。
pub fn initialize_setting_avd_carry_weights_base() {
    initialize_setting(&AVD_CARRY_WEIGHTS_BASE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、12 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca6750 の初期化関数 (fAVDDefaultBodyPartCondition)。
pub fn initialize_setting_avd_default_body_part_condition() {
    initialize_setting(&AVD_DEFAULT_BODY_PART_CONDITION);
}

/// 原典アドレス 0x00ca67b0 の初期化関数 (fAVDHealRateEndurance6Bonus)。
pub fn initialize_setting_avd_heal_rate_endurance_6_bonus() {
    initialize_setting(&AVD_HEAL_RATE_ENDURANCE_6_BONUS);
}

/// 原典アドレス 0x00ca6810 の初期化関数 (fAVDHealRateEndurance7Bonus)。
pub fn initialize_setting_avd_heal_rate_endurance_7_bonus() {
    initialize_setting(&AVD_HEAL_RATE_ENDURANCE_7_BONUS);
}

/// 原典アドレス 0x00ca6870 の初期化関数 (fAVDHealRateEndurance8Bonus)。
pub fn initialize_setting_avd_heal_rate_endurance_8_bonus() {
    initialize_setting(&AVD_HEAL_RATE_ENDURANCE_8_BONUS);
}

/// 原典アドレス 0x00ca68d0 の初期化関数 (fAVDHealRateEndurance9Bonus)。
pub fn initialize_setting_avd_heal_rate_endurance_9_bonus() {
    initialize_setting(&AVD_HEAL_RATE_ENDURANCE_9_BONUS);
}

/// 原典アドレス 0x00ca6930 の初期化関数 (fAVDHealRateEndurance10Bonus)。
pub fn initialize_setting_avd_heal_rate_endurance_10_bonus() {
    initialize_setting(&AVD_HEAL_RATE_ENDURANCE_10_BONUS);
}

/// 原典アドレス 0x00ca6990 の初期化関数 (fAVDCritLuckBase)。
pub fn initialize_setting_avd_crit_luck_base() {
    initialize_setting(&AVD_CRIT_LUCK_BASE);
}

/// 原典アドレス 0x00ca69f0 の初期化関数 (fAVDCritLuckMult)。
pub fn initialize_setting_avd_crit_luck_mult() {
    initialize_setting(&AVD_CRIT_LUCK_MULT);
}

/// 原典アドレス 0x00ca6a50 の初期化関数 (fAVDMeleeDamageStrengthOffset)。
pub fn initialize_setting_avd_melee_damage_strength_offset() {
    initialize_setting(&AVD_MELEE_DAMAGE_STRENGTH_OFFSET);
}

/// 原典アドレス 0x00ca6ab0 の初期化関数 (fAVDMeleeDamageStrengthMult)。
pub fn initialize_setting_avd_melee_damage_strength_mult() {
    initialize_setting(&AVD_MELEE_DAMAGE_STRENGTH_MULT);
}

/// 原典アドレス 0x00ca6b10 の初期化関数 (fAVDSkillLuckBonusMult)。
pub fn initialize_setting_avd_skill_luck_bonus_mult() {
    initialize_setting(&AVD_SKILL_LUCK_BONUS_MULT);
}

/// 原典アドレス 0x00ca6b70 の初期化関数 (fAVDSkillBarterBase)。
pub fn initialize_setting_avd_skill_barter_base() {
    initialize_setting(&AVD_SKILL_BARTER_BASE);
}

/// 原典アドレス 0x00ca6bd0 の初期化関数 (fAVDSkillBigGunsBase)。
pub fn initialize_setting_avd_skill_big_guns_base() {
    initialize_setting(&AVD_SKILL_BIG_GUNS_BASE);
}

/// 原典アドレス 0x00ca6c30 の初期化関数 (fAVDSkillEnergyWeaponsBase)。
pub fn initialize_setting_avd_skill_energy_weapons_base() {
    initialize_setting(&AVD_SKILL_ENERGY_WEAPONS_BASE);
}

/// 原典アドレス 0x00ca6c90 の初期化関数 (fAVDSkillExplosivesBase)。
pub fn initialize_setting_avd_skill_explosives_base() {
    initialize_setting(&AVD_SKILL_EXPLOSIVES_BASE);
}

/// 原典アドレス 0x00ca6cf0 の初期化関数 (fAVDSkillLockpickBase)。
pub fn initialize_setting_avd_skill_lockpick_base() {
    initialize_setting(&AVD_SKILL_LOCKPICK_BASE);
}

/// 原典アドレス 0x00ca6d50 の初期化関数 (fAVDSkillMedicineBase)。
pub fn initialize_setting_avd_skill_medicine_base() {
    initialize_setting(&AVD_SKILL_MEDICINE_BASE);
}

/// 原典アドレス 0x00ca6db0 の初期化関数 (fAVDSkillMeleeWeaponsBase)。
pub fn initialize_setting_avd_skill_melee_weapons_base() {
    initialize_setting(&AVD_SKILL_MELEE_WEAPONS_BASE);
}

/// 原典アドレス 0x00ca6e10 の初期化関数 (fAVDSkillRepairBase)。
pub fn initialize_setting_avd_skill_repair_base() {
    initialize_setting(&AVD_SKILL_REPAIR_BASE);
}

/// 原典アドレス 0x00ca6e70 の初期化関数 (fAVDSkillScienceBase)。
pub fn initialize_setting_avd_skill_science_base() {
    initialize_setting(&AVD_SKILL_SCIENCE_BASE);
}

/// 原典アドレス 0x00ca6ed0 の初期化関数 (fAVDSkillSmallGunsBase)。
pub fn initialize_setting_avd_skill_small_guns_base() {
    initialize_setting(&AVD_SKILL_SMALL_GUNS_BASE);
}

/// 原典アドレス 0x00ca6f30 の初期化関数 (fAVDSkillSneakBase)。
pub fn initialize_setting_avd_skill_sneak_base() {
    initialize_setting(&AVD_SKILL_SNEAK_BASE);
}

/// 原典アドレス 0x00ca6f90 の初期化関数 (fAVDSkillSpeechBase)。
pub fn initialize_setting_avd_skill_speech_base() {
    initialize_setting(&AVD_SKILL_SPEECH_BASE);
}

/// 原典アドレス 0x00ca6ff0 の初期化関数 (fAVDSkillUnarmedBase)。
pub fn initialize_setting_avd_skill_unarmed_base() {
    initialize_setting(&AVD_SKILL_UNARMED_BASE);
}

/// 原典アドレス 0x00ca7050 の初期化関数 (fAVDSkillPrimaryBonusMult)。
pub fn initialize_setting_avd_skill_primary_bonus_mult() {
    initialize_setting(&AVD_SKILL_PRIMARY_BONUS_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、13 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca70b0 の初期化関数 (fAVDTagSkillBonus)。
pub fn initialize_setting_avd_tag_skill_bonus() {
    initialize_setting(&AVD_TAG_SKILL_BONUS);
}

/// 原典アドレス 0x00ca7110 の初期化関数 (fAVDPoisonResistEnduranceMult)。
pub fn initialize_setting_avd_poison_resist_endurance_mult() {
    initialize_setting(&AVD_POISON_RESIST_ENDURANCE_MULT);
}

/// 原典アドレス 0x00ca7170 の初期化関数 (fAVDPoisonResistEnduranceOffset)。
pub fn initialize_setting_avd_poison_resist_endurance_offset() {
    initialize_setting(&AVD_POISON_RESIST_ENDURANCE_OFFSET);
}

/// 原典アドレス 0x00ca71d0 の初期化関数 (fAVDRadResistEnduranceMult)。
pub fn initialize_setting_avd_rad_resist_endurance_mult() {
    initialize_setting(&AVD_RAD_RESIST_ENDURANCE_MULT);
}

/// 原典アドレス 0x00ca7230 の初期化関数 (fAVDRadResistEnduranceOffset)。
pub fn initialize_setting_avd_rad_resist_endurance_offset() {
    initialize_setting(&AVD_RAD_RESIST_ENDURANCE_OFFSET);
}

/// 原典アドレス 0x00ca7290 の初期化関数 (fAVDUnarmedDamageMult)。
pub fn initialize_setting_avd_unarmed_damage_mult() {
    initialize_setting(&AVD_UNARMED_DAMAGE_MULT);
}

/// 原典アドレス 0x00ca72f0 の初期化関数 (fAVDUnarmedDamageBase)。
pub fn initialize_setting_avd_unarmed_damage_base() {
    initialize_setting(&AVD_UNARMED_DAMAGE_BASE);
}

/// 原典アドレス 0x00ca7500 の初期化関数 (fAIMeleeWeaponMult)。
pub fn initialize_setting_ai_melee_weapon_mult() {
    initialize_setting(&AI_MELEE_WEAPON_MULT);
}

/// 原典アドレス 0x00ca7560 の初期化関数 (fAIMeleeArmorMult)。
pub fn initialize_setting_ai_melee_armor_mult() {
    initialize_setting(&AI_MELEE_ARMOR_MULT);
}

/// 原典アドレス 0x00ca75c0 の初期化関数 (fAIMeleeHandMult)。
pub fn initialize_setting_ai_melee_hand_mult() {
    initialize_setting(&AI_MELEE_HAND_MULT);
}

/// 原典アドレス 0x00ca7620 の初期化関数 (fAIRangedWeaponMult)。
pub fn initialize_setting_ai_ranged_weapon_mult() {
    initialize_setting(&AI_RANGED_WEAPON_MULT);
}

/// 原典アドレス 0x00ca7680 の初期化関数 (fAIMagicSpellMult)。
pub fn initialize_setting_ai_magic_spell_mult() {
    initialize_setting(&AI_MAGIC_SPELL_MULT);
}

/// 原典アドレス 0x00ca76e0 の初期化関数 (fAIRangMagicSpellMult)。
pub fn initialize_setting_ai_rang_magic_spell_mult() {
    initialize_setting(&AI_RANG_MAGIC_SPELL_MULT);
}

/// 原典アドレス 0x00ca7740 の初期化関数 (fAIFleeHealthMult)。
pub fn initialize_setting_ai_flee_health_mult() {
    initialize_setting(&AI_FLEE_HEALTH_MULT);
}

/// 原典アドレス 0x00ca77a0 の初期化関数 (fAIFleeConfBase)。
pub fn initialize_setting_ai_flee_conf_base() {
    initialize_setting(&AI_FLEE_CONF_BASE);
}

/// 原典アドレス 0x00ca7800 の初期化関数 (fAIFleeConfMult)。
pub fn initialize_setting_ai_flee_conf_mult() {
    initialize_setting(&AI_FLEE_CONF_MULT);
}

/// 原典アドレス 0x00ca7860 の初期化関数 (iAIFleeMaxHitCount)。
pub fn initialize_setting_ai_flee_max_hit_count() {
    initialize_setting(&AI_FLEE_MAX_HIT_COUNT);
}

/// 原典アドレス 0x00ca78c0 の初期化関数 (fAIFleeSuccessTimeout)。
pub fn initialize_setting_ai_flee_success_timeout() {
    initialize_setting(&AI_FLEE_SUCCESS_TIMEOUT);
}

/// 原典アドレス 0x00ca7920 の初期化関数 (fAIDodgeFavorLeftRightMult)。
pub fn initialize_setting_ai_dodge_favor_left_right_mult() {
    initialize_setting(&AI_DODGE_FAVOR_LEFT_RIGHT_MULT);
}

/// 原典アドレス 0x00ca7980 の初期化関数 (fAIDodgeDecisionBase)。
pub fn initialize_setting_ai_dodge_decision_base() {
    initialize_setting(&AI_DODGE_DECISION_BASE);
}

/// 原典アドレス 0x00ca79e0 の初期化関数 (fAIDodgeWalkChance)。
pub fn initialize_setting_ai_dodge_walk_chance() {
    initialize_setting(&AI_DODGE_WALK_CHANCE);
}

/// 原典アドレス 0x00ca7a40 の初期化関数 (fAIDodgeVerticalRangedAttackMult)。
pub fn initialize_setting_ai_dodge_vertical_ranged_attack_mult() {
    initialize_setting(&AI_DODGE_VERTICAL_RANGED_ATTACK_MULT);
}

/// 原典アドレス 0x00ca7aa0 の初期化関数 (fDetectionEventExpireTime)。
pub fn initialize_setting_detection_event_expire_time() {
    initialize_setting(&DETECTION_EVENT_EXPIRE_TIME);
}

/// 原典アドレス 0x00ca7b00 の初期化関数 (fAIFaceTargetAnimationAngle)。
pub fn initialize_setting_ai_face_target_animation_angle() {
    initialize_setting(&AI_FACE_TARGET_ANIMATION_ANGLE);
}

/// 原典アドレス 0x00ca7b60 の初期化関数 (fPlayerTargetCombatDistance)。
pub fn initialize_setting_player_target_combat_distance() {
    initialize_setting(&PLAYER_TARGET_COMBAT_DISTANCE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、14 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca7bc0 の初期化関数 (iCombatTargetPlayerSoftCap)。
pub fn initialize_setting_combat_target_player_soft_cap() {
    initialize_setting(&COMBAT_TARGET_PLAYER_SOFT_CAP);
}

/// 原典アドレス 0x00ca7c20 の初期化関数 (fCombatSplashDamageMinRadius)。
pub fn initialize_setting_combat_splash_damage_min_radius() {
    initialize_setting(&COMBAT_SPLASH_DAMAGE_MIN_RADIUS);
}

/// 原典アドレス 0x00ca7c80 の初期化関数 (fCombatSplashDamageMinDamage)。
pub fn initialize_setting_combat_splash_damage_min_damage() {
    initialize_setting(&COMBAT_SPLASH_DAMAGE_MIN_DAMAGE);
}

/// 原典アドレス 0x00ca7ce0 の初期化関数 (fCombatSplashDamageMaxSpeed)。
pub fn initialize_setting_combat_splash_damage_max_speed() {
    initialize_setting(&COMBAT_SPLASH_DAMAGE_MAX_SPEED);
}

/// 原典アドレス 0x00ca7d40 の初期化関数 (iAvoidHurtingNonTargetsResponsibility)。
pub fn initialize_setting_avoid_hurting_non_targets_responsibility() {
    initialize_setting(&AVOID_HURTING_NON_TARGETS_RESPONSIBILITY);
}

/// 原典アドレス 0x00ca7da0 の初期化関数 (fDangerousProjectileExplosionDamage)。
pub fn initialize_setting_dangerous_projectile_explosion_damage() {
    initialize_setting(&DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE);
}

/// 原典アドレス 0x00ca7e00 の初期化関数 (fDangerousProjectileExplosionRadius)。
pub fn initialize_setting_dangerous_projectile_explosion_radius() {
    initialize_setting(&DANGEROUS_PROJECTILE_EXPLOSION_RADIUS);
}

/// 原典アドレス 0x00ca7e60 の初期化関数 (fDangerousObjectExplosionDamage)。
pub fn initialize_setting_dangerous_object_explosion_damage() {
    initialize_setting(&DANGEROUS_OBJECT_EXPLOSION_DAMAGE);
}

/// 原典アドレス 0x00ca7ec0 の初期化関数 (fDangerousObjectExplosionRadius)。
pub fn initialize_setting_dangerous_object_explosion_radius() {
    initialize_setting(&DANGEROUS_OBJECT_EXPLOSION_RADIUS);
}

/// 原典アドレス 0x00ca7f20 の初期化関数 (fCombatAvoidThreatsChance)。
pub fn initialize_setting_combat_avoid_threats_chance() {
    initialize_setting(&COMBAT_AVOID_THREATS_CHANCE);
}

/// 原典アドレス 0x00ca7f80 の初期化関数 (fExplosiveProjectileBlockedWaitTime)。
pub fn initialize_setting_explosive_projectile_blocked_wait_time() {
    initialize_setting(&EXPLOSIVE_PROJECTILE_BLOCKED_WAIT_TIME);
}

/// 原典アドレス 0x00ca7fe0 の初期化関数 (fExplosiveProjectileBlockedResetTime)。
pub fn initialize_setting_explosive_projectile_blocked_reset_time() {
    initialize_setting(&EXPLOSIVE_PROJECTILE_BLOCKED_RESET_TIME);
}

/// 原典アドレス 0x00ca8040 の初期化関数 (fCombatFindBetterWeaponTime)。
pub fn initialize_setting_combat_find_better_weapon_time() {
    initialize_setting(&COMBAT_FIND_BETTER_WEAPON_TIME);
}

/// 原典アドレス 0x00ca80a0 の初期化関数 (fCombatDisarmedFindBetterWeaponTime)。
pub fn initialize_setting_combat_disarmed_find_better_weapon_time() {
    initialize_setting(&COMBAT_DISARMED_FIND_BETTER_WEAPON_TIME);
}

/// 原典アドレス 0x00ca8100 の初期化関数 (fCombatDisarmedFindBetterWeaponInitialTime)。
pub fn initialize_setting_combat_disarmed_find_better_weapon_initial_time() {
    initialize_setting(&COMBAT_DISARMED_FIND_BETTER_WEAPON_INITIAL_TIME);
}

/// 原典アドレス 0x00ca8160 の初期化関数 (fPickupWeaponMinDPSImprovementPercent)。
pub fn initialize_setting_pickup_weapon_min_dps_improvement_percent() {
    initialize_setting(&PICKUP_WEAPON_MIN_DPS_IMPROVEMENT_PERCENT);
}

/// 原典アドレス 0x00ca81c0 の初期化関数 (fPickupWeaponUnarmedDistanceMin)。
pub fn initialize_setting_pickup_weapon_unarmed_distance_min() {
    initialize_setting(&PICKUP_WEAPON_UNARMED_DISTANCE_MIN);
}

/// 原典アドレス 0x00ca8220 の初期化関数 (fPickupWeaponUnarmedDistanceMax)。
pub fn initialize_setting_pickup_weapon_unarmed_distance_max() {
    initialize_setting(&PICKUP_WEAPON_UNARMED_DISTANCE_MAX);
}

/// 原典アドレス 0x00ca8280 の初期化関数 (fPickupWeaponMeleeDistanceMin)。
pub fn initialize_setting_pickup_weapon_melee_distance_min() {
    initialize_setting(&PICKUP_WEAPON_MELEE_DISTANCE_MIN);
}

/// 原典アドレス 0x00ca82e0 の初期化関数 (fPickupWeaponMeleeDistanceMax)。
pub fn initialize_setting_pickup_weapon_melee_distance_max() {
    initialize_setting(&PICKUP_WEAPON_MELEE_DISTANCE_MAX);
}

/// 原典アドレス 0x00ca8340 の初期化関数 (fPickupWeaponRangedDistanceMin)。
pub fn initialize_setting_pickup_weapon_ranged_distance_min() {
    initialize_setting(&PICKUP_WEAPON_RANGED_DISTANCE_MIN);
}

/// 原典アドレス 0x00ca83a0 の初期化関数 (fPickupWeaponRangedDistanceMax)。
pub fn initialize_setting_pickup_weapon_ranged_distance_max() {
    initialize_setting(&PICKUP_WEAPON_RANGED_DISTANCE_MAX);
}

/// 原典アドレス 0x00ca8400 の初期化関数 (fDisarmedPickupWeaponDistanceMult)。
pub fn initialize_setting_disarmed_pickup_weapon_distance_mult() {
    initialize_setting(&DISARMED_PICKUP_WEAPON_DISTANCE_MULT);
}

/// 原典アドレス 0x00ca8460 の初期化関数 (fPickupWeaponTargetUnreachableDistanceMult)。
pub fn initialize_setting_pickup_weapon_target_unreachable_distance_mult() {
    initialize_setting(&PICKUP_WEAPON_TARGET_UNREACHABLE_DISTANCE_MULT);
}

/// 原典アドレス 0x00ca84c0 の初期化関数 (fPickupWeaponRangedMeleeDPSRatioThreshold)。
pub fn initialize_setting_pickup_weapon_ranged_melee_dps_ratio_threshold() {
    initialize_setting(&PICKUP_WEAPON_RANGED_MELEE_DPS_RATIO_THRESHOLD);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、15 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca8520 の初期化関数 (fPickupWeaponDistanceMinMaxDPSMult)。
pub fn initialize_setting_pickup_weapon_distance_min_max_dps_mult() {
    initialize_setting(&PICKUP_WEAPON_DISTANCE_MIN_MAX_DPS_MULT);
}

/// 原典アドレス 0x00ca8580 の初期化関数 (fPickupWeaponMeleeWeaponDPSMult)。
pub fn initialize_setting_pickup_weapon_melee_weapon_dps_mult() {
    initialize_setting(&PICKUP_WEAPON_MELEE_WEAPON_DPS_MULT);
}

/// 原典アドレス 0x00ca85e0 の初期化関数 (fPickupItemDistanceFudge)。
pub fn initialize_setting_pickup_item_distance_fudge() {
    initialize_setting(&PICKUP_ITEM_DISTANCE_FUDGE);
}

/// 原典アドレス 0x00ca8640 の初期化関数 (fGrenadeHighArcSpeedPercentage)。
pub fn initialize_setting_grenade_high_arc_speed_percentage() {
    initialize_setting(&GRENADE_HIGH_ARC_SPEED_PERCENTAGE);
}

/// 原典アドレス 0x00ca86a0 の初期化関数 (fCoverEvaluationLastSeenExpireTime)。
pub fn initialize_setting_cover_evaluation_last_seen_expire_time() {
    initialize_setting(&COVER_EVALUATION_LAST_SEEN_EXPIRE_TIME);
}

/// 原典アドレス 0x00ca8700 の初期化関数 (fCoverFiredProjectileExpireTime)。
pub fn initialize_setting_cover_fired_projectile_expire_time() {
    initialize_setting(&COVER_FIRED_PROJECTILE_EXPIRE_TIME);
}

/// 原典アドレス 0x00ca8760 の初期化関数 (fCoverWaitReloadClipPercent)。
pub fn initialize_setting_cover_wait_reload_clip_percent() {
    initialize_setting(&COVER_WAIT_RELOAD_CLIP_PERCENT);
}

/// 原典アドレス 0x00ca87c0 の初期化関数 (fCoverFiringReloadClipPercent)。
pub fn initialize_setting_cover_firing_reload_clip_percent() {
    initialize_setting(&COVER_FIRING_RELOAD_CLIP_PERCENT);
}

/// 原典アドレス 0x00ca8820 の初期化関数 (fEmbeddedWeaponSwitchChance)。
pub fn initialize_setting_embedded_weapon_switch_chance() {
    initialize_setting(&EMBEDDED_WEAPON_SWITCH_CHANCE);
}

/// 原典アドレス 0x00ca8880 の初期化関数 (fEmbeddedWeaponSwitchTime)。
pub fn initialize_setting_embedded_weapon_switch_time() {
    initialize_setting(&EMBEDDED_WEAPON_SWITCH_TIME);
}

/// 原典アドレス 0x00ca88e0 の初期化関数 (fMovementTargetAvoidRadiusMult)。
pub fn initialize_setting_movement_target_avoid_radius_mult() {
    initialize_setting(&MOVEMENT_TARGET_AVOID_RADIUS_MULT);
}

/// 原典アドレス 0x00ca8940 の初期化関数 (fMovementTargetAvoidRadius)。
pub fn initialize_setting_movement_target_avoid_radius() {
    initialize_setting(&MOVEMENT_TARGET_AVOID_RADIUS);
}

/// 原典アドレス 0x00ca89a0 の初期化関数 (fMovementTargetAvoidCost)。
pub fn initialize_setting_movement_target_avoid_cost() {
    initialize_setting(&MOVEMENT_TARGET_AVOID_COST);
}

/// 原典アドレス 0x00ca8a00 の初期化関数 (fMovementNearTargetAvoidRadius)。
pub fn initialize_setting_movement_near_target_avoid_radius() {
    initialize_setting(&MOVEMENT_NEAR_TARGET_AVOID_RADIUS);
}

/// 原典アドレス 0x00ca8a60 の初期化関数 (fMovementNearTargetAvoidCost)。
pub fn initialize_setting_movement_near_target_avoid_cost() {
    initialize_setting(&MOVEMENT_NEAR_TARGET_AVOID_COST);
}

/// 原典アドレス 0x00ca8ac0 の初期化関数 (fCombatIronSightsDistance)。
pub fn initialize_setting_combat_iron_sights_distance() {
    initialize_setting(&COMBAT_IRON_SIGHTS_DISTANCE);
}

/// 原典アドレス 0x00ca8b20 の初期化関数 (fCombatIronSightsRangeMult)。
pub fn initialize_setting_combat_iron_sights_range_mult() {
    initialize_setting(&COMBAT_IRON_SIGHTS_RANGE_MULT);
}

/// 原典アドレス 0x00ca8b80 の初期化関数 (fTargetMovedRepathLength)。
pub fn initialize_setting_target_moved_repath_length() {
    initialize_setting(&TARGET_MOVED_REPATH_LENGTH);
}

/// 原典アドレス 0x00ca8be0 の初期化関数 (fTargetMovedCoveredMoveRepathLength)。
pub fn initialize_setting_target_moved_covered_move_repath_length() {
    initialize_setting(&TARGET_MOVED_COVERED_MOVE_REPATH_LENGTH);
}

/// 原典アドレス 0x00ca8c40 の初期化関数 (fTargetMovedRepathLengthLow)。
pub fn initialize_setting_target_moved_repath_length_low() {
    initialize_setting(&TARGET_MOVED_REPATH_LENGTH_LOW);
}

/// 原典アドレス 0x00ca8ca0 の初期化関数 (iBallisticProjectilePathPickSegments)。
pub fn initialize_setting_ballistic_projectile_path_pick_segments() {
    initialize_setting(&BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS);
}

/// 原典アドレス 0x00ca8d00 の初期化関数 (fGrenadeThrowHitFractionThreshold)。
pub fn initialize_setting_grenade_throw_hit_fraction_threshold() {
    initialize_setting(&GRENADE_THROW_HIT_FRACTION_THRESHOLD);
}

/// 原典アドレス 0x00ca8d60 の初期化関数 (fNPCMaxGunWobbleAngle)。
pub fn initialize_setting_npc_max_gun_wobble_angle() {
    initialize_setting(&NPC_MAX_GUN_WOBBLE_ANGLE);
}

/// 原典アドレス 0x00ca8dc0 の初期化関数 (fMeleeMovementRestrictionsUpdateTime)。
pub fn initialize_setting_melee_movement_restrictions_update_time() {
    initialize_setting(&MELEE_MOVEMENT_RESTRICTIONS_UPDATE_TIME);
}

/// 原典アドレス 0x00ca8e20 の初期化関数 (fAutomaticWeaponBurstFireTime)。
pub fn initialize_setting_automatic_weapon_burst_fire_time() {
    initialize_setting(&AUTOMATIC_WEAPON_BURST_FIRE_TIME);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、16 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca8e80 の初期化関数 (fAutomaticWeaponBurstCooldownTime)。
pub fn initialize_setting_automatic_weapon_burst_cooldown_time() {
    initialize_setting(&AUTOMATIC_WEAPON_BURST_COOLDOWN_TIME);
}

/// 原典アドレス 0x00ca8ee0 の初期化関数 (fCombatAbsoluteMaxRangeMult)。
pub fn initialize_setting_combat_absolute_max_range_mult() {
    initialize_setting(&COMBAT_ABSOLUTE_MAX_RANGE_MULT);
}

/// 原典アドレス 0x00ca8f40 の初期化関数 (fCombatCurrentWeaponAbsoluteMaxRangeMult)。
pub fn initialize_setting_combat_current_weapon_absolute_max_range_mult() {
    initialize_setting(&COMBAT_CURRENT_WEAPON_ABSOLUTE_MAX_RANGE_MULT);
}

/// 原典アドレス 0x00ca8fa0 の初期化関数 (fCombatProjectileMaxRangeOptimalMult)。
pub fn initialize_setting_combat_projectile_max_range_optimal_mult() {
    initialize_setting(&COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT);
}

/// 原典アドレス 0x00ca9000 の初期化関数 (fCombatCoverMaxRangeMult)。
pub fn initialize_setting_combat_cover_max_range_mult() {
    initialize_setting(&COMBAT_COVER_MAX_RANGE_MULT);
}

/// 原典アドレス 0x00ca9060 の初期化関数 (fCombatMissileStickDepth)。
pub fn initialize_setting_combat_missile_stick_depth() {
    initialize_setting(&COMBAT_MISSILE_STICK_DEPTH);
}

/// 原典アドレス 0x00ca90c0 の初期化関数 (fCombatMissileImpaleDepth)。
pub fn initialize_setting_combat_missile_impale_depth() {
    initialize_setting(&COMBAT_MISSILE_IMPALE_DEPTH);
}

/// 原典アドレス 0x00ca9120 の初期化関数 (fCombatPathingLookAheadDelta)。
pub fn initialize_setting_combat_pathing_look_ahead_delta() {
    initialize_setting(&COMBAT_PATHING_LOOK_AHEAD_DELTA);
}

/// 原典アドレス 0x00ca9180 の初期化関数 (fCoveredAdvanceMinAdvanceDistanceMin)。
pub fn initialize_setting_covered_advance_min_advance_distance_min() {
    initialize_setting(&COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MIN);
}

/// 原典アドレス 0x00ca91e0 の初期化関数 (fCoveredAdvanceMinAdvanceDistanceMax)。
pub fn initialize_setting_covered_advance_min_advance_distance_max() {
    initialize_setting(&COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MAX);
}

/// 原典アドレス 0x00ca9240 の初期化関数 (fCombatGroupFleeingTargetLostRemoveTime)。
pub fn initialize_setting_combat_group_fleeing_target_lost_remove_time() {
    initialize_setting(&COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_TIME);
}

/// 原典アドレス 0x00ca92a0 の初期化関数 (fCombatGroupFleeingTargetLostRemoveDistanceTime)。
pub fn initialize_setting_combat_group_fleeing_target_lost_remove_distance_time() {
    initialize_setting(&COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE_TIME);
}

/// 原典アドレス 0x00ca9300 の初期化関数 (fCombatGroupFleeingTargetLostRemoveDistance)。
pub fn initialize_setting_combat_group_fleeing_target_lost_remove_distance() {
    initialize_setting(&COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE);
}

/// 原典アドレス 0x00ca9360 の初期化関数 (fCombatTargetLostRemoveTime)。
pub fn initialize_setting_combat_target_lost_remove_time() {
    initialize_setting(&COMBAT_TARGET_LOST_REMOVE_TIME);
}

/// 原典アドレス 0x00ca93c0 の初期化関数 (fCombatTargetLostRemoveDistanceTime)。
pub fn initialize_setting_combat_target_lost_remove_distance_time() {
    initialize_setting(&COMBAT_TARGET_LOST_REMOVE_DISTANCE_TIME);
}

/// 原典アドレス 0x00ca9420 の初期化関数 (fCombatTargetLostRemoveDistance)。
pub fn initialize_setting_combat_target_lost_remove_distance() {
    initialize_setting(&COMBAT_TARGET_LOST_REMOVE_DISTANCE);
}

/// 原典アドレス 0x00ca9480 の初期化関数 (iCombatTargetLostRemoveSearchCount)。
pub fn initialize_setting_combat_target_lost_remove_search_count() {
    initialize_setting(&COMBAT_TARGET_LOST_REMOVE_SEARCH_COUNT);
}

/// 原典アドレス 0x00ca94e0 の初期化関数 (fCombatSearchTargetHiddenRemoveTime)。
pub fn initialize_setting_combat_search_target_hidden_remove_time() {
    initialize_setting(&COMBAT_SEARCH_TARGET_HIDDEN_REMOVE_TIME);
}

/// 原典アドレス 0x00ca9540 の初期化関数 (fCombatSearchTargetHiddenMaxTime)。
pub fn initialize_setting_combat_search_target_hidden_max_time() {
    initialize_setting(&COMBAT_SEARCH_TARGET_HIDDEN_MAX_TIME);
}

/// 原典アドレス 0x00ca95a0 の初期化関数 (fCombatLOSBufferTime)。
pub fn initialize_setting_combat_los_buffer_time() {
    initialize_setting(&COMBAT_LOS_BUFFER_TIME);
}

/// 原典アドレス 0x00ca9600 の初期化関数 (fCombatDetectionBufferTime)。
pub fn initialize_setting_combat_detection_buffer_time() {
    initialize_setting(&COMBAT_DETECTION_BUFFER_TIME);
}

/// 原典アドレス 0x00ca9660 の初期化関数 (fCombatDetectionLostTime)。
pub fn initialize_setting_combat_detection_lost_time() {
    initialize_setting(&COMBAT_DETECTION_LOST_TIME);
}

/// 原典アドレス 0x00ca96c0 の初期化関数 (fCombatFollowSneakFollowRadius)。
pub fn initialize_setting_combat_follow_sneak_follow_radius() {
    initialize_setting(&COMBAT_FOLLOW_SNEAK_FOLLOW_RADIUS);
}

/// 原典アドレス 0x00ca9720 の初期化関数 (fCombatFollowRadiusMult)。
pub fn initialize_setting_combat_follow_radius_mult() {
    initialize_setting(&COMBAT_FOLLOW_RADIUS_MULT);
}

/// 原典アドレス 0x00ca9780 の初期化関数 (fCombatFollowRadiusMin)。
pub fn initialize_setting_combat_follow_radius_min() {
    initialize_setting(&COMBAT_FOLLOW_RADIUS_MIN);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、17 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00ca97e0 の初期化関数 (fCombatFollowRadiusBase)。
pub fn initialize_setting_combat_follow_radius_base() {
    initialize_setting(&COMBAT_FOLLOW_RADIUS_BASE);
}

/// 原典アドレス 0x00ca9840 の初期化関数 (fCombatTeammateFollowRadiusMult)。
pub fn initialize_setting_combat_teammate_follow_radius_mult() {
    initialize_setting(&COMBAT_TEAMMATE_FOLLOW_RADIUS_MULT);
}

/// 原典アドレス 0x00ca98a0 の初期化関数 (fCombatTeammateFollowRadiusMin)。
pub fn initialize_setting_combat_teammate_follow_radius_min() {
    initialize_setting(&COMBAT_TEAMMATE_FOLLOW_RADIUS_MIN);
}

/// 原典アドレス 0x00ca9900 の初期化関数 (fCombatTeammateFollowRadiusBase)。
pub fn initialize_setting_combat_teammate_follow_radius_base() {
    initialize_setting(&COMBAT_TEAMMATE_FOLLOW_RADIUS_BASE);
}

/// 原典アドレス 0x00ca9960 の初期化関数 (fCombatGuardRadiusMult)。
pub fn initialize_setting_combat_guard_radius_mult() {
    initialize_setting(&COMBAT_GUARD_RADIUS_MULT);
}

/// 原典アドレス 0x00ca99c0 の初期化関数 (fCombatGuardRadiusMin)。
pub fn initialize_setting_combat_guard_radius_min() {
    initialize_setting(&COMBAT_GUARD_RADIUS_MIN);
}

/// 原典アドレス 0x00ca9a20 の初期化関数 (fCombatLocationTargetRadiusMin)。
pub fn initialize_setting_combat_location_target_radius_min() {
    initialize_setting(&COMBAT_LOCATION_TARGET_RADIUS_MIN);
}

/// 原典アドレス 0x00ca9a80 の初期化関数 (fCombatGuardFollowBufferDistance)。
pub fn initialize_setting_combat_guard_follow_buffer_distance() {
    initialize_setting(&COMBAT_GUARD_FOLLOW_BUFFER_DISTANCE);
}

/// 原典アドレス 0x00ca9ae0 の初期化関数 (fCombatItemRestoreTimer)。
pub fn initialize_setting_combat_item_restore_timer() {
    initialize_setting(&COMBAT_ITEM_RESTORE_TIMER);
}

/// 原典アドレス 0x00ca9b40 の初期化関数 (fCombatItemBuffTimer)。
pub fn initialize_setting_combat_item_buff_timer() {
    initialize_setting(&COMBAT_ITEM_BUFF_TIMER);
}

/// 原典アドレス 0x00ca9ba0 の初期化関数 (fCombatInventoryUpdateTimer)。
pub fn initialize_setting_combat_inventory_update_timer() {
    initialize_setting(&COMBAT_INVENTORY_UPDATE_TIMER);
}

/// 原典アドレス 0x00ca9c00 の初期化関数 (fCombatFiringArcStationaryTurnMult)。
pub fn initialize_setting_combat_firing_arc_stationary_turn_mult() {
    initialize_setting(&COMBAT_FIRING_ARC_STATIONARY_TURN_MULT);
}

/// 原典アドレス 0x00ca9c60 の初期化関数 (fCombatRadiusMinMult)。
pub fn initialize_setting_combat_radius_min_mult() {
    initialize_setting(&COMBAT_RADIUS_MIN_MULT);
}

/// 原典アドレス 0x00ca9cc0 の初期化関数 (fCombatMoveToActorBufferDistance)。
pub fn initialize_setting_combat_move_to_actor_buffer_distance() {
    initialize_setting(&COMBAT_MOVE_TO_ACTOR_BUFFER_DISTANCE);
}

/// 原典アドレス 0x00ca9d20 の初期化関数 (fCombatHideFailedTargetDistance)。
pub fn initialize_setting_combat_hide_failed_target_distance() {
    initialize_setting(&COMBAT_HIDE_FAILED_TARGET_DISTANCE);
}

/// 原典アドレス 0x00ca9d80 の初期化関数 (fCombatFleeWaitTime)。
pub fn initialize_setting_combat_flee_wait_time() {
    initialize_setting(&COMBAT_FLEE_WAIT_TIME);
}

/// 原典アドレス 0x00ca9de0 の初期化関数 (fCombatFleeMinAllyDistance)。
pub fn initialize_setting_combat_flee_min_ally_distance() {
    initialize_setting(&COMBAT_FLEE_MIN_ALLY_DISTANCE);
}

/// 原典アドレス 0x00ca9e40 の初期化関数 (fCombatFleeMaxAllyDistance)。
pub fn initialize_setting_combat_flee_max_ally_distance() {
    initialize_setting(&COMBAT_FLEE_MAX_ALLY_DISTANCE);
}

/// 原典アドレス 0x00ca9ea0 の初期化関数 (fCombatFleeMaxDoorDistance)。
pub fn initialize_setting_combat_flee_max_door_distance() {
    initialize_setting(&COMBAT_FLEE_MAX_DOOR_DISTANCE);
}

/// 原典アドレス 0x00ca9f00 の初期化関数 (fCombatFleeMinCoverDistance)。
pub fn initialize_setting_combat_flee_min_cover_distance() {
    initialize_setting(&COMBAT_FLEE_MIN_COVER_DISTANCE);
}

/// 原典アドレス 0x00ca9f60 の初期化関数 (fCombatFleeMaxCoverDistance)。
pub fn initialize_setting_combat_flee_max_cover_distance() {
    initialize_setting(&COMBAT_FLEE_MAX_COVER_DISTANCE);
}

/// 原典アドレス 0x00ca9fc0 の初期化関数 (fCombatFleeNormalDistance)。
pub fn initialize_setting_combat_flee_normal_distance() {
    initialize_setting(&COMBAT_FLEE_NORMAL_DISTANCE);
}

/// 原典アドレス 0x00caa020 の初期化関数 (fCombatFleeBoostConfidenceTargetRadius)。
pub fn initialize_setting_combat_flee_boost_confidence_target_radius() {
    initialize_setting(&COMBAT_FLEE_BOOST_CONFIDENCE_TARGET_RADIUS);
}

/// 原典アドレス 0x00caa080 の初期化関数 (fCombatFleeTargetAvoidRadius)。
pub fn initialize_setting_combat_flee_target_avoid_radius() {
    initialize_setting(&COMBAT_FLEE_TARGET_AVOID_RADIUS);
}

/// 原典アドレス 0x00caa0e0 の初期化関数 (fCombatFleeTargetGatherRadius)。
pub fn initialize_setting_combat_flee_target_gather_radius() {
    initialize_setting(&COMBAT_FLEE_TARGET_GATHER_RADIUS);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、18 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00caa140 の初期化関数 (fCombatFleeTargetAvoidCost)。
pub fn initialize_setting_combat_flee_target_avoid_cost() {
    initialize_setting(&COMBAT_FLEE_TARGET_AVOID_COST);
}

/// 原典アドレス 0x00caa1a0 の初期化関数 (fCombatFleeLastDoorRestrictTime)。
pub fn initialize_setting_combat_flee_last_door_restrict_time() {
    initialize_setting(&COMBAT_FLEE_LAST_DOOR_RESTRICT_TIME);
}

/// 原典アドレス 0x00caa200 の初期化関数 (fCombatFleeUseDoorRestrictTime)。
pub fn initialize_setting_combat_flee_use_door_restrict_time() {
    initialize_setting(&COMBAT_FLEE_USE_DOOR_RESTRICT_TIME);
}

/// 原典アドレス 0x00caa260 の初期化関数 (fCombatFleeInitialDoorRestrictChance)。
pub fn initialize_setting_combat_flee_initial_door_restrict_chance() {
    initialize_setting(&COMBAT_FLEE_INITIAL_DOOR_RESTRICT_CHANCE);
}

/// 原典アドレス 0x00caa2c0 の初期化関数 (fCombatFleeDoorTargetCheckDistance)。
pub fn initialize_setting_combat_flee_door_target_check_distance() {
    initialize_setting(&COMBAT_FLEE_DOOR_TARGET_CHECK_DISTANCE);
}

/// 原典アドレス 0x00caa320 の初期化関数 (fCombatSearchUpdateTime)。
pub fn initialize_setting_combat_search_update_time() {
    initialize_setting(&COMBAT_SEARCH_UPDATE_TIME);
}

/// 原典アドレス 0x00caa380 の初期化関数 (fCombatSearchAreaUpdateTime)。
pub fn initialize_setting_combat_search_area_update_time() {
    initialize_setting(&COMBAT_SEARCH_AREA_UPDATE_TIME);
}

/// 原典アドレス 0x00caa3e0 の初期化関数 (fCombatSearchSightRadius)。
pub fn initialize_setting_combat_search_sight_radius() {
    initialize_setting(&COMBAT_SEARCH_SIGHT_RADIUS);
}

/// 原典アドレス 0x00caa440 の初期化関数 (fCombatSearchExteriorMinRadius)。
pub fn initialize_setting_combat_search_exterior_min_radius() {
    initialize_setting(&COMBAT_SEARCH_EXTERIOR_MIN_RADIUS);
}

/// 原典アドレス 0x00caa4a0 の初期化関数 (fCombatSearchExteriorMediumRadius)。
pub fn initialize_setting_combat_search_exterior_medium_radius() {
    initialize_setting(&COMBAT_SEARCH_EXTERIOR_MEDIUM_RADIUS);
}

/// 原典アドレス 0x00caa500 の初期化関数 (fCombatSearchExteriorMaxRadius)。
pub fn initialize_setting_combat_search_exterior_max_radius() {
    initialize_setting(&COMBAT_SEARCH_EXTERIOR_MAX_RADIUS);
}

/// 原典アドレス 0x00caa560 の初期化関数 (fCombatSearchInteriorMinRadius)。
pub fn initialize_setting_combat_search_interior_min_radius() {
    initialize_setting(&COMBAT_SEARCH_INTERIOR_MIN_RADIUS);
}

/// 原典アドレス 0x00caa5c0 の初期化関数 (fCombatSearchInteriorMediumRadius)。
pub fn initialize_setting_combat_search_interior_medium_radius() {
    initialize_setting(&COMBAT_SEARCH_INTERIOR_MEDIUM_RADIUS);
}

/// 原典アドレス 0x00caa620 の初期化関数 (fCombatSearchInteriorMaxRadius)。
pub fn initialize_setting_combat_search_interior_max_radius() {
    initialize_setting(&COMBAT_SEARCH_INTERIOR_MAX_RADIUS);
}

/// 原典アドレス 0x00caa680 の初期化関数 (fCombatSearchBufferDistance)。
pub fn initialize_setting_combat_search_buffer_distance() {
    initialize_setting(&COMBAT_SEARCH_BUFFER_DISTANCE);
}

/// 原典アドレス 0x00caa6e0 の初期化関数 (fCombatSearchLocationRemoveDistance)。
pub fn initialize_setting_combat_search_location_remove_distance() {
    initialize_setting(&COMBAT_SEARCH_LOCATION_REMOVE_DISTANCE);
}

/// 原典アドレス 0x00caa740 の初期化関数 (iCombatSearchMaxSearchDoorFailure)。
pub fn initialize_setting_combat_search_max_search_door_failure() {
    initialize_setting(&COMBAT_SEARCH_MAX_SEARCH_DOOR_FAILURE);
}

/// 原典アドレス 0x00caa7a0 の初期化関数 (fCombatSearchLookTime)。
pub fn initialize_setting_combat_search_look_time() {
    initialize_setting(&COMBAT_SEARCH_LOOK_TIME);
}

/// 原典アドレス 0x00caa800 の初期化関数 (fCombatSearchCheckDestinationMaxDistance)。
pub fn initialize_setting_combat_search_check_destination_max_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DESTINATION_MAX_DISTANCE);
}

/// 原典アドレス 0x00caa860 の初期化関数 (fCombatSearchCheckDestinationMidDistance)。
pub fn initialize_setting_combat_search_check_destination_mid_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DESTINATION_MID_DISTANCE);
}

/// 原典アドレス 0x00caa8c0 の初期化関数 (fCombatSearchCheckDestinationMinDistance)。
pub fn initialize_setting_combat_search_check_destination_min_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DESTINATION_MIN_DISTANCE);
}

/// 原典アドレス 0x00caa920 の初期化関数 (fCombatSearchCheckDestinationTime)。
pub fn initialize_setting_combat_search_check_destination_time() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DESTINATION_TIME);
}

/// 原典アドレス 0x00caa980 の初期化関数 (fCombatSearchCheckInvestigateMaxDistance)。
pub fn initialize_setting_combat_search_check_investigate_max_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_INVESTIGATE_MAX_DISTANCE);
}

/// 原典アドレス 0x00caa9e0 の初期化関数 (fCombatSearchCheckInvestigateTime)。
pub fn initialize_setting_combat_search_check_investigate_time() {
    initialize_setting(&COMBAT_SEARCH_CHECK_INVESTIGATE_TIME);
}

/// 原典アドレス 0x00caaa40 の初期化関数 (fCombatSearchCheckInvestigateInitialTime)。
pub fn initialize_setting_combat_search_check_investigate_initial_time() {
    initialize_setting(&COMBAT_SEARCH_CHECK_INVESTIGATE_INITIAL_TIME);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、19 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00caaaa0 の初期化関数 (fCombatSearchCheckDoorDistance)。
pub fn initialize_setting_combat_search_check_door_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DOOR_DISTANCE);
}

/// 原典アドレス 0x00caab00 の初期化関数 (fCombatSearchCheckDoorMovingDistance)。
pub fn initialize_setting_combat_search_check_door_moving_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DOOR_MOVING_DISTANCE);
}

/// 原典アドレス 0x00caab60 の初期化関数 (fCombatSearchCheckDoorLowDistance)。
pub fn initialize_setting_combat_search_check_door_low_distance() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DOOR_LOW_DISTANCE);
}

/// 原典アドレス 0x00caabc0 の初期化関数 (fCombatSearchCheckDoorMovingTime)。
pub fn initialize_setting_combat_search_check_door_moving_time() {
    initialize_setting(&COMBAT_SEARCH_CHECK_DOOR_MOVING_TIME);
}

/// 原典アドレス 0x00caac20 の初期化関数 (fCombatDialogueAttackMinElapsedTime)。
pub fn initialize_setting_combat_dialogue_attack_min_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_ATTACK_MIN_ELAPSED_TIME);
}

/// 原典アドレス 0x00caac80 の初期化関数 (fCombatDialogueAttackMaxElapsedTime)。
pub fn initialize_setting_combat_dialogue_attack_max_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_ATTACK_MAX_ELAPSED_TIME);
}

/// 原典アドレス 0x00caace0 の初期化関数 (fCombatDialogueFireExplosiveMinElapsedTime)。
pub fn initialize_setting_combat_dialogue_fire_explosive_min_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_FIRE_EXPLOSIVE_MIN_ELAPSED_TIME);
}

/// 原典アドレス 0x00caad40 の初期化関数 (fCombatDialogueFireExplosiveMaxElapsedTime)。
pub fn initialize_setting_combat_dialogue_fire_explosive_max_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_FIRE_EXPLOSIVE_MAX_ELAPSED_TIME);
}

/// 原典アドレス 0x00caada0 の初期化関数 (fCombatDialogueAvoidThreatMinElapsedTime)。
pub fn initialize_setting_combat_dialogue_avoid_threat_min_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_AVOID_THREAT_MIN_ELAPSED_TIME);
}

/// 原典アドレス 0x00caae00 の初期化関数 (fCombatDialogueAvoidThreatMaxElapsedTime)。
pub fn initialize_setting_combat_dialogue_avoid_threat_max_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_AVOID_THREAT_MAX_ELAPSED_TIME);
}

/// 原典アドレス 0x00caae60 の初期化関数 (fCombatDialogueFleeMinElapsedTime)。
pub fn initialize_setting_combat_dialogue_flee_min_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_FLEE_MIN_ELAPSED_TIME);
}

/// 原典アドレス 0x00caaec0 の初期化関数 (fCombatDialogueFleeMaxElapsedTime)。
pub fn initialize_setting_combat_dialogue_flee_max_elapsed_time() {
    initialize_setting(&COMBAT_DIALOGUE_FLEE_MAX_ELAPSED_TIME);
}

/// 原典アドレス 0x00caaf20 の初期化関数 (fCombatDetectionDialogueMinElapsedTime)。
pub fn initialize_setting_combat_detection_dialogue_min_elapsed_time() {
    initialize_setting(&COMBAT_DETECTION_DIALOGUE_MIN_ELAPSED_TIME);
}

/// 原典アドレス 0x00caaf80 の初期化関数 (fCombatDetectionDialogueMaxElapsedTime)。
pub fn initialize_setting_combat_detection_dialogue_max_elapsed_time() {
    initialize_setting(&COMBAT_DETECTION_DIALOGUE_MAX_ELAPSED_TIME);
}

/// 原典アドレス 0x00caafe0 の初期化関数 (fCombatDetectionDialogueIdleMinElapsedTime)。
pub fn initialize_setting_combat_detection_dialogue_idle_min_elapsed_time() {
    initialize_setting(&COMBAT_DETECTION_DIALOGUE_IDLE_MIN_ELAPSED_TIME);
}

/// 原典アドレス 0x00cab040 の初期化関数 (fCombatDetectionDialogueIdleMaxElapsedTime)。
pub fn initialize_setting_combat_detection_dialogue_idle_max_elapsed_time() {
    initialize_setting(&COMBAT_DETECTION_DIALOGUE_IDLE_MAX_ELAPSED_TIME);
}

/// 原典アドレス 0x00cab0a0 の初期化関数 (fCombatThreatExtrudeVelocityThreshold)。
pub fn initialize_setting_combat_threat_extrude_velocity_threshold() {
    initialize_setting(&COMBAT_THREAT_EXTRUDE_VELOCITY_THRESHOLD);
}

/// 原典アドレス 0x00cab100 の初期化関数 (fCombatThreatExtrudeTime)。
pub fn initialize_setting_combat_threat_extrude_time() {
    initialize_setting(&COMBAT_THREAT_EXTRUDE_TIME);
}

/// 原典アドレス 0x00cab160 の初期化関数 (fCombatThreatNegativeExtrudeTime)。
pub fn initialize_setting_combat_threat_negative_extrude_time() {
    initialize_setting(&COMBAT_THREAT_NEGATIVE_EXTRUDE_TIME);
}

/// 原典アドレス 0x00cab1c0 の初期化関数 (fCombatThreatTimedExplosionLength)。
pub fn initialize_setting_combat_threat_timed_explosion_length() {
    initialize_setting(&COMBAT_THREAT_TIMED_EXPLOSION_LENGTH);
}

/// 原典アドレス 0x00cab220 の初期化関数 (fCombatThreatExplosiveObjectThreatTime)。
pub fn initialize_setting_combat_threat_explosive_object_threat_time() {
    initialize_setting(&COMBAT_THREAT_EXPLOSIVE_OBJECT_THREAT_TIME);
}

/// 原典アドレス 0x00cab280 の初期化関数 (fCombatThreatDangerousObjectHealth)。
pub fn initialize_setting_combat_threat_dangerous_object_health() {
    initialize_setting(&COMBAT_THREAT_DANGEROUS_OBJECT_HEALTH);
}

/// 原典アドレス 0x00cab2e0 の初期化関数 (fCombatThreatSignificantScore)。
pub fn initialize_setting_combat_threat_significant_score() {
    initialize_setting(&COMBAT_THREAT_SIGNIFICANT_SCORE);
}

/// 原典アドレス 0x00cab340 の初期化関数 (fCombatThreatAvoidCost)。
pub fn initialize_setting_combat_threat_avoid_cost() {
    initialize_setting(&COMBAT_THREAT_AVOID_COST);
}

/// 原典アドレス 0x00cab3a0 の初期化関数 (fCombatThreatProximityExplosionAvoidTime)。
pub fn initialize_setting_combat_threat_proximity_explosion_avoid_time() {
    initialize_setting(&COMBAT_THREAT_PROXIMITY_EXPLOSION_AVOID_TIME);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、20 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00cab400 の初期化関数 (fCombatMusicUpdateTime)。
pub fn initialize_setting_combat_music_update_time() {
    initialize_setting(&COMBAT_MUSIC_UPDATE_TIME);
}

/// 原典アドレス 0x00cab460 の初期化関数 (fCombatMusicStopTime)。
pub fn initialize_setting_combat_music_stop_time() {
    initialize_setting(&COMBAT_MUSIC_STOP_TIME);
}

/// 原典アドレス 0x00cab4c0 の初期化関数 (fCombatMusicNearCombatInnerRadius)。
pub fn initialize_setting_combat_music_near_combat_inner_radius() {
    initialize_setting(&COMBAT_MUSIC_NEAR_COMBAT_INNER_RADIUS);
}

/// 原典アドレス 0x00cab520 の初期化関数 (fCombatMusicNearCombatOuterRadius)。
pub fn initialize_setting_combat_music_near_combat_outer_radius() {
    initialize_setting(&COMBAT_MUSIC_NEAR_COMBAT_OUTER_RADIUS);
}

/// 原典アドレス 0x00cab580 の初期化関数 (fCombatMusicPlayerTargetedThreatRatio)。
pub fn initialize_setting_combat_music_player_targeted_threat_ratio() {
    initialize_setting(&COMBAT_MUSIC_PLAYER_TARGETED_THREAT_RATIO);
}

/// 原典アドレス 0x00cab5e0 の初期化関数 (fCombatMusicGroupThreatRatioTimer)。
pub fn initialize_setting_combat_music_group_threat_ratio_timer() {
    initialize_setting(&COMBAT_MUSIC_GROUP_THREAT_RATIO_TIMER);
}

/// 原典アドレス 0x00cab640 の初期化関数 (fCombatMusicGroupThreatRatioMin)。
pub fn initialize_setting_combat_music_group_threat_ratio_min() {
    initialize_setting(&COMBAT_MUSIC_GROUP_THREAT_RATIO_MIN);
}

/// 原典アドレス 0x00cab6a0 の初期化関数 (fCombatMusicGroupThreatRatioMax)。
pub fn initialize_setting_combat_music_group_threat_ratio_max() {
    initialize_setting(&COMBAT_MUSIC_GROUP_THREAT_RATIO_MAX);
}

/// 原典アドレス 0x00cab700 の初期化関数 (fCombatMusicPlayerNearStrengthMult)。
pub fn initialize_setting_combat_music_player_near_strength_mult() {
    initialize_setting(&COMBAT_MUSIC_PLAYER_NEAR_STRENGTH_MULT);
}

/// 原典アドレス 0x00cab760 の初期化関数 (fCombatMusicPlayerCombatStrengthCap)。
pub fn initialize_setting_combat_music_player_combat_strength_cap() {
    initialize_setting(&COMBAT_MUSIC_PLAYER_COMBAT_STRENGTH_CAP);
}

/// 原典アドレス 0x00cab7c0 の初期化関数 (fCombatClusterUpdateTime)。
pub fn initialize_setting_combat_cluster_update_time() {
    initialize_setting(&COMBAT_CLUSTER_UPDATE_TIME);
}

/// 原典アドレス 0x00cab820 の初期化関数 (fCombatYieldTime)。
pub fn initialize_setting_combat_yield_time() {
    initialize_setting(&COMBAT_YIELD_TIME);
}

/// 原典アドレス 0x00cab880 の初期化関数 (fCombatYieldRetryTime)。
pub fn initialize_setting_combat_yield_retry_time() {
    initialize_setting(&COMBAT_YIELD_RETRY_TIME);
}

/// 原典アドレス 0x00cab8e0 の初期化関数 (fCombatStrengthUpdateTime)。
pub fn initialize_setting_combat_strength_update_time() {
    initialize_setting(&COMBAT_STRENGTH_UPDATE_TIME);
}

/// 原典アドレス 0x00cab940 の初期化関数 (fCombatThreatRatioUpdateTime)。
pub fn initialize_setting_combat_threat_ratio_update_time() {
    initialize_setting(&COMBAT_THREAT_RATIO_UPDATE_TIME);
}

/// 原典アドレス 0x00cab9a0 の初期化関数 (fCombatGroupCombatStrengthUpdateTime)。
pub fn initialize_setting_combat_group_combat_strength_update_time() {
    initialize_setting(&COMBAT_GROUP_COMBAT_STRENGTH_UPDATE_TIME);
}

/// 原典アドレス 0x00caba00 の初期化関数 (fCombatConfidenceModifierMin)。
pub fn initialize_setting_combat_confidence_modifier_min() {
    initialize_setting(&COMBAT_CONFIDENCE_MODIFIER_MIN);
}

/// 原典アドレス 0x00caba60 の初期化関数 (fCombatConfidenceModifierMax)。
pub fn initialize_setting_combat_confidence_modifier_max() {
    initialize_setting(&COMBAT_CONFIDENCE_MODIFIER_MAX);
}

/// 原典アドレス 0x00cabac0 の初期化関数 (fCombatLowTargetHitPercent)。
pub fn initialize_setting_combat_low_target_hit_percent() {
    initialize_setting(&COMBAT_LOW_TARGET_HIT_PERCENT);
}

/// 原典アドレス 0x00cabb20 の初期化関数 (fCombatLowFleeingTargetHitPercent)。
pub fn initialize_setting_combat_low_fleeing_target_hit_percent() {
    initialize_setting(&COMBAT_LOW_FLEEING_TARGET_HIT_PERCENT);
}

/// 原典アドレス 0x00cabb80 の初期化関数 (fCombatLowMaxAttackDistance)。
pub fn initialize_setting_combat_low_max_attack_distance() {
    initialize_setting(&COMBAT_LOW_MAX_ATTACK_DISTANCE);
}

/// 原典アドレス 0x00cabbe0 の初期化関数 (fAIPowerAttackCreatureChance)。
pub fn initialize_setting_ai_power_attack_creature_chance() {
    initialize_setting(&AI_POWER_ATTACK_CREATURE_CHANCE);
}

/// 原典アドレス 0x00cabc40 の初期化関数 (fAIPowerAttackNPCChance)。
pub fn initialize_setting_ai_power_attack_npc_chance() {
    initialize_setting(&AI_POWER_ATTACK_NPC_CHANCE);
}

/// 原典アドレス 0x00cabca0 の初期化関数 (fAIPowerAttackRecoilBonus)。
pub fn initialize_setting_ai_power_attack_recoil_bonus() {
    initialize_setting(&AI_POWER_ATTACK_RECOIL_BONUS);
}

/// 原典アドレス 0x00cabd00 の初期化関数 (fAIPowerAttackKnockdownBonus)。
pub fn initialize_setting_ai_power_attack_knockdown_bonus() {
    initialize_setting(&AI_POWER_ATTACK_KNOCKDOWN_BONUS);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、21 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00cabd60 の初期化関数 (fAIPowerAttackFatigueBase)。
pub fn initialize_setting_ai_power_attack_fatigue_base() {
    initialize_setting(&AI_POWER_ATTACK_FATIGUE_BASE);
}

/// 原典アドレス 0x00cabdc0 の初期化関数 (fAIPowerAttackFatigueMult)。
pub fn initialize_setting_ai_power_attack_fatigue_mult() {
    initialize_setting(&AI_POWER_ATTACK_FATIGUE_MULT);
}

/// 原典アドレス 0x00cabe20 の初期化関数 (fDamageWeaponMult)。
pub fn initialize_setting_damage_weapon_mult() {
    initialize_setting(&DAMAGE_WEAPON_MULT);
}

/// 原典アドレス 0x00cabe80 の初期化関数 (fDamageSkillBase)。
pub fn initialize_setting_damage_skill_base() {
    initialize_setting(&DAMAGE_SKILL_BASE);
}

/// 原典アドレス 0x00cabee0 の初期化関数 (fDamageSkillMult)。
pub fn initialize_setting_damage_skill_mult() {
    initialize_setting(&DAMAGE_SKILL_MULT);
}

/// 原典アドレス 0x00cabf40 の初期化関数 (fDamageGunWeapCondBase)。
pub fn initialize_setting_damage_gun_weap_cond_base() {
    initialize_setting(&DAMAGE_GUN_WEAP_COND_BASE);
}

/// 原典アドレス 0x00cabfa0 の初期化関数 (fDamageGunWeapCondMult)。
pub fn initialize_setting_damage_gun_weap_cond_mult() {
    initialize_setting(&DAMAGE_GUN_WEAP_COND_MULT);
}

/// 原典アドレス 0x00cac000 の初期化関数 (fDamageMeleeWeapCondBase)。
pub fn initialize_setting_damage_melee_weap_cond_base() {
    initialize_setting(&DAMAGE_MELEE_WEAP_COND_BASE);
}

/// 原典アドレス 0x00cac060 の初期化関数 (fDamageMeleeWeapCondMult)。
pub fn initialize_setting_damage_melee_weap_cond_mult() {
    initialize_setting(&DAMAGE_MELEE_WEAP_COND_MULT);
}

/// 原典アドレス 0x00cac0c0 の初期化関数 (fDamageStrengthBase)。
pub fn initialize_setting_damage_strength_base() {
    initialize_setting(&DAMAGE_STRENGTH_BASE);
}

/// 原典アドレス 0x00cac120 の初期化関数 (fDamageStrengthMult)。
pub fn initialize_setting_damage_strength_mult() {
    initialize_setting(&DAMAGE_STRENGTH_MULT);
}

/// 原典アドレス 0x00cac180 の初期化関数 (fDamageToArmorPercentage)。
pub fn initialize_setting_damage_to_armor_percentage() {
    initialize_setting(&DAMAGE_TO_ARMOR_PERCENTAGE);
}

/// 原典アドレス 0x00cac1e0 の初期化関数 (fDamagePowerAttackBonus)。
pub fn initialize_setting_damage_power_attack_bonus() {
    initialize_setting(&DAMAGE_POWER_ATTACK_BONUS);
}

/// 原典アドレス 0x00cac240 の初期化関数 (fDamagePowerAttackStandBonus)。
pub fn initialize_setting_damage_power_attack_stand_bonus() {
    initialize_setting(&DAMAGE_POWER_ATTACK_STAND_BONUS);
}

/// 原典アドレス 0x00cac2a0 の初期化関数 (fDamagePowerAttackSideBonus)。
pub fn initialize_setting_damage_power_attack_side_bonus() {
    initialize_setting(&DAMAGE_POWER_ATTACK_SIDE_BONUS);
}

/// 原典アドレス 0x00cac300 の初期化関数 (fDamagePowerAttackBackBonus)。
pub fn initialize_setting_damage_power_attack_back_bonus() {
    initialize_setting(&DAMAGE_POWER_ATTACK_BACK_BONUS);
}

/// 原典アドレス 0x00cac360 の初期化関数 (fDamagePowerAttackForwardBonus)。
pub fn initialize_setting_damage_power_attack_forward_bonus() {
    initialize_setting(&DAMAGE_POWER_ATTACK_FORWARD_BONUS);
}

/// 原典アドレス 0x00cac3c0 の初期化関数 (fDamageSneakAttackMult)。
pub fn initialize_setting_damage_sneak_attack_mult() {
    initialize_setting(&DAMAGE_SNEAK_ATTACK_MULT);
}

/// 原典アドレス 0x00cac420 の初期化関数 (fAutoAimMaxDistance)。
pub fn initialize_setting_auto_aim_max_distance() {
    initialize_setting(&AUTO_AIM_MAX_DISTANCE);
}

/// 原典アドレス 0x00cac480 の初期化関数 (fAutoAimScreenPercentage)。
pub fn initialize_setting_auto_aim_screen_percentage() {
    initialize_setting(&AUTO_AIM_SCREEN_PERCENTAGE);
}

/// 原典アドレス 0x00cac4e0 の初期化関数 (fAutoAimMaxDegrees)。
pub fn initialize_setting_auto_aim_max_degrees() {
    initialize_setting(&AUTO_AIM_MAX_DEGREES);
}

/// 原典アドレス 0x00cac540 の初期化関数 (fAutoAimMaxDegrees3rdPerson)。
pub fn initialize_setting_auto_aim_max_degrees_3rd_person() {
    initialize_setting(&AUTO_AIM_MAX_DEGREES_3RD_PERSON);
}

/// 原典アドレス 0x00cac5a0 の初期化関数 (fAutoAimMaxDegreesVATS)。
pub fn initialize_setting_auto_aim_max_degrees_vats() {
    initialize_setting(&AUTO_AIM_MAX_DEGREES_VATS);
}

/// 原典アドレス 0x00cac600 の初期化関数 (fAutoAimMaxDegreesMelee)。
pub fn initialize_setting_auto_aim_max_degrees_melee() {
    initialize_setting(&AUTO_AIM_MAX_DEGREES_MELEE);
}

/// 原典アドレス 0x00cac660 の初期化関数 (fAutoAimMaxDegreesMiss)。
pub fn initialize_setting_auto_aim_max_degrees_miss() {
    initialize_setting(&AUTO_AIM_MAX_DEGREES_MISS);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、22 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 原典アドレス 0x00cac6c0 の初期化関数 (fAutoAimMeleeChaseMult)。
pub fn initialize_setting_auto_aim_melee_chase_mult() {
    initialize_setting(&AUTO_AIM_MELEE_CHASE_MULT);
}

/// 原典アドレス 0x00cac720 の初期化関数 (fAutoAimMissRatioLow)。
pub fn initialize_setting_auto_aim_miss_ratio_low() {
    initialize_setting(&AUTO_AIM_MISS_RATIO_LOW);
}

/// 原典アドレス 0x00cac780 の初期化関数 (fAutoAimMissRatioHigh)。
pub fn initialize_setting_auto_aim_miss_ratio_high() {
    initialize_setting(&AUTO_AIM_MISS_RATIO_HIGH);
}

/// 原典アドレス 0x00cac7e0 の初期化関数 (fDOFDistanceMult)。
pub fn initialize_setting_dof_distance_mult() {
    initialize_setting(&DOF_DISTANCE_MULT);
}

/// 原典アドレス 0x00cac840 の初期化関数 (fIronSightsDOFSwitchSeconds)。
pub fn initialize_setting_iron_sights_dof_switch_seconds() {
    initialize_setting(&IRON_SIGHTS_DOF_SWITCH_SECONDS);
}

/// 原典アドレス 0x00cac8a0 の初期化関数 (fIronSightsDOFStrengthCap)。
pub fn initialize_setting_iron_sights_dof_strength_cap() {
    initialize_setting(&IRON_SIGHTS_DOF_STRENGTH_CAP);
}

/// 原典アドレス 0x00cac900 の初期化関数 (fIronSightsDOFDistance)。
pub fn initialize_setting_iron_sights_dof_distance() {
    initialize_setting(&IRON_SIGHTS_DOF_DISTANCE);
}

/// 原典アドレス 0x00cac960 の初期化関数 (fIronSightsDOFRange)。
pub fn initialize_setting_iron_sights_dof_range() {
    initialize_setting(&IRON_SIGHTS_DOF_RANGE);
}

/// 原典アドレス 0x00cac9c0 の初期化関数 (fVATSDOFSwitchSeconds)。
pub fn initialize_setting_vats_dof_switch_seconds() {
    initialize_setting(&VATS_DOF_SWITCH_SECONDS);
}

/// 原典アドレス 0x00caca20 の初期化関数 (fVATSDOFStrengthCap)。
pub fn initialize_setting_vats_dof_strength_cap() {
    initialize_setting(&VATS_DOF_STRENGTH_CAP);
}

/// 原典アドレス 0x00caca80 の初期化関数 (fVATSDOFRange)。
pub fn initialize_setting_vats_dof_range() {
    initialize_setting(&VATS_DOF_RANGE);
}

/// 原典アドレス 0x00cacae0 の初期化関数 (fVATSRadialStrength)。
pub fn initialize_setting_vats_radial_strength() {
    initialize_setting(&VATS_RADIAL_STRENGTH);
}

/// 原典アドレス 0x00cacb40 の初期化関数 (fVATSRadialRampup)。
pub fn initialize_setting_vats_radial_rampup() {
    initialize_setting(&VATS_RADIAL_RAMPUP);
}

/// 原典アドレス 0x00cacba0 の初期化関数 (fVATSRadialStart)。
pub fn initialize_setting_vats_radial_start() {
    initialize_setting(&VATS_RADIAL_START);
}

/// 原典アドレス 0x00cacc00 の初期化関数 (fIronSightsMotionBlur)。
pub fn initialize_setting_iron_sights_motion_blur() {
    initialize_setting(&IRON_SIGHTS_MOTION_BLUR);
}

/// 原典アドレス 0x00cacc60 の初期化関数 (fIronSightsGunMotionBlur)。
pub fn initialize_setting_iron_sights_gun_motion_blur() {
    initialize_setting(&IRON_SIGHTS_GUN_MOTION_BLUR);
}

/// 原典アドレス 0x00caccc0 の初期化関数 (fMotionBlur)。
pub fn initialize_setting_motion_blur() {
    initialize_setting(&MOTION_BLUR);
}

/// 原典アドレス 0x00cacd20 の初期化関数 (fObjectMotionBlur)。
pub fn initialize_setting_object_motion_blur() {
    initialize_setting(&OBJECT_MOTION_BLUR);
}

/// 原典アドレス 0x00cacd80 の初期化関数 (fVATSPlayerTimeUpdateMult)。
pub fn initialize_setting_vats_player_time_update_mult() {
    initialize_setting(&VATS_PLAYER_TIME_UPDATE_MULT);
}

/// 原典アドレス 0x00cacde0 の初期化関数 (fVATSTargetTimeUpdateMult)。
pub fn initialize_setting_vats_target_time_update_mult() {
    initialize_setting(&VATS_TARGET_TIME_UPDATE_MULT);
}

/// 原典アドレス 0x00cace40 の初期化関数 (fVATSShotBurstTime)。
pub fn initialize_setting_vats_shot_burst_time() {
    initialize_setting(&VATS_SHOT_BURST_TIME);
}

/// 原典アドレス 0x00cacea0 の初期化関数 (fVATSShotLongBurstTime)。
pub fn initialize_setting_vats_shot_long_burst_time() {
    initialize_setting(&VATS_SHOT_LONG_BURST_TIME);
}

/// 原典アドレス 0x00cacf00 の初期化関数 (iVATSCameraHitDist)。
pub fn initialize_setting_vats_camera_hit_dist() {
    initialize_setting(&VATS_CAMERA_HIT_DIST);
}

/// 原典アドレス 0x00cacf60 の初期化関数 (fVATSCameraMaxTime)。
pub fn initialize_setting_vats_camera_max_time() {
    initialize_setting(&VATS_CAMERA_MAX_TIME);
}

/// 原典アドレス 0x00cacfc0 の初期化関数 (fVATSCameraMinTime)。
pub fn initialize_setting_vats_camera_min_time() {
    initialize_setting(&VATS_CAMERA_MIN_TIME);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、23 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fVATSGrenadeDistAimZMult)。
pub fn initialize_setting_vats_grenade_dist_aim_z_mult() {
    initialize_setting(&VATS_GRENADE_DIST_AIM_Z_MULT);
}

/// 初期化関数 (fVATSImageSpaceTransitionTime)。
pub fn initialize_setting_vats_image_space_transition_time() {
    initialize_setting(&VATS_IMAGE_SPACE_TRANSITION_TIME);
}

/// 初期化関数 (fVATSPlaybackDelay)。
pub fn initialize_setting_vats_playback_delay() {
    initialize_setting(&VATS_PLAYBACK_DELAY);
}

/// 初期化関数 (fVATSCamTransRBStrengthCap)。
pub fn initialize_setting_vats_cam_trans_rb_strength_cap() {
    initialize_setting(&VATS_CAM_TRANS_RB_STRENGTH_CAP);
}

/// 初期化関数 (fVATSCamTransRBRampup)。
pub fn initialize_setting_vats_cam_trans_rb_rampup() {
    initialize_setting(&VATS_CAM_TRANS_RB_RAMPUP);
}

/// 初期化関数 (fVATSCamTransRBStart)。
pub fn initialize_setting_vats_cam_trans_rb_start() {
    initialize_setting(&VATS_CAM_TRANS_RB_START);
}

/// 初期化関数 (fVATSCamTransRBRampDown)。
pub fn initialize_setting_vats_cam_trans_rb_ramp_down() {
    initialize_setting(&VATS_CAM_TRANS_RB_RAMP_DOWN);
}

/// 初期化関数 (fVATSCamTransRBDownStart)。
pub fn initialize_setting_vats_cam_trans_rb_down_start() {
    initialize_setting(&VATS_CAM_TRANS_RB_DOWN_START);
}

/// 初期化関数 (fVATSPlayerDamageMult)。
pub fn initialize_setting_vats_player_damage_mult() {
    initialize_setting(&VATS_PLAYER_DAMAGE_MULT);
}

/// 初期化関数 (fVATSMeleeMaxDistance)。
pub fn initialize_setting_vats_melee_max_distance() {
    initialize_setting(&VATS_MELEE_MAX_DISTANCE);
}

/// 初期化関数 (fVATSMeleeReachMult)。
pub fn initialize_setting_vats_melee_reach_mult() {
    initialize_setting(&VATS_MELEE_REACH_MULT);
}

/// 初期化関数 (fVATSStrangerDistance)。
pub fn initialize_setting_vats_stranger_distance() {
    initialize_setting(&VATS_STRANGER_DISTANCE);
}

/// 初期化関数 (fVATSStrangerOdds)。
pub fn initialize_setting_vats_stranger_odds() {
    initialize_setting(&VATS_STRANGER_ODDS);
}

/// 初期化関数 (iVATSStrangerMaxHP)。
pub fn initialize_setting_vats_stranger_max_hp() {
    initialize_setting(&VATS_STRANGER_MAX_HP);
}

/// 初期化関数 (fVatsShotgunSpreadRatio)。
pub fn initialize_setting_vats_shotgun_spread_ratio() {
    initialize_setting(&VATS_SHOTGUN_SPREAD_RATIO);
}

/// 初期化関数 (fVATSParalyzePalmChance)。
pub fn initialize_setting_vats_paralyze_palm_chance() {
    initialize_setting(&VATS_PARALYZE_PALM_CHANCE);
}

/// 初期化関数 (fVATSGrenadeSuccessExplodeTimer)。
pub fn initialize_setting_vats_grenade_success_explode_timer() {
    initialize_setting(&VATS_GRENADE_SUCCESS_EXPLODE_TIMER);
}

/// 初期化関数 (fVATSGrenadeSuccessMaxDistance)。
pub fn initialize_setting_vats_grenade_success_max_distance() {
    initialize_setting(&VATS_GRENADE_SUCCESS_MAX_DISTANCE);
}

/// 初期化関数 (fVATSCriticalChanceBonus)。
pub fn initialize_setting_vats_critical_chance_bonus() {
    initialize_setting(&VATS_CRITICAL_CHANCE_BONUS);
}

/// 初期化関数 (fVATSH2HWarpDistanceMult)。
pub fn initialize_setting_vats_h2h_warp_distance_mult() {
    initialize_setting(&VATS_H2H_WARP_DISTANCE_MULT);
}

/// 初期化関数 (fVATSMeleeWarpDistanceMult)。
pub fn initialize_setting_vats_melee_warp_distance_mult() {
    initialize_setting(&VATS_MELEE_WARP_DISTANCE_MULT);
}

/// 初期化関数 (fVATSAutomaticMeleeDamageMult)。
pub fn initialize_setting_vats_automatic_melee_damage_mult() {
    initialize_setting(&VATS_AUTOMATIC_MELEE_DAMAGE_MULT);
}

/// 初期化関数 (fWeaponConditionJam1)。
pub fn initialize_setting_weapon_condition_jam1() {
    initialize_setting(&WEAPON_CONDITION_JAM1);
}

/// 初期化関数 (fWeaponConditionJam2)。
pub fn initialize_setting_weapon_condition_jam2() {
    initialize_setting(&WEAPON_CONDITION_JAM2);
}

/// 初期化関数 (fWeaponConditionJam3)。
pub fn initialize_setting_weapon_condition_jam3() {
    initialize_setting(&WEAPON_CONDITION_JAM3);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、24 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fWeaponConditionJam4)。
pub fn initialize_setting_weapon_condition_jam4() {
    initialize_setting(&WEAPON_CONDITION_JAM4);
}

/// 初期化関数 (fWeaponConditionJam5)。
pub fn initialize_setting_weapon_condition_jam5() {
    initialize_setting(&WEAPON_CONDITION_JAM5);
}

/// 初期化関数 (fWeaponConditionJam6)。
pub fn initialize_setting_weapon_condition_jam6() {
    initialize_setting(&WEAPON_CONDITION_JAM6);
}

/// 初期化関数 (fWeaponConditionJam7)。
pub fn initialize_setting_weapon_condition_jam7() {
    initialize_setting(&WEAPON_CONDITION_JAM7);
}

/// 初期化関数 (fWeaponConditionJam8)。
pub fn initialize_setting_weapon_condition_jam8() {
    initialize_setting(&WEAPON_CONDITION_JAM8);
}

/// 初期化関数 (fWeaponConditionJam9)。
pub fn initialize_setting_weapon_condition_jam9() {
    initialize_setting(&WEAPON_CONDITION_JAM9);
}

/// 初期化関数 (fWeaponConditionJam10)。
pub fn initialize_setting_weapon_condition_jam10() {
    initialize_setting(&WEAPON_CONDITION_JAM10);
}

/// 初期化関数 (fWeaponConditionRateOfFire1)。
pub fn initialize_setting_weapon_condition_rate_of_fire1() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE1);
}

/// 初期化関数 (fWeaponConditionRateOfFire2)。
pub fn initialize_setting_weapon_condition_rate_of_fire2() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE2);
}

/// 初期化関数 (fWeaponConditionRateOfFire3)。
pub fn initialize_setting_weapon_condition_rate_of_fire3() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE3);
}

/// 初期化関数 (fWeaponConditionRateOfFire4)。
pub fn initialize_setting_weapon_condition_rate_of_fire4() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE4);
}

/// 初期化関数 (fWeaponConditionRateOfFire5)。
pub fn initialize_setting_weapon_condition_rate_of_fire5() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE5);
}

/// 初期化関数 (fWeaponConditionRateOfFire6)。
pub fn initialize_setting_weapon_condition_rate_of_fire6() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE6);
}

/// 初期化関数 (fWeaponConditionRateOfFire7)。
pub fn initialize_setting_weapon_condition_rate_of_fire7() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE7);
}

/// 初期化関数 (fWeaponConditionRateOfFire8)。
pub fn initialize_setting_weapon_condition_rate_of_fire8() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE8);
}

/// 初期化関数 (fWeaponConditionRateOfFire9)。
pub fn initialize_setting_weapon_condition_rate_of_fire9() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE9);
}

/// 初期化関数 (fWeaponConditionRateOfFire10)。
pub fn initialize_setting_weapon_condition_rate_of_fire10() {
    initialize_setting(&WEAPON_CONDITION_RATE_OF_FIRE10);
}

/// 初期化関数 (fWeaponConditionReloadJam1)。
pub fn initialize_setting_weapon_condition_reload_jam1() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM1);
}

/// 初期化関数 (fWeaponConditionReloadJam2)。
pub fn initialize_setting_weapon_condition_reload_jam2() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM2);
}

/// 初期化関数 (fWeaponConditionReloadJam3)。
pub fn initialize_setting_weapon_condition_reload_jam3() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM3);
}

/// 初期化関数 (fWeaponConditionReloadJam4)。
pub fn initialize_setting_weapon_condition_reload_jam4() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM4);
}

/// 初期化関数 (fWeaponConditionReloadJam5)。
pub fn initialize_setting_weapon_condition_reload_jam5() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM5);
}

/// 初期化関数 (fWeaponConditionReloadJam6)。
pub fn initialize_setting_weapon_condition_reload_jam6() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM6);
}

/// 初期化関数 (fWeaponConditionReloadJam7)。
pub fn initialize_setting_weapon_condition_reload_jam7() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM7);
}

/// 初期化関数 (fWeaponConditionReloadJam8)。
pub fn initialize_setting_weapon_condition_reload_jam8() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM8);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、25 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fWeaponConditionReloadJam9)。
pub fn initialize_setting_weapon_condition_reload_jam9() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM9);
}

/// 初期化関数 (fWeaponConditionReloadJam10)。
pub fn initialize_setting_weapon_condition_reload_jam10() {
    initialize_setting(&WEAPON_CONDITION_RELOAD_JAM10);
}

/// 初期化関数 (fWeaponConditionCriticalChanceMult)。
pub fn initialize_setting_weapon_condition_critical_chance_mult() {
    initialize_setting(&WEAPON_CONDITION_CRITICAL_CHANCE_MULT);
}

/// 初期化関数 (fWeaponConditionSpread1)。
pub fn initialize_setting_weapon_condition_spread1() {
    initialize_setting(&WEAPON_CONDITION_SPREAD1);
}

/// 初期化関数 (fWeaponConditionSpread2)。
pub fn initialize_setting_weapon_condition_spread2() {
    initialize_setting(&WEAPON_CONDITION_SPREAD2);
}

/// 初期化関数 (fWeaponConditionSpread3)。
pub fn initialize_setting_weapon_condition_spread3() {
    initialize_setting(&WEAPON_CONDITION_SPREAD3);
}

/// 初期化関数 (fWeaponConditionSpread4)。
pub fn initialize_setting_weapon_condition_spread4() {
    initialize_setting(&WEAPON_CONDITION_SPREAD4);
}

/// 初期化関数 (fWeaponConditionSpread5)。
pub fn initialize_setting_weapon_condition_spread5() {
    initialize_setting(&WEAPON_CONDITION_SPREAD5);
}

/// 初期化関数 (fWeaponConditionSpread6)。
pub fn initialize_setting_weapon_condition_spread6() {
    initialize_setting(&WEAPON_CONDITION_SPREAD6);
}

/// 初期化関数 (fWeaponConditionSpread7)。
pub fn initialize_setting_weapon_condition_spread7() {
    initialize_setting(&WEAPON_CONDITION_SPREAD7);
}

/// 初期化関数 (fWeaponConditionSpread8)。
pub fn initialize_setting_weapon_condition_spread8() {
    initialize_setting(&WEAPON_CONDITION_SPREAD8);
}

/// 初期化関数 (fWeaponConditionSpread9)。
pub fn initialize_setting_weapon_condition_spread9() {
    initialize_setting(&WEAPON_CONDITION_SPREAD9);
}

/// 初期化関数 (fWeaponConditionSpread10)。
pub fn initialize_setting_weapon_condition_spread10() {
    initialize_setting(&WEAPON_CONDITION_SPREAD10);
}

/// 初期化関数 (fHandDamageSkillBase)。
pub fn initialize_setting_hand_damage_skill_base() {
    initialize_setting(&HAND_DAMAGE_SKILL_BASE);
}

/// 初期化関数 (fHandDamageSkillMult)。
pub fn initialize_setting_hand_damage_skill_mult() {
    initialize_setting(&HAND_DAMAGE_SKILL_MULT);
}

/// 初期化関数 (fHandDamageStrengthBase)。
pub fn initialize_setting_hand_damage_strength_base() {
    initialize_setting(&HAND_DAMAGE_STRENGTH_BASE);
}

/// 初期化関数 (fHandDamageStrengthMult)。
pub fn initialize_setting_hand_damage_strength_mult() {
    initialize_setting(&HAND_DAMAGE_STRENGTH_MULT);
}

/// 初期化関数 (fHandHealthMin)。
pub fn initialize_setting_hand_health_min() {
    initialize_setting(&HAND_HEALTH_MIN);
}

/// 初期化関数 (fHandHealthMax)。
pub fn initialize_setting_hand_health_max() {
    initialize_setting(&HAND_HEALTH_MAX);
}

/// 初期化関数 (fHandFatigueDamageMult)。
pub fn initialize_setting_hand_fatigue_damage_mult() {
    initialize_setting(&HAND_FATIGUE_DAMAGE_MULT);
}

/// 初期化関数 (fHandFatigueDamageBase)。
pub fn initialize_setting_hand_fatigue_damage_base() {
    initialize_setting(&HAND_FATIGUE_DAMAGE_BASE);
}

/// 初期化関数 (fHandReachMult)。
pub fn initialize_setting_hand_reach_mult() {
    initialize_setting(&HAND_REACH_MULT);
}

/// 初期化関数 (iArmorDamageCuirassChance)。
pub fn initialize_setting_armor_damage_cuirass_chance() {
    initialize_setting(&ARMOR_DAMAGE_CUIRASS_CHANCE);
}

/// 初期化関数 (iArmorDamageGreavesChance)。
pub fn initialize_setting_armor_damage_greaves_chance() {
    initialize_setting(&ARMOR_DAMAGE_GREAVES_CHANCE);
}

/// 初期化関数 (iArmorDamageHelmChance)。
pub fn initialize_setting_armor_damage_helm_chance() {
    initialize_setting(&ARMOR_DAMAGE_HELM_CHANCE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、26 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (iArmorDamageGauntletsChance)。
pub fn initialize_setting_armor_damage_gauntlets_chance() {
    initialize_setting(&ARMOR_DAMAGE_GAUNTLETS_CHANCE);
}

/// 初期化関数 (iArmorDamageBootsChance)。
pub fn initialize_setting_armor_damage_boots_chance() {
    initialize_setting(&ARMOR_DAMAGE_BOOTS_CHANCE);
}

/// 初期化関数 (iArmorDamageShieldChance)。
pub fn initialize_setting_armor_damage_shield_chance() {
    initialize_setting(&ARMOR_DAMAGE_SHIELD_CHANCE);
}

/// 初期化関数 (fBlockSkillBase)。
pub fn initialize_setting_block_skill_base() {
    initialize_setting(&BLOCK_SKILL_BASE);
}

/// 初期化関数 (fBlockSkillMult)。
pub fn initialize_setting_block_skill_mult() {
    initialize_setting(&BLOCK_SKILL_MULT);
}

/// 初期化関数 (fBlockMax)。
pub fn initialize_setting_block_max() {
    initialize_setting(&BLOCK_MAX);
}

/// 初期化関数 (fBlockAmountWeaponMult)。
pub fn initialize_setting_block_amount_weapon_mult() {
    initialize_setting(&BLOCK_AMOUNT_WEAPON_MULT);
}

/// 初期化関数 (fBlockAmountHandToHandMult)。
pub fn initialize_setting_block_amount_hand_to_hand_mult() {
    initialize_setting(&BLOCK_AMOUNT_HAND_TO_HAND_MULT);
}

/// 初期化関数 (fBlockScoreNoShieldMult)。
pub fn initialize_setting_block_score_no_shield_mult() {
    initialize_setting(&BLOCK_SCORE_NO_SHIELD_MULT);
}

/// 初期化関数 (fCombatMinEngageDistance)。
pub fn initialize_setting_combat_min_engage_distance() {
    initialize_setting(&COMBAT_MIN_ENGAGE_DISTANCE);
}

/// 初期化関数 (fCombatDistance)。
pub fn initialize_setting_combat_distance() {
    initialize_setting(&COMBAT_DISTANCE);
}

/// 初期化関数 (fCombatHitConeAngle)。
pub fn initialize_setting_combat_hit_cone_angle() {
    initialize_setting(&COMBAT_HIT_CONE_ANGLE);
}

/// 初期化関数 (fCombatDeadActorHitConeMult)。
pub fn initialize_setting_combat_dead_actor_hit_cone_mult() {
    initialize_setting(&COMBAT_DEAD_ACTOR_HIT_CONE_MULT);
}

/// 初期化関数 (fCombatStepAdvanceDistance)。
pub fn initialize_setting_combat_step_advance_distance() {
    initialize_setting(&COMBAT_STEP_ADVANCE_DISTANCE);
}

/// 初期化関数 (fCombatSpeakAttackChance)。
pub fn initialize_setting_combat_speak_attack_chance() {
    initialize_setting(&COMBAT_SPEAK_ATTACK_CHANCE);
}

/// 初期化関数 (fCombatSpeakPowerAttackChance)。
pub fn initialize_setting_combat_speak_power_attack_chance() {
    initialize_setting(&COMBAT_SPEAK_POWER_ATTACK_CHANCE);
}

/// 初期化関数 (fCombatSpeakTauntChance)。
pub fn initialize_setting_combat_speak_taunt_chance() {
    initialize_setting(&COMBAT_SPEAK_TAUNT_CHANCE);
}

/// 初期化関数 (fCombatSpeakHitChance)。
pub fn initialize_setting_combat_speak_hit_chance() {
    initialize_setting(&COMBAT_SPEAK_HIT_CHANCE);
}

/// 初期化関数 (fCombatSpeakHitThreshold)。
pub fn initialize_setting_combat_speak_hit_threshold() {
    initialize_setting(&COMBAT_SPEAK_HIT_THRESHOLD);
}

/// 初期化関数 (fCombatForwardAttackChance)。
pub fn initialize_setting_combat_forward_attack_chance() {
    initialize_setting(&COMBAT_FORWARD_ATTACK_CHANCE);
}

/// 初期化関数 (fCombatAdvanceNormalAttackChance)。
pub fn initialize_setting_combat_advance_normal_attack_chance() {
    initialize_setting(&COMBAT_ADVANCE_NORMAL_ATTACK_CHANCE);
}

/// 初期化関数 (fCombatBetweenAdvanceTimer)。
pub fn initialize_setting_combat_between_advance_timer() {
    initialize_setting(&COMBAT_BETWEEN_ADVANCE_TIMER);
}

/// 初期化関数 (fCombatStaffTimer)。
pub fn initialize_setting_combat_staff_timer() {
    initialize_setting(&COMBAT_STAFF_TIMER);
}

/// 初期化関数 (fKnockdownAgilBase)。
pub fn initialize_setting_knockdown_agil_base() {
    initialize_setting(&KNOCKDOWN_AGIL_BASE);
}

/// 初期化関数 (fKnockdownAgilMult)。
pub fn initialize_setting_knockdown_agil_mult() {
    initialize_setting(&KNOCKDOWN_AGIL_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、27 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fKnockdownDamageBase)。
pub fn initialize_setting_knockdown_damage_base() {
    initialize_setting(&KNOCKDOWN_DAMAGE_BASE);
}

/// 初期化関数 (fKnockdownDamageMult)。
pub fn initialize_setting_knockdown_damage_mult() {
    initialize_setting(&KNOCKDOWN_DAMAGE_MULT);
}

/// 初期化関数 (fKnockdownChance)。
pub fn initialize_setting_knockdown_chance() {
    initialize_setting(&KNOCKDOWN_CHANCE);
}

/// 初期化関数 (fKnockbackAgilBase)。
pub fn initialize_setting_knockback_agil_base() {
    initialize_setting(&KNOCKBACK_AGIL_BASE);
}

/// 初期化関数 (fKnockbackAgilMult)。
pub fn initialize_setting_knockback_agil_mult() {
    initialize_setting(&KNOCKBACK_AGIL_MULT);
}

/// 初期化関数 (fKnockbackDamageBase)。
pub fn initialize_setting_knockback_damage_base() {
    initialize_setting(&KNOCKBACK_DAMAGE_BASE);
}

/// 初期化関数 (fKnockbackDamageMult)。
pub fn initialize_setting_knockback_damage_mult() {
    initialize_setting(&KNOCKBACK_DAMAGE_MULT);
}

/// 初期化関数 (fKnockbackForceMax)。
pub fn initialize_setting_knockback_force_max() {
    initialize_setting(&KNOCKBACK_FORCE_MAX);
}

/// 初期化関数 (fKnockbackTime)。
pub fn initialize_setting_knockback_time() {
    initialize_setting(&KNOCKBACK_TIME);
}

/// 初期化関数 (fFatigueAttackWeaponBase)。
pub fn initialize_setting_fatigue_attack_weapon_base() {
    initialize_setting(&FATIGUE_ATTACK_WEAPON_BASE);
}

/// 初期化関数 (fFatigueAttackWeaponMult)。
pub fn initialize_setting_fatigue_attack_weapon_mult() {
    initialize_setting(&FATIGUE_ATTACK_WEAPON_MULT);
}

/// 初期化関数 (fPowerAttackFatiguePenalty)。
pub fn initialize_setting_power_attack_fatigue_penalty() {
    initialize_setting(&POWER_ATTACK_FATIGUE_PENALTY);
}

/// 初期化関数 (fFatigueBlockBase)。
pub fn initialize_setting_fatigue_block_base() {
    initialize_setting(&FATIGUE_BLOCK_BASE);
}

/// 初期化関数 (fFatigueBlockMult)。
pub fn initialize_setting_fatigue_block_mult() {
    initialize_setting(&FATIGUE_BLOCK_MULT);
}

/// 初期化関数 (fFatigueBlockSkillBase)。
pub fn initialize_setting_fatigue_block_skill_base() {
    initialize_setting(&FATIGUE_BLOCK_SKILL_BASE);
}

/// 初期化関数 (fFatigueBlockSkillMult)。
pub fn initialize_setting_fatigue_block_skill_mult() {
    initialize_setting(&FATIGUE_BLOCK_SKILL_MULT);
}

/// 初期化関数 (fMarksmanFatigueBurnPerSecond)。
pub fn initialize_setting_marksman_fatigue_burn_per_second() {
    initialize_setting(&MARKSMAN_FATIGUE_BURN_PER_SECOND);
}

/// 初期化関数 (iMarksmanFatigueBurnPerSecondSkill)。
pub fn initialize_setting_marksman_fatigue_burn_per_second_skill() {
    initialize_setting(&MARKSMAN_FATIGUE_BURN_PER_SECOND_SKILL);
}

/// 初期化関数 (fMarksmanFatigueBurnPerShot)。
pub fn initialize_setting_marksman_fatigue_burn_per_shot() {
    initialize_setting(&MARKSMAN_FATIGUE_BURN_PER_SHOT);
}

/// 初期化関数 (fFleeDistanceExterior)。
pub fn initialize_setting_flee_distance_exterior() {
    initialize_setting(&FLEE_DISTANCE_EXTERIOR);
}

/// 初期化関数 (fFleeDistanceInterior)。
pub fn initialize_setting_flee_distance_interior() {
    initialize_setting(&FLEE_DISTANCE_INTERIOR);
}

/// 初期化関数 (fFleeDoneDistanceExterior)。
pub fn initialize_setting_flee_done_distance_exterior() {
    initialize_setting(&FLEE_DONE_DISTANCE_EXTERIOR);
}

/// 初期化関数 (fFleeDoneDistanceInterior)。
pub fn initialize_setting_flee_done_distance_interior() {
    initialize_setting(&FLEE_DONE_DISTANCE_INTERIOR);
}

/// 初期化関数 (fAICombatFleeScoreThreshold)。
pub fn initialize_setting_ai_combat_flee_score_threshold() {
    initialize_setting(&AI_COMBAT_FLEE_SCORE_THRESHOLD);
}

/// 初期化関数 (fGunSpreadCondBase)。
pub fn initialize_setting_gun_spread_cond_base() {
    initialize_setting(&GUN_SPREAD_COND_BASE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、28 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fGunSpreadCondMult)。
pub fn initialize_setting_gun_spread_cond_mult() {
    initialize_setting(&GUN_SPREAD_COND_MULT);
}

/// 初期化関数 (fGunSpreadSkillBase)。
pub fn initialize_setting_gun_spread_skill_base() {
    initialize_setting(&GUN_SPREAD_SKILL_BASE);
}

/// 初期化関数 (fGunSpreadSkillMult)。
pub fn initialize_setting_gun_spread_skill_mult() {
    initialize_setting(&GUN_SPREAD_SKILL_MULT);
}

/// 初期化関数 (fGunSpreadArmBase)。
pub fn initialize_setting_gun_spread_arm_base() {
    initialize_setting(&GUN_SPREAD_ARM_BASE);
}

/// 初期化関数 (fGunSpreadArmMult)。
pub fn initialize_setting_gun_spread_arm_mult() {
    initialize_setting(&GUN_SPREAD_ARM_MULT);
}

/// 初期化関数 (fGunSpreadNPCArmBase)。
pub fn initialize_setting_gun_spread_npc_arm_base() {
    initialize_setting(&GUN_SPREAD_NPC_ARM_BASE);
}

/// 初期化関数 (fGunSpreadNPCArmMult)。
pub fn initialize_setting_gun_spread_npc_arm_mult() {
    initialize_setting(&GUN_SPREAD_NPC_ARM_MULT);
}

/// 初期化関数 (fGunSpreadHeadBase)。
pub fn initialize_setting_gun_spread_head_base() {
    initialize_setting(&GUN_SPREAD_HEAD_BASE);
}

/// 初期化関数 (fGunSpreadHeadMult)。
pub fn initialize_setting_gun_spread_head_mult() {
    initialize_setting(&GUN_SPREAD_HEAD_MULT);
}

/// 初期化関数 (fGunSpreadDriftBase)。
pub fn initialize_setting_gun_spread_drift_base() {
    initialize_setting(&GUN_SPREAD_DRIFT_BASE);
}

/// 初期化関数 (fGunSpreadDriftMult)。
pub fn initialize_setting_gun_spread_drift_mult() {
    initialize_setting(&GUN_SPREAD_DRIFT_MULT);
}

/// 初期化関数 (fGunSpreadIronSightsBase)。
pub fn initialize_setting_gun_spread_iron_sights_base() {
    initialize_setting(&GUN_SPREAD_IRON_SIGHTS_BASE);
}

/// 初期化関数 (fGunSpreadIronSightsMult)。
pub fn initialize_setting_gun_spread_iron_sights_mult() {
    initialize_setting(&GUN_SPREAD_IRON_SIGHTS_MULT);
}

/// 初期化関数 (fGunSpreadCrouchBase)。
pub fn initialize_setting_gun_spread_crouch_base() {
    initialize_setting(&GUN_SPREAD_CROUCH_BASE);
}

/// 初期化関数 (fGunSpreadCrouchMult)。
pub fn initialize_setting_gun_spread_crouch_mult() {
    initialize_setting(&GUN_SPREAD_CROUCH_MULT);
}

/// 初期化関数 (fGunSpreadWalkBase)。
pub fn initialize_setting_gun_spread_walk_base() {
    initialize_setting(&GUN_SPREAD_WALK_BASE);
}

/// 初期化関数 (fGunSpreadWalkMult)。
pub fn initialize_setting_gun_spread_walk_mult() {
    initialize_setting(&GUN_SPREAD_WALK_MULT);
}

/// 初期化関数 (fGunSpreadRunBase)。
pub fn initialize_setting_gun_spread_run_base() {
    initialize_setting(&GUN_SPREAD_RUN_BASE);
}

/// 初期化関数 (fGunSpreadRunMult)。
pub fn initialize_setting_gun_spread_run_mult() {
    initialize_setting(&GUN_SPREAD_RUN_MULT);
}

/// 初期化関数 (fGunShellRotateSpeed)。
pub fn initialize_setting_gun_shell_rotate_speed() {
    initialize_setting(&GUN_SHELL_ROTATE_SPEED);
}

/// 初期化関数 (fGunShellEjectSpeed)。
pub fn initialize_setting_gun_shell_eject_speed() {
    initialize_setting(&GUN_SHELL_EJECT_SPEED);
}

/// 初期化関数 (fGunShellLifetime)。
pub fn initialize_setting_gun_shell_lifetime() {
    initialize_setting(&GUN_SHELL_LIFETIME);
}

/// 初期化関数 (fGunShellDirectionRandomize)。
pub fn initialize_setting_gun_shell_direction_randomize() {
    initialize_setting(&GUN_SHELL_DIRECTION_RANDOMIZE);
}

/// 初期化関数 (fGunShellRotateRandomize)。
pub fn initialize_setting_gun_shell_rotate_randomize() {
    initialize_setting(&GUN_SHELL_ROTATE_RANDOMIZE);
}

/// 初期化関数 (fGunShellCameraDistance)。
pub fn initialize_setting_gun_shell_camera_distance() {
    initialize_setting(&GUN_SHELL_CAMERA_DISTANCE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、29 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fGunDecalCameraDistance)。
pub fn initialize_setting_gun_decal_camera_distance() {
    initialize_setting(&GUN_DECAL_CAMERA_DISTANCE);
}

/// 初期化関数 (fGunParticleCameraDistance)。
pub fn initialize_setting_gun_particle_camera_distance() {
    initialize_setting(&GUN_PARTICLE_CAMERA_DISTANCE);
}

/// 初期化関数 (fGunReferenceSkill)。
pub fn initialize_setting_gun_reference_skill() {
    initialize_setting(&GUN_REFERENCE_SKILL);
}

/// 初期化関数 (fDebrisFadeTime)。
pub fn initialize_setting_debris_fade_time() {
    initialize_setting(&DEBRIS_FADE_TIME);
}

/// 初期化関数 (iDebrisMaxCount)。
pub fn initialize_setting_debris_max_count() {
    initialize_setting(&DEBRIS_MAX_COUNT);
}

/// 初期化関数 (fNonAttackGunWobbleMult)。
pub fn initialize_setting_non_attack_gun_wobble_mult() {
    initialize_setting(&NON_ATTACK_GUN_WOBBLE_MULT);
}

/// 初期化関数 (fGunWobbleMultScope)。
pub fn initialize_setting_gun_wobble_mult_scope() {
    initialize_setting(&GUN_WOBBLE_MULT_SCOPE);
}

/// 初期化関数 (fGunWobbleChaseDriftTime)。
pub fn initialize_setting_gun_wobble_chase_drift_time() {
    initialize_setting(&GUN_WOBBLE_CHASE_DRIFT_TIME);
}

/// 初期化関数 (fGrenadeAgeMax)。
pub fn initialize_setting_grenade_age_max() {
    initialize_setting(&GRENADE_AGE_MAX);
}

/// 初期化関数 (fMineAgeMax)。
pub fn initialize_setting_mine_age_max() {
    initialize_setting(&MINE_AGE_MAX);
}

/// 初期化関数 (fArrowSpeedMult)。
pub fn initialize_setting_arrow_speed_mult() {
    initialize_setting(&ARROW_SPEED_MULT);
}

/// 初期化関数 (fArrowAgeMax)。
pub fn initialize_setting_arrow_age_max() {
    initialize_setting(&ARROW_AGE_MAX);
}

/// 初期化関数 (fArrowBounceRotateSpeed)。
pub fn initialize_setting_arrow_bounce_rotate_speed() {
    initialize_setting(&ARROW_BOUNCE_ROTATE_SPEED);
}

/// 初期化関数 (fArrowBounceLinearSpeed)。
pub fn initialize_setting_arrow_bounce_linear_speed() {
    initialize_setting(&ARROW_BOUNCE_LINEAR_SPEED);
}

/// 初期化関数 (fArrowBounceBlockPercentage)。
pub fn initialize_setting_arrow_bounce_block_percentage() {
    initialize_setting(&ARROW_BOUNCE_BLOCK_PERCENTAGE);
}

/// 初期化関数 (fArrowGravityBase)。
pub fn initialize_setting_arrow_gravity_base() {
    initialize_setting(&ARROW_GRAVITY_BASE);
}

/// 初期化関数 (fArrowGravityMult)。
pub fn initialize_setting_arrow_gravity_mult() {
    initialize_setting(&ARROW_GRAVITY_MULT);
}

/// 初期化関数 (fArrowGravityMin)。
pub fn initialize_setting_arrow_gravity_min() {
    initialize_setting(&ARROW_GRAVITY_MIN);
}

/// 初期化関数 (fArrowBowTimerBase)。
pub fn initialize_setting_arrow_bow_timer_base() {
    initialize_setting(&ARROW_BOW_TIMER_BASE);
}

/// 初期化関数 (fArrowBowTimerMult)。
pub fn initialize_setting_arrow_bow_timer_mult() {
    initialize_setting(&ARROW_BOW_TIMER_MULT);
}

/// 初期化関数 (fArrowWeakSpeed)。
pub fn initialize_setting_arrow_weak_speed() {
    initialize_setting(&ARROW_WEAK_SPEED);
}

/// 初期化関数 (fArrowWeakGravity)。
pub fn initialize_setting_arrow_weak_gravity() {
    initialize_setting(&ARROW_WEAK_GRAVITY);
}

/// 初期化関数 (fIronSightsFOVTimeChange)。
pub fn initialize_setting_iron_sights_fov_time_change() {
    initialize_setting(&IRON_SIGHTS_FOV_TIME_CHANGE);
}

/// 初期化関数 (fVATSTargetFOVMultNear)。
pub fn initialize_setting_vats_target_fov_mult_near() {
    initialize_setting(&VATS_TARGET_FOV_MULT_NEAR);
}

/// 初期化関数 (fVATSTargetFOVMultFar)。
pub fn initialize_setting_vats_target_fov_mult_far() {
    initialize_setting(&VATS_TARGET_FOV_MULT_FAR);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、30 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fVATSTargetFOVMultFarDist)。
pub fn initialize_setting_vats_target_fov_mult_far_dist() {
    initialize_setting(&VATS_TARGET_FOV_MULT_FAR_DIST);
}

/// 初期化関数 (fVATSTargetFOVMinDist)。
pub fn initialize_setting_vats_target_fov_min_dist() {
    initialize_setting(&VATS_TARGET_FOV_MIN_DIST);
}

/// 初期化関数 (fVATSTargetFOVMinFOV)。
pub fn initialize_setting_vats_target_fov_min_fov() {
    initialize_setting(&VATS_TARGET_FOV_MIN_FOV);
}

/// 初期化関数 (fVATSTargetRotateMult)。
pub fn initialize_setting_vats_target_rotate_mult() {
    initialize_setting(&VATS_TARGET_ROTATE_MULT);
}

/// 初期化関数 (fVATSTargetScanRotateMult)。
pub fn initialize_setting_vats_target_scan_rotate_mult() {
    initialize_setting(&VATS_TARGET_SCAN_ROTATE_MULT);
}

/// 初期化関数 (fVATSTargetActorZMultNear)。
pub fn initialize_setting_vats_target_actor_z_mult_near() {
    initialize_setting(&VATS_TARGET_ACTOR_Z_MULT_NEAR);
}

/// 初期化関数 (fVATSTargetActorZMultFar)。
pub fn initialize_setting_vats_target_actor_z_mult_far() {
    initialize_setting(&VATS_TARGET_ACTOR_Z_MULT_FAR);
}

/// 初期化関数 (fVATSTargetActorZMultFarDist)。
pub fn initialize_setting_vats_target_actor_z_mult_far_dist() {
    initialize_setting(&VATS_TARGET_ACTOR_Z_MULT_FAR_DIST);
}

/// 初期化関数 (fVATSTargetActorHeightPanMult)。
pub fn initialize_setting_vats_target_actor_height_pan_mult() {
    initialize_setting(&VATS_TARGET_ACTOR_HEIGHT_PAN_MULT);
}

/// 初期化関数 (fVATSMoveCameraXPercent)。
pub fn initialize_setting_vats_move_camera_x_percent() {
    initialize_setting(&VATS_MOVE_CAMERA_X_PERCENT);
}

/// 初期化関数 (fVATSMoveCameraYPercent)。
pub fn initialize_setting_vats_move_camera_y_percent() {
    initialize_setting(&VATS_MOVE_CAMERA_Y_PERCENT);
}

/// 初期化関数 (fVATSMoveCameraMaxSpeed)。
pub fn initialize_setting_vats_move_camera_max_speed() {
    initialize_setting(&VATS_MOVE_CAMERA_MAX_SPEED);
}

/// 初期化関数 (fVATSMoveCameraLimbPercent)。
pub fn initialize_setting_vats_move_camera_limb_percent() {
    initialize_setting(&VATS_MOVE_CAMERA_LIMB_PERCENT);
}

/// 初期化関数 (fVATSMoveCameraLimbMult)。
pub fn initialize_setting_vats_move_camera_limb_mult() {
    initialize_setting(&VATS_MOVE_CAMERA_LIMB_MULT);
}

/// 初期化関数 (fProjectileMaxDistance)。
pub fn initialize_setting_projectile_max_distance() {
    initialize_setting(&PROJECTILE_MAX_DISTANCE);
}

/// 初期化関数 (iAimingNumIterations)。
pub fn initialize_setting_aiming_num_iterations() {
    initialize_setting(&AIMING_NUM_ITERATIONS);
}

/// 初期化関数 (iArrowInventoryChance)。
pub fn initialize_setting_arrow_inventory_chance() {
    initialize_setting(&ARROW_INVENTORY_CHANCE);
}

/// 初期化関数 (iArrowMaxRefCount)。
pub fn initialize_setting_arrow_max_ref_count() {
    initialize_setting(&ARROW_MAX_REF_COUNT);
}

/// 初期化関数 (fArrowFakeMass)。
pub fn initialize_setting_arrow_fake_mass() {
    initialize_setting(&ARROW_FAKE_MASS);
}

/// 初期化関数 (fProjectileCollisionImpulseScale)。
pub fn initialize_setting_projectile_collision_impulse_scale() {
    initialize_setting(&PROJECTILE_COLLISION_IMPULSE_SCALE);
}

/// 初期化関数 (fProjectileKnockMultClutter)。
pub fn initialize_setting_projectile_knock_mult_clutter() {
    initialize_setting(&PROJECTILE_KNOCK_MULT_CLUTTER);
}

/// 初期化関数 (fProjectileKnockMultProp)。
pub fn initialize_setting_projectile_knock_mult_prop() {
    initialize_setting(&PROJECTILE_KNOCK_MULT_PROP);
}

/// 初期化関数 (fProjectileKnockMultBiped)。
pub fn initialize_setting_projectile_knock_mult_biped() {
    initialize_setting(&PROJECTILE_KNOCK_MULT_BIPED);
}

/// 初期化関数 (fProjectileKnockMultTrap)。
pub fn initialize_setting_projectile_knock_mult_trap() {
    initialize_setting(&PROJECTILE_KNOCK_MULT_TRAP);
}

/// 初期化関数 (fProjectileKnockMinMass)。
pub fn initialize_setting_projectile_knock_min_mass() {
    initialize_setting(&PROJECTILE_KNOCK_MIN_MASS);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、31 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fMineExteriorRadiusMult)。
pub fn initialize_setting_mine_exterior_radius_mult() {
    initialize_setting(&MINE_EXTERIOR_RADIUS_MULT);
}

/// 初期化関数 (iMineDisarmExperience)。
pub fn initialize_setting_mine_disarm_experience() {
    initialize_setting(&MINE_DISARM_EXPERIENCE);
}

/// 初期化関数 (fArrowOptimalDistance)。
pub fn initialize_setting_arrow_optimal_distance() {
    initialize_setting(&ARROW_OPTIMAL_DISTANCE);
}

/// 初期化関数 (fArrowMaxDistance)。
pub fn initialize_setting_arrow_max_distance() {
    initialize_setting(&ARROW_MAX_DISTANCE);
}

/// 初期化関数 (fGrenadeRestitution)。
pub fn initialize_setting_grenade_restitution() {
    initialize_setting(&GRENADE_RESTITUTION);
}

/// 初期化関数 (fGrenadeFriction)。
pub fn initialize_setting_grenade_friction() {
    initialize_setting(&GRENADE_FRICTION);
}

/// 初期化関数 (fProjectileInventoryGrenadeTimer)。
pub fn initialize_setting_projectile_inventory_grenade_timer() {
    initialize_setting(&PROJECTILE_INVENTORY_GRENADE_TIMER);
}

/// 初期化関数 (fProjectileInventoryGrenadeFreakoutTime)。
pub fn initialize_setting_projectile_inventory_grenade_freakout_time() {
    initialize_setting(&PROJECTILE_INVENTORY_GRENADE_FREAKOUT_TIME);
}

/// 初期化関数 (iProjectileMineShooterCanTrigger)。
pub fn initialize_setting_projectile_mine_shooter_can_trigger() {
    initialize_setting(&PROJECTILE_MINE_SHOOTER_CAN_TRIGGER);
}

/// 初期化関数 (fRockitDamageBonusWeightMult)。
pub fn initialize_setting_rockit_damage_bonus_weight_mult() {
    initialize_setting(&ROCKIT_DAMAGE_BONUS_WEIGHT_MULT);
}

/// 初期化関数 (fRockitDamageBonusWeightMin)。
pub fn initialize_setting_rockit_damage_bonus_weight_min() {
    initialize_setting(&ROCKIT_DAMAGE_BONUS_WEIGHT_MIN);
}

/// 初期化関数 (fMinesDelayMin)。
pub fn initialize_setting_mines_delay_min() {
    initialize_setting(&MINES_DELAY_MIN);
}

/// 初期化関数 (fMinesBlinkMax)。
pub fn initialize_setting_mines_blink_max() {
    initialize_setting(&MINES_BLINK_MAX);
}

/// 初期化関数 (fMinesBlinkSlow)。
pub fn initialize_setting_mines_blink_slow() {
    initialize_setting(&MINES_BLINK_SLOW);
}

/// 初期化関数 (fMinesBlinkFast)。
pub fn initialize_setting_mines_blink_fast() {
    initialize_setting(&MINES_BLINK_FAST);
}

/// 初期化関数 (fEnemyHealthBarTimer)。
pub fn initialize_setting_enemy_health_bar_timer() {
    initialize_setting(&ENEMY_HEALTH_BAR_TIMER);
}

/// 初期化関数 (fCombatMaxHoldScore)。
pub fn initialize_setting_combat_max_hold_score() {
    initialize_setting(&COMBAT_MAX_HOLD_SCORE);
}

/// 初期化関数 (fWeaponClutterKnockMult)。
pub fn initialize_setting_weapon_clutter_knock_mult() {
    initialize_setting(&WEAPON_CLUTTER_KNOCK_MULT);
}

/// 初期化関数 (fWeaponClutterKnockMaxWeaponMass)。
pub fn initialize_setting_weapon_clutter_knock_max_weapon_mass() {
    initialize_setting(&WEAPON_CLUTTER_KNOCK_MAX_WEAPON_MASS);
}

/// 初期化関数 (fWeaponClutterKnockMinClutterMass)。
pub fn initialize_setting_weapon_clutter_knock_min_clutter_mass() {
    initialize_setting(&WEAPON_CLUTTER_KNOCK_MIN_CLUTTER_MASS);
}

/// 初期化関数 (fWeaponClutterKnockBipedScale)。
pub fn initialize_setting_weapon_clutter_knock_biped_scale() {
    initialize_setting(&WEAPON_CLUTTER_KNOCK_BIPED_SCALE);
}

/// 初期化関数 (sBloodParticleDefault)。
pub fn initialize_setting_blood_particle_default() {
    initialize_setting(&BLOOD_PARTICLE_DEFAULT);
}

/// 初期化関数 (sDismemberParticleDefault)。
pub fn initialize_setting_dismember_particle_default() {
    initialize_setting(&DISMEMBER_PARTICLE_DEFAULT);
}

/// 初期化関数 (sDismemberRobotParticleDefault)。
pub fn initialize_setting_dismember_robot_particle_default() {
    initialize_setting(&DISMEMBER_ROBOT_PARTICLE_DEFAULT);
}

/// 初期化関数 (sBloodTextureDefault)。
pub fn initialize_setting_blood_texture_default() {
    initialize_setting(&BLOOD_TEXTURE_DEFAULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、32 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (sBloodParticleMeleeDefault)。
pub fn initialize_setting_blood_particle_melee_default() {
    initialize_setting(&BLOOD_PARTICLE_MELEE_DEFAULT);
}

/// 初期化関数 (sImpactParticleMetalDefault)。
pub fn initialize_setting_impact_particle_metal_default() {
    initialize_setting(&IMPACT_PARTICLE_METAL_DEFAULT);
}

/// 初期化関数 (sImpactParticleConcreteDefault)。
pub fn initialize_setting_impact_particle_concrete_default() {
    initialize_setting(&IMPACT_PARTICLE_CONCRETE_DEFAULT);
}

/// 初期化関数 (sImpactParticleWoodDefault)。
pub fn initialize_setting_impact_particle_wood_default() {
    initialize_setting(&IMPACT_PARTICLE_WOOD_DEFAULT);
}

/// 初期化関数 (fDeathForceForceMin)。
pub fn initialize_setting_death_force_force_min() {
    initialize_setting(&DEATH_FORCE_FORCE_MIN);
}

/// 初期化関数 (fDeathForceForceMax)。
pub fn initialize_setting_death_force_force_max() {
    initialize_setting(&DEATH_FORCE_FORCE_MAX);
}

/// 初期化関数 (fDeathForceDamageMin)。
pub fn initialize_setting_death_force_damage_min() {
    initialize_setting(&DEATH_FORCE_DAMAGE_MIN);
}

/// 初期化関数 (fDeathForceDamageMax)。
pub fn initialize_setting_death_force_damage_max() {
    initialize_setting(&DEATH_FORCE_DAMAGE_MAX);
}

/// 初期化関数 (fDeathForceRangedForceMin)。
pub fn initialize_setting_death_force_ranged_force_min() {
    initialize_setting(&DEATH_FORCE_RANGED_FORCE_MIN);
}

/// 初期化関数 (fDeathForceRangedForceMax)。
pub fn initialize_setting_death_force_ranged_force_max() {
    initialize_setting(&DEATH_FORCE_RANGED_FORCE_MAX);
}

/// 初期化関数 (fDeathForceRangedDamageMin)。
pub fn initialize_setting_death_force_ranged_damage_min() {
    initialize_setting(&DEATH_FORCE_RANGED_DAMAGE_MIN);
}

/// 初期化関数 (fDeathForceRangedDamageMax)。
pub fn initialize_setting_death_force_ranged_damage_max() {
    initialize_setting(&DEATH_FORCE_RANGED_DAMAGE_MAX);
}

/// 初期化関数 (iAINPCRacePowerChance)。
pub fn initialize_setting_ainpc_race_power_chance() {
    initialize_setting(&AINPC_RACE_POWER_CHANCE);
}

/// 初期化関数 (sNormalWeaponsResisted)。
pub fn initialize_setting_normal_weapons_resisted() {
    initialize_setting(&NORMAL_WEAPONS_RESISTED);
}

/// 初期化関数 (iCombatHighPriorityModifier)。
pub fn initialize_setting_combat_high_priority_modifier() {
    initialize_setting(&COMBAT_HIGH_PRIORITY_MODIFIER);
}

/// 初期化関数 (fAICombatUnreachableTargetPriorityMult)。
pub fn initialize_setting_ai_combat_unreachable_target_priority_mult() {
    initialize_setting(&AI_COMBAT_UNREACHABLE_TARGET_PRIORITY_MULT);
}

/// 初期化関数 (fAICombatNoTargetLOSPriorityMult)。
pub fn initialize_setting_ai_combat_no_target_los_priority_mult() {
    initialize_setting(&AI_COMBAT_NO_TARGET_LOS_PRIORITY_MULT);
}

/// 初期化関数 (iPerkAttackDisarmChance)。
pub fn initialize_setting_perk_attack_disarm_chance() {
    initialize_setting(&PERK_ATTACK_DISARM_CHANCE);
}

/// 初期化関数 (iPerkBlockDisarmChance)。
pub fn initialize_setting_perk_block_disarm_chance() {
    initialize_setting(&PERK_BLOCK_DISARM_CHANCE);
}

/// 初期化関数 (iPerkBlockStaggerChance)。
pub fn initialize_setting_perk_block_stagger_chance() {
    initialize_setting(&PERK_BLOCK_STAGGER_CHANCE);
}

/// 初期化関数 (iPerkMarksmanKnockdownChance)。
pub fn initialize_setting_perk_marksman_knockdown_chance() {
    initialize_setting(&PERK_MARKSMAN_KNOCKDOWN_CHANCE);
}

/// 初期化関数 (iPerkMarksmanParalyzeChance)。
pub fn initialize_setting_perk_marksman_paralyze_chance() {
    initialize_setting(&PERK_MARKSMAN_PARALYZE_CHANCE);
}

/// 初期化関数 (iPerkHandToHandBlockRecoilChance)。
pub fn initialize_setting_perk_hand_to_hand_block_recoil_chance() {
    initialize_setting(&PERK_HAND_TO_HAND_BLOCK_RECOIL_CHANCE);
}

/// 初期化関数 (fPerkLightArmorMasterRatingMult)。
pub fn initialize_setting_perk_light_armor_master_rating_mult() {
    initialize_setting(&PERK_LIGHT_ARMOR_MASTER_RATING_MULT);
}

/// 初期化関数 (iPerkLightArmorMasterMinSum)。
pub fn initialize_setting_perk_light_armor_master_min_sum() {
    initialize_setting(&PERK_LIGHT_ARMOR_MASTER_MIN_SUM);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、33 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fCombatGiantCreatureReachMult)。
pub fn initialize_setting_combat_giant_creature_reach_mult() {
    initialize_setting(&COMBAT_GIANT_CREATURE_REACH_MULT);
}

/// 初期化関数 (fCreatureDefaultTurningSpeed)。
pub fn initialize_setting_creature_default_turning_speed() {
    initialize_setting(&CREATURE_DEFAULT_TURNING_SPEED);
}

/// 初期化関数 (iCombatCastDrainMinimumValue)。
pub fn initialize_setting_combat_cast_drain_minimum_value() {
    initialize_setting(&COMBAT_CAST_DRAIN_MINIMUM_VALUE);
}

/// 初期化関数 (fCombatLineOfSightTimer)。
pub fn initialize_setting_combat_line_of_sight_timer() {
    initialize_setting(&COMBAT_LINE_OF_SIGHT_TIMER);
}

/// 初期化関数 (fCombatCollectAlliesTimer)。
pub fn initialize_setting_combat_collect_allies_timer() {
    initialize_setting(&COMBAT_COLLECT_ALLIES_TIMER);
}

/// 初期化関数 (fCombatMonitorBuffsTimer)。
pub fn initialize_setting_combat_monitor_buffs_timer() {
    initialize_setting(&COMBAT_MONITOR_BUFFS_TIMER);
}

/// 初期化関数 (fCombatInTheWayTimer)。
pub fn initialize_setting_combat_in_the_way_timer() {
    initialize_setting(&COMBAT_IN_THE_WAY_TIMER);
}

/// 初期化関数 (fCombatBuffStandoffTimer)。
pub fn initialize_setting_combat_buff_standoff_timer() {
    initialize_setting(&COMBAT_BUFF_STANDOFF_TIMER);
}

/// 初期化関数 (fCombatBuffMaxTimer)。
pub fn initialize_setting_combat_buff_max_timer() {
    initialize_setting(&COMBAT_BUFF_MAX_TIMER);
}

/// 初期化関数 (fCombatRangedStandoffTimer)。
pub fn initialize_setting_combat_ranged_standoff_timer() {
    initialize_setting(&COMBAT_RANGED_STANDOFF_TIMER);
}

/// 初期化関数 (iAICombatMaxAllySummonCount)。
pub fn initialize_setting_ai_combat_max_ally_summon_count() {
    initialize_setting(&AI_COMBAT_MAX_ALLY_SUMMON_COUNT);
}

/// 初期化関数 (fAICombatNoAreaEffectAllyDistance)。
pub fn initialize_setting_ai_combat_no_area_effect_ally_distance() {
    initialize_setting(&AI_COMBAT_NO_AREA_EFFECT_ALLY_DISTANCE);
}

/// 初期化関数 (fAICombatTargetUnreachablePriorityMult)。
pub fn initialize_setting_ai_combat_target_unreachable_priority_mult() {
    initialize_setting(&AI_COMBAT_TARGET_UNREACHABLE_PRIORITY_MULT);
}

/// 初期化関数 (fAIUpdateMovementRestrictionsDistance)。
pub fn initialize_setting_ai_update_movement_restrictions_distance() {
    initialize_setting(&AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE);
}

/// 初期化関数 (iAICombatRestoreHealthPercentage)。
pub fn initialize_setting_ai_combat_restore_health_percentage() {
    initialize_setting(&AI_COMBAT_RESTORE_HEALTH_PERCENTAGE);
}

/// 初期化関数 (iAICombatRestoreMagickaPercentage)。
pub fn initialize_setting_ai_combat_restore_magicka_percentage() {
    initialize_setting(&AI_COMBAT_RESTORE_MAGICKA_PERCENTAGE);
}

/// 初期化関数 (iAICombatRestoreFatiguePercentage)。
pub fn initialize_setting_ai_combat_restore_fatigue_percentage() {
    initialize_setting(&AI_COMBAT_RESTORE_FATIGUE_PERCENTAGE);
}

/// 初期化関数 (fAIMagicTimer)。
pub fn initialize_setting_ai_magic_timer() {
    initialize_setting(&AI_MAGIC_TIMER);
}

/// 初期化関数 (iAICombatMinDetection)。
pub fn initialize_setting_ai_combat_min_detection() {
    initialize_setting(&AI_COMBAT_MIN_DETECTION);
}

/// 初期化関数 (sActivateNPCCalmed)。
pub fn initialize_setting_activate_npc_calmed() {
    initialize_setting(&ACTIVATE_NPC_CALMED);
}

/// 初期化関数 (sActivateCreatureCalmed)。
pub fn initialize_setting_activate_creature_calmed() {
    initialize_setting(&ACTIVATE_CREATURE_CALMED);
}

/// 初期化関数 (fCombatVulnerabilityMod)。
pub fn initialize_setting_combat_vulnerability_mod() {
    initialize_setting(&COMBAT_VULNERABILITY_MOD);
}

/// 初期化関数 (fCombatRelativeDamageMod)。
pub fn initialize_setting_combat_relative_damage_mod() {
    initialize_setting(&COMBAT_RELATIVE_DAMAGE_MOD);
}

/// 初期化関数 (fCombatDamageScale)。
pub fn initialize_setting_combat_damage_scale() {
    initialize_setting(&COMBAT_DAMAGE_SCALE);
}

/// 初期化関数 (fCombatDistanceMin)。
pub fn initialize_setting_combat_distance_min() {
    initialize_setting(&COMBAT_DISTANCE_MIN);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、34 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fCheckPositionFallDistance)。
pub fn initialize_setting_check_position_fall_distance() {
    initialize_setting(&CHECK_POSITION_FALL_DISTANCE);
}

/// 初期化関数 (fAICombatSlopeDifference)。
pub fn initialize_setting_ai_combat_slope_difference() {
    initialize_setting(&AI_COMBAT_SLOPE_DIFFERENCE);
}

/// 初期化関数 (fPhysicsDamage1Mass)。
pub fn initialize_setting_physics_damage1_mass() {
    initialize_setting(&PHYSICS_DAMAGE1_MASS);
}

/// 初期化関数 (fPhysicsDamage2Mass)。
pub fn initialize_setting_physics_damage2_mass() {
    initialize_setting(&PHYSICS_DAMAGE2_MASS);
}

/// 初期化関数 (fPhysicsDamage3Mass)。
pub fn initialize_setting_physics_damage3_mass() {
    initialize_setting(&PHYSICS_DAMAGE3_MASS);
}

/// 初期化関数 (fPhysicsDamage1Damage)。
pub fn initialize_setting_physics_damage1_damage() {
    initialize_setting(&PHYSICS_DAMAGE1_DAMAGE);
}

/// 初期化関数 (fPhysicsDamage2Damage)。
pub fn initialize_setting_physics_damage2_damage() {
    initialize_setting(&PHYSICS_DAMAGE2_DAMAGE);
}

/// 初期化関数 (fPhysicsDamage3Damage)。
pub fn initialize_setting_physics_damage3_damage() {
    initialize_setting(&PHYSICS_DAMAGE3_DAMAGE);
}

/// 初期化関数 (fPhysicsDamageSpeedBase)。
pub fn initialize_setting_physics_damage_speed_base() {
    initialize_setting(&PHYSICS_DAMAGE_SPEED_BASE);
}

/// 初期化関数 (fPhysicsDamageSpeedMult)。
pub fn initialize_setting_physics_damage_speed_mult() {
    initialize_setting(&PHYSICS_DAMAGE_SPEED_MULT);
}

/// 初期化関数 (fPhysicsDamageSpeedMin)。
pub fn initialize_setting_physics_damage_speed_min() {
    initialize_setting(&PHYSICS_DAMAGE_SPEED_MIN);
}

/// 初期化関数 (fGetHitPainMult)。
pub fn initialize_setting_get_hit_pain_mult() {
    initialize_setting(&GET_HIT_PAIN_MULT);
}

/// 初期化関数 (fBeamWidthDefault)。
pub fn initialize_setting_beam_width_default() {
    initialize_setting(&BEAM_WIDTH_DEFAULT);
}

/// 初期化関数 (iMessIntactLimbDismemberChance)。
pub fn initialize_setting_mess_intact_limb_dismember_chance() {
    initialize_setting(&MESS_INTACT_LIMB_DISMEMBER_CHANCE);
}

/// 初期化関数 (iMessIntactLimbExplodeBonus)。
pub fn initialize_setting_mess_intact_limb_explode_bonus() {
    initialize_setting(&MESS_INTACT_LIMB_EXPLODE_BONUS);
}

/// 初期化関数 (iMessCrippledLimbExplodeBonus)。
pub fn initialize_setting_mess_crippled_limb_explode_bonus() {
    initialize_setting(&MESS_CRIPPLED_LIMB_EXPLODE_BONUS);
}

/// 初期化関数 (iMessTargetedLimbExplodeBonus)。
pub fn initialize_setting_mess_targeted_limb_explode_bonus() {
    initialize_setting(&MESS_TARGETED_LIMB_EXPLODE_BONUS);
}

/// 初期化関数 (iMessTorsoExplodeChance)。
pub fn initialize_setting_mess_torso_explode_chance() {
    initialize_setting(&MESS_TORSO_EXPLODE_CHANCE);
}

/// 初期化関数 (iCombatCrippledTorsoHitStaggerChance)。
pub fn initialize_setting_combat_crippled_torso_hit_stagger_chance() {
    initialize_setting(&COMBAT_CRIPPLED_TORSO_HIT_STAGGER_CHANCE);
}

/// 初期化関数 (iDismemberBloodDecalCount)。
pub fn initialize_setting_dismember_blood_decal_count() {
    initialize_setting(&DISMEMBER_BLOOD_DECAL_COUNT);
}

/// 初期化関数 (fExplodeLimbRemovalDelay)。
pub fn initialize_setting_explode_limb_removal_delay() {
    initialize_setting(&EXPLODE_LIMB_REMOVAL_DELAY);
}

/// 初期化関数 (fExplodeLimbRemovalDelayVATS)。
pub fn initialize_setting_explode_limb_removal_delay_vats() {
    initialize_setting(&EXPLODE_LIMB_REMOVAL_DELAY_VATS);
}

/// 初期化関数 (fBloodSplatterDuration)。
pub fn initialize_setting_blood_splatter_duration() {
    initialize_setting(&BLOOD_SPLATTER_DURATION);
}

/// 初期化関数 (fBloodSplatterFadeStart)。
pub fn initialize_setting_blood_splatter_fade_start() {
    initialize_setting(&BLOOD_SPLATTER_FADE_START);
}

/// 初期化関数 (fBloodSplatterMinSize)。
pub fn initialize_setting_blood_splatter_min_size() {
    initialize_setting(&BLOOD_SPLATTER_MIN_SIZE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、35 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fBloodSplatterMaxSize)。
pub fn initialize_setting_blood_splatter_max_size() {
    initialize_setting(&BLOOD_SPLATTER_MAX_SIZE);
}

/// 初期化関数 (fBloodSplatterMinOpacity)。
pub fn initialize_setting_blood_splatter_min_opacity() {
    initialize_setting(&BLOOD_SPLATTER_MIN_OPACITY);
}

/// 初期化関数 (fBloodSplatterMaxOpacity)。
pub fn initialize_setting_blood_splatter_max_opacity() {
    initialize_setting(&BLOOD_SPLATTER_MAX_OPACITY);
}

/// 初期化関数 (fBloodSplatterMinOpacity2)。
pub fn initialize_setting_blood_splatter_min_opacity2() {
    initialize_setting(&BLOOD_SPLATTER_MIN_OPACITY2);
}

/// 初期化関数 (fBloodSplatterMaxOpacity2)。
pub fn initialize_setting_blood_splatter_max_opacity2() {
    initialize_setting(&BLOOD_SPLATTER_MAX_OPACITY2);
}

/// 初期化関数 (fBloodSplatterOpacityChance)。
pub fn initialize_setting_blood_splatter_opacity_chance() {
    initialize_setting(&BLOOD_SPLATTER_OPACITY_CHANCE);
}

/// 初期化関数 (fBloodSplatterFlareOffsetScale)。
pub fn initialize_setting_blood_splatter_flare_offset_scale() {
    initialize_setting(&BLOOD_SPLATTER_FLARE_OFFSET_SCALE);
}

/// 初期化関数 (fBloodSplatterFlareSize)。
pub fn initialize_setting_blood_splatter_flare_size() {
    initialize_setting(&BLOOD_SPLATTER_FLARE_SIZE);
}

/// 初期化関数 (fBloodSplatterFlareMult)。
pub fn initialize_setting_blood_splatter_flare_mult() {
    initialize_setting(&BLOOD_SPLATTER_FLARE_MULT);
}

/// 初期化関数 (iBloodSplatterMaxCount)。
pub fn initialize_setting_blood_splatter_max_count() {
    initialize_setting(&BLOOD_SPLATTER_MAX_COUNT);
}

/// 初期化関数 (sBloodSplatterAlpha01OPTFilename)。
pub fn initialize_setting_blood_splatter_alpha01_opt_filename() {
    initialize_setting(&BLOOD_SPLATTER_ALPHA01_OPT_FILENAME);
}

/// 初期化関数 (sBloodSplatterColor01OPTFilename)。
pub fn initialize_setting_blood_splatter_color01_opt_filename() {
    initialize_setting(&BLOOD_SPLATTER_COLOR01_OPT_FILENAME);
}

/// 初期化関数 (sBloodSplatterFlare01Filename)。
pub fn initialize_setting_blood_splatter_flare01_filename() {
    initialize_setting(&BLOOD_SPLATTER_FLARE01_FILENAME);
}

/// 初期化関数 (fBloodSplatterCountBase)。
pub fn initialize_setting_blood_splatter_count_base() {
    initialize_setting(&BLOOD_SPLATTER_COUNT_BASE);
}

/// 初期化関数 (fBloodSplatterCountDamageBase)。
pub fn initialize_setting_blood_splatter_count_damage_base() {
    initialize_setting(&BLOOD_SPLATTER_COUNT_DAMAGE_BASE);
}

/// 初期化関数 (fBloodSplatterCountDamageMult)。
pub fn initialize_setting_blood_splatter_count_damage_mult() {
    initialize_setting(&BLOOD_SPLATTER_COUNT_DAMAGE_MULT);
}

/// 初期化関数 (fBloodSplatterCountRandomMargin)。
pub fn initialize_setting_blood_splatter_count_random_margin() {
    initialize_setting(&BLOOD_SPLATTER_COUNT_RANDOM_MARGIN);
}

/// 初期化関数 (fCombatEnvironmentBloodChance)。
pub fn initialize_setting_combat_environment_blood_chance() {
    initialize_setting(&COMBAT_ENVIRONMENT_BLOOD_CHANCE);
}

/// 初期化関数 (fCombatSneakAttackBonusMult)。
pub fn initialize_setting_combat_sneak_attack_bonus_mult() {
    initialize_setting(&COMBAT_SNEAK_ATTACK_BONUS_MULT);
}

/// 初期化関数 (fCombatDamageBonusSneakingMult)。
pub fn initialize_setting_combat_damage_bonus_sneaking_mult() {
    initialize_setting(&COMBAT_DAMAGE_BONUS_SNEAKING_MULT);
}

/// 初期化関数 (fCombatDamageBonusMeleeSneakingMult)。
pub fn initialize_setting_combat_damage_bonus_melee_sneaking_mult() {
    initialize_setting(&COMBAT_DAMAGE_BONUS_MELEE_SNEAKING_MULT);
}

/// 初期化関数 (fMinimumFatigue)。
pub fn initialize_setting_minimum_fatigue() {
    initialize_setting(&MINIMUM_FATIGUE);
}

/// 初期化関数 (iWeaponCriticalHitDropChance)。
pub fn initialize_setting_weapon_critical_hit_drop_chance() {
    initialize_setting(&WEAPON_CRITICAL_HIT_DROP_CHANCE);
}

/// 初期化関数 (fCombatPlayerLimbDamageMult)。
pub fn initialize_setting_combat_player_limb_damage_mult() {
    initialize_setting(&COMBAT_PLAYER_LIMB_DAMAGE_MULT);
}

/// 初期化関数 (fCombatDismemberedLimbVelocity)。
pub fn initialize_setting_combat_dismembered_limb_velocity() {
    initialize_setting(&COMBAT_DISMEMBERED_LIMB_VELOCITY);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、36 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fCombatUnarmedCritDamageMult)。
pub fn initialize_setting_combat_unarmed_crit_damage_mult() {
    initialize_setting(&COMBAT_UNARMED_CRIT_DAMAGE_MULT);
}

/// 初期化関数 (fAIExplosiveWeaponDamageMult)。
pub fn initialize_setting_ai_explosive_weapon_damage_mult() {
    initialize_setting(&AI_EXPLOSIVE_WEAPON_DAMAGE_MULT);
}

/// 初期化関数 (fAIExplosiveWeaponRangeMult)。
pub fn initialize_setting_ai_explosive_weapon_range_mult() {
    initialize_setting(&AI_EXPLOSIVE_WEAPON_RANGE_MULT);
}

/// 初期化関数 (fDamageArmConditionMult)。
pub fn initialize_setting_damage_arm_condition_mult() {
    initialize_setting(&DAMAGE_ARM_CONDITION_MULT);
}

/// 初期化関数 (fDamageArmConditionBase)。
pub fn initialize_setting_damage_arm_condition_base() {
    initialize_setting(&DAMAGE_ARM_CONDITION_BASE);
}

/// 初期化関数 (iMinClipSizeToAddReloadDelay)。
pub fn initialize_setting_min_clip_size_to_add_reload_delay() {
    initialize_setting(&MIN_CLIP_SIZE_TO_ADD_RELOAD_DELAY);
}

/// 初期化関数 (fUnarmedNPCDPSMult)。
pub fn initialize_setting_unarmed_npcdps_mult() {
    initialize_setting(&UNARMED_NPCDPS_MULT);
}

/// 初期化関数 (fUnarmedCreatureDPSMult)。
pub fn initialize_setting_unarmed_creature_dps_mult() {
    initialize_setting(&UNARMED_CREATURE_DPS_MULT);
}

/// 初期化関数 (fUnarmedDamageMult)。
pub fn initialize_setting_unarmed_damage_mult() {
    initialize_setting(&UNARMED_DAMAGE_MULT);
}

/// 初期化関数 (fVATSDamageToWeaponMult)。
pub fn initialize_setting_vats_damage_to_weapon_mult() {
    initialize_setting(&VATS_DAMAGE_TO_WEAPON_MULT);
}

/// 初期化関数 (fDamageToWeaponGunMult)。
pub fn initialize_setting_damage_to_weapon_gun_mult() {
    initialize_setting(&DAMAGE_TO_WEAPON_GUN_MULT);
}

/// 初期化関数 (fDamageToWeaponEnergyMult)。
pub fn initialize_setting_damage_to_weapon_energy_mult() {
    initialize_setting(&DAMAGE_TO_WEAPON_ENERGY_MULT);
}

/// 初期化関数 (fDamageToWeaponLauncherMult)。
pub fn initialize_setting_damage_to_weapon_launcher_mult() {
    initialize_setting(&DAMAGE_TO_WEAPON_LAUNCHER_MULT);
}

/// 初期化関数 (fDamageToWeaponMeleeMult)。
pub fn initialize_setting_damage_to_weapon_melee_mult() {
    initialize_setting(&DAMAGE_TO_WEAPON_MELEE_MULT);
}

/// 初期化関数 (fArmorRatingMax)。
pub fn initialize_setting_armor_rating_max() {
    initialize_setting(&ARMOR_RATING_MAX);
}

/// 初期化関数 (fArmorRatingBase)。
pub fn initialize_setting_armor_rating_base() {
    initialize_setting(&ARMOR_RATING_BASE);
}

/// 初期化関数 (fArmorRatingMult)。
pub fn initialize_setting_armor_rating_mult() {
    initialize_setting(&ARMOR_RATING_MULT);
}

/// 初期化関数 (fArmorRatingConditionBase)。
pub fn initialize_setting_armor_rating_condition_base() {
    initialize_setting(&ARMOR_RATING_CONDITION_BASE);
}

/// 初期化関数 (fArmorRatingConditionMult)。
pub fn initialize_setting_armor_rating_condition_mult() {
    initialize_setting(&ARMOR_RATING_CONDITION_MULT);
}

/// 初期化関数 (fKnockdownBaseHealthThreshold)。
pub fn initialize_setting_knockdown_base_health_threshold() {
    initialize_setting(&KNOCKDOWN_BASE_HEALTH_THRESHOLD);
}

/// 初期化関数 (fKnockdownCurrentHealthThreshold)。
pub fn initialize_setting_knockdown_current_health_threshold() {
    initialize_setting(&KNOCKDOWN_CURRENT_HEALTH_THRESHOLD);
}

/// 初期化関数 (fPerkSneakAttackMeleeNoviceMult)。
pub fn initialize_setting_perk_sneak_attack_melee_novice_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MELEE_NOVICE_MULT);
}

/// 初期化関数 (fPerkSneakAttackMarksmanNoviceMult)。
pub fn initialize_setting_perk_sneak_attack_marksman_novice_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MARKSMAN_NOVICE_MULT);
}

/// 初期化関数 (fPerkSneakAttackMeleeApprenticeMult)。
pub fn initialize_setting_perk_sneak_attack_melee_apprentice_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MELEE_APPRENTICE_MULT);
}

/// 初期化関数 (fPerkSneakAttackMarksmanApprenticeMult)。
pub fn initialize_setting_perk_sneak_attack_marksman_apprentice_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MARKSMAN_APPRENTICE_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、37 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPerkSneakAttackMeleeJourneymanMult)。
pub fn initialize_setting_perk_sneak_attack_melee_journeyman_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MELEE_JOURNEYMAN_MULT);
}

/// 初期化関数 (fPerkSneakAttackMarksmanJourneymanMult)。
pub fn initialize_setting_perk_sneak_attack_marksman_journeyman_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MARKSMAN_JOURNEYMAN_MULT);
}

/// 初期化関数 (fPerkSneakAttackMeleeExpertMult)。
pub fn initialize_setting_perk_sneak_attack_melee_expert_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MELEE_EXPERT_MULT);
}

/// 初期化関数 (fPerkSneakAttackMarksmanExpertMult)。
pub fn initialize_setting_perk_sneak_attack_marksman_expert_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MARKSMAN_EXPERT_MULT);
}

/// 初期化関数 (fPerkSneakAttackMeleeMasterMult)。
pub fn initialize_setting_perk_sneak_attack_melee_master_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MELEE_MASTER_MULT);
}

/// 初期化関数 (fPerkSneakAttackMarksmanMasterMult)。
pub fn initialize_setting_perk_sneak_attack_marksman_master_mult() {
    initialize_setting(&PERK_SNEAK_ATTACK_MARKSMAN_MASTER_MULT);
}

/// 初期化関数 (iCombatDismemberPartChance)。
pub fn initialize_setting_combat_dismember_part_chance() {
    initialize_setting(&COMBAT_DISMEMBER_PART_CHANCE);
}

/// 初期化関数 (iCombatExplodePartChance)。
pub fn initialize_setting_combat_explode_part_chance() {
    initialize_setting(&COMBAT_EXPLODE_PART_CHANCE);
}

/// 初期化関数 (fVATSThrownWeaponRangeMult)。
pub fn initialize_setting_vats_thrown_weapon_range_mult() {
    initialize_setting(&VATS_THROWN_WEAPON_RANGE_MULT);
}

/// 初期化関数 (fVATSMaxChance)。
pub fn initialize_setting_vats_max_chance() {
    initialize_setting(&VATS_MAX_CHANCE);
}

/// 初期化関数 (fVATSRangeSpreadMax)。
pub fn initialize_setting_vats_range_spread_max() {
    initialize_setting(&VATS_RANGE_SPREAD_MAX);
}

/// 初期化関数 (fVATSHitChanceMult)。
pub fn initialize_setting_vats_hit_chance_mult() {
    initialize_setting(&VATS_HIT_CHANCE_MULT);
}

/// 初期化関数 (fVATSDistanceFactor)。
pub fn initialize_setting_vats_distance_factor() {
    initialize_setting(&VATS_DISTANCE_FACTOR);
}

/// 初期化関数 (fVATSSpreadMult)。
pub fn initialize_setting_vats_spread_mult() {
    initialize_setting(&VATS_SPREAD_MULT);
}

/// 初期化関数 (fVATSScreenPercentFactor)。
pub fn initialize_setting_vats_screen_percent_factor() {
    initialize_setting(&VATS_SCREEN_PERCENT_FACTOR);
}

/// 初期化関数 (fVATSMeleeChanceMult)。
pub fn initialize_setting_vats_melee_chance_mult() {
    initialize_setting(&VATS_MELEE_CHANCE_MULT);
}

/// 初期化関数 (fVATSSkillFactor)。
pub fn initialize_setting_vats_skill_factor() {
    initialize_setting(&VATS_SKILL_FACTOR);
}

/// 初期化関数 (fVATSMeleeArmConditionMult)。
pub fn initialize_setting_vats_melee_arm_condition_mult() {
    initialize_setting(&VATS_MELEE_ARM_CONDITION_MULT);
}

/// 初期化関数 (fVATSMeleeArmConditionBase)。
pub fn initialize_setting_vats_melee_arm_condition_base() {
    initialize_setting(&VATS_MELEE_ARM_CONDITION_BASE);
}

/// 初期化関数 (fVATSStealthMult)。
pub fn initialize_setting_vats_stealth_mult() {
    initialize_setting(&VATS_STEALTH_MULT);
}

/// 初期化関数 (fVATSGrenadeTargetArea)。
pub fn initialize_setting_vats_grenade_target_area() {
    initialize_setting(&VATS_GRENADE_TARGET_AREA);
}

/// 初期化関数 (fVATSGrenadeTargetMelee)。
pub fn initialize_setting_vats_grenade_target_melee() {
    initialize_setting(&VATS_GRENADE_TARGET_MELEE);
}

/// 初期化関数 (fVATSDestructibleMult)。
pub fn initialize_setting_vats_destructible_mult() {
    initialize_setting(&VATS_DESTRUCTIBLE_MULT);
}

/// 初期化関数 (fVATSGrenadeChanceMult)。
pub fn initialize_setting_vats_grenade_chance_mult() {
    initialize_setting(&VATS_GRENADE_CHANCE_MULT);
}

/// 初期化関数 (fVATSGrenadeRangeMult)。
pub fn initialize_setting_vats_grenade_range_mult() {
    initialize_setting(&VATS_GRENADE_RANGE_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、38 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fVATSGrenadeRangeMin)。
pub fn initialize_setting_vats_grenade_range_min() {
    initialize_setting(&VATS_GRENADE_RANGE_MIN);
}

/// 初期化関数 (fVATSGrenadeSkillFactor)。
pub fn initialize_setting_vats_grenade_skill_factor() {
    initialize_setting(&VATS_GRENADE_SKILL_FACTOR);
}

/// 初期化関数 (fVATSRangeSpreadUncertainty)。
pub fn initialize_setting_vats_range_spread_uncertainty() {
    initialize_setting(&VATS_RANGE_SPREAD_UNCERTAINTY);
}

/// 初期化関数 (fCombatGrenadeBounceTimeMin)。
pub fn initialize_setting_combat_grenade_bounce_time_min() {
    initialize_setting(&COMBAT_GRENADE_BOUNCE_TIME_MIN);
}

/// 初期化関数 (fCombatGrenadeBounceTimeMax)。
pub fn initialize_setting_combat_grenade_bounce_time_max() {
    initialize_setting(&COMBAT_GRENADE_BOUNCE_TIME_MAX);
}

/// 初期化関数 (fBSUnitsPerFoot)。
pub fn initialize_setting_bs_units_per_foot() {
    initialize_setting(&BS_UNITS_PER_FOOT);
}

/// 初期化関数 (iActorLuckSkillBase)。
pub fn initialize_setting_actor_luck_skill_base() {
    initialize_setting(&ACTOR_LUCK_SKILL_BASE);
}

/// 初期化関数 (fActorLuckSkillMult)。
pub fn initialize_setting_actor_luck_skill_mult() {
    initialize_setting(&ACTOR_LUCK_SKILL_MULT);
}

/// 初期化関数 (fArmorWeightLightMaxMod)。
pub fn initialize_setting_armor_weight_light_max_mod() {
    initialize_setting(&ARMOR_WEIGHT_LIGHT_MAX_MOD);
}

/// 初期化関数 (iArmorBaseSkill)。
pub fn initialize_setting_armor_base_skill() {
    initialize_setting(&ARMOR_BASE_SKILL);
}

/// 初期化関数 (fActorWeaponDesirabilityDamageMult)。
pub fn initialize_setting_actor_weapon_desirability_damage_mult() {
    initialize_setting(&ACTOR_WEAPON_DESIRABILITY_DAMAGE_MULT);
}

/// 初期化関数 (fActorWeaponDesirabilitySkillMult)。
pub fn initialize_setting_actor_weapon_desirability_skill_mult() {
    initialize_setting(&ACTOR_WEAPON_DESIRABILITY_SKILL_MULT);
}

/// 初期化関数 (fActorArmorDesirabilityDamageMult)。
pub fn initialize_setting_actor_armor_desirability_damage_mult() {
    initialize_setting(&ACTOR_ARMOR_DESIRABILITY_DAMAGE_MULT);
}

/// 初期化関数 (fActorArmorDesirabilitySkillMult)。
pub fn initialize_setting_actor_armor_desirability_skill_mult() {
    initialize_setting(&ACTOR_ARMOR_DESIRABILITY_SKILL_MULT);
}

/// 初期化関数 (fValueofItemForNoOwnership)。
pub fn initialize_setting_valueof_item_for_no_ownership() {
    initialize_setting(&VALUEOF_ITEM_FOR_NO_OWNERSHIP);
}

/// 初期化関数 (fMoveEncumEffect)。
pub fn initialize_setting_move_encum_effect() {
    initialize_setting(&MOVE_ENCUM_EFFECT);
}

/// 初期化関数 (fMoveEncumEffectNoWea)。
pub fn initialize_setting_move_encum_effect_no_wea() {
    initialize_setting(&MOVE_ENCUM_EFFECT_NO_WEA);
}

/// 初期化関数 (fMoveRunMult)。
pub fn initialize_setting_move_run_mult() {
    initialize_setting(&MOVE_RUN_MULT);
}

/// 初期化関数 (fMoveWeightMin)。
pub fn initialize_setting_move_weight_min() {
    initialize_setting(&MOVE_WEIGHT_MIN);
}

/// 初期化関数 (fMoveWeightMax)。
pub fn initialize_setting_move_weight_max() {
    initialize_setting(&MOVE_WEIGHT_MAX);
}

/// 初期化関数 (fMoveNoWeaponMult)。
pub fn initialize_setting_move_no_weapon_mult() {
    initialize_setting(&MOVE_NO_WEAPON_MULT);
}

/// 初期化関数 (fMoveSneakMult)。
pub fn initialize_setting_move_sneak_mult() {
    initialize_setting(&MOVE_SNEAK_MULT);
}

/// 初期化関数 (fMoveBaseSpeed)。
pub fn initialize_setting_move_base_speed() {
    initialize_setting(&MOVE_BASE_SPEED);
}

/// 初期化関数 (fMoveLegConditionMult)。
pub fn initialize_setting_move_leg_condition_mult() {
    initialize_setting(&MOVE_LEG_CONDITION_MULT);
}

/// 初期化関数 (fMoveSwimWalkBase)。
pub fn initialize_setting_move_swim_walk_base() {
    initialize_setting(&MOVE_SWIM_WALK_BASE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、39 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fMoveSwimWalkAthleticsMult)。
pub fn initialize_setting_move_swim_walk_athletics_mult() {
    initialize_setting(&MOVE_SWIM_WALK_ATHLETICS_MULT);
}

/// 初期化関数 (fMoveSwimRunBase)。
pub fn initialize_setting_move_swim_run_base() {
    initialize_setting(&MOVE_SWIM_RUN_BASE);
}

/// 初期化関数 (fMoveSwimRunAthleticsMult)。
pub fn initialize_setting_move_swim_run_athletics_mult() {
    initialize_setting(&MOVE_SWIM_RUN_ATHLETICS_MULT);
}

/// 初期化関数 (fMoveMinFlySpeed)。
pub fn initialize_setting_move_min_fly_speed() {
    initialize_setting(&MOVE_MIN_FLY_SPEED);
}

/// 初期化関数 (fMoveMaxFlySpeed)。
pub fn initialize_setting_move_max_fly_speed() {
    initialize_setting(&MOVE_MAX_FLY_SPEED);
}

/// 初期化関数 (fJumpFallHeightMin)。
pub fn initialize_setting_jump_fall_height_min() {
    initialize_setting(&JUMP_FALL_HEIGHT_MIN);
}

/// 初期化関数 (fJumpFallHeightExponent)。
pub fn initialize_setting_jump_fall_height_exponent() {
    initialize_setting(&JUMP_FALL_HEIGHT_EXPONENT);
}

/// 初期化関数 (fJumpFallHeightMult)。
pub fn initialize_setting_jump_fall_height_mult() {
    initialize_setting(&JUMP_FALL_HEIGHT_MULT);
}

/// 初期化関数 (fJumpFallVelocityMin)。
pub fn initialize_setting_jump_fall_velocity_min() {
    initialize_setting(&JUMP_FALL_VELOCITY_MIN);
}

/// 初期化関数 (fJumpFallSkillBase)。
pub fn initialize_setting_jump_fall_skill_base() {
    initialize_setting(&JUMP_FALL_SKILL_BASE);
}

/// 初期化関数 (fJumpFallSkillMult)。
pub fn initialize_setting_jump_fall_skill_mult() {
    initialize_setting(&JUMP_FALL_SKILL_MULT);
}

/// 初期化関数 (fJumpFallRiderMult)。
pub fn initialize_setting_jump_fall_rider_mult() {
    initialize_setting(&JUMP_FALL_RIDER_MULT);
}

/// 初期化関数 (fJumpHeightMin)。
pub fn initialize_setting_jump_height_min() {
    initialize_setting(&JUMP_HEIGHT_MIN);
}

/// 初期化関数 (fJumpSwimmingMult)。
pub fn initialize_setting_jump_swimming_mult() {
    initialize_setting(&JUMP_SWIMMING_MULT);
}

/// 初期化関数 (fJumpDoubleMult)。
pub fn initialize_setting_jump_double_mult() {
    initialize_setting(&JUMP_DOUBLE_MULT);
}

/// 初期化関数 (fJumpMoveBase)。
pub fn initialize_setting_jump_move_base() {
    initialize_setting(&JUMP_MOVE_BASE);
}

/// 初期化関数 (fJumpMoveMult)。
pub fn initialize_setting_jump_move_mult() {
    initialize_setting(&JUMP_MOVE_MULT);
}

/// 初期化関数 (iPerkHeavyArmorJumpSum)。
pub fn initialize_setting_perk_heavy_armor_jump_sum() {
    initialize_setting(&PERK_HEAVY_ARMOR_JUMP_SUM);
}

/// 初期化関数 (iPerkHeavyArmorSinkSum)。
pub fn initialize_setting_perk_heavy_armor_sink_sum() {
    initialize_setting(&PERK_HEAVY_ARMOR_SINK_SUM);
}

/// 初期化関数 (fPerkHeavyArmorSinkGravityMult)。
pub fn initialize_setting_perk_heavy_armor_sink_gravity_mult() {
    initialize_setting(&PERK_HEAVY_ARMOR_SINK_GRAVITY_MULT);
}

/// 初期化関数 (fPerkHeavyArmorExpertSpeedMult)。
pub fn initialize_setting_perk_heavy_armor_expert_speed_mult() {
    initialize_setting(&PERK_HEAVY_ARMOR_EXPERT_SPEED_MULT);
}

/// 初期化関数 (fPerkHeavyArmorMasterSpeedMult)。
pub fn initialize_setting_perk_heavy_armor_master_speed_mult() {
    initialize_setting(&PERK_HEAVY_ARMOR_MASTER_SPEED_MULT);
}

/// 初期化関数 (fPerkLightArmorExpertSpeedMult)。
pub fn initialize_setting_perk_light_armor_expert_speed_mult() {
    initialize_setting(&PERK_LIGHT_ARMOR_EXPERT_SPEED_MULT);
}

/// 初期化関数 (fPerkLightArmorNoviceDamageMult)。
pub fn initialize_setting_perk_light_armor_novice_damage_mult() {
    initialize_setting(&PERK_LIGHT_ARMOR_NOVICE_DAMAGE_MULT);
}

/// 初期化関数 (fPerkHeavyArmorNoviceDamageMult)。
pub fn initialize_setting_perk_heavy_armor_novice_damage_mult() {
    initialize_setting(&PERK_HEAVY_ARMOR_NOVICE_DAMAGE_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、40 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPerkHeavyArmorJourneymanDamageMult)。
pub fn initialize_setting_perk_heavy_armor_journeyman_damage_mult() {
    initialize_setting(&PERK_HEAVY_ARMOR_JOURNEYMAN_DAMAGE_MULT);
}

/// 初期化関数 (fPerkLightArmorJourneymanDamageMult)。
pub fn initialize_setting_perk_light_armor_journeyman_damage_mult() {
    initialize_setting(&PERK_LIGHT_ARMOR_JOURNEYMAN_DAMAGE_MULT);
}

/// 初期化関数 (fPerkJumpFatigueExpertMult)。
pub fn initialize_setting_perk_jump_fatigue_expert_mult() {
    initialize_setting(&PERK_JUMP_FATIGUE_EXPERT_MULT);
}

/// 初期化関数 (iHorseTurnDegreesPerSecond)。
pub fn initialize_setting_horse_turn_degrees_per_second() {
    initialize_setting(&HORSE_TURN_DEGREES_PER_SECOND);
}

/// 初期化関数 (iHorseTurnDegreesRampUpPerSecond)。
pub fn initialize_setting_horse_turn_degrees_ramp_up_per_second() {
    initialize_setting(&HORSE_TURN_DEGREES_RAMP_UP_PER_SECOND);
}

/// 初期化関数 (fMinDistanceUseHorse)。
pub fn initialize_setting_min_distance_use_horse() {
    initialize_setting(&MIN_DISTANCE_USE_HORSE);
}

/// 初期化関数 (fFallLegDamageMult)。
pub fn initialize_setting_fall_leg_damage_mult() {
    initialize_setting(&FALL_LEG_DAMAGE_MULT);
}

/// 初期化関数 (iFallLegDamageChance)。
pub fn initialize_setting_fall_leg_damage_chance() {
    initialize_setting(&FALL_LEG_DAMAGE_CHANCE);
}

/// 初期化関数 (fFatigueReturnBase)。
pub fn initialize_setting_fatigue_return_base() {
    initialize_setting(&FATIGUE_RETURN_BASE);
}

/// 初期化関数 (fFatigueReturnMult)。
pub fn initialize_setting_fatigue_return_mult() {
    initialize_setting(&FATIGUE_RETURN_MULT);
}

/// 初期化関数 (fActorStrengthEncumbranceMult)。
pub fn initialize_setting_actor_strength_encumbrance_mult() {
    initialize_setting(&ACTOR_STRENGTH_ENCUMBRANCE_MULT);
}

/// 初期化関数 (fActorSwimBreathBase)。
pub fn initialize_setting_actor_swim_breath_base() {
    initialize_setting(&ACTOR_SWIM_BREATH_BASE);
}

/// 初期化関数 (fActorSwimBreathMult)。
pub fn initialize_setting_actor_swim_breath_mult() {
    initialize_setting(&ACTOR_SWIM_BREATH_MULT);
}

/// 初期化関数 (fActorSwimBreathDamage)。
pub fn initialize_setting_actor_swim_breath_damage() {
    initialize_setting(&ACTOR_SWIM_BREATH_DAMAGE);
}

/// 初期化関数 (fBarterBuyBase)。
pub fn initialize_setting_barter_buy_base() {
    initialize_setting(&BARTER_BUY_BASE);
}

/// 初期化関数 (fBarterSellBase)。
pub fn initialize_setting_barter_sell_base() {
    initialize_setting(&BARTER_SELL_BASE);
}

/// 初期化関数 (fBarterBuyMult)。
pub fn initialize_setting_barter_buy_mult() {
    initialize_setting(&BARTER_BUY_MULT);
}

/// 初期化関数 (fBarterSellMult)。
pub fn initialize_setting_barter_sell_mult() {
    initialize_setting(&BARTER_SELL_MULT);
}

/// 初期化関数 (fItemConditionValueMult)。
pub fn initialize_setting_item_condition_value_mult() {
    initialize_setting(&ITEM_CONDITION_VALUE_MULT);
}

/// 初期化関数 (fItemConditionValueExp)。
pub fn initialize_setting_item_condition_value_exp() {
    initialize_setting(&ITEM_CONDITION_VALUE_EXP);
}

/// 初期化関数 (fItemConditionValueBase)。
pub fn initialize_setting_item_condition_value_base() {
    initialize_setting(&ITEM_CONDITION_VALUE_BASE);
}

/// 初期化関数 (fBarterDispBase)。
pub fn initialize_setting_barter_disp_base() {
    initialize_setting(&BARTER_DISP_BASE);
}

/// 初期化関数 (fBarterHaggleDispMult)。
pub fn initialize_setting_barter_haggle_disp_mult() {
    initialize_setting(&BARTER_HAGGLE_DISP_MULT);
}

/// 初期化関数 (fBarterHaggleBase)。
pub fn initialize_setting_barter_haggle_base() {
    initialize_setting(&BARTER_HAGGLE_BASE);
}

/// 初期化関数 (fBarterHaggleMax)。
pub fn initialize_setting_barter_haggle_max() {
    initialize_setting(&BARTER_HAGGLE_MAX);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、41 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fBarterHaggleCurve)。
pub fn initialize_setting_barter_haggle_curve() {
    initialize_setting(&BARTER_HAGGLE_CURVE);
}

/// 初期化関数 (fBarterDispositionMod)。
pub fn initialize_setting_barter_disposition_mod() {
    initialize_setting(&BARTER_DISPOSITION_MOD);
}

/// 初期化関数 (iBarterDispositionPenalty)。
pub fn initialize_setting_barter_disposition_penalty() {
    initialize_setting(&BARTER_DISPOSITION_PENALTY);
}

/// 初期化関数 (iPerkExtraBarterGoldMaster)。
pub fn initialize_setting_perk_extra_barter_gold_master() {
    initialize_setting(&PERK_EXTRA_BARTER_GOLD_MASTER);
}

/// 初期化関数 (fPerkAthleticsNoviceFatigueMult)。
pub fn initialize_setting_perk_athletics_novice_fatigue_mult() {
    initialize_setting(&PERK_ATHLETICS_NOVICE_FATIGUE_MULT);
}

/// 初期化関数 (fPerkAthleticsApprenticeFatigueMult)。
pub fn initialize_setting_perk_athletics_apprentice_fatigue_mult() {
    initialize_setting(&PERK_ATHLETICS_APPRENTICE_FATIGUE_MULT);
}

/// 初期化関数 (fPerkAthleticsJourneymanFatigueMult)。
pub fn initialize_setting_perk_athletics_journeyman_fatigue_mult() {
    initialize_setting(&PERK_ATHLETICS_JOURNEYMAN_FATIGUE_MULT);
}

/// 初期化関数 (fPerkAthleticsExpertFatigueMult)。
pub fn initialize_setting_perk_athletics_expert_fatigue_mult() {
    initialize_setting(&PERK_ATHLETICS_EXPERT_FATIGUE_MULT);
}

/// 初期化関数 (fPerkAthleticsMasterFatigueMult)。
pub fn initialize_setting_perk_athletics_master_fatigue_mult() {
    initialize_setting(&PERK_ATHLETICS_MASTER_FATIGUE_MULT);
}

/// 初期化関数 (iLevelUpSkillCount)。
pub fn initialize_setting_level_up_skill_count() {
    initialize_setting(&LEVEL_UP_SKILL_COUNT);
}

/// 初期化関数 (iLevelUp01Mult)。
pub fn initialize_setting_level_up01_mult() {
    initialize_setting(&LEVEL_UP01_MULT);
}

/// 初期化関数 (iLevelUp02Mult)。
pub fn initialize_setting_level_up02_mult() {
    initialize_setting(&LEVEL_UP02_MULT);
}

/// 初期化関数 (iLevelUp03Mult)。
pub fn initialize_setting_level_up03_mult() {
    initialize_setting(&LEVEL_UP03_MULT);
}

/// 初期化関数 (iLevelUp04Mult)。
pub fn initialize_setting_level_up04_mult() {
    initialize_setting(&LEVEL_UP04_MULT);
}

/// 初期化関数 (iLevelUp05Mult)。
pub fn initialize_setting_level_up05_mult() {
    initialize_setting(&LEVEL_UP05_MULT);
}

/// 初期化関数 (iLevelUp06Mult)。
pub fn initialize_setting_level_up06_mult() {
    initialize_setting(&LEVEL_UP06_MULT);
}

/// 初期化関数 (iLevelUp07Mult)。
pub fn initialize_setting_level_up07_mult() {
    initialize_setting(&LEVEL_UP07_MULT);
}

/// 初期化関数 (iLevelUp08Mult)。
pub fn initialize_setting_level_up08_mult() {
    initialize_setting(&LEVEL_UP08_MULT);
}

/// 初期化関数 (iLevelUp09Mult)。
pub fn initialize_setting_level_up09_mult() {
    initialize_setting(&LEVEL_UP09_MULT);
}

/// 初期化関数 (iLevelUp10Mult)。
pub fn initialize_setting_level_up10_mult() {
    initialize_setting(&LEVEL_UP10_MULT);
}

/// 初期化関数 (fSkillUseSpecMult)。
pub fn initialize_setting_skill_use_spec_mult() {
    initialize_setting(&SKILL_USE_SPEC_MULT);
}

/// 初期化関数 (fSkillUseMajorMult)。
pub fn initialize_setting_skill_use_major_mult() {
    initialize_setting(&SKILL_USE_MAJOR_MULT);
}

/// 初期化関数 (fSkillUseMinorMult)。
pub fn initialize_setting_skill_use_minor_mult() {
    initialize_setting(&SKILL_USE_MINOR_MULT);
}

/// 初期化関数 (iCrimeGoldAttack)。
pub fn initialize_setting_crime_gold_attack() {
    initialize_setting(&CRIME_GOLD_ATTACK);
}

/// 初期化関数 (iCrimeGoldMurder)。
pub fn initialize_setting_crime_gold_murder() {
    initialize_setting(&CRIME_GOLD_MURDER);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、42 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fCrimeGoldSteal)。
pub fn initialize_setting_crime_gold_steal() {
    initialize_setting(&CRIME_GOLD_STEAL);
}

/// 初期化関数 (iCrimeGoldPickpocket)。
pub fn initialize_setting_crime_gold_pickpocket() {
    initialize_setting(&CRIME_GOLD_PICKPOCKET);
}

/// 初期化関数 (iCrimeGoldTresspass)。
pub fn initialize_setting_crime_gold_tresspass() {
    initialize_setting(&CRIME_GOLD_TRESSPASS);
}

/// 初期化関数 (iCrimeGoldStealHorse)。
pub fn initialize_setting_crime_gold_steal_horse() {
    initialize_setting(&CRIME_GOLD_STEAL_HORSE);
}

/// 初期化関数 (iCrimeGoldMinValue)。
pub fn initialize_setting_crime_gold_min_value() {
    initialize_setting(&CRIME_GOLD_MIN_VALUE);
}

/// 初期化関数 (fCrimeDispAttack)。
pub fn initialize_setting_crime_disp_attack() {
    initialize_setting(&CRIME_DISP_ATTACK);
}

/// 初期化関数 (fCrimeDispMurder)。
pub fn initialize_setting_crime_disp_murder() {
    initialize_setting(&CRIME_DISP_MURDER);
}

/// 初期化関数 (fCrimeDispSteal)。
pub fn initialize_setting_crime_disp_steal() {
    initialize_setting(&CRIME_DISP_STEAL);
}

/// 初期化関数 (fCrimeDispPickpocket)。
pub fn initialize_setting_crime_disp_pickpocket() {
    initialize_setting(&CRIME_DISP_PICKPOCKET);
}

/// 初期化関数 (fCrimeDispTresspass)。
pub fn initialize_setting_crime_disp_tresspass() {
    initialize_setting(&CRIME_DISP_TRESSPASS);
}

/// 初期化関数 (fCrimeDispPersonal)。
pub fn initialize_setting_crime_disp_personal() {
    initialize_setting(&CRIME_DISP_PERSONAL);
}

/// 初期化関数 (iCrimeDaysInPrisonMod)。
pub fn initialize_setting_crime_days_in_prison_mod() {
    initialize_setting(&CRIME_DAYS_IN_PRISON_MOD);
}

/// 初期化関数 (fMaximumWind)。
pub fn initialize_setting_maximum_wind() {
    initialize_setting(&MAXIMUM_WIND);
}

/// 初期化関数 (fStatsHealthStartMult)。
pub fn initialize_setting_stats_health_start_mult() {
    initialize_setting(&STATS_HEALTH_START_MULT);
}

/// 初期化関数 (fStatsHealthLevelMult)。
pub fn initialize_setting_stats_health_level_mult() {
    initialize_setting(&STATS_HEALTH_LEVEL_MULT);
}

/// 初期化関数 (fPCBaseMagickaMult)。
pub fn initialize_setting_pc_base_magicka_mult() {
    initialize_setting(&PC_BASE_MAGICKA_MULT);
}

/// 初期化関数 (fNPCBaseMagickaMult)。
pub fn initialize_setting_npc_base_magicka_mult() {
    initialize_setting(&NPC_BASE_MAGICKA_MULT);
}

/// 初期化関数 (fPCBaseHealthMult)。
pub fn initialize_setting_pc_base_health_mult() {
    initialize_setting(&PC_BASE_HEALTH_MULT);
}

/// 初期化関数 (iTrainingSkills)。
pub fn initialize_setting_training_skills() {
    initialize_setting(&TRAINING_SKILLS);
}

/// 初期化関数 (fTorchLightLevelMorning)。
pub fn initialize_setting_torch_light_level_morning() {
    initialize_setting(&TORCH_LIGHT_LEVEL_MORNING);
}

/// 初期化関数 (fTorchLightLevelNight)。
pub fn initialize_setting_torch_light_level_night() {
    initialize_setting(&TORCH_LIGHT_LEVEL_NIGHT);
}

/// 初期化関数 (fTorchLightLevelInterior)。
pub fn initialize_setting_torch_light_level_interior() {
    initialize_setting(&TORCH_LIGHT_LEVEL_INTERIOR);
}

/// 初期化関数 (fTrainingCostMult)。
pub fn initialize_setting_training_cost_mult() {
    initialize_setting(&TRAINING_COST_MULT);
}

/// 初期化関数 (fPersAdmireAggr)。
pub fn initialize_setting_pers_admire_aggr() {
    initialize_setting(&PERS_ADMIRE_AGGR);
}

/// 初期化関数 (fPersAdmireConf)。
pub fn initialize_setting_pers_admire_conf() {
    initialize_setting(&PERS_ADMIRE_CONF);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、43 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPersAdmireEner)。
pub fn initialize_setting_pers_admire_ener() {
    initialize_setting(&PERS_ADMIRE_ENER);
}

/// 初期化関数 (fPersAdmireResp)。
pub fn initialize_setting_pers_admire_resp() {
    initialize_setting(&PERS_ADMIRE_RESP);
}

/// 初期化関数 (fPersAdmireStre)。
pub fn initialize_setting_pers_admire_stre() {
    initialize_setting(&PERS_ADMIRE_STRE);
}

/// 初期化関数 (fPersAdmireIntel)。
pub fn initialize_setting_pers_admire_intel() {
    initialize_setting(&PERS_ADMIRE_INTEL);
}

/// 初期化関数 (fPersAdmireWillp)。
pub fn initialize_setting_pers_admire_willp() {
    initialize_setting(&PERS_ADMIRE_WILLP);
}

/// 初期化関数 (fPersAdmirePers)。
pub fn initialize_setting_pers_admire_pers() {
    initialize_setting(&PERS_ADMIRE_PERS);
}

/// 初期化関数 (fPersJokeAggr)。
pub fn initialize_setting_pers_joke_aggr() {
    initialize_setting(&PERS_JOKE_AGGR);
}

/// 初期化関数 (fPersJokeConf)。
pub fn initialize_setting_pers_joke_conf() {
    initialize_setting(&PERS_JOKE_CONF);
}

/// 初期化関数 (fPersJokeEner)。
pub fn initialize_setting_pers_joke_ener() {
    initialize_setting(&PERS_JOKE_ENER);
}

/// 初期化関数 (fPersJokeResp)。
pub fn initialize_setting_pers_joke_resp() {
    initialize_setting(&PERS_JOKE_RESP);
}

/// 初期化関数 (fPersJokeStre)。
pub fn initialize_setting_pers_joke_stre() {
    initialize_setting(&PERS_JOKE_STRE);
}

/// 初期化関数 (fPersJokeIntel)。
pub fn initialize_setting_pers_joke_intel() {
    initialize_setting(&PERS_JOKE_INTEL);
}

/// 初期化関数 (fPersJokeWillp)。
pub fn initialize_setting_pers_joke_willp() {
    initialize_setting(&PERS_JOKE_WILLP);
}

/// 初期化関数 (fPersJokePers)。
pub fn initialize_setting_pers_joke_pers() {
    initialize_setting(&PERS_JOKE_PERS);
}

/// 初期化関数 (fPersBullyAggr)。
pub fn initialize_setting_pers_bully_aggr() {
    initialize_setting(&PERS_BULLY_AGGR);
}

/// 初期化関数 (fPersBullyConf)。
pub fn initialize_setting_pers_bully_conf() {
    initialize_setting(&PERS_BULLY_CONF);
}

/// 初期化関数 (fPersBullyEner)。
pub fn initialize_setting_pers_bully_ener() {
    initialize_setting(&PERS_BULLY_ENER);
}

/// 初期化関数 (fPersBullyResp)。
pub fn initialize_setting_pers_bully_resp() {
    initialize_setting(&PERS_BULLY_RESP);
}

/// 初期化関数 (fPersBullyStre)。
pub fn initialize_setting_pers_bully_stre() {
    initialize_setting(&PERS_BULLY_STRE);
}

/// 初期化関数 (fPersBullyIntel)。
pub fn initialize_setting_pers_bully_intel() {
    initialize_setting(&PERS_BULLY_INTEL);
}

/// 初期化関数 (fPersBullyWillp)。
pub fn initialize_setting_pers_bully_willp() {
    initialize_setting(&PERS_BULLY_WILLP);
}

/// 初期化関数 (fPersBullyPers)。
pub fn initialize_setting_pers_bully_pers() {
    initialize_setting(&PERS_BULLY_PERS);
}

/// 初期化関数 (fPersBoastAggr)。
pub fn initialize_setting_pers_boast_aggr() {
    initialize_setting(&PERS_BOAST_AGGR);
}

/// 初期化関数 (fPersBoastConf)。
pub fn initialize_setting_pers_boast_conf() {
    initialize_setting(&PERS_BOAST_CONF);
}

/// 初期化関数 (fPersBoastEner)。
pub fn initialize_setting_pers_boast_ener() {
    initialize_setting(&PERS_BOAST_ENER);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、44 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPersBoastResp)。
pub fn initialize_setting_pers_boast_resp() {
    initialize_setting(&PERS_BOAST_RESP);
}

/// 初期化関数 (fPersBoastStre)。
pub fn initialize_setting_pers_boast_stre() {
    initialize_setting(&PERS_BOAST_STRE);
}

/// 初期化関数 (fPersBoastIntel)。
pub fn initialize_setting_pers_boast_intel() {
    initialize_setting(&PERS_BOAST_INTEL);
}

/// 初期化関数 (fPersBoastWillp)。
pub fn initialize_setting_pers_boast_willp() {
    initialize_setting(&PERS_BOAST_WILLP);
}

/// 初期化関数 (fPersBoastPers)。
pub fn initialize_setting_pers_boast_pers() {
    initialize_setting(&PERS_BOAST_PERS);
}

/// 初期化関数 (iPersuasionPower1)。
pub fn initialize_setting_persuasion_power1() {
    initialize_setting(&PERSUASION_POWER1);
}

/// 初期化関数 (iPersuasionPower2)。
pub fn initialize_setting_persuasion_power2() {
    initialize_setting(&PERSUASION_POWER2);
}

/// 初期化関数 (iPersuasionPower3)。
pub fn initialize_setting_persuasion_power3() {
    initialize_setting(&PERSUASION_POWER3);
}

/// 初期化関数 (iPersuasionAngleMin)。
pub fn initialize_setting_persuasion_angle_min() {
    initialize_setting(&PERSUASION_ANGLE_MIN);
}

/// 初期化関数 (iPersuasionAngleMax)。
pub fn initialize_setting_persuasion_angle_max() {
    initialize_setting(&PERSUASION_ANGLE_MAX);
}

/// 初期化関数 (iPersuasionBribeGold)。
pub fn initialize_setting_persuasion_bribe_gold() {
    initialize_setting(&PERSUASION_BRIBE_GOLD);
}

/// 初期化関数 (iPersuasionDemandGold)。
pub fn initialize_setting_persuasion_demand_gold() {
    initialize_setting(&PERSUASION_DEMAND_GOLD);
}

/// 初期化関数 (iPersuasionOuter)。
pub fn initialize_setting_persuasion_outer() {
    initialize_setting(&PERSUASION_OUTER);
}

/// 初期化関数 (iPersuasionMiddle)。
pub fn initialize_setting_persuasion_middle() {
    initialize_setting(&PERSUASION_MIDDLE);
}

/// 初期化関数 (iPersuasionInner)。
pub fn initialize_setting_persuasion_inner() {
    initialize_setting(&PERSUASION_INNER);
}

/// 初期化関数 (iPersuasionDemandDisposition)。
pub fn initialize_setting_persuasion_demand_disposition() {
    initialize_setting(&PERSUASION_DEMAND_DISPOSITION);
}

/// 初期化関数 (fDetectionTimerSetting)。
pub fn initialize_setting_detection_timer_setting() {
    initialize_setting(&DETECTION_TIMER_SETTING);
}

/// 初期化関数 (iDeathDropWeaponChance)。
pub fn initialize_setting_death_drop_weapon_chance() {
    initialize_setting(&DEATH_DROP_WEAPON_CHANCE);
}

/// 初期化関数 (fSpeechCraftBase)。
pub fn initialize_setting_speech_craft_base() {
    initialize_setting(&SPEECH_CRAFT_BASE);
}

/// 初期化関数 (fSpeechCraftMult)。
pub fn initialize_setting_speech_craft_mult() {
    initialize_setting(&SPEECH_CRAFT_MULT);
}

/// 初期化関数 (fBribeBase)。
pub fn initialize_setting_bribe_base() {
    initialize_setting(&BRIBE_BASE);
}

/// 初期化関数 (fBribeMult)。
pub fn initialize_setting_bribe_mult() {
    initialize_setting(&BRIBE_MULT);
}

/// 初期化関数 (fDemandBase)。
pub fn initialize_setting_demand_base() {
    initialize_setting(&DEMAND_BASE);
}

/// 初期化関数 (fDemandMult)。
pub fn initialize_setting_demand_mult() {
    initialize_setting(&DEMAND_MULT);
}

/// 初期化関数 (fPersuasionShape)。
pub fn initialize_setting_persuasion_shape() {
    initialize_setting(&PERSUASION_SHAPE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、45 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPersuasionMinDispostion)。
pub fn initialize_setting_persuasion_min_dispostion() {
    initialize_setting(&PERSUASION_MIN_DISPOSTION);
}

/// 初期化関数 (fPersuasionMaxDisposition)。
pub fn initialize_setting_persuasion_max_disposition() {
    initialize_setting(&PERSUASION_MAX_DISPOSITION);
}

/// 初期化関数 (fPersuasionBaseValueShape)。
pub fn initialize_setting_persuasion_base_value_shape() {
    initialize_setting(&PERSUASION_BASE_VALUE_SHAPE);
}

/// 初期化関数 (fPersuasionBaseValueMinDispostion)。
pub fn initialize_setting_persuasion_base_value_min_dispostion() {
    initialize_setting(&PERSUASION_BASE_VALUE_MIN_DISPOSTION);
}

/// 初期化関数 (fPersuasionBaseValueMaxDisposition)。
pub fn initialize_setting_persuasion_base_value_max_disposition() {
    initialize_setting(&PERSUASION_BASE_VALUE_MAX_DISPOSITION);
}

/// 初期化関数 (fPersuasionAccuracyMinDispostion)。
pub fn initialize_setting_persuasion_accuracy_min_dispostion() {
    initialize_setting(&PERSUASION_ACCURACY_MIN_DISPOSTION);
}

/// 初期化関数 (fPersuasionAccuracyMaxDisposition)。
pub fn initialize_setting_persuasion_accuracy_max_disposition() {
    initialize_setting(&PERSUASION_ACCURACY_MAX_DISPOSITION);
}

/// 初期化関数 (fPersuasionAccuracyMinSelect)。
pub fn initialize_setting_persuasion_accuracy_min_select() {
    initialize_setting(&PERSUASION_ACCURACY_MIN_SELECT);
}

/// 初期化関数 (fPersuasionAccuracyMaxSelect)。
pub fn initialize_setting_persuasion_accuracy_max_select() {
    initialize_setting(&PERSUASION_ACCURACY_MAX_SELECT);
}

/// 初期化関数 (fPersuasionBaseValueMinSelect)。
pub fn initialize_setting_persuasion_base_value_min_select() {
    initialize_setting(&PERSUASION_BASE_VALUE_MIN_SELECT);
}

/// 初期化関数 (fPersuasionBaseValueMaxSelect)。
pub fn initialize_setting_persuasion_base_value_max_select() {
    initialize_setting(&PERSUASION_BASE_VALUE_MAX_SELECT);
}

/// 初期化関数 (fPersuasionMinSelect)。
pub fn initialize_setting_persuasion_min_select() {
    initialize_setting(&PERSUASION_MIN_SELECT);
}

/// 初期化関数 (fPersuasionMaxSelect)。
pub fn initialize_setting_persuasion_max_select() {
    initialize_setting(&PERSUASION_MAX_SELECT);
}

/// 初期化関数 (iPersuasionBribeScale)。
pub fn initialize_setting_persuasion_bribe_scale() {
    initialize_setting(&PERSUASION_BRIBE_SCALE);
}

/// 初期化関数 (iPersuasionBribeRefuse)。
pub fn initialize_setting_persuasion_bribe_refuse() {
    initialize_setting(&PERSUASION_BRIBE_REFUSE);
}

/// 初期化関数 (iPersuasionBribeCrime)。
pub fn initialize_setting_persuasion_bribe_crime() {
    initialize_setting(&PERSUASION_BRIBE_CRIME);
}

/// 初期化関数 (iPersuasionDemandScale)。
pub fn initialize_setting_persuasion_demand_scale() {
    initialize_setting(&PERSUASION_DEMAND_SCALE);
}

/// 初期化関数 (iPersuasionDemandRefuse)。
pub fn initialize_setting_persuasion_demand_refuse() {
    initialize_setting(&PERSUASION_DEMAND_REFUSE);
}

/// 初期化関数 (fPersuasionMaxInput)。
pub fn initialize_setting_persuasion_max_input() {
    initialize_setting(&PERSUASION_MAX_INPUT);
}

/// 初期化関数 (fPersuasionMinInput)。
pub fn initialize_setting_persuasion_min_input() {
    initialize_setting(&PERSUASION_MIN_INPUT);
}

/// 初期化関数 (fPersuasionMinPercentCircle)。
pub fn initialize_setting_persuasion_min_percent_circle() {
    initialize_setting(&PERSUASION_MIN_PERCENT_CIRCLE);
}

/// 初期化関数 (fRepairMin)。
pub fn initialize_setting_repair_min() {
    initialize_setting(&REPAIR_MIN);
}

/// 初期化関数 (fRepairMax)。
pub fn initialize_setting_repair_max() {
    initialize_setting(&REPAIR_MAX);
}

/// 初期化関数 (fRepairScavengeMult)。
pub fn initialize_setting_repair_scavenge_mult() {
    initialize_setting(&REPAIR_SCAVENGE_MULT);
}

/// 初期化関数 (fRepairSkillBase)。
pub fn initialize_setting_repair_skill_base() {
    initialize_setting(&REPAIR_SKILL_BASE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、46 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fRepairSkillMax)。
pub fn initialize_setting_repair_skill_max() {
    initialize_setting(&REPAIR_SKILL_MAX);
}

/// 初期化関数 (fItemRepairCostMult)。
pub fn initialize_setting_item_repair_cost_mult() {
    initialize_setting(&ITEM_REPAIR_COST_MULT);
}

/// 初期化関数 (fRechargeGoldMult)。
pub fn initialize_setting_recharge_gold_mult() {
    initialize_setting(&RECHARGE_GOLD_MULT);
}

/// 初期化関数 (fPotionMortPestleMult)。
pub fn initialize_setting_potion_mort_pestle_mult() {
    initialize_setting(&POTION_MORT_PESTLE_MULT);
}

/// 初期化関数 (fPotionT1MagMult)。
pub fn initialize_setting_potion_t1_mag_mult() {
    initialize_setting(&POTION_T1_MAG_MULT);
}

/// 初期化関数 (fPotionT1RetMagMult)。
pub fn initialize_setting_potion_t1_ret_mag_mult() {
    initialize_setting(&POTION_T1_RET_MAG_MULT);
}

/// 初期化関数 (fPotionT1RetDurMult)。
pub fn initialize_setting_potion_t1_ret_dur_mult() {
    initialize_setting(&POTION_T1_RET_DUR_MULT);
}

/// 初期化関数 (fPotionT1CalMagMult)。
pub fn initialize_setting_potion_t1_cal_mag_mult() {
    initialize_setting(&POTION_T1_CAL_MAG_MULT);
}

/// 初期化関数 (fPotionT1CalDurMult)。
pub fn initialize_setting_potion_t1_cal_dur_mult() {
    initialize_setting(&POTION_T1_CAL_DUR_MULT);
}

/// 初期化関数 (fPotionT1AleMagMult)。
pub fn initialize_setting_potion_t1_ale_mag_mult() {
    initialize_setting(&POTION_T1_ALE_MAG_MULT);
}

/// 初期化関数 (fPotionT1AleDurMult)。
pub fn initialize_setting_potion_t1_ale_dur_mult() {
    initialize_setting(&POTION_T1_ALE_DUR_MULT);
}

/// 初期化関数 (fPotionT2RetDurMult)。
pub fn initialize_setting_potion_t2_ret_dur_mult() {
    initialize_setting(&POTION_T2_RET_DUR_MULT);
}

/// 初期化関数 (fPotionT2CalDurMult)。
pub fn initialize_setting_potion_t2_cal_dur_mult() {
    initialize_setting(&POTION_T2_CAL_DUR_MULT);
}

/// 初期化関数 (fPotionT2AleDurMult)。
pub fn initialize_setting_potion_t2_ale_dur_mult() {
    initialize_setting(&POTION_T2_ALE_DUR_MULT);
}

/// 初期化関数 (fPotionT3RetMagMult)。
pub fn initialize_setting_potion_t3_ret_mag_mult() {
    initialize_setting(&POTION_T3_RET_MAG_MULT);
}

/// 初期化関数 (fPotionT3CalMagMult)。
pub fn initialize_setting_potion_t3_cal_mag_mult() {
    initialize_setting(&POTION_T3_CAL_MAG_MULT);
}

/// 初期化関数 (fPotionT3AleMagMult)。
pub fn initialize_setting_potion_t3_ale_mag_mult() {
    initialize_setting(&POTION_T3_ALE_MAG_MULT);
}

/// 初期化関数 (fPotionGoldValueMult)。
pub fn initialize_setting_potion_gold_value_mult() {
    initialize_setting(&POTION_GOLD_VALUE_MULT);
}

/// 初期化関数 (fDetectionNightEyeBonus)。
pub fn initialize_setting_detection_night_eye_bonus() {
    initialize_setting(&DETECTION_NIGHT_EYE_BONUS);
}

/// 初期化関数 (fTorchEvaluationTimer)。
pub fn initialize_setting_torch_evaluation_timer() {
    initialize_setting(&TORCH_EVALUATION_TIMER);
}

/// 初期化関数 (fEnchantmentPointsMult)。
pub fn initialize_setting_enchantment_points_mult() {
    initialize_setting(&ENCHANTMENT_POINTS_MULT);
}

/// 初期化関数 (fEnchantmentEffectPointsMult)。
pub fn initialize_setting_enchantment_effect_points_mult() {
    initialize_setting(&ENCHANTMENT_EFFECT_POINTS_MULT);
}

/// 初期化関数 (iPCStartSpellSkillLevel)。
pub fn initialize_setting_pc_start_spell_skill_level() {
    initialize_setting(&PC_START_SPELL_SKILL_LEVEL);
}

/// 初期化関数 (fBuoyancyStone)。
pub fn initialize_setting_buoyancy_stone() {
    initialize_setting(&BUOYANCY_STONE);
}

/// 初期化関数 (fBuoyancySodaCan)。
pub fn initialize_setting_buoyancy_soda_can() {
    initialize_setting(&BUOYANCY_SODA_CAN);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、47 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fBuoyancyBottle)。
pub fn initialize_setting_buoyancy_bottle() {
    initialize_setting(&BUOYANCY_BOTTLE);
}

/// 初期化関数 (fBuoyancyCloth)。
pub fn initialize_setting_buoyancy_cloth() {
    initialize_setting(&BUOYANCY_CLOTH);
}

/// 初期化関数 (fBuoyancyDirt)。
pub fn initialize_setting_buoyancy_dirt() {
    initialize_setting(&BUOYANCY_DIRT);
}

/// 初期化関数 (fBuoyancyGlass)。
pub fn initialize_setting_buoyancy_glass() {
    initialize_setting(&BUOYANCY_GLASS);
}

/// 初期化関数 (fBuoyancyGrass)。
pub fn initialize_setting_buoyancy_grass() {
    initialize_setting(&BUOYANCY_GRASS);
}

/// 初期化関数 (fBuoyancyMetal)。
pub fn initialize_setting_buoyancy_metal() {
    initialize_setting(&BUOYANCY_METAL);
}

/// 初期化関数 (fBuoyancyOrganic)。
pub fn initialize_setting_buoyancy_organic() {
    initialize_setting(&BUOYANCY_ORGANIC);
}

/// 初期化関数 (fBuoyancySkin)。
pub fn initialize_setting_buoyancy_skin() {
    initialize_setting(&BUOYANCY_SKIN);
}

/// 初期化関数 (fBuoyancyWater)。
pub fn initialize_setting_buoyancy_water() {
    initialize_setting(&BUOYANCY_WATER);
}

/// 初期化関数 (fBuoyancyWood)。
pub fn initialize_setting_buoyancy_wood() {
    initialize_setting(&BUOYANCY_WOOD);
}

/// 初期化関数 (fBuoyancyMultBody)。
pub fn initialize_setting_buoyancy_mult_body() {
    initialize_setting(&BUOYANCY_MULT_BODY);
}

/// 初期化関数 (fBuoyancyMultExtremity)。
pub fn initialize_setting_buoyancy_mult_extremity() {
    initialize_setting(&BUOYANCY_MULT_EXTREMITY);
}

/// 初期化関数 (fSubmergedMaxSpeed)。
pub fn initialize_setting_submerged_max_speed() {
    initialize_setting(&SUBMERGED_MAX_SPEED);
}

/// 初期化関数 (fSubmergedLODDistance)。
pub fn initialize_setting_submerged_lod_distance() {
    initialize_setting(&SUBMERGED_LOD_DISTANCE);
}

/// 初期化関数 (fSubmergedMaxWaterDistance)。
pub fn initialize_setting_submerged_max_water_distance() {
    initialize_setting(&SUBMERGED_MAX_WATER_DISTANCE);
}

/// 初期化関数 (fSubmergedLinearDampingH)。
pub fn initialize_setting_submerged_linear_damping_h() {
    initialize_setting(&SUBMERGED_LINEAR_DAMPING_H);
}

/// 初期化関数 (fSubmergedLinearDampingV)。
pub fn initialize_setting_submerged_linear_damping_v() {
    initialize_setting(&SUBMERGED_LINEAR_DAMPING_V);
}

/// 初期化関数 (fSubmergedAngularDamping)。
pub fn initialize_setting_submerged_angular_damping() {
    initialize_setting(&SUBMERGED_ANGULAR_DAMPING);
}

/// 初期化関数 (fSplashSoundHeavy)。
pub fn initialize_setting_splash_sound_heavy() {
    initialize_setting(&SPLASH_SOUND_HEAVY);
}

/// 初期化関数 (fSplashSoundMedium)。
pub fn initialize_setting_splash_sound_medium() {
    initialize_setting(&SPLASH_SOUND_MEDIUM);
}

/// 初期化関数 (fSplashSoundLight)。
pub fn initialize_setting_splash_sound_light() {
    initialize_setting(&SPLASH_SOUND_LIGHT);
}

/// 初期化関数 (fSplashSoundTimer)。
pub fn initialize_setting_splash_sound_timer() {
    initialize_setting(&SPLASH_SOUND_TIMER);
}

/// 初期化関数 (fSplashSoundVelocityMult)。
pub fn initialize_setting_splash_sound_velocity_mult() {
    initialize_setting(&SPLASH_SOUND_VELOCITY_MULT);
}

/// 初期化関数 (fSplashSoundOutMult)。
pub fn initialize_setting_splash_sound_out_mult() {
    initialize_setting(&SPLASH_SOUND_OUT_MULT);
}

/// 初期化関数 (sSplashParticles)。
pub fn initialize_setting_splash_particles() {
    initialize_setting(&SPLASH_PARTICLES);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、48 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fSplashScale1)。
pub fn initialize_setting_splash_scale1() {
    initialize_setting(&SPLASH_SCALE1);
}

/// 初期化関数 (fSplashScale2)。
pub fn initialize_setting_splash_scale2() {
    initialize_setting(&SPLASH_SCALE2);
}

/// 初期化関数 (fSplashScale3)。
pub fn initialize_setting_splash_scale3() {
    initialize_setting(&SPLASH_SCALE3);
}

/// 初期化関数 (fGrabMaxWeightWalking)。
pub fn initialize_setting_grab_max_weight_walking() {
    initialize_setting(&GRAB_MAX_WEIGHT_WALKING);
}

/// 初期化関数 (fGrabMaxWeightRunning)。
pub fn initialize_setting_grab_max_weight_running() {
    initialize_setting(&GRAB_MAX_WEIGHT_RUNNING);
}

/// 初期化関数 (fHostileActorInteriorDistance)。
pub fn initialize_setting_hostile_actor_interior_distance() {
    initialize_setting(&HOSTILE_ACTOR_INTERIOR_DISTANCE);
}

/// 初期化関数 (fHostileActorExteriorDistance)。
pub fn initialize_setting_hostile_actor_exterior_distance() {
    initialize_setting(&HOSTILE_ACTOR_EXTERIOR_DISTANCE);
}

/// 初期化関数 (fDifficultyMinValue)。
pub fn initialize_setting_difficulty_min_value() {
    initialize_setting(&DIFFICULTY_MIN_VALUE);
}

/// 初期化関数 (fDifficultyMaxValue)。
pub fn initialize_setting_difficulty_max_value() {
    initialize_setting(&DIFFICULTY_MAX_VALUE);
}

/// 初期化関数 (fDifficultyDefaultValue)。
pub fn initialize_setting_difficulty_default_value() {
    initialize_setting(&DIFFICULTY_DEFAULT_VALUE);
}

/// 初期化関数 (fDifficultyDamageMultiplier)。
pub fn initialize_setting_difficulty_damage_multiplier() {
    initialize_setting(&DIFFICULTY_DAMAGE_MULTIPLIER);
}

/// 初期化関数 (fClothingJewelryBase)。
pub fn initialize_setting_clothing_jewelry_base() {
    initialize_setting(&CLOTHING_JEWELRY_BASE);
}

/// 初期化関数 (fClothingJewelryScale)。
pub fn initialize_setting_clothing_jewelry_scale() {
    initialize_setting(&CLOTHING_JEWELRY_SCALE);
}

/// 初期化関数 (fClothingBase)。
pub fn initialize_setting_clothing_base() {
    initialize_setting(&CLOTHING_BASE);
}

/// 初期化関数 (fClothingClassScale)。
pub fn initialize_setting_clothing_class_scale() {
    initialize_setting(&CLOTHING_CLASS_SCALE);
}

/// 初期化関数 (fClothingArmorScale)。
pub fn initialize_setting_clothing_armor_scale() {
    initialize_setting(&CLOTHING_ARMOR_SCALE);
}

/// 初期化関数 (fClothingArmorBase)。
pub fn initialize_setting_clothing_armor_base() {
    initialize_setting(&CLOTHING_ARMOR_BASE);
}

/// 初期化関数 (iMapMarkerRevealDistance)。
pub fn initialize_setting_map_marker_reveal_distance() {
    initialize_setting(&MAP_MARKER_REVEAL_DISTANCE);
}

/// 初期化関数 (iMapMarkerVisibleDistance)。
pub fn initialize_setting_map_marker_visible_distance() {
    initialize_setting(&MAP_MARKER_VISIBLE_DISTANCE);
}

/// 初期化関数 (fLowLevelNPCBaseHealthMult)。
pub fn initialize_setting_low_level_npc_base_health_mult() {
    initialize_setting(&LOW_LEVEL_NPC_BASE_HEALTH_MULT);
}

/// 初期化関数 (iLowLevelNPCMaxLevel)。
pub fn initialize_setting_low_level_npc_max_level() {
    initialize_setting(&LOW_LEVEL_NPC_MAX_LEVEL);
}

/// 初期化関数 (iNPCBasePerLevelHealthMult)。
pub fn initialize_setting_npc_base_per_level_health_mult() {
    initialize_setting(&NPC_BASE_PER_LEVEL_HEALTH_MULT);
}

/// 初期化関数 (fNPCAttributeHealthMult)。
pub fn initialize_setting_npc_attribute_health_mult() {
    initialize_setting(&NPC_ATTRIBUTE_HEALTH_MULT);
}

/// 初期化関数 (fPlayerHealthHeartbeatSlow)。
pub fn initialize_setting_player_health_heartbeat_slow() {
    initialize_setting(&PLAYER_HEALTH_HEARTBEAT_SLOW);
}

/// 初期化関数 (fPlayerHealthHeartbeatFast)。
pub fn initialize_setting_player_health_heartbeat_fast() {
    initialize_setting(&PLAYER_HEALTH_HEARTBEAT_FAST);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、49 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPainDelay)。
pub fn initialize_setting_pain_delay() {
    initialize_setting(&PAIN_DELAY);
}

/// 初期化関数 (fRumblePainTime)。
pub fn initialize_setting_rumble_pain_time() {
    initialize_setting(&RUMBLE_PAIN_TIME);
}

/// 初期化関数 (fRumblePainStrength)。
pub fn initialize_setting_rumble_pain_strength() {
    initialize_setting(&RUMBLE_PAIN_STRENGTH);
}

/// 初期化関数 (fRumbleStruckTime)。
pub fn initialize_setting_rumble_struck_time() {
    initialize_setting(&RUMBLE_STRUCK_TIME);
}

/// 初期化関数 (fRumbleStruckStrength)。
pub fn initialize_setting_rumble_struck_strength() {
    initialize_setting(&RUMBLE_STRUCK_STRENGTH);
}

/// 初期化関数 (fRumbleBlockTime)。
pub fn initialize_setting_rumble_block_time() {
    initialize_setting(&RUMBLE_BLOCK_TIME);
}

/// 初期化関数 (fRumbleBlockStrength)。
pub fn initialize_setting_rumble_block_strength() {
    initialize_setting(&RUMBLE_BLOCK_STRENGTH);
}

/// 初期化関数 (fRumbleHitBlockedTime)。
pub fn initialize_setting_rumble_hit_blocked_time() {
    initialize_setting(&RUMBLE_HIT_BLOCKED_TIME);
}

/// 初期化関数 (fRumbleHitBlockedStrength)。
pub fn initialize_setting_rumble_hit_blocked_strength() {
    initialize_setting(&RUMBLE_HIT_BLOCKED_STRENGTH);
}

/// 初期化関数 (fRumbleHitTime)。
pub fn initialize_setting_rumble_hit_time() {
    initialize_setting(&RUMBLE_HIT_TIME);
}

/// 初期化関数 (fRumbleHitStrength)。
pub fn initialize_setting_rumble_hit_strength() {
    initialize_setting(&RUMBLE_HIT_STRENGTH);
}

/// 初期化関数 (fRumbleShakeRadiusMult)。
pub fn initialize_setting_rumble_shake_radius_mult() {
    initialize_setting(&RUMBLE_SHAKE_RADIUS_MULT);
}

/// 初期化関数 (fRumbleShakeTimeMult)。
pub fn initialize_setting_rumble_shake_time_mult() {
    initialize_setting(&RUMBLE_SHAKE_TIME_MULT);
}

/// 初期化関数 (iClassAcrobat)。
pub fn initialize_setting_class_acrobat() {
    initialize_setting(&CLASS_ACROBAT);
}

/// 初期化関数 (iClassAgent)。
pub fn initialize_setting_class_agent() {
    initialize_setting(&CLASS_AGENT);
}

/// 初期化関数 (iClassAssassin)。
pub fn initialize_setting_class_assassin() {
    initialize_setting(&CLASS_ASSASSIN);
}

/// 初期化関数 (iClassPilgrim)。
pub fn initialize_setting_class_pilgrim() {
    initialize_setting(&CLASS_PILGRIM);
}

/// 初期化関数 (iClassKnight)。
pub fn initialize_setting_class_knight() {
    initialize_setting(&CLASS_KNIGHT);
}

/// 初期化関数 (iClassHealer)。
pub fn initialize_setting_class_healer() {
    initialize_setting(&CLASS_HEALER);
}

/// 初期化関数 (iClassMage)。
pub fn initialize_setting_class_mage() {
    initialize_setting(&CLASS_MAGE);
}

/// 初期化関数 (iClassBard)。
pub fn initialize_setting_class_bard() {
    initialize_setting(&CLASS_BARD);
}

/// 初期化関数 (iPlayerCustomClass)。
pub fn initialize_setting_player_custom_class() {
    initialize_setting(&PLAYER_CUSTOM_CLASS);
}

/// 初期化関数 (iClassPriest)。
pub fn initialize_setting_class_priest() {
    initialize_setting(&CLASS_PRIEST);
}

/// 初期化関数 (iClassWarrior)。
pub fn initialize_setting_class_warrior() {
    initialize_setting(&CLASS_WARRIOR);
}

/// 初期化関数 (iClassBarbarian)。
pub fn initialize_setting_class_barbarian() {
    initialize_setting(&CLASS_BARBARIAN);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、50 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (iClassCrusader)。
pub fn initialize_setting_class_crusader() {
    initialize_setting(&CLASS_CRUSADER);
}

/// 初期化関数 (iClassScout)。
pub fn initialize_setting_class_scout() {
    initialize_setting(&CLASS_SCOUT);
}

/// 初期化関数 (iClassArcher)。
pub fn initialize_setting_class_archer() {
    initialize_setting(&CLASS_ARCHER);
}

/// 初期化関数 (iClassRogue)。
pub fn initialize_setting_class_rogue() {
    initialize_setting(&CLASS_ROGUE);
}

/// 初期化関数 (iClassThief)。
pub fn initialize_setting_class_thief() {
    initialize_setting(&CLASS_THIEF);
}

/// 初期化関数 (iClassMonk)。
pub fn initialize_setting_class_monk() {
    initialize_setting(&CLASS_MONK);
}

/// 初期化関数 (iClassSorcerer)。
pub fn initialize_setting_class_sorcerer() {
    initialize_setting(&CLASS_SORCERER);
}

/// 初期化関数 (iClassBattlemage)。
pub fn initialize_setting_class_battlemage() {
    initialize_setting(&CLASS_BATTLEMAGE);
}

/// 初期化関数 (iClassWitchhunter)。
pub fn initialize_setting_class_witchhunter() {
    initialize_setting(&CLASS_WITCHHUNTER);
}

/// 初期化関数 (iClassSpellsword)。
pub fn initialize_setting_class_spellsword() {
    initialize_setting(&CLASS_SPELLSWORD);
}

/// 初期化関数 (iClassNightblade)。
pub fn initialize_setting_class_nightblade() {
    initialize_setting(&CLASS_NIGHTBLADE);
}

/// 初期化関数 (iClassCharactergenClass)。
pub fn initialize_setting_class_charactergen_class() {
    initialize_setting(&CLASS_CHARACTERGEN_CLASS);
}

/// 初期化関数 (fEssentialDeathTime)。
pub fn initialize_setting_essential_death_time() {
    initialize_setting(&ESSENTIAL_DEATH_TIME);
}

/// 初期化関数 (fEssentialHealthPercentReGain)。
pub fn initialize_setting_essential_health_percent_re_gain() {
    initialize_setting(&ESSENTIAL_HEALTH_PERCENT_RE_GAIN);
}

/// 初期化関数 (iNumberActorsGoThroughLoadDoorInCombat)。
pub fn initialize_setting_number_actors_go_through_load_door_in_combat() {
    initialize_setting(&NUMBER_ACTORS_GO_THROUGH_LOAD_DOOR_IN_COMBAT);
}

/// 初期化関数 (fMaxArmorRating)。
pub fn initialize_setting_max_armor_rating() {
    initialize_setting(&MAX_ARMOR_RATING);
}

/// 初期化関数 (fPlayerMaxResistance)。
pub fn initialize_setting_player_max_resistance() {
    initialize_setting(&PLAYER_MAX_RESISTANCE);
}

/// 初期化関数 (fPlayerDropDistance)。
pub fn initialize_setting_player_drop_distance() {
    initialize_setting(&PLAYER_DROP_DISTANCE);
}

/// 初期化関数 (iActivatePickLength)。
pub fn initialize_setting_activate_pick_length() {
    initialize_setting(&ACTIVATE_PICK_LENGTH);
}

/// 初期化関数 (fObjectHitWeaponReach)。
pub fn initialize_setting_object_hit_weapon_reach() {
    initialize_setting(&OBJECT_HIT_WEAPON_REACH);
}

/// 初期化関数 (fObjectHitH2HReach)。
pub fn initialize_setting_object_hit_h2_h_reach() {
    initialize_setting(&OBJECT_HIT_H2_H_REACH);
}

/// 初期化関数 (fObjectHitOneHandReach)。
pub fn initialize_setting_object_hit_one_hand_reach() {
    initialize_setting(&OBJECT_HIT_ONE_HAND_REACH);
}

/// 初期化関数 (fObjectHitTwoHandReach)。
pub fn initialize_setting_object_hit_two_hand_reach() {
    initialize_setting(&OBJECT_HIT_TWO_HAND_REACH);
}

/// 初期化関数 (fRemoveExcessDeadTime)。
pub fn initialize_setting_remove_excess_dead_time() {
    initialize_setting(&REMOVE_EXCESS_DEAD_TIME);
}

/// 初期化関数 (iRemoveExcessDeadCount)。
pub fn initialize_setting_remove_excess_dead_count() {
    initialize_setting(&REMOVE_EXCESS_DEAD_COUNT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、51 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (iRemoveExcessDeadTotalActorCount)。
pub fn initialize_setting_remove_excess_dead_total_actor_count() {
    initialize_setting(&REMOVE_EXCESS_DEAD_TOTAL_ACTOR_COUNT);
}

/// 初期化関数 (fRemoveExcessComplexDeadTime)。
pub fn initialize_setting_remove_excess_complex_dead_time() {
    initialize_setting(&REMOVE_EXCESS_COMPLEX_DEAD_TIME);
}

/// 初期化関数 (iRemoveExcessDeadComplexCount)。
pub fn initialize_setting_remove_excess_dead_complex_count() {
    initialize_setting(&REMOVE_EXCESS_DEAD_COMPLEX_COUNT);
}

/// 初期化関数 (iRemoveExcessDeadComplexTotalActorCount)。
pub fn initialize_setting_remove_excess_dead_complex_total_actor_count() {
    initialize_setting(&REMOVE_EXCESS_DEAD_COMPLEX_TOTAL_ACTOR_COUNT);
}

/// 初期化関数 (fActorAnimZAdjust)。
pub fn initialize_setting_actor_anim_z_adjust() {
    initialize_setting(&ACTOR_ANIM_Z_ADJUST);
}

/// 初期化関数 (fDeathSoundMaxDistance)。
pub fn initialize_setting_death_sound_max_distance() {
    initialize_setting(&DEATH_SOUND_MAX_DISTANCE);
}

/// 初期化関数 (iMerchantRespawnDay1)。
pub fn initialize_setting_merchant_respawn_day1() {
    initialize_setting(&MERCHANT_RESPAWN_DAY1);
}

/// 初期化関数 (iMerchantRespawnDay2)。
pub fn initialize_setting_merchant_respawn_day2() {
    initialize_setting(&MERCHANT_RESPAWN_DAY2);
}

/// 初期化関数 (fExplosionForceKnockdownMinimum)。
pub fn initialize_setting_explosion_force_knockdown_minimum() {
    initialize_setting(&EXPLOSION_FORCE_KNOCKDOWN_MINIMUM);
}

/// 初期化関数 (fExplosionForceClutterUpBias)。
pub fn initialize_setting_explosion_force_clutter_up_bias() {
    initialize_setting(&EXPLOSION_FORCE_CLUTTER_UP_BIAS);
}

/// 初期化関数 (fExplosionForceMultLinear)。
pub fn initialize_setting_explosion_force_mult_linear() {
    initialize_setting(&EXPLOSION_FORCE_MULT_LINEAR);
}

/// 初期化関数 (fExplosionForceMultAngular)。
pub fn initialize_setting_explosion_force_mult_angular() {
    initialize_setting(&EXPLOSION_FORCE_MULT_ANGULAR);
}

/// 初期化関数 (fExplosionLOSBuffer)。
pub fn initialize_setting_explosion_los_buffer() {
    initialize_setting(&EXPLOSION_LOS_BUFFER);
}

/// 初期化関数 (fExplosionImageSpaceSwapPower)。
pub fn initialize_setting_explosion_image_space_swap_power() {
    initialize_setting(&EXPLOSION_IMAGE_SPACE_SWAP_POWER);
}

/// 初期化関数 (sExplosionSplashParticles)。
pub fn initialize_setting_explosion_splash_particles() {
    initialize_setting(&EXPLOSION_SPLASH_PARTICLES);
}

/// 初期化関数 (fExplosionSplashRadius)。
pub fn initialize_setting_explosion_splash_radius() {
    initialize_setting(&EXPLOSION_SPLASH_RADIUS);
}

/// 初期化関数 (fExplosionMaxImpulse)。
pub fn initialize_setting_explosion_max_impulse() {
    initialize_setting(&EXPLOSION_MAX_IMPULSE);
}

/// 初期化関数 (fExplosionLOSBufferDistance)。
pub fn initialize_setting_explosion_los_buffer_distance() {
    initialize_setting(&EXPLOSION_LOS_BUFFER_DISTANCE);
}

/// 初期化関数 (fExplosionWaterRadiusRatio)。
pub fn initialize_setting_explosion_water_radius_ratio() {
    initialize_setting(&EXPLOSION_WATER_RADIUS_RATIO);
}

/// 初期化関数 (fExplosionSourceRefMult)。
pub fn initialize_setting_explosion_source_ref_mult() {
    initialize_setting(&EXPLOSION_SOURCE_REF_MULT);
}

/// 初期化関数 (iNumExplosionDecalCDPoint)。
pub fn initialize_setting_num_explosion_decal_cd_point() {
    initialize_setting(&NUM_EXPLOSION_DECAL_CD_POINT);
}

/// 初期化関数 (fGameplayImpulseScale)。
pub fn initialize_setting_gameplay_impulse_scale() {
    initialize_setting(&GAMEPLAY_IMPULSE_SCALE);
}

/// 初期化関数 (fGameplayImpulseMultTrap)。
pub fn initialize_setting_gameplay_impulse_mult_trap() {
    initialize_setting(&GAMEPLAY_IMPULSE_MULT_TRAP);
}

/// 初期化関数 (fGameplayImpulseMultBiped)。
pub fn initialize_setting_gameplay_impulse_mult_biped() {
    initialize_setting(&GAMEPLAY_IMPULSE_MULT_BIPED);
}

/// 初期化関数 (fGameplayImpulseMultProp)。
pub fn initialize_setting_gameplay_impulse_mult_prop() {
    initialize_setting(&GAMEPLAY_IMPULSE_MULT_PROP);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、52 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fGameplayImpulseMultClutter)。
pub fn initialize_setting_gameplay_impulse_mult_clutter() {
    initialize_setting(&GAMEPLAY_IMPULSE_MULT_CLUTTER);
}

/// 初期化関数 (fGameplayImpulseMinMass)。
pub fn initialize_setting_gameplay_impulse_min_mass() {
    initialize_setting(&GAMEPLAY_IMPULSE_MIN_MASS);
}

/// 初期化関数 (fGameplayImpulseMultDebrisLarge)。
pub fn initialize_setting_gameplay_impulse_mult_debris_large() {
    initialize_setting(&GAMEPLAY_IMPULSE_MULT_DEBRIS_LARGE);
}

/// 初期化関数 (fExplosionShudderPowerMin)。
pub fn initialize_setting_explosion_shudder_power_min() {
    initialize_setting(&EXPLOSION_SHUDDER_POWER_MIN);
}

/// 初期化関数 (fExplosionShudderDurationX)。
pub fn initialize_setting_explosion_shudder_duration_x() {
    initialize_setting(&EXPLOSION_SHUDDER_DURATION_X);
}

/// 初期化関数 (fExplosionShudderDurationY)。
pub fn initialize_setting_explosion_shudder_duration_y() {
    initialize_setting(&EXPLOSION_SHUDDER_DURATION_Y);
}

/// 初期化関数 (fExplosionShudderIntensityX)。
pub fn initialize_setting_explosion_shudder_intensity_x() {
    initialize_setting(&EXPLOSION_SHUDDER_INTENSITY_X);
}

/// 初期化関数 (fExplosionShudderIntensityY)。
pub fn initialize_setting_explosion_shudder_intensity_y() {
    initialize_setting(&EXPLOSION_SHUDDER_INTENSITY_Y);
}

/// 初期化関数 (fExplosionShudderFrequencyX)。
pub fn initialize_setting_explosion_shudder_frequency_x() {
    initialize_setting(&EXPLOSION_SHUDDER_FREQUENCY_X);
}

/// 初期化関数 (fExplosionShudderFrequencyY)。
pub fn initialize_setting_explosion_shudder_frequency_y() {
    initialize_setting(&EXPLOSION_SHUDDER_FREQUENCY_Y);
}

/// 初期化関数 (fRadiationReevaluationRate)。
pub fn initialize_setting_radiation_reevaluation_rate() {
    initialize_setting(&RADIATION_REEVALUATION_RATE);
}

/// 初期化関数 (fRadiationAccumulationRate)。
pub fn initialize_setting_radiation_accumulation_rate() {
    initialize_setting(&RADIATION_ACCUMULATION_RATE);
}

/// 初期化関数 (fRadiationDecayRate)。
pub fn initialize_setting_radiation_decay_rate() {
    initialize_setting(&RADIATION_DECAY_RATE);
}

/// 初期化関数 (fSwimRadiationDamageMult)。
pub fn initialize_setting_swim_radiation_damage_mult() {
    initialize_setting(&SWIM_RADIATION_DAMAGE_MULT);
}

/// 初期化関数 (fWadeRadiationDamageMult)。
pub fn initialize_setting_wade_radiation_damage_mult() {
    initialize_setting(&WADE_RADIATION_DAMAGE_MULT);
}

/// 初期化関数 (iXPRewardKillOpponent)。
pub fn initialize_setting_xp_reward_kill_opponent() {
    initialize_setting(&XP_REWARD_KILL_OPPONENT);
}

/// 初期化関数 (iXPRewardPickLock)。
pub fn initialize_setting_xp_reward_pick_lock() {
    initialize_setting(&XP_REWARD_PICK_LOCK);
}

/// 初期化関数 (iXPRewardHackComputer)。
pub fn initialize_setting_xp_reward_hack_computer() {
    initialize_setting(&XP_REWARD_HACK_COMPUTER);
}

/// 初期化関数 (iXPRewardDiscoverMapMarker)。
pub fn initialize_setting_xp_reward_discover_map_marker() {
    initialize_setting(&XP_REWARD_DISCOVER_MAP_MARKER);
}

/// 初期化関数 (iXPRewardDiscoverSecretArea)。
pub fn initialize_setting_xp_reward_discover_secret_area() {
    initialize_setting(&XP_REWARD_DISCOVER_SECRET_AREA);
}

/// 初期化関数 (iDialogueDispositionFriendValue)。
pub fn initialize_setting_dialogue_disposition_friend_value() {
    initialize_setting(&DIALOGUE_DISPOSITION_FRIEND_VALUE);
}

/// 初期化関数 (fZKeySpringDamping)。
pub fn initialize_setting_z_key_spring_damping() {
    initialize_setting(&Z_KEY_SPRING_DAMPING);
}

/// 初期化関数 (fZKeySpringElasticity)。
pub fn initialize_setting_z_key_spring_elasticity() {
    initialize_setting(&Z_KEY_SPRING_ELASTICITY);
}

/// 初期化関数 (fZKeyObjectDamping)。
pub fn initialize_setting_z_key_object_damping() {
    initialize_setting(&Z_KEY_OBJECT_DAMPING);
}

/// 初期化関数 (fZKeyMaxForce)。
pub fn initialize_setting_z_key_max_force() {
    initialize_setting(&Z_KEY_MAX_FORCE);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、53 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fZKeyMaxForceScaleHigh)。
pub fn initialize_setting_z_key_max_force_scale_high() {
    initialize_setting(&Z_KEY_MAX_FORCE_SCALE_HIGH);
}

/// 初期化関数 (fZKeyMaxForceScaleLow)。
pub fn initialize_setting_z_key_max_force_scale_low() {
    initialize_setting(&Z_KEY_MAX_FORCE_SCALE_LOW);
}

/// 初期化関数 (fZKeyMaxForceWeightHigh)。
pub fn initialize_setting_z_key_max_force_weight_high() {
    initialize_setting(&Z_KEY_MAX_FORCE_WEIGHT_HIGH);
}

/// 初期化関数 (fZKeyMaxForceWeightLow)。
pub fn initialize_setting_z_key_max_force_weight_low() {
    initialize_setting(&Z_KEY_MAX_FORCE_WEIGHT_LOW);
}

/// 初期化関数 (fZKeyMaxContactMassRatio)。
pub fn initialize_setting_z_key_max_contact_mass_ratio() {
    initialize_setting(&Z_KEY_MAX_CONTACT_MASS_RATIO);
}

/// 初期化関数 (fZKeyMaxContactDistance)。
pub fn initialize_setting_z_key_max_contact_distance() {
    initialize_setting(&Z_KEY_MAX_CONTACT_DISTANCE);
}

/// 初期化関数 (fZKeyComplexHelperMinDistance)。
pub fn initialize_setting_z_key_complex_helper_min_distance() {
    initialize_setting(&Z_KEY_COMPLEX_HELPER_MIN_DISTANCE);
}

/// 初期化関数 (fZKeyComplexHelperScale)。
pub fn initialize_setting_z_key_complex_helper_scale() {
    initialize_setting(&Z_KEY_COMPLEX_HELPER_SCALE);
}

/// 初期化関数 (fZKeyComplexHelperWeightMax)。
pub fn initialize_setting_z_key_complex_helper_weight_max() {
    initialize_setting(&Z_KEY_COMPLEX_HELPER_WEIGHT_MAX);
}

/// 初期化関数 (fZKeyComplexHelperWeightMin)。
pub fn initialize_setting_z_key_complex_helper_weight_min() {
    initialize_setting(&Z_KEY_COMPLEX_HELPER_WEIGHT_MIN);
}

/// 初期化関数 (fCommentOnPlayerActionsTimer)。
pub fn initialize_setting_comment_on_player_actions_timer() {
    initialize_setting(&COMMENT_ON_PLAYER_ACTIONS_TIMER);
}

/// 初期化関数 (fSayOncePerDayInfoTimer)。
pub fn initialize_setting_say_once_per_day_info_timer() {
    initialize_setting(&SAY_ONCE_PER_DAY_INFO_TIMER);
}

/// 初期化関数 (fCommentOnPlayerKnockingThings)。
pub fn initialize_setting_comment_on_player_knocking_things() {
    initialize_setting(&COMMENT_ON_PLAYER_KNOCKING_THINGS);
}

/// 初期化関数 (sRagdollDataDefault)。
pub fn initialize_setting_ragdoll_data_default() {
    initialize_setting(&RAGDOLL_DATA_DEFAULT);
}

/// 初期化関数 (fCameraShakeTime)。
pub fn initialize_setting_camera_shake_time() {
    initialize_setting(&CAMERA_SHAKE_TIME);
}

/// 初期化関数 (fCameraShakeFadeTime)。
pub fn initialize_setting_camera_shake_fade_time() {
    initialize_setting(&CAMERA_SHAKE_FADE_TIME);
}

/// 初期化関数 (fCameraShakeMultMin)。
pub fn initialize_setting_camera_shake_mult_min() {
    initialize_setting(&CAMERA_SHAKE_MULT_MIN);
}

/// 初期化関数 (fCameraShakeDistMin)。
pub fn initialize_setting_camera_shake_dist_min() {
    initialize_setting(&CAMERA_SHAKE_DIST_MIN);
}

/// 初期化関数 (fCameraShakeDistFadeStart)。
pub fn initialize_setting_camera_shake_dist_fade_start() {
    initialize_setting(&CAMERA_SHAKE_DIST_FADE_START);
}

/// 初期化関数 (fCameraShakeDistFadeDelta)。
pub fn initialize_setting_camera_shake_dist_fade_delta() {
    initialize_setting(&CAMERA_SHAKE_DIST_FADE_DELTA);
}

/// 初期化関数 (fCameraShakeExplosionDistMult)。
pub fn initialize_setting_camera_shake_explosion_dist_mult() {
    initialize_setting(&CAMERA_SHAKE_EXPLOSION_DIST_MULT);
}

/// 初期化関数 (fLockSkillBase)。
pub fn initialize_setting_lock_skill_base() {
    initialize_setting(&LOCK_SKILL_BASE);
}

/// 初期化関数 (fVATSSmartCameraCheckStepDistance)。
pub fn initialize_setting_vats_smart_camera_check_step_distance() {
    initialize_setting(&VATS_SMART_CAMERA_CHECK_STEP_DISTANCE);
}

/// 初期化関数 (fVATSSmartCameraCheckStepCount)。
pub fn initialize_setting_vats_smart_camera_check_step_count() {
    initialize_setting(&VATS_SMART_CAMERA_CHECK_STEP_COUNT);
}

/// 初期化関数 (fVATSSmartCameraCheckHeight)。
pub fn initialize_setting_vats_smart_camera_check_height() {
    initialize_setting(&VATS_SMART_CAMERA_CHECK_HEIGHT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、54 番目の 25 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fPlayerDetectActorValue)。
pub fn initialize_setting_player_detect_actor_value() {
    initialize_setting(&PLAYER_DETECT_ACTOR_VALUE);
}

/// 初期化関数 (fMoveOneCrippledLegSpeedMult)。
pub fn initialize_setting_move_one_crippled_leg_speed_mult() {
    initialize_setting(&MOVE_ONE_CRIPPLED_LEG_SPEED_MULT);
}

/// 初期化関数 (fMoveTwoCrippledLegsSpeedMult)。
pub fn initialize_setting_move_two_crippled_legs_speed_mult() {
    initialize_setting(&MOVE_TWO_CRIPPLED_LEGS_SPEED_MULT);
}

/// 初期化関数 (fSkillUseExp)。
pub fn initialize_setting_skill_use_exp() {
    initialize_setting(&SKILL_USE_EXP);
}

/// 初期化関数 (fSkillUseFactor)。
pub fn initialize_setting_skill_use_factor() {
    initialize_setting(&SKILL_USE_FACTOR);
}

/// 初期化関数 (fImpactShaderMaxDistance)。
pub fn initialize_setting_impact_shader_max_distance() {
    initialize_setting(&IMPACT_SHADER_MAX_DISTANCE);
}

/// 初期化関数 (fImpactShaderMinMagnitude)。
pub fn initialize_setting_impact_shader_min_magnitude() {
    initialize_setting(&IMPACT_SHADER_MIN_MAGNITUDE);
}

/// 初期化関数 (fImpactShaderMaxMagnitude)。
pub fn initialize_setting_impact_shader_max_magnitude() {
    initialize_setting(&IMPACT_SHADER_MAX_MAGNITUDE);
}

/// 初期化関数 (fHealingRateSleepingBase)。
pub fn initialize_setting_healing_rate_sleeping_base() {
    initialize_setting(&HEALING_RATE_SLEEPING_BASE);
}

/// 初期化関数 (fHealingRateSleepingMult)。
pub fn initialize_setting_healing_rate_sleeping_mult() {
    initialize_setting(&HEALING_RATE_SLEEPING_MULT);
}

/// 初期化関数 (iMaxCharacterLevel)。
pub fn initialize_setting_max_character_level() {
    initialize_setting(&MAX_CHARACTER_LEVEL);
}

/// 初期化関数 (iXPBase)。
pub fn initialize_setting_xp_base() {
    initialize_setting(&XP_BASE);
}

/// 初期化関数 (iXPBumpBase)。
pub fn initialize_setting_xp_bump_base() {
    initialize_setting(&XP_BUMP_BASE);
}

/// 初期化関数 (iLevelUpSkillPointsBase)。
pub fn initialize_setting_level_up_skill_points_base() {
    initialize_setting(&LEVEL_UP_SKILL_POINTS_BASE);
}

/// 初期化関数 (iLevelUpSkillPointsInterval)。
pub fn initialize_setting_level_up_skill_points_interval() {
    initialize_setting(&LEVEL_UP_SKILL_POINTS_INTERVAL);
}

/// 初期化関数 (fDiffMultHPToPCVE)。
pub fn initialize_setting_diff_mult_hp_to_pcve() {
    initialize_setting(&DIFF_MULT_HP_TO_PCVE);
}

/// 初期化関数 (fDiffMultHPToPCE)。
pub fn initialize_setting_diff_mult_hp_to_pce() {
    initialize_setting(&DIFF_MULT_HP_TO_PCE);
}

/// 初期化関数 (fDiffMultHPToPCN)。
pub fn initialize_setting_diff_mult_hp_to_pcn() {
    initialize_setting(&DIFF_MULT_HP_TO_PCN);
}

/// 初期化関数 (fDiffMultHPToPCH)。
pub fn initialize_setting_diff_mult_hp_to_pch() {
    initialize_setting(&DIFF_MULT_HP_TO_PCH);
}

/// 初期化関数 (fDiffMultHPToPCVH)。
pub fn initialize_setting_diff_mult_hp_to_pcvh() {
    initialize_setting(&DIFF_MULT_HP_TO_PCVH);
}

/// 初期化関数 (fDiffMultHPByPCVE)。
pub fn initialize_setting_diff_mult_hp_by_pcve() {
    initialize_setting(&DIFF_MULT_HP_BY_PCVE);
}

/// 初期化関数 (fDiffMultHPByPCE)。
pub fn initialize_setting_diff_mult_hp_by_pce() {
    initialize_setting(&DIFF_MULT_HP_BY_PCE);
}

/// 初期化関数 (fDiffMultHPByPCN)。
pub fn initialize_setting_diff_mult_hp_by_pcn() {
    initialize_setting(&DIFF_MULT_HP_BY_PCN);
}

/// 初期化関数 (fDiffMultHPByPCH)。
pub fn initialize_setting_diff_mult_hp_by_pch() {
    initialize_setting(&DIFF_MULT_HP_BY_PCH);
}

/// 初期化関数 (fDiffMultHPByPCVH)。
pub fn initialize_setting_diff_mult_hp_by_pcvh() {
    initialize_setting(&DIFF_MULT_HP_BY_PCVH);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、55 番目の最終 10 件)。
// ---------------------------------------------------------------------------

/// 初期化関数 (fDiffMultXPVE)。
pub fn initialize_setting_diff_mult_xpve() {
    initialize_setting(&DIFF_MULT_XPVE);
}

/// 初期化関数 (fDiffMultXPE)。
pub fn initialize_setting_diff_mult_xpe() {
    initialize_setting(&DIFF_MULT_XPE);
}

/// 初期化関数 (fDiffMultXPN)。
pub fn initialize_setting_diff_mult_xpn() {
    initialize_setting(&DIFF_MULT_XPN);
}

/// 初期化関数 (fDiffMultXPH)。
pub fn initialize_setting_diff_mult_xph() {
    initialize_setting(&DIFF_MULT_XPH);
}

/// 初期化関数 (fDiffMultXPVH)。
pub fn initialize_setting_diff_mult_xpvh() {
    initialize_setting(&DIFF_MULT_XPVH);
}

/// 初期化関数 (fSpeechAutoSuccessThreshold)。
pub fn initialize_setting_speech_auto_success_threshold() {
    initialize_setting(&SPEECH_AUTO_SUCCESS_THRESHOLD);
}

/// 初期化関数 (fSpeechChallengeMultiplier)。
pub fn initialize_setting_speech_challenge_multiplier() {
    initialize_setting(&SPEECH_CHALLENGE_MULTIPLIER);
}

/// 初期化関数 (fSpeechChallengeDispositionMultiplier)。
pub fn initialize_setting_speech_challenge_disposition_multiplier() {
    initialize_setting(&SPEECH_CHALLENGE_DISPOSITION_MULTIPLIER);
}

/// 初期化関数 (fSpeechChallengeSpeechBase)。
pub fn initialize_setting_speech_challenge_speech_base() {
    initialize_setting(&SPEECH_CHALLENGE_SPEECH_BASE);
}

/// 初期化関数 (fSpeechChallengeDispositionBase)。
pub fn initialize_setting_speech_challenge_disposition_base() {
    initialize_setting(&SPEECH_CHALLENGE_DISPOSITION_BASE);
}

// G-A 系統の静的設定オブジェクトと初期化関数 (522 件)。
// ---------------------------------------------------------------------------
static MAGIC_EFFECT_ITEM_FOR: GameSetting =
    GameSetting::new_string("for", "sMagicEffectItemFor");

static MAGIC_EFFECT_ITEM_ON: GameSetting =
    GameSetting::new_string("on", "sMagicEffectItemOn");

static MAGIC_EFFECT_ITEM_IN: GameSetting =
    GameSetting::new_string("in", "sMagicEffectItemIn");

static MAGIC_EFFECT_ITEM_SECONDS_SINGULAR: GameSetting =
    GameSetting::new_string("sec", "sMagicEffectItemSecondsSingular");

static MAGIC_EFFECT_ITEM_PERCENT: GameSetting =
    GameSetting::new_string("%", "sMagicEffectItemPercent");

static MAGIC_EFFECT_ITEM_POINTS_SINGULAR: GameSetting =
    GameSetting::new_string("pt", "sMagicEffectItemPointsSingular");

static MAGIC_EFFECT_ITEM_SECONDS_PLURAL: GameSetting =
    GameSetting::new_string("secs", "sMagicEffectItemSecondsPlural");

static MAGIC_EFFECT_ITEM_POINTS_PLURAL: GameSetting =
    GameSetting::new_string("pts", "sMagicEffectItemPointsPlural");

static MAGIC_EFFECT_ITEM_FEET: GameSetting =
    GameSetting::new_string("ft", "sMagicEffectItemFeet");

static MAGIC_EFFECT_ITEM_LOCK: GameSetting =
    GameSetting::new_string("Lock", "sMagicEffectItemLock");

static MAGIC_EFFECT_ITEM_CREATE_LOCK: GameSetting =
    GameSetting::new_string("Create", "sMagicEffectItemCreateLock");

static MAGIC_EFFECT_ITEM_UP_TO_LEVEL: GameSetting =
    GameSetting::new_string("up to level", "sMagicEffectItemUpToLevel");

static MAGIC_EFFECT_ITEM_FORTIFY: GameSetting =
    GameSetting::new_string("Fortify", "sMagicEffectItemFortify");

static MAGIC_EFFECT_ITEM_RESTORE: GameSetting =
    GameSetting::new_string("Restore", "sMagicEffectItemRestore");

static MAGIC_EFFECT_ITEM_DRAIN: GameSetting =
    GameSetting::new_string("Drain", "sMagicEffectItemDrain");

static MAGIC_EFFECT_ITEM_DAMAGE: GameSetting =
    GameSetting::new_string("Damage", "sMagicEffectItemDamage");

static MAGIC_EFFECT_ITEM_ABSORB: GameSetting =
    GameSetting::new_string("Absorb", "sMagicEffectItemAbsorb");

static MAGIC_RANGE_STRIKE: GameSetting =
    GameSetting::new_string("Strike", "sMagicRangeStrike");

static MAGIC_COSTLIEST_EFFECT_REQUIRES: GameSetting =
    GameSetting::new_string("Requires ", "sMagicCostliestEffectRequires");

static MAGIC_COSTLIEST_EFFECT_SKILL_OF: GameSetting =
    GameSetting::new_string(" Skill of ", "sMagicCostliestEffectSkillOf");

static MAGIC_SCHOOL: GameSetting =
    GameSetting::new_string("Magic School", "sMagicSchool");

static MAGIC_CAST_OK_TEXT: GameSetting =
    GameSetting::new_string("", "sMagicCastOKText");

static MAGIC_CAST_INSUFFICIENT_MAGICKA: GameSetting =
    GameSetting::new_string("You don't have enough Magicka", "sMagicCastInsufficientMagicka");

static MAGIC_CAST_INSUFFICIENT_SKILL: GameSetting =
    GameSetting::new_string("Your Skill level is too low", "sMagicCastInsufficientSkill");

static MAGIC_CAST_SILENCED: GameSetting =
    GameSetting::new_string("You are currently Silenced", "sMagicCastSilenced");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、2 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static MAGIC_CAST_POWER_USED: GameSetting =
    GameSetting::new_string("You can only cast Powers once per day", "sMagicCastPowerUsed");

static MAGIC_CAST_MULTIPLE_BOUND_EFFECTS: GameSetting =
    GameSetting::new_string("You already have that kind of Bound Item", "sMagicCastMultipleBoundEffects");

static MAGIC_CAST_RANGED_UNDERWATER: GameSetting =
    GameSetting::new_string("You cannot cast ranged spells underwater", "sMagicCastRangedUnderwater");

static MAGIC_MAX_SUMMONED_CREATURE_TYPES: GameSetting = GameSetting::new(0x0000_000a, "iMagicMaxSummonedCreatureTypes");

static MAGIC_SCHOOL_ALTERATION: GameSetting =
    GameSetting::new_string("Alteration", "sMagicSchoolAlteration");

static MAGIC_SCHOOL_CONJURATION: GameSetting =
    GameSetting::new_string("Conjuration", "sMagicSchoolConjuration");

static MAGIC_SCHOOL_DESTRUCTION: GameSetting =
    GameSetting::new_string("Destruction", "sMagicSchoolDestruction");

static MAGIC_SCHOOL_ILLUSION: GameSetting =
    GameSetting::new_string("Illusion", "sMagicSchoolIllusion");

static MAGIC_SCHOOL_MYSTICISM: GameSetting =
    GameSetting::new_string("Mysticism", "sMagicSchoolMysticism");

static MAGIC_SCHOOL_RESTORATION: GameSetting =
    GameSetting::new_string("Restoration", "sMagicSchoolRestoration");

static MAGIC_TYPE_SPELL: GameSetting =
    GameSetting::new_string("Actor Effect", "sMagicTypeSpell");

static MAGIC_TYPE_ABILITY: GameSetting =
    GameSetting::new_string("Ability", "sMagicTypeAbility");

static MAGIC_TYPE_DISEASE: GameSetting =
    GameSetting::new_string("Disease", "sMagicTypeDisease");

static MAGIC_TYPE_LESSER_POWER: GameSetting =
    GameSetting::new_string("Lesser Power", "sMagicTypeLesserPower");

static MAGIC_TYPE_POWER: GameSetting =
    GameSetting::new_string("Power", "sMagicTypePower");

static MAGIC_TYPE_POISON: GameSetting =
    GameSetting::new_string("Poison", "sMagicTypePoison");

static MAGIC_TYPE_ENCHANTMENT: GameSetting =
    GameSetting::new_string("Object Effect", "sMagicTypeEnchantment");

static MAGIC_TYPE_POTION: GameSetting =
    GameSetting::new_string("Potion", "sMagicTypePotion");

static MAGIC_TYPE_WORTCRAFT: GameSetting =
    GameSetting::new_string("Wortcraft", "sMagicTypeWortcraft");

static MAGIC_TYPE_LEVELLED: GameSetting =
    GameSetting::new_string("Leveled Actor Effect", "sMagicTypeLevelled");

static MAGIC_TYPE_ADDICTION: GameSetting =
    GameSetting::new_string("Addiction", "sMagicTypeAddiction");

static MAGIC_CAST_ONCE: GameSetting =
    GameSetting::new_string("(unused)", "sMagicCastOnce");

static MAGIC_CAST_WHEN_STRIKES: GameSetting =
    GameSetting::new_string("Weapon", "sMagicCastWhenStrikes");

static MAGIC_CAST_WHEN_USED: GameSetting =
    GameSetting::new_string("(unused)", "sMagicCastWhenUsed");

static MAGIC_CAST_CONSTANT: GameSetting =
    GameSetting::new_string("Apparel", "sMagicCastConstant");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、3 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static MAGIC_RANGE_SELF: GameSetting =
    GameSetting::new_string("Self", "sMagicRangeSelf");

static MAGIC_RANGE_TOUCH: GameSetting =
    GameSetting::new_string("Touch", "sMagicRangeTouch");

static MAGIC_RANGE_TARGET: GameSetting =
    GameSetting::new_string("Target", "sMagicRangeTarget");

static MAGIC_PROJECTILE_TYPE_BALL: GameSetting =
    GameSetting::new_string("Ball", "sMagicProjectileTypeBall");

static MAGIC_PROJECTILE_TYPE_BOLT: GameSetting =
    GameSetting::new_string("Bolt", "sMagicProjectileTypeBolt");

static MAGIC_PROJECTILE_TYPE_SPRAY: GameSetting =
    GameSetting::new_string("Spray", "sMagicProjectileTypeSpray");

static MAGIC_PROJECTILE_TYPE_FOG: GameSetting =
    GameSetting::new_string("Fog", "sMagicProjectileTypeFog");

static MAGIC_BALL_OPTIMAL_DISTANCE: GameSetting = GameSetting::new(0x447a_0000, "fMagicBallOptimalDistance");

static MAGIC_BALL_MAXIMUM_DISTANCE: GameSetting = GameSetting::new(0x44fa_0000, "fMagicBallMaximumDistance");

static MAGIC_BOLT_OPTIMAL_DISTANCE: GameSetting = GameSetting::new(0x447a_0000, "fMagicBoltOptimalDistance");

static MAGIC_BOLT_MAXIMUM_DISTANCE: GameSetting = GameSetting::new(0x44fa_0000, "fMagicBoltMaximumDistance");

static MAGIC_SPRAY_OPTIMAL_DISTANCE: GameSetting = GameSetting::new(0x43fa_0000, "fMagicSprayOptimalDistance");

static MAGIC_SPRAY_MAXIMUM_DISTANCE: GameSetting = GameSetting::new(0x447a_0000, "fMagicSprayMaximumDistance");

static MAGIC_FOG_OPTIMAL_DISTANCE: GameSetting = GameSetting::new(0x4396_0000, "fMagicFogOptimalDistance");

static MAGIC_FOG_MAXIMUM_DISTANCE: GameSetting = GameSetting::new(0x43fa_0000, "fMagicFogMaximumDistance");

static WORTCRAFT_MAX_EFFECTS_NOVICE: GameSetting = GameSetting::new(0x0000_0001, "iWortcraftMaxEffectsNovice");

static WORTCRAFT_MAX_EFFECTS_APPRENTICE: GameSetting = GameSetting::new(0x0000_0002, "iWortcraftMaxEffectsApprentice");

static WORTCRAFT_MAX_EFFECTS_JOURNEYMAN: GameSetting = GameSetting::new(0x0000_0003, "iWortcraftMaxEffectsJourneyman");

static WORTCRAFT_MAX_EFFECTS_EXPERT: GameSetting = GameSetting::new(0x0000_0004, "iWortcraftMaxEffectsExpert");

static WORTCRAFT_MAX_EFFECTS_MASTER: GameSetting = GameSetting::new(0x0000_0005, "iWortcraftMaxEffectsMaster");

static CHAMELEON_MAX_REFRACTION: GameSetting = GameSetting::new(0x3f80_0000, "fChameleonMaxRefraction");

static CHAMELEON_MIN_REFRACTION: GameSetting = GameSetting::new(0x3c23_d70a, "fChameleonMinRefraction");

static MAGIC_DEFAULT_CE_ENCHANT_FACTOR: GameSetting = GameSetting::new(0x3f80_0000, "fMagicDefaultCEEnchantFactor");

static MAGIC_DEFAULT_CE_BARTER_FACTOR: GameSetting = GameSetting::new(0x3f80_0000, "fMagicDefaultCEBarterFactor");

static LEVELED_LOCK_MULT: GameSetting = GameSetting::new(0x3fc0_0000, "fLeveledLockMult");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、4 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static LOCK_LEVEL_NAME_VERY_EASY: GameSetting =
    GameSetting::new_string("Very Easy", "sLockLevelNameVeryEasy");

static LOCK_LEVEL_NAME_EASY: GameSetting =
    GameSetting::new_string("Easy", "sLockLevelNameEasy");

static LOCK_LEVEL_NAME_AVERAGE: GameSetting =
    GameSetting::new_string("Average", "sLockLevelNameAverage");

static LOCK_LEVEL_NAME_HARD: GameSetting =
    GameSetting::new_string("Hard", "sLockLevelNameHard");

static LOCK_LEVEL_NAME_VERY_HARD: GameSetting =
    GameSetting::new_string("Very Hard", "sLockLevelNameVeryHard");

static LOCK_LEVEL_NAME_IMPOSSIBLE: GameSetting =
    GameSetting::new_string("Requires Key", "sLockLevelNameImpossible");

static LOCK_LEVEL_MAX_VERY_EASY: GameSetting = GameSetting::new(0x0000_0000, "iLockLevelMaxVeryEasy");

static LOCK_LEVEL_MAX_EASY: GameSetting = GameSetting::new(0x0000_0019, "iLockLevelMaxEasy");

static LOCK_LEVEL_MAX_AVERAGE: GameSetting = GameSetting::new(0x0000_0032, "iLockLevelMaxAverage");

static LOCK_LEVEL_MAX_HARD: GameSetting = GameSetting::new(0x0000_004b, "iLockLevelMaxHard");

static LOCK_LEVEL_MAX_VERY_HARD: GameSetting = GameSetting::new(0x0000_0064, "iLockLevelMaxVeryHard");

static LOCK_LEVEL_MAX_IMPOSSIBLE: GameSetting = GameSetting::new(0x0000_00ff, "iLockLevelMaxImpossible");

static LEVELED_ACTOR_MULT_EASY: GameSetting = GameSetting::new(0x3e80_0000, "fLeveledActorMultEasy");

static LEVELED_ACTOR_MULT_MEDIUM: GameSetting = GameSetting::new(0x3f00_0000, "fLeveledActorMultMedium");

static LEVELED_ACTOR_MULT_HARD: GameSetting = GameSetting::new(0x3f40_0000, "fLeveledActorMultHard");

static LEVELED_ACTOR_MULT_BOSS: GameSetting = GameSetting::new(0x3f80_0000, "fLeveledActorMultBoss");

static DEBRIS_MIN_EXTENT: GameSetting = GameSetting::new(0x4000_0000, "fDebrisMinExtent");

static DEBRIS_MAX_VELOCITY: GameSetting = GameSetting::new(0x41c8_0000, "fDebrisMaxVelocity");

static FADE_TO_BLACK_FADE_SECONDS: GameSetting = GameSetting::new(0x3e99_999a, "fFadeToBlackFadeSeconds");

static CHARACTER_CONTROLLER_MULTIPLE_STEP_SPEED: GameSetting = GameSetting::new(0x41c8_0000, "fCharacterControllerMultipleStepSpeed");

static DEFAULT_FATIGUE: GameSetting = GameSetting::new(0x4248_0000, "fDefaultFatigue");

static DEFAULT_KARMA: GameSetting = GameSetting::new(0x0000_0000, "fDefaultKarma");

static KARMA_DEATH_PENALTY: GameSetting = GameSetting::new(0x3fc0_0000, "fKarmaDeathPenalty");

static BASE_DISPOSITION: GameSetting = GameSetting::new(0x0000_0023, "iBaseDisposition");

static ALIGN_EVIL_MAX_KARMA: GameSetting = GameSetting::new(0xc37a_0000, "fAlignEvilMaxKarma");

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、1 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sMagicEffectItemFor` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_for() {
    initialize_setting(&MAGIC_EFFECT_ITEM_FOR);
}

/// `sMagicEffectItemOn` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_on() {
    initialize_setting(&MAGIC_EFFECT_ITEM_ON);
}

/// `sMagicEffectItemIn` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_in() {
    initialize_setting(&MAGIC_EFFECT_ITEM_IN);
}

/// `sMagicEffectItemSecondsSingular` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_seconds_singular() {
    initialize_setting(&MAGIC_EFFECT_ITEM_SECONDS_SINGULAR);
}

/// `sMagicEffectItemPercent` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_percent() {
    initialize_setting(&MAGIC_EFFECT_ITEM_PERCENT);
}

/// `sMagicEffectItemPointsSingular` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_points_singular() {
    initialize_setting(&MAGIC_EFFECT_ITEM_POINTS_SINGULAR);
}

/// `sMagicEffectItemSecondsPlural` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_seconds_plural() {
    initialize_setting(&MAGIC_EFFECT_ITEM_SECONDS_PLURAL);
}

/// `sMagicEffectItemPointsPlural` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_points_plural() {
    initialize_setting(&MAGIC_EFFECT_ITEM_POINTS_PLURAL);
}

/// `sMagicEffectItemFeet` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_feet() {
    initialize_setting(&MAGIC_EFFECT_ITEM_FEET);
}

/// `sMagicEffectItemLock` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_lock() {
    initialize_setting(&MAGIC_EFFECT_ITEM_LOCK);
}

/// `sMagicEffectItemCreateLock` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_create_lock() {
    initialize_setting(&MAGIC_EFFECT_ITEM_CREATE_LOCK);
}

/// `sMagicEffectItemUpToLevel` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_up_to_level() {
    initialize_setting(&MAGIC_EFFECT_ITEM_UP_TO_LEVEL);
}

/// `sMagicEffectItemFortify` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_fortify() {
    initialize_setting(&MAGIC_EFFECT_ITEM_FORTIFY);
}

/// `sMagicEffectItemRestore` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_restore() {
    initialize_setting(&MAGIC_EFFECT_ITEM_RESTORE);
}

/// `sMagicEffectItemDrain` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_drain() {
    initialize_setting(&MAGIC_EFFECT_ITEM_DRAIN);
}

/// `sMagicEffectItemDamage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_damage() {
    initialize_setting(&MAGIC_EFFECT_ITEM_DAMAGE);
}

/// `sMagicEffectItemAbsorb` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_effect_item_absorb() {
    initialize_setting(&MAGIC_EFFECT_ITEM_ABSORB);
}

/// `sMagicRangeStrike` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_range_strike() {
    initialize_setting(&MAGIC_RANGE_STRIKE);
}

/// `sMagicCostliestEffectRequires` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_costliest_effect_requires() {
    initialize_setting(&MAGIC_COSTLIEST_EFFECT_REQUIRES);
}

/// `sMagicCostliestEffectSkillOf` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_costliest_effect_skill_of() {
    initialize_setting(&MAGIC_COSTLIEST_EFFECT_SKILL_OF);
}

/// `sMagicSchool` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school() {
    initialize_setting(&MAGIC_SCHOOL);
}

/// `sMagicCastOKText` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_ok_text() {
    initialize_setting(&MAGIC_CAST_OK_TEXT);
}

/// `sMagicCastInsufficientMagicka` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_insufficient_magicka() {
    initialize_setting(&MAGIC_CAST_INSUFFICIENT_MAGICKA);
}

/// `sMagicCastInsufficientSkill` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_insufficient_skill() {
    initialize_setting(&MAGIC_CAST_INSUFFICIENT_SKILL);
}

/// `sMagicCastSilenced` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_silenced() {
    initialize_setting(&MAGIC_CAST_SILENCED);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、2 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sMagicCastPowerUsed` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_power_used() {
    initialize_setting(&MAGIC_CAST_POWER_USED);
}

/// `sMagicCastMultipleBoundEffects` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_multiple_bound_effects() {
    initialize_setting(&MAGIC_CAST_MULTIPLE_BOUND_EFFECTS);
}

/// `sMagicCastRangedUnderwater` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_ranged_underwater() {
    initialize_setting(&MAGIC_CAST_RANGED_UNDERWATER);
}

/// `iMagicMaxSummonedCreatureTypes` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_max_summoned_creature_types() {
    initialize_setting(&MAGIC_MAX_SUMMONED_CREATURE_TYPES);
}

/// `sMagicSchoolAlteration` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school_alteration() {
    initialize_setting(&MAGIC_SCHOOL_ALTERATION);
}

/// `sMagicSchoolConjuration` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school_conjuration() {
    initialize_setting(&MAGIC_SCHOOL_CONJURATION);
}

/// `sMagicSchoolDestruction` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school_destruction() {
    initialize_setting(&MAGIC_SCHOOL_DESTRUCTION);
}

/// `sMagicSchoolIllusion` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school_illusion() {
    initialize_setting(&MAGIC_SCHOOL_ILLUSION);
}

/// `sMagicSchoolMysticism` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school_mysticism() {
    initialize_setting(&MAGIC_SCHOOL_MYSTICISM);
}

/// `sMagicSchoolRestoration` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_school_restoration() {
    initialize_setting(&MAGIC_SCHOOL_RESTORATION);
}

/// `sMagicTypeSpell` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_spell() {
    initialize_setting(&MAGIC_TYPE_SPELL);
}

/// `sMagicTypeAbility` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_ability() {
    initialize_setting(&MAGIC_TYPE_ABILITY);
}

/// `sMagicTypeDisease` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_disease() {
    initialize_setting(&MAGIC_TYPE_DISEASE);
}

/// `sMagicTypeLesserPower` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_lesser_power() {
    initialize_setting(&MAGIC_TYPE_LESSER_POWER);
}

/// `sMagicTypePower` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_power() {
    initialize_setting(&MAGIC_TYPE_POWER);
}

/// `sMagicTypePoison` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_poison() {
    initialize_setting(&MAGIC_TYPE_POISON);
}

/// `sMagicTypeEnchantment` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_enchantment() {
    initialize_setting(&MAGIC_TYPE_ENCHANTMENT);
}

/// `sMagicTypePotion` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_potion() {
    initialize_setting(&MAGIC_TYPE_POTION);
}

/// `sMagicTypeWortcraft` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_wortcraft() {
    initialize_setting(&MAGIC_TYPE_WORTCRAFT);
}

/// `sMagicTypeLevelled` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_levelled() {
    initialize_setting(&MAGIC_TYPE_LEVELLED);
}

/// `sMagicTypeAddiction` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_type_addiction() {
    initialize_setting(&MAGIC_TYPE_ADDICTION);
}

/// `sMagicCastOnce` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_once() {
    initialize_setting(&MAGIC_CAST_ONCE);
}

/// `sMagicCastWhenStrikes` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_when_strikes() {
    initialize_setting(&MAGIC_CAST_WHEN_STRIKES);
}

/// `sMagicCastWhenUsed` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_when_used() {
    initialize_setting(&MAGIC_CAST_WHEN_USED);
}

/// `sMagicCastConstant` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_cast_constant() {
    initialize_setting(&MAGIC_CAST_CONSTANT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、3 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sMagicRangeSelf` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_range_self() {
    initialize_setting(&MAGIC_RANGE_SELF);
}

/// `sMagicRangeTouch` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_range_touch() {
    initialize_setting(&MAGIC_RANGE_TOUCH);
}

/// `sMagicRangeTarget` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_range_target() {
    initialize_setting(&MAGIC_RANGE_TARGET);
}

/// `sMagicProjectileTypeBall` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_projectile_type_ball() {
    initialize_setting(&MAGIC_PROJECTILE_TYPE_BALL);
}

/// `sMagicProjectileTypeBolt` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_projectile_type_bolt() {
    initialize_setting(&MAGIC_PROJECTILE_TYPE_BOLT);
}

/// `sMagicProjectileTypeSpray` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_projectile_type_spray() {
    initialize_setting(&MAGIC_PROJECTILE_TYPE_SPRAY);
}

/// `sMagicProjectileTypeFog` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_projectile_type_fog() {
    initialize_setting(&MAGIC_PROJECTILE_TYPE_FOG);
}

/// `fMagicBallOptimalDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_ball_optimal_distance() {
    initialize_setting(&MAGIC_BALL_OPTIMAL_DISTANCE);
}

/// `fMagicBallMaximumDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_ball_maximum_distance() {
    initialize_setting(&MAGIC_BALL_MAXIMUM_DISTANCE);
}

/// `fMagicBoltOptimalDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_bolt_optimal_distance() {
    initialize_setting(&MAGIC_BOLT_OPTIMAL_DISTANCE);
}

/// `fMagicBoltMaximumDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_bolt_maximum_distance() {
    initialize_setting(&MAGIC_BOLT_MAXIMUM_DISTANCE);
}

/// `fMagicSprayOptimalDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_spray_optimal_distance() {
    initialize_setting(&MAGIC_SPRAY_OPTIMAL_DISTANCE);
}

/// `fMagicSprayMaximumDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_spray_maximum_distance() {
    initialize_setting(&MAGIC_SPRAY_MAXIMUM_DISTANCE);
}

/// `fMagicFogOptimalDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_fog_optimal_distance() {
    initialize_setting(&MAGIC_FOG_OPTIMAL_DISTANCE);
}

/// `fMagicFogMaximumDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_fog_maximum_distance() {
    initialize_setting(&MAGIC_FOG_MAXIMUM_DISTANCE);
}

/// `iWortcraftMaxEffectsNovice` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_wortcraft_max_effects_novice() {
    initialize_setting(&WORTCRAFT_MAX_EFFECTS_NOVICE);
}

/// `iWortcraftMaxEffectsApprentice` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_wortcraft_max_effects_apprentice() {
    initialize_setting(&WORTCRAFT_MAX_EFFECTS_APPRENTICE);
}

/// `iWortcraftMaxEffectsJourneyman` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_wortcraft_max_effects_journeyman() {
    initialize_setting(&WORTCRAFT_MAX_EFFECTS_JOURNEYMAN);
}

/// `iWortcraftMaxEffectsExpert` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_wortcraft_max_effects_expert() {
    initialize_setting(&WORTCRAFT_MAX_EFFECTS_EXPERT);
}

/// `iWortcraftMaxEffectsMaster` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_wortcraft_max_effects_master() {
    initialize_setting(&WORTCRAFT_MAX_EFFECTS_MASTER);
}

/// `fChameleonMaxRefraction` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_chameleon_max_refraction() {
    initialize_setting(&CHAMELEON_MAX_REFRACTION);
}

/// `fChameleonMinRefraction` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_chameleon_min_refraction() {
    initialize_setting(&CHAMELEON_MIN_REFRACTION);
}

/// `fMagicDefaultCEEnchantFactor` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_default_ce_enchant_factor() {
    initialize_setting(&MAGIC_DEFAULT_CE_ENCHANT_FACTOR);
}

/// `fMagicDefaultCEBarterFactor` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_magic_default_ce_barter_factor() {
    initialize_setting(&MAGIC_DEFAULT_CE_BARTER_FACTOR);
}

/// `fLeveledLockMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_leveled_lock_mult() {
    initialize_setting(&LEVELED_LOCK_MULT);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、4 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sLockLevelNameVeryEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_name_very_easy() {
    initialize_setting(&LOCK_LEVEL_NAME_VERY_EASY);
}

/// `sLockLevelNameEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_name_easy() {
    initialize_setting(&LOCK_LEVEL_NAME_EASY);
}

/// `sLockLevelNameAverage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_name_average() {
    initialize_setting(&LOCK_LEVEL_NAME_AVERAGE);
}

/// `sLockLevelNameHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_name_hard() {
    initialize_setting(&LOCK_LEVEL_NAME_HARD);
}

/// `sLockLevelNameVeryHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_name_very_hard() {
    initialize_setting(&LOCK_LEVEL_NAME_VERY_HARD);
}

/// `sLockLevelNameImpossible` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_name_impossible() {
    initialize_setting(&LOCK_LEVEL_NAME_IMPOSSIBLE);
}

/// `iLockLevelMaxVeryEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_max_very_easy() {
    initialize_setting(&LOCK_LEVEL_MAX_VERY_EASY);
}

/// `iLockLevelMaxEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_max_easy() {
    initialize_setting(&LOCK_LEVEL_MAX_EASY);
}

/// `iLockLevelMaxAverage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_max_average() {
    initialize_setting(&LOCK_LEVEL_MAX_AVERAGE);
}

/// `iLockLevelMaxHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_max_hard() {
    initialize_setting(&LOCK_LEVEL_MAX_HARD);
}

/// `iLockLevelMaxVeryHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_max_very_hard() {
    initialize_setting(&LOCK_LEVEL_MAX_VERY_HARD);
}

/// `iLockLevelMaxImpossible` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lock_level_max_impossible() {
    initialize_setting(&LOCK_LEVEL_MAX_IMPOSSIBLE);
}

/// `fLeveledActorMultEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_leveled_actor_mult_easy() {
    initialize_setting(&LEVELED_ACTOR_MULT_EASY);
}

/// `fLeveledActorMultMedium` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_leveled_actor_mult_medium() {
    initialize_setting(&LEVELED_ACTOR_MULT_MEDIUM);
}

/// `fLeveledActorMultHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_leveled_actor_mult_hard() {
    initialize_setting(&LEVELED_ACTOR_MULT_HARD);
}

/// `fLeveledActorMultBoss` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_leveled_actor_mult_boss() {
    initialize_setting(&LEVELED_ACTOR_MULT_BOSS);
}

/// `fDebrisMinExtent` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_debris_min_extent() {
    initialize_setting(&DEBRIS_MIN_EXTENT);
}

/// `fDebrisMaxVelocity` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_debris_max_velocity() {
    initialize_setting(&DEBRIS_MAX_VELOCITY);
}

/// `fFadeToBlackFadeSeconds` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_fade_to_black_fade_seconds() {
    initialize_setting(&FADE_TO_BLACK_FADE_SECONDS);
}

/// `fCharacterControllerMultipleStepSpeed` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_character_controller_multiple_step_speed() {
    initialize_setting(&CHARACTER_CONTROLLER_MULTIPLE_STEP_SPEED);
}

/// `fDefaultFatigue` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_default_fatigue() {
    initialize_setting(&DEFAULT_FATIGUE);
}

/// `fDefaultKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_default_karma() {
    initialize_setting(&DEFAULT_KARMA);
}

/// `fKarmaDeathPenalty` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karma_death_penalty() {
    initialize_setting(&KARMA_DEATH_PENALTY);
}

/// `iBaseDisposition` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_base_disposition() {
    initialize_setting(&BASE_DISPOSITION);
}

/// `fAlignEvilMaxKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_align_evil_max_karma() {
    initialize_setting(&ALIGN_EVIL_MAX_KARMA);
}

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、5 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static ALIGN_GOOD_MIN_KARMA: GameSetting = GameSetting::new(0x437a_0000, "fAlignGoodMinKarma");

static ALIGN_VERY_EVIL_MAX_KARMA: GameSetting = GameSetting::new(0xc43b_8000, "fAlignVeryEvilMaxKarma");

static ALIGN_VERY_GOOD_MIN_KARMA: GameSetting = GameSetting::new(0x443b_8000, "fAlignVeryGoodMinKarma");

static ALIGN_MIN_KARMA: GameSetting = GameSetting::new(0xc47a_0000, "fAlignMinKarma");

static ALIGN_MAX_KARMA: GameSetting = GameSetting::new(0x447a_0000, "fAlignMaxKarma");

static KARMIC_TITLE_GOOD01: GameSetting =
    GameSetting::new_string("Vault Guardian", "sKarmicTitleGood01");

static KARMIC_TITLE_GOOD02: GameSetting =
    GameSetting::new_string("Vault Martyr", "sKarmicTitleGood02");

static KARMIC_TITLE_GOOD03: GameSetting =
    GameSetting::new_string("Sentinel", "sKarmicTitleGood03");

static KARMIC_TITLE_GOOD04: GameSetting =
    GameSetting::new_string("Defender", "sKarmicTitleGood04");

static KARMIC_TITLE_GOOD05: GameSetting =
    GameSetting::new_string("Dignitary", "sKarmicTitleGood05");

static KARMIC_TITLE_GOOD06: GameSetting =
    GameSetting::new_string("Peacekeeper", "sKarmicTitleGood06");

static KARMIC_TITLE_GOOD07: GameSetting =
    GameSetting::new_string("Ranger of the Wastes", "sKarmicTitleGood07");

static KARMIC_TITLE_GOOD08: GameSetting =
    GameSetting::new_string("Protector", "sKarmicTitleGood08");

static KARMIC_TITLE_GOOD09: GameSetting =
    GameSetting::new_string("Urban Avenger", "sKarmicTitleGood09");

static KARMIC_TITLE_GOOD10: GameSetting =
    GameSetting::new_string("Exemplar", "sKarmicTitleGood10");

static KARMIC_TITLE_GOOD11: GameSetting =
    GameSetting::new_string("Capitol Crusader", "sKarmicTitleGood11");

static KARMIC_TITLE_GOOD12: GameSetting =
    GameSetting::new_string("Paladin", "sKarmicTitleGood12");

static KARMIC_TITLE_GOOD13: GameSetting =
    GameSetting::new_string("Vault Legend", "sKarmicTitleGood13");

static KARMIC_TITLE_GOOD14: GameSetting =
    GameSetting::new_string("Ambassador of Peace", "sKarmicTitleGood14");

static KARMIC_TITLE_GOOD15: GameSetting =
    GameSetting::new_string("Urban Legend", "sKarmicTitleGood15");

static KARMIC_TITLE_GOOD16: GameSetting =
    GameSetting::new_string("Hero of the Wastes", "sKarmicTitleGood16");

static KARMIC_TITLE_GOOD17: GameSetting =
    GameSetting::new_string("Paragon", "sKarmicTitleGood17");

static KARMIC_TITLE_GOOD18: GameSetting =
    GameSetting::new_string("Wasteland Savior", "sKarmicTitleGood18");

static KARMIC_TITLE_GOOD19: GameSetting =
    GameSetting::new_string("Saint", "sKarmicTitleGood19");

static KARMIC_TITLE_GOOD20: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood20");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、6 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static KARMIC_TITLE_GOOD21: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood21");

static KARMIC_TITLE_GOOD22: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood22");

static KARMIC_TITLE_GOOD23: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood23");

static KARMIC_TITLE_GOOD24: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood24");

static KARMIC_TITLE_GOOD25: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood25");

static KARMIC_TITLE_GOOD26: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood26");

static KARMIC_TITLE_GOOD27: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood27");

static KARMIC_TITLE_GOOD28: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood28");

static KARMIC_TITLE_GOOD29: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood29");

static KARMIC_TITLE_GOOD30: GameSetting =
    GameSetting::new_string("Last, Best Hope of Humanity", "sKarmicTitleGood30");

static KARMIC_TITLE_NEUTRAL01: GameSetting =
    GameSetting::new_string("Vault Dweller", "sKarmicTitleNeutral01");

static KARMIC_TITLE_NEUTRAL02: GameSetting =
    GameSetting::new_string("Vault Renegade", "sKarmicTitleNeutral02");

static KARMIC_TITLE_NEUTRAL03: GameSetting =
    GameSetting::new_string("Seeker", "sKarmicTitleNeutral03");

static KARMIC_TITLE_NEUTRAL04: GameSetting =
    GameSetting::new_string("Wanderer", "sKarmicTitleNeutral04");

static KARMIC_TITLE_NEUTRAL05: GameSetting =
    GameSetting::new_string("Citizen", "sKarmicTitleNeutral05");

static KARMIC_TITLE_NEUTRAL06: GameSetting =
    GameSetting::new_string("Adventurer", "sKarmicTitleNeutral06");

static KARMIC_TITLE_NEUTRAL07: GameSetting =
    GameSetting::new_string("Vagabond of the Wastes", "sKarmicTitleNeutral07");

static KARMIC_TITLE_NEUTRAL08: GameSetting =
    GameSetting::new_string("Mercenary", "sKarmicTitleNeutral08");

static KARMIC_TITLE_NEUTRAL09: GameSetting =
    GameSetting::new_string("Urban Ranger", "sKarmicTitleNeutral09");

static KARMIC_TITLE_NEUTRAL10: GameSetting =
    GameSetting::new_string("Observer", "sKarmicTitleNeutral10");

static KARMIC_TITLE_NEUTRAL11: GameSetting =
    GameSetting::new_string("Capitol Councilor", "sKarmicTitleNeutral11");

static KARMIC_TITLE_NEUTRAL12: GameSetting =
    GameSetting::new_string("Keeper", "sKarmicTitleNeutral12");

static KARMIC_TITLE_NEUTRAL13: GameSetting =
    GameSetting::new_string("Vault Descendant", "sKarmicTitleNeutral13");

static KARMIC_TITLE_NEUTRAL14: GameSetting =
    GameSetting::new_string("Pinnacle of Survival", "sKarmicTitleNeutral14");

static KARMIC_TITLE_NEUTRAL15: GameSetting =
    GameSetting::new_string("Urban Myth", "sKarmicTitleNeutral15");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、7 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static KARMIC_TITLE_NEUTRAL16: GameSetting =
    GameSetting::new_string("Strider of the Wastes", "sKarmicTitleNeutral16");

static KARMIC_TITLE_NEUTRAL17: GameSetting =
    GameSetting::new_string("Beholder", "sKarmicTitleNeutral17");

static KARMIC_TITLE_NEUTRAL18: GameSetting =
    GameSetting::new_string("Wasteland Watcher", "sKarmicTitleNeutral18");

static KARMIC_TITLE_NEUTRAL19: GameSetting =
    GameSetting::new_string("Super-Human", "sKarmicTitleNeutral19");

static KARMIC_TITLE_NEUTRAL20: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral20");

static KARMIC_TITLE_NEUTRAL21: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral21");

static KARMIC_TITLE_NEUTRAL22: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral22");

static KARMIC_TITLE_NEUTRAL23: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral23");

static KARMIC_TITLE_NEUTRAL24: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral24");

static KARMIC_TITLE_NEUTRAL25: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral25");

static KARMIC_TITLE_NEUTRAL26: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral26");

static KARMIC_TITLE_NEUTRAL27: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral27");

static KARMIC_TITLE_NEUTRAL28: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral28");

static KARMIC_TITLE_NEUTRAL29: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral29");

static KARMIC_TITLE_NEUTRAL30: GameSetting =
    GameSetting::new_string("Paradigm of Humanity", "sKarmicTitleNeutral30");

static KARMIC_TITLE_EVIL01: GameSetting =
    GameSetting::new_string("Vault Delinquent", "sKarmicTitleEvil01");

static KARMIC_TITLE_EVIL02: GameSetting =
    GameSetting::new_string("Vault Outlaw", "sKarmicTitleEvil02");

static KARMIC_TITLE_EVIL03: GameSetting =
    GameSetting::new_string("Opportunist", "sKarmicTitleEvil03");

static KARMIC_TITLE_EVIL04: GameSetting =
    GameSetting::new_string("Plunderer", "sKarmicTitleEvil04");

static KARMIC_TITLE_EVIL05: GameSetting =
    GameSetting::new_string("Fat Cat", "sKarmicTitleEvil05");

static KARMIC_TITLE_EVIL06: GameSetting =
    GameSetting::new_string("Marauder", "sKarmicTitleEvil06");

static KARMIC_TITLE_EVIL07: GameSetting =
    GameSetting::new_string("Pirate of the Wastes", "sKarmicTitleEvil07");

static KARMIC_TITLE_EVIL08: GameSetting =
    GameSetting::new_string("Reaver", "sKarmicTitleEvil08");

static KARMIC_TITLE_EVIL09: GameSetting =
    GameSetting::new_string("Urban Invader", "sKarmicTitleEvil09");

static KARMIC_TITLE_EVIL10: GameSetting =
    GameSetting::new_string("Ne'er-do-well", "sKarmicTitleEvil10");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、8 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static KARMIC_TITLE_EVIL11: GameSetting =
    GameSetting::new_string("Capitol Crimelord", "sKarmicTitleEvil11");

static KARMIC_TITLE_EVIL12: GameSetting =
    GameSetting::new_string("Defiler", "sKarmicTitleEvil12");

static KARMIC_TITLE_EVIL13: GameSetting =
    GameSetting::new_string("Vault Boogeyman", "sKarmicTitleEvil13");

static KARMIC_TITLE_EVIL14: GameSetting =
    GameSetting::new_string("Harbinger of War", "sKarmicTitleEvil14");

static KARMIC_TITLE_EVIL15: GameSetting =
    GameSetting::new_string("Urban Superstition", "sKarmicTitleEvil15");

static KARMIC_TITLE_EVIL16: GameSetting =
    GameSetting::new_string("Villain of the Wastes", "sKarmicTitleEvil16");

static KARMIC_TITLE_EVIL17: GameSetting =
    GameSetting::new_string("Fiend", "sKarmicTitleEvil17");

static KARMIC_TITLE_EVIL18: GameSetting =
    GameSetting::new_string("Wasteland Destroyer", "sKarmicTitleEvil18");

static KARMIC_TITLE_EVIL19: GameSetting =
    GameSetting::new_string("Evil Incarnate", "sKarmicTitleEvil19");

static KARMIC_TITLE_EVIL20: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil20");

static KARMIC_TITLE_EVIL21: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil21");

static KARMIC_TITLE_EVIL22: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil22");

static KARMIC_TITLE_EVIL23: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil23");

static KARMIC_TITLE_EVIL24: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil24");

static KARMIC_TITLE_EVIL25: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil25");

static KARMIC_TITLE_EVIL26: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil26");

static KARMIC_TITLE_EVIL27: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil27");

static KARMIC_TITLE_EVIL28: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil28");

static KARMIC_TITLE_EVIL29: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil29");

static KARMIC_TITLE_EVIL30: GameSetting =
    GameSetting::new_string("Scourge of Humanity", "sKarmicTitleEvil30");

static CONFIDENCE_FOOLHARDY: GameSetting = GameSetting::new(0x0000_0000, "fConfidenceFoolhardy");

static CONFIDENCE_BRAVE: GameSetting = GameSetting::new(0x3f00_0000, "fConfidenceBrave");

static CONFIDENCE_AVERAGE: GameSetting = GameSetting::new(0x3f80_0000, "fConfidenceAverage");

static CONFIDENCE_CAUTIOUS: GameSetting = GameSetting::new(0x4000_0000, "fConfidenceCautious");

static CONFIDENCE_COWARDLY: GameSetting = GameSetting::new(0x447a_0000, "fConfidenceCowardly");

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、5 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fAlignGoodMinKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_align_good_min_karma() {
    initialize_setting(&ALIGN_GOOD_MIN_KARMA);
}

/// `fAlignVeryEvilMaxKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_align_very_evil_max_karma() {
    initialize_setting(&ALIGN_VERY_EVIL_MAX_KARMA);
}

/// `fAlignVeryGoodMinKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_align_very_good_min_karma() {
    initialize_setting(&ALIGN_VERY_GOOD_MIN_KARMA);
}

/// `fAlignMinKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_align_min_karma() {
    initialize_setting(&ALIGN_MIN_KARMA);
}

/// `fAlignMaxKarma` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_align_max_karma() {
    initialize_setting(&ALIGN_MAX_KARMA);
}

/// `sKarmicTitleGood01` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good01() {
    initialize_setting(&KARMIC_TITLE_GOOD01);
}

/// `sKarmicTitleGood02` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good02() {
    initialize_setting(&KARMIC_TITLE_GOOD02);
}

/// `sKarmicTitleGood03` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good03() {
    initialize_setting(&KARMIC_TITLE_GOOD03);
}

/// `sKarmicTitleGood04` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good04() {
    initialize_setting(&KARMIC_TITLE_GOOD04);
}

/// `sKarmicTitleGood05` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good05() {
    initialize_setting(&KARMIC_TITLE_GOOD05);
}

/// `sKarmicTitleGood06` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good06() {
    initialize_setting(&KARMIC_TITLE_GOOD06);
}

/// `sKarmicTitleGood07` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good07() {
    initialize_setting(&KARMIC_TITLE_GOOD07);
}

/// `sKarmicTitleGood08` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good08() {
    initialize_setting(&KARMIC_TITLE_GOOD08);
}

/// `sKarmicTitleGood09` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good09() {
    initialize_setting(&KARMIC_TITLE_GOOD09);
}

/// `sKarmicTitleGood10` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good10() {
    initialize_setting(&KARMIC_TITLE_GOOD10);
}

/// `sKarmicTitleGood11` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good11() {
    initialize_setting(&KARMIC_TITLE_GOOD11);
}

/// `sKarmicTitleGood12` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good12() {
    initialize_setting(&KARMIC_TITLE_GOOD12);
}

/// `sKarmicTitleGood13` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good13() {
    initialize_setting(&KARMIC_TITLE_GOOD13);
}

/// `sKarmicTitleGood14` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good14() {
    initialize_setting(&KARMIC_TITLE_GOOD14);
}

/// `sKarmicTitleGood15` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good15() {
    initialize_setting(&KARMIC_TITLE_GOOD15);
}

/// `sKarmicTitleGood16` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good16() {
    initialize_setting(&KARMIC_TITLE_GOOD16);
}

/// `sKarmicTitleGood17` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good17() {
    initialize_setting(&KARMIC_TITLE_GOOD17);
}

/// `sKarmicTitleGood18` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good18() {
    initialize_setting(&KARMIC_TITLE_GOOD18);
}

/// `sKarmicTitleGood19` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good19() {
    initialize_setting(&KARMIC_TITLE_GOOD19);
}

/// `sKarmicTitleGood20` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good20() {
    initialize_setting(&KARMIC_TITLE_GOOD20);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、6 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sKarmicTitleGood21` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good21() {
    initialize_setting(&KARMIC_TITLE_GOOD21);
}

/// `sKarmicTitleGood22` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good22() {
    initialize_setting(&KARMIC_TITLE_GOOD22);
}

/// `sKarmicTitleGood23` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good23() {
    initialize_setting(&KARMIC_TITLE_GOOD23);
}

/// `sKarmicTitleGood24` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good24() {
    initialize_setting(&KARMIC_TITLE_GOOD24);
}

/// `sKarmicTitleGood25` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good25() {
    initialize_setting(&KARMIC_TITLE_GOOD25);
}

/// `sKarmicTitleGood26` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good26() {
    initialize_setting(&KARMIC_TITLE_GOOD26);
}

/// `sKarmicTitleGood27` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good27() {
    initialize_setting(&KARMIC_TITLE_GOOD27);
}

/// `sKarmicTitleGood28` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good28() {
    initialize_setting(&KARMIC_TITLE_GOOD28);
}

/// `sKarmicTitleGood29` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good29() {
    initialize_setting(&KARMIC_TITLE_GOOD29);
}

/// `sKarmicTitleGood30` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_good30() {
    initialize_setting(&KARMIC_TITLE_GOOD30);
}

/// `sKarmicTitleNeutral01` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral01() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL01);
}

/// `sKarmicTitleNeutral02` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral02() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL02);
}

/// `sKarmicTitleNeutral03` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral03() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL03);
}

/// `sKarmicTitleNeutral04` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral04() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL04);
}

/// `sKarmicTitleNeutral05` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral05() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL05);
}

/// `sKarmicTitleNeutral06` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral06() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL06);
}

/// `sKarmicTitleNeutral07` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral07() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL07);
}

/// `sKarmicTitleNeutral08` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral08() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL08);
}

/// `sKarmicTitleNeutral09` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral09() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL09);
}

/// `sKarmicTitleNeutral10` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral10() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL10);
}

/// `sKarmicTitleNeutral11` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral11() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL11);
}

/// `sKarmicTitleNeutral12` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral12() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL12);
}

/// `sKarmicTitleNeutral13` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral13() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL13);
}

/// `sKarmicTitleNeutral14` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral14() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL14);
}

/// `sKarmicTitleNeutral15` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral15() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL15);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、7 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sKarmicTitleNeutral16` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral16() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL16);
}

/// `sKarmicTitleNeutral17` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral17() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL17);
}

/// `sKarmicTitleNeutral18` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral18() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL18);
}

/// `sKarmicTitleNeutral19` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral19() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL19);
}

/// `sKarmicTitleNeutral20` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral20() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL20);
}

/// `sKarmicTitleNeutral21` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral21() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL21);
}

/// `sKarmicTitleNeutral22` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral22() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL22);
}

/// `sKarmicTitleNeutral23` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral23() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL23);
}

/// `sKarmicTitleNeutral24` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral24() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL24);
}

/// `sKarmicTitleNeutral25` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral25() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL25);
}

/// `sKarmicTitleNeutral26` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral26() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL26);
}

/// `sKarmicTitleNeutral27` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral27() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL27);
}

/// `sKarmicTitleNeutral28` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral28() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL28);
}

/// `sKarmicTitleNeutral29` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral29() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL29);
}

/// `sKarmicTitleNeutral30` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_neutral30() {
    initialize_setting(&KARMIC_TITLE_NEUTRAL30);
}

/// `sKarmicTitleEvil01` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil01() {
    initialize_setting(&KARMIC_TITLE_EVIL01);
}

/// `sKarmicTitleEvil02` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil02() {
    initialize_setting(&KARMIC_TITLE_EVIL02);
}

/// `sKarmicTitleEvil03` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil03() {
    initialize_setting(&KARMIC_TITLE_EVIL03);
}

/// `sKarmicTitleEvil04` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil04() {
    initialize_setting(&KARMIC_TITLE_EVIL04);
}

/// `sKarmicTitleEvil05` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil05() {
    initialize_setting(&KARMIC_TITLE_EVIL05);
}

/// `sKarmicTitleEvil06` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil06() {
    initialize_setting(&KARMIC_TITLE_EVIL06);
}

/// `sKarmicTitleEvil07` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil07() {
    initialize_setting(&KARMIC_TITLE_EVIL07);
}

/// `sKarmicTitleEvil08` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil08() {
    initialize_setting(&KARMIC_TITLE_EVIL08);
}

/// `sKarmicTitleEvil09` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil09() {
    initialize_setting(&KARMIC_TITLE_EVIL09);
}

/// `sKarmicTitleEvil10` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil10() {
    initialize_setting(&KARMIC_TITLE_EVIL10);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、8 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sKarmicTitleEvil11` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil11() {
    initialize_setting(&KARMIC_TITLE_EVIL11);
}

/// `sKarmicTitleEvil12` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil12() {
    initialize_setting(&KARMIC_TITLE_EVIL12);
}

/// `sKarmicTitleEvil13` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil13() {
    initialize_setting(&KARMIC_TITLE_EVIL13);
}

/// `sKarmicTitleEvil14` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil14() {
    initialize_setting(&KARMIC_TITLE_EVIL14);
}

/// `sKarmicTitleEvil15` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil15() {
    initialize_setting(&KARMIC_TITLE_EVIL15);
}

/// `sKarmicTitleEvil16` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil16() {
    initialize_setting(&KARMIC_TITLE_EVIL16);
}

/// `sKarmicTitleEvil17` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil17() {
    initialize_setting(&KARMIC_TITLE_EVIL17);
}

/// `sKarmicTitleEvil18` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil18() {
    initialize_setting(&KARMIC_TITLE_EVIL18);
}

/// `sKarmicTitleEvil19` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil19() {
    initialize_setting(&KARMIC_TITLE_EVIL19);
}

/// `sKarmicTitleEvil20` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil20() {
    initialize_setting(&KARMIC_TITLE_EVIL20);
}

/// `sKarmicTitleEvil21` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil21() {
    initialize_setting(&KARMIC_TITLE_EVIL21);
}

/// `sKarmicTitleEvil22` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil22() {
    initialize_setting(&KARMIC_TITLE_EVIL22);
}

/// `sKarmicTitleEvil23` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil23() {
    initialize_setting(&KARMIC_TITLE_EVIL23);
}

/// `sKarmicTitleEvil24` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil24() {
    initialize_setting(&KARMIC_TITLE_EVIL24);
}

/// `sKarmicTitleEvil25` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil25() {
    initialize_setting(&KARMIC_TITLE_EVIL25);
}

/// `sKarmicTitleEvil26` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil26() {
    initialize_setting(&KARMIC_TITLE_EVIL26);
}

/// `sKarmicTitleEvil27` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil27() {
    initialize_setting(&KARMIC_TITLE_EVIL27);
}

/// `sKarmicTitleEvil28` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil28() {
    initialize_setting(&KARMIC_TITLE_EVIL28);
}

/// `sKarmicTitleEvil29` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil29() {
    initialize_setting(&KARMIC_TITLE_EVIL29);
}

/// `sKarmicTitleEvil30` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_karmic_title_evil30() {
    initialize_setting(&KARMIC_TITLE_EVIL30);
}

/// `fConfidenceFoolhardy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_confidence_foolhardy() {
    initialize_setting(&CONFIDENCE_FOOLHARDY);
}

/// `fConfidenceBrave` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_confidence_brave() {
    initialize_setting(&CONFIDENCE_BRAVE);
}

/// `fConfidenceAverage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_confidence_average() {
    initialize_setting(&CONFIDENCE_AVERAGE);
}

/// `fConfidenceCautious` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_confidence_cautious() {
    initialize_setting(&CONFIDENCE_CAUTIOUS);
}

/// `fConfidenceCowardly` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_confidence_cowardly() {
    initialize_setting(&CONFIDENCE_COWARDLY);
}

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、9 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static SPRAY_DECALS_DISTANCE: GameSetting = GameSetting::new(0x4280_0000, "fSprayDecalsDistance");

static SPRAY_DECALS_GRAVITY: GameSetting = GameSetting::new(0x4300_0000, "fSprayDecalsGravity");

static SPRAY_DECALS_DEBUG: GameSetting = GameSetting::new(0x0000_0000, "iSprayDecalsDebug");

static HAND_TO_HAND_ICON: GameSetting =
    GameSetting::new_string("Icons\\Weapons\\HandToHand.dds", "sHandToHandIcon");

static MONTH_JANUARY: GameSetting =
    GameSetting::new_string("January", "sMonthJanuary");

static MONTH_FEBRUARY: GameSetting =
    GameSetting::new_string("February", "sMonthFebruary");

static MONTH_MARCH: GameSetting =
    GameSetting::new_string("March", "sMonthMarch");

static MONTH_APRIL: GameSetting =
    GameSetting::new_string("April", "sMonthApril");

static MONTH_MAY: GameSetting =
    GameSetting::new_string("May", "sMonthMay");

static MONTH_JUNE: GameSetting =
    GameSetting::new_string("June", "sMonthJune");

static MONTH_JULY: GameSetting =
    GameSetting::new_string("July", "sMonthJuly");

static MONTH_AUGUST: GameSetting =
    GameSetting::new_string("August", "sMonthAugust");

static MONTH_SEPTEMBER: GameSetting =
    GameSetting::new_string("September", "sMonthSeptember");

static MONTH_OCTOBER: GameSetting =
    GameSetting::new_string("October", "sMonthOctober");

static MONTH_NOVEMBER: GameSetting =
    GameSetting::new_string("November", "sMonthNovember");

static MONTH_DECEMBER: GameSetting =
    GameSetting::new_string("December", "sMonthDecember");

static DAY_SUNDAY: GameSetting =
    GameSetting::new_string("Sunday", "sDaySunday");

static DAY_MONDAY: GameSetting =
    GameSetting::new_string("Monday", "sDayMonday");

static DAY_TUESDAY: GameSetting =
    GameSetting::new_string("Tuesday", "sDayTuesday");

static DAY_WEDNESDAY: GameSetting =
    GameSetting::new_string("Wednesday", "sDayWednesday");

static DAY_THURSDAY: GameSetting =
    GameSetting::new_string("Thursday", "sDayThursday");

static DAY_FRIDAY: GameSetting =
    GameSetting::new_string("Friday", "sDayFriday");

static DAY_SATURDAY: GameSetting =
    GameSetting::new_string("Saturday", "sDaySaturday");

static HOLIDAY_NEW_LIFE_FESTIVAL: GameSetting =
    GameSetting::new_string("New Life Festival", "sHolidayNewLifeFestival");

static HOLIDAY_SOUTH_WINDS_PRAYER: GameSetting =
    GameSetting::new_string("South Wind's Prayer", "sHolidaySouthWindsPrayer");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、10 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static HOLIDAY_FIRST_PLANTING: GameSetting =
    GameSetting::new_string("First Planting", "sHolidayFirstPlanting");

static HOLIDAY_JESTERS_DAY: GameSetting =
    GameSetting::new_string("Jester's Day", "sHolidayJestersDay");

static HOLIDAY_SECOND_PLANTING: GameSetting =
    GameSetting::new_string("Second Planting", "sHolidaySecondPlanting");

static HOLIDAY_MID_YEAR_CELEBRATION: GameSetting =
    GameSetting::new_string("Mid Year Celebration", "sHolidayMidYearCelebration");

static HOLIDAY_MERCHANTS_FESTIVAL: GameSetting =
    GameSetting::new_string("Merchant's Festival", "sHolidayMerchantsFestival");

static HOLIDAY_SUNS_REST: GameSetting =
    GameSetting::new_string("Sun's Rest", "sHolidaySunsRest");

static HOLIDAY_HARVESTS_END: GameSetting =
    GameSetting::new_string("Harvest's End", "sHolidayHarvestsEnd");

static HOLIDAY_TALES_AND_TALLOWS: GameSetting =
    GameSetting::new_string("Tales and Tallows", "sHolidayTalesAndTallows");

static HOLIDAY_WITCHES_FESTIVAL: GameSetting =
    GameSetting::new_string("Witches' Festival", "sHolidayWitchesFestival");

static HOLIDAY_EMPERORS_BIRTHDAY: GameSetting =
    GameSetting::new_string("Emperor's Birthday", "sHolidayEmperorsBirthday");

static HOLIDAY_WARRIORS_FESTIVAL: GameSetting =
    GameSetting::new_string("Warrior's Festival", "sHolidayWarriorsFestival");

static HOLIDAY_NORTH_WINDS_PRAYER: GameSetting =
    GameSetting::new_string("North Wind's Prayer", "sHolidayNorthWindsPrayer");

static HOLIDAY_OLD_LIFE_FESTIVAL: GameSetting =
    GameSetting::new_string("Old Life Festival", "sHolidayOldLifeFestival");

static SEASON_SPRING: GameSetting =
    GameSetting::new_string("Spring", "sSeasonSpring");

static SEASON_SUMMER: GameSetting =
    GameSetting::new_string("Summer", "sSeasonSummer");

static SEASON_FALL: GameSetting =
    GameSetting::new_string("Fall", "sSeasonFall");

static SEASON_WINTER: GameSetting =
    GameSetting::new_string("Winter", "sSeasonWinter");

static HACK_LEVEL_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fHackLevelMult");

static TERMINAL_LOCKED: GameSetting =
    GameSetting::new_string("You cannot hack this computer.", "sTerminalLocked");

static TERMINAL_SERVER_TEXT1: GameSetting =
    GameSetting::new_string("-Server 1-", "sTerminalServerText1");

static TERMINAL_SERVER_TEXT2: GameSetting =
    GameSetting::new_string("-Server 2-", "sTerminalServerText2");

static TERMINAL_SERVER_TEXT3: GameSetting =
    GameSetting::new_string("-Server 3-", "sTerminalServerText3");

static TERMINAL_SERVER_TEXT4: GameSetting =
    GameSetting::new_string("-Server 4-", "sTerminalServerText4");

static TERMINAL_SERVER_TEXT5: GameSetting =
    GameSetting::new_string("-Server 5-", "sTerminalServerText5");

static TERMINAL_SERVER_TEXT6: GameSetting =
    GameSetting::new_string("-Server 6-", "sTerminalServerText6");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、11 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static TERMINAL_SERVER_TEXT7: GameSetting =
    GameSetting::new_string("-Server 7-", "sTerminalServerText7");

static TERMINAL_SERVER_TEXT8: GameSetting =
    GameSetting::new_string("-Server 8-", "sTerminalServerText8");

static TERMINAL_SERVER_TEXT9: GameSetting =
    GameSetting::new_string("-Server 9-", "sTerminalServerText9");

static TERMINAL_SERVER_TEXT10: GameSetting =
    GameSetting::new_string("-Server 10-.", "sTerminalServerText10");

static HACK_INELIGIBLE: GameSetting =
    GameSetting::new_string("A %s skill of %d is required to hack this terminal.", "sHackIneligible");

static MAX_ARROWS_IN_QUIVER: GameSetting = GameSetting::new(0x0000_0014, "iMaxArrowsInQuiver");

static FLORA_SUCCESS_MESSAGE: GameSetting =
    GameSetting::new_string("You successfully harvest %s.", "sFloraSuccessMessage");

static FLORA_FAILURE_MESSAGE: GameSetting =
    GameSetting::new_string("You find nothing of use.", "sFloraFailureMessage");

static FURNITURE_MARKER01_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker01DeltaX");

static FURNITURE_MARKER01_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker01DeltaY");

static FURNITURE_MARKER01_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker01DeltaZ");

static FURNITURE_MARKER02_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker02DeltaX");

static FURNITURE_MARKER02_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker02DeltaY");

static FURNITURE_MARKER02_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker02DeltaZ");

static FURNITURE_MARKER03_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker03DeltaX");

static FURNITURE_MARKER03_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker03DeltaY");

static FURNITURE_MARKER03_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker03DeltaZ");

static FURNITURE_MARKER04_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker04DeltaX");

static FURNITURE_MARKER04_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker04DeltaY");

static FURNITURE_MARKER04_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker04DeltaZ");

static FURNITURE_MARKER05_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker05DeltaX");

static FURNITURE_MARKER05_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker05DeltaY");

static FURNITURE_MARKER05_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker05DeltaZ");

static FURNITURE_MARKER06_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker06DeltaX");

static FURNITURE_MARKER06_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker06DeltaY");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、12 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FURNITURE_MARKER06_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker06DeltaZ");

static FURNITURE_MARKER07_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker07DeltaX");

static FURNITURE_MARKER07_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker07DeltaY");

static FURNITURE_MARKER07_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker07DeltaZ");

static FURNITURE_MARKER08_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker08DeltaX");

static FURNITURE_MARKER08_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker08DeltaY");

static FURNITURE_MARKER08_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker08DeltaZ");

static FURNITURE_MARKER09_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker09DeltaX");

static FURNITURE_MARKER09_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker09DeltaY");

static FURNITURE_MARKER09_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker09DeltaZ");

static FURNITURE_MARKER10_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker10DeltaX");

static FURNITURE_MARKER10_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker10DeltaY");

static FURNITURE_MARKER10_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker10DeltaZ");

static FURNITURE_MARKER11_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker11DeltaX");

static FURNITURE_MARKER11_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker11DeltaY");

static FURNITURE_MARKER11_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker11DeltaZ");

static FURNITURE_MARKER12_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker12DeltaX");

static FURNITURE_MARKER12_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker12DeltaY");

static FURNITURE_MARKER12_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker12DeltaZ");

static FURNITURE_MARKER13_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker13DeltaX");

static FURNITURE_MARKER13_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker13DeltaY");

static FURNITURE_MARKER13_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker13DeltaZ");

static FURNITURE_MARKER14_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker14DeltaX");

static FURNITURE_MARKER14_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker14DeltaY");

static FURNITURE_MARKER14_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker14DeltaZ");

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、9 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fSprayDecalsDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_spray_decals_distance() {
    initialize_setting(&SPRAY_DECALS_DISTANCE);
}

/// `fSprayDecalsGravity` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_spray_decals_gravity() {
    initialize_setting(&SPRAY_DECALS_GRAVITY);
}

/// `iSprayDecalsDebug` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_spray_decals_debug() {
    initialize_setting(&SPRAY_DECALS_DEBUG);
}

/// `sHandToHandIcon` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_hand_to_hand_icon() {
    initialize_setting(&HAND_TO_HAND_ICON);
}

/// `sMonthJanuary` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_january() {
    initialize_setting(&MONTH_JANUARY);
}

/// `sMonthFebruary` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_february() {
    initialize_setting(&MONTH_FEBRUARY);
}

/// `sMonthMarch` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_march() {
    initialize_setting(&MONTH_MARCH);
}

/// `sMonthApril` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_april() {
    initialize_setting(&MONTH_APRIL);
}

/// `sMonthMay` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_may() {
    initialize_setting(&MONTH_MAY);
}

/// `sMonthJune` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_june() {
    initialize_setting(&MONTH_JUNE);
}

/// `sMonthJuly` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_july() {
    initialize_setting(&MONTH_JULY);
}

/// `sMonthAugust` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_august() {
    initialize_setting(&MONTH_AUGUST);
}

/// `sMonthSeptember` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_september() {
    initialize_setting(&MONTH_SEPTEMBER);
}

/// `sMonthOctober` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_october() {
    initialize_setting(&MONTH_OCTOBER);
}

/// `sMonthNovember` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_november() {
    initialize_setting(&MONTH_NOVEMBER);
}

/// `sMonthDecember` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_month_december() {
    initialize_setting(&MONTH_DECEMBER);
}

/// `sDaySunday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_sunday() {
    initialize_setting(&DAY_SUNDAY);
}

/// `sDayMonday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_monday() {
    initialize_setting(&DAY_MONDAY);
}

/// `sDayTuesday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_tuesday() {
    initialize_setting(&DAY_TUESDAY);
}

/// `sDayWednesday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_wednesday() {
    initialize_setting(&DAY_WEDNESDAY);
}

/// `sDayThursday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_thursday() {
    initialize_setting(&DAY_THURSDAY);
}

/// `sDayFriday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_friday() {
    initialize_setting(&DAY_FRIDAY);
}

/// `sDaySaturday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_day_saturday() {
    initialize_setting(&DAY_SATURDAY);
}

/// `sHolidayNewLifeFestival` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_new_life_festival() {
    initialize_setting(&HOLIDAY_NEW_LIFE_FESTIVAL);
}

/// `sHolidaySouthWindsPrayer` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_south_winds_prayer() {
    initialize_setting(&HOLIDAY_SOUTH_WINDS_PRAYER);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、10 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sHolidayFirstPlanting` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_first_planting() {
    initialize_setting(&HOLIDAY_FIRST_PLANTING);
}

/// `sHolidayJestersDay` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_jesters_day() {
    initialize_setting(&HOLIDAY_JESTERS_DAY);
}

/// `sHolidaySecondPlanting` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_second_planting() {
    initialize_setting(&HOLIDAY_SECOND_PLANTING);
}

/// `sHolidayMidYearCelebration` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_mid_year_celebration() {
    initialize_setting(&HOLIDAY_MID_YEAR_CELEBRATION);
}

/// `sHolidayMerchantsFestival` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_merchants_festival() {
    initialize_setting(&HOLIDAY_MERCHANTS_FESTIVAL);
}

/// `sHolidaySunsRest` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_suns_rest() {
    initialize_setting(&HOLIDAY_SUNS_REST);
}

/// `sHolidayHarvestsEnd` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_harvests_end() {
    initialize_setting(&HOLIDAY_HARVESTS_END);
}

/// `sHolidayTalesAndTallows` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_tales_and_tallows() {
    initialize_setting(&HOLIDAY_TALES_AND_TALLOWS);
}

/// `sHolidayWitchesFestival` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_witches_festival() {
    initialize_setting(&HOLIDAY_WITCHES_FESTIVAL);
}

/// `sHolidayEmperorsBirthday` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_emperors_birthday() {
    initialize_setting(&HOLIDAY_EMPERORS_BIRTHDAY);
}

/// `sHolidayWarriorsFestival` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_warriors_festival() {
    initialize_setting(&HOLIDAY_WARRIORS_FESTIVAL);
}

/// `sHolidayNorthWindsPrayer` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_north_winds_prayer() {
    initialize_setting(&HOLIDAY_NORTH_WINDS_PRAYER);
}

/// `sHolidayOldLifeFestival` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_holiday_old_life_festival() {
    initialize_setting(&HOLIDAY_OLD_LIFE_FESTIVAL);
}

/// `sSeasonSpring` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_season_spring() {
    initialize_setting(&SEASON_SPRING);
}

/// `sSeasonSummer` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_season_summer() {
    initialize_setting(&SEASON_SUMMER);
}

/// `sSeasonFall` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_season_fall() {
    initialize_setting(&SEASON_FALL);
}

/// `sSeasonWinter` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_season_winter() {
    initialize_setting(&SEASON_WINTER);
}

/// `fHackLevelMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_hack_level_mult() {
    initialize_setting(&HACK_LEVEL_MULT);
}

/// `sTerminalLocked` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_locked() {
    initialize_setting(&TERMINAL_LOCKED);
}

/// `sTerminalServerText1` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text1() {
    initialize_setting(&TERMINAL_SERVER_TEXT1);
}

/// `sTerminalServerText2` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text2() {
    initialize_setting(&TERMINAL_SERVER_TEXT2);
}

/// `sTerminalServerText3` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text3() {
    initialize_setting(&TERMINAL_SERVER_TEXT3);
}

/// `sTerminalServerText4` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text4() {
    initialize_setting(&TERMINAL_SERVER_TEXT4);
}

/// `sTerminalServerText5` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text5() {
    initialize_setting(&TERMINAL_SERVER_TEXT5);
}

/// `sTerminalServerText6` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text6() {
    initialize_setting(&TERMINAL_SERVER_TEXT6);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、11 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sTerminalServerText7` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text7() {
    initialize_setting(&TERMINAL_SERVER_TEXT7);
}

/// `sTerminalServerText8` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text8() {
    initialize_setting(&TERMINAL_SERVER_TEXT8);
}

/// `sTerminalServerText9` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text9() {
    initialize_setting(&TERMINAL_SERVER_TEXT9);
}

/// `sTerminalServerText10` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_terminal_server_text10() {
    initialize_setting(&TERMINAL_SERVER_TEXT10);
}

/// `sHackIneligible` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_hack_ineligible() {
    initialize_setting(&HACK_INELIGIBLE);
}

/// `iMaxArrowsInQuiver` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_max_arrows_in_quiver() {
    initialize_setting(&MAX_ARROWS_IN_QUIVER);
}

/// `sFloraSuccessMessage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_flora_success_message() {
    initialize_setting(&FLORA_SUCCESS_MESSAGE);
}

/// `sFloraFailureMessage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_flora_failure_message() {
    initialize_setting(&FLORA_FAILURE_MESSAGE);
}

/// `fFurnitureMarker01DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker01_delta_x() {
    initialize_setting(&FURNITURE_MARKER01_DELTA_X);
}

/// `fFurnitureMarker01DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker01_delta_y() {
    initialize_setting(&FURNITURE_MARKER01_DELTA_Y);
}

/// `fFurnitureMarker01DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker01_delta_z() {
    initialize_setting(&FURNITURE_MARKER01_DELTA_Z);
}

/// `fFurnitureMarker02DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker02_delta_x() {
    initialize_setting(&FURNITURE_MARKER02_DELTA_X);
}

/// `fFurnitureMarker02DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker02_delta_y() {
    initialize_setting(&FURNITURE_MARKER02_DELTA_Y);
}

/// `fFurnitureMarker02DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker02_delta_z() {
    initialize_setting(&FURNITURE_MARKER02_DELTA_Z);
}

/// `fFurnitureMarker03DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker03_delta_x() {
    initialize_setting(&FURNITURE_MARKER03_DELTA_X);
}

/// `fFurnitureMarker03DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker03_delta_y() {
    initialize_setting(&FURNITURE_MARKER03_DELTA_Y);
}

/// `fFurnitureMarker03DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker03_delta_z() {
    initialize_setting(&FURNITURE_MARKER03_DELTA_Z);
}

/// `fFurnitureMarker04DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker04_delta_x() {
    initialize_setting(&FURNITURE_MARKER04_DELTA_X);
}

/// `fFurnitureMarker04DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker04_delta_y() {
    initialize_setting(&FURNITURE_MARKER04_DELTA_Y);
}

/// `fFurnitureMarker04DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker04_delta_z() {
    initialize_setting(&FURNITURE_MARKER04_DELTA_Z);
}

/// `fFurnitureMarker05DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker05_delta_x() {
    initialize_setting(&FURNITURE_MARKER05_DELTA_X);
}

/// `fFurnitureMarker05DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker05_delta_y() {
    initialize_setting(&FURNITURE_MARKER05_DELTA_Y);
}

/// `fFurnitureMarker05DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker05_delta_z() {
    initialize_setting(&FURNITURE_MARKER05_DELTA_Z);
}

/// `fFurnitureMarker06DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker06_delta_x() {
    initialize_setting(&FURNITURE_MARKER06_DELTA_X);
}

/// `fFurnitureMarker06DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker06_delta_y() {
    initialize_setting(&FURNITURE_MARKER06_DELTA_Y);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、12 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fFurnitureMarker06DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker06_delta_z() {
    initialize_setting(&FURNITURE_MARKER06_DELTA_Z);
}

/// `fFurnitureMarker07DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker07_delta_x() {
    initialize_setting(&FURNITURE_MARKER07_DELTA_X);
}

/// `fFurnitureMarker07DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker07_delta_y() {
    initialize_setting(&FURNITURE_MARKER07_DELTA_Y);
}

/// `fFurnitureMarker07DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker07_delta_z() {
    initialize_setting(&FURNITURE_MARKER07_DELTA_Z);
}

/// `fFurnitureMarker08DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker08_delta_x() {
    initialize_setting(&FURNITURE_MARKER08_DELTA_X);
}

/// `fFurnitureMarker08DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker08_delta_y() {
    initialize_setting(&FURNITURE_MARKER08_DELTA_Y);
}

/// `fFurnitureMarker08DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker08_delta_z() {
    initialize_setting(&FURNITURE_MARKER08_DELTA_Z);
}

/// `fFurnitureMarker09DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker09_delta_x() {
    initialize_setting(&FURNITURE_MARKER09_DELTA_X);
}

/// `fFurnitureMarker09DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker09_delta_y() {
    initialize_setting(&FURNITURE_MARKER09_DELTA_Y);
}

/// `fFurnitureMarker09DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker09_delta_z() {
    initialize_setting(&FURNITURE_MARKER09_DELTA_Z);
}

/// `fFurnitureMarker10DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker10_delta_x() {
    initialize_setting(&FURNITURE_MARKER10_DELTA_X);
}

/// `fFurnitureMarker10DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker10_delta_y() {
    initialize_setting(&FURNITURE_MARKER10_DELTA_Y);
}

/// `fFurnitureMarker10DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker10_delta_z() {
    initialize_setting(&FURNITURE_MARKER10_DELTA_Z);
}

/// `fFurnitureMarker11DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker11_delta_x() {
    initialize_setting(&FURNITURE_MARKER11_DELTA_X);
}

/// `fFurnitureMarker11DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker11_delta_y() {
    initialize_setting(&FURNITURE_MARKER11_DELTA_Y);
}

/// `fFurnitureMarker11DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker11_delta_z() {
    initialize_setting(&FURNITURE_MARKER11_DELTA_Z);
}

/// `fFurnitureMarker12DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker12_delta_x() {
    initialize_setting(&FURNITURE_MARKER12_DELTA_X);
}

/// `fFurnitureMarker12DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker12_delta_y() {
    initialize_setting(&FURNITURE_MARKER12_DELTA_Y);
}

/// `fFurnitureMarker12DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker12_delta_z() {
    initialize_setting(&FURNITURE_MARKER12_DELTA_Z);
}

/// `fFurnitureMarker13DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker13_delta_x() {
    initialize_setting(&FURNITURE_MARKER13_DELTA_X);
}

/// `fFurnitureMarker13DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker13_delta_y() {
    initialize_setting(&FURNITURE_MARKER13_DELTA_Y);
}

/// `fFurnitureMarker13DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker13_delta_z() {
    initialize_setting(&FURNITURE_MARKER13_DELTA_Z);
}

/// `fFurnitureMarker14DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker14_delta_x() {
    initialize_setting(&FURNITURE_MARKER14_DELTA_X);
}

/// `fFurnitureMarker14DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker14_delta_y() {
    initialize_setting(&FURNITURE_MARKER14_DELTA_Y);
}

/// `fFurnitureMarker14DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker14_delta_z() {
    initialize_setting(&FURNITURE_MARKER14_DELTA_Z);
}



// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、13 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FURNITURE_MARKER15_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker15DeltaX");

static FURNITURE_MARKER15_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker15DeltaY");

static FURNITURE_MARKER15_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker15DeltaZ");

static FURNITURE_MARKER16_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker16DeltaX");

static FURNITURE_MARKER16_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker16DeltaY");

static FURNITURE_MARKER16_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker16DeltaZ");

static FURNITURE_MARKER17_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker17DeltaX");

static FURNITURE_MARKER17_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker17DeltaY");

static FURNITURE_MARKER17_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker17DeltaZ");

static FURNITURE_MARKER18_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker18DeltaX");

static FURNITURE_MARKER18_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker18DeltaY");

static FURNITURE_MARKER18_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker18DeltaZ");

static FURNITURE_MARKER19_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker19DeltaX");

static FURNITURE_MARKER19_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker19DeltaY");

static FURNITURE_MARKER19_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker19DeltaZ");

static FURNITURE_MARKER20_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker20DeltaX");

static FURNITURE_MARKER20_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker20DeltaY");

static FURNITURE_MARKER20_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker20DeltaZ");

static FURNITURE_MARKER21_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker21DeltaX");

static FURNITURE_MARKER21_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker21DeltaY");

static FURNITURE_MARKER21_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker21DeltaZ");

static FURNITURE_MARKER22_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker22DeltaX");

static FURNITURE_MARKER22_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker22DeltaY");

static FURNITURE_MARKER22_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker22DeltaZ");

static FURNITURE_MARKER23_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker23DeltaX");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、14 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FURNITURE_MARKER23_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker23DeltaY");

static FURNITURE_MARKER23_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker23DeltaZ");

static FURNITURE_MARKER24_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker24DeltaX");

static FURNITURE_MARKER24_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker24DeltaY");

static FURNITURE_MARKER24_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker24DeltaZ");

static FURNITURE_MARKER25_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker25DeltaX");

static FURNITURE_MARKER25_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker25DeltaY");

static FURNITURE_MARKER25_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker25DeltaZ");

static FURNITURE_MARKER26_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker26DeltaX");

static FURNITURE_MARKER26_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker26DeltaY");

static FURNITURE_MARKER26_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker26DeltaZ");

static FURNITURE_MARKER27_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker27DeltaX");

static FURNITURE_MARKER27_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker27DeltaY");

static FURNITURE_MARKER27_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker27DeltaZ");

static FURNITURE_MARKER28_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker28DeltaX");

static FURNITURE_MARKER28_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker28DeltaY");

static FURNITURE_MARKER28_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker28DeltaZ");

static FURNITURE_MARKER29_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker29DeltaX");

static FURNITURE_MARKER29_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker29DeltaY");

static FURNITURE_MARKER29_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker29DeltaZ");

static FURNITURE_MARKER30_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker30DeltaX");

static FURNITURE_MARKER30_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker30DeltaY");

static FURNITURE_MARKER30_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker30DeltaZ");

static FURNITURE_MARKER31_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker31DeltaX");

static FURNITURE_MARKER31_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker31DeltaY");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、15 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FURNITURE_MARKER31_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker31DeltaZ");

static FURNITURE_MARKER32_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker32DeltaX");

static FURNITURE_MARKER32_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker32DeltaY");

static FURNITURE_MARKER32_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker32DeltaZ");

static FURNITURE_MARKER33_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker33DeltaX");

static FURNITURE_MARKER33_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker33DeltaY");

static FURNITURE_MARKER33_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker33DeltaZ");

static FURNITURE_MARKER34_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker34DeltaX");

static FURNITURE_MARKER34_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker34DeltaY");

static FURNITURE_MARKER34_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker34DeltaZ");

static FURNITURE_MARKER35_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker35DeltaX");

static FURNITURE_MARKER35_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker35DeltaY");

static FURNITURE_MARKER35_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker35DeltaZ");

static FURNITURE_MARKER36_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker36DeltaX");

static FURNITURE_MARKER36_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker36DeltaY");

static FURNITURE_MARKER36_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker36DeltaZ");

static FURNITURE_MARKER37_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker37DeltaX");

static FURNITURE_MARKER37_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker37DeltaY");

static FURNITURE_MARKER37_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker37DeltaZ");

static FURNITURE_MARKER38_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker38DeltaX");

static FURNITURE_MARKER38_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker38DeltaY");

static FURNITURE_MARKER38_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker38DeltaZ");

static FURNITURE_MARKER39_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker39DeltaX");

static FURNITURE_MARKER39_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker39DeltaY");

static FURNITURE_MARKER39_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker39DeltaZ");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、16 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FURNITURE_MARKER40_DELTA_X: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker40DeltaX");

static FURNITURE_MARKER40_DELTA_Y: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker40DeltaY");

static FURNITURE_MARKER40_DELTA_Z: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker40DeltaZ");

static FURNITURE_MARKER01_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker01HeadingDelta");

static FURNITURE_MARKER02_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker02HeadingDelta");

static FURNITURE_MARKER03_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker03HeadingDelta");

static FURNITURE_MARKER04_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker04HeadingDelta");

static FURNITURE_MARKER05_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker05HeadingDelta");

static FURNITURE_MARKER06_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker06HeadingDelta");

static FURNITURE_MARKER07_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker07HeadingDelta");

static FURNITURE_MARKER08_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker08HeadingDelta");

static FURNITURE_MARKER09_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker09HeadingDelta");

static FURNITURE_MARKER10_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker10HeadingDelta");

static FURNITURE_MARKER11_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker11HeadingDelta");

static FURNITURE_MARKER12_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker12HeadingDelta");

static FURNITURE_MARKER13_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker13HeadingDelta");

static FURNITURE_MARKER14_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker14HeadingDelta");

static FURNITURE_MARKER15_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker15HeadingDelta");

static FURNITURE_MARKER16_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker16HeadingDelta");

static FURNITURE_MARKER17_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker17HeadingDelta");

static FURNITURE_MARKER18_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker18HeadingDelta");

static FURNITURE_MARKER19_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker19HeadingDelta");

static FURNITURE_MARKER20_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker20HeadingDelta");

static FURNITURE_MARKER21_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker21HeadingDelta");

static FURNITURE_MARKER22_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker22HeadingDelta");

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、13 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fFurnitureMarker15DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker15_delta_x() {
    initialize_setting(&FURNITURE_MARKER15_DELTA_X);
}

/// `fFurnitureMarker15DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker15_delta_y() {
    initialize_setting(&FURNITURE_MARKER15_DELTA_Y);
}

/// `fFurnitureMarker15DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker15_delta_z() {
    initialize_setting(&FURNITURE_MARKER15_DELTA_Z);
}

/// `fFurnitureMarker16DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker16_delta_x() {
    initialize_setting(&FURNITURE_MARKER16_DELTA_X);
}

/// `fFurnitureMarker16DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker16_delta_y() {
    initialize_setting(&FURNITURE_MARKER16_DELTA_Y);
}

/// `fFurnitureMarker16DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker16_delta_z() {
    initialize_setting(&FURNITURE_MARKER16_DELTA_Z);
}

/// `fFurnitureMarker17DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker17_delta_x() {
    initialize_setting(&FURNITURE_MARKER17_DELTA_X);
}

/// `fFurnitureMarker17DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker17_delta_y() {
    initialize_setting(&FURNITURE_MARKER17_DELTA_Y);
}

/// `fFurnitureMarker17DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker17_delta_z() {
    initialize_setting(&FURNITURE_MARKER17_DELTA_Z);
}

/// `fFurnitureMarker18DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker18_delta_x() {
    initialize_setting(&FURNITURE_MARKER18_DELTA_X);
}

/// `fFurnitureMarker18DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker18_delta_y() {
    initialize_setting(&FURNITURE_MARKER18_DELTA_Y);
}

/// `fFurnitureMarker18DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker18_delta_z() {
    initialize_setting(&FURNITURE_MARKER18_DELTA_Z);
}

/// `fFurnitureMarker19DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker19_delta_x() {
    initialize_setting(&FURNITURE_MARKER19_DELTA_X);
}

/// `fFurnitureMarker19DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker19_delta_y() {
    initialize_setting(&FURNITURE_MARKER19_DELTA_Y);
}

/// `fFurnitureMarker19DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker19_delta_z() {
    initialize_setting(&FURNITURE_MARKER19_DELTA_Z);
}

/// `fFurnitureMarker20DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker20_delta_x() {
    initialize_setting(&FURNITURE_MARKER20_DELTA_X);
}

/// `fFurnitureMarker20DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker20_delta_y() {
    initialize_setting(&FURNITURE_MARKER20_DELTA_Y);
}

/// `fFurnitureMarker20DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker20_delta_z() {
    initialize_setting(&FURNITURE_MARKER20_DELTA_Z);
}

/// `fFurnitureMarker21DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker21_delta_x() {
    initialize_setting(&FURNITURE_MARKER21_DELTA_X);
}

/// `fFurnitureMarker21DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker21_delta_y() {
    initialize_setting(&FURNITURE_MARKER21_DELTA_Y);
}

/// `fFurnitureMarker21DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker21_delta_z() {
    initialize_setting(&FURNITURE_MARKER21_DELTA_Z);
}

/// `fFurnitureMarker22DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker22_delta_x() {
    initialize_setting(&FURNITURE_MARKER22_DELTA_X);
}

/// `fFurnitureMarker22DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker22_delta_y() {
    initialize_setting(&FURNITURE_MARKER22_DELTA_Y);
}

/// `fFurnitureMarker22DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker22_delta_z() {
    initialize_setting(&FURNITURE_MARKER22_DELTA_Z);
}

/// `fFurnitureMarker23DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker23_delta_x() {
    initialize_setting(&FURNITURE_MARKER23_DELTA_X);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、14 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fFurnitureMarker23DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker23_delta_y() {
    initialize_setting(&FURNITURE_MARKER23_DELTA_Y);
}

/// `fFurnitureMarker23DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker23_delta_z() {
    initialize_setting(&FURNITURE_MARKER23_DELTA_Z);
}

/// `fFurnitureMarker24DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker24_delta_x() {
    initialize_setting(&FURNITURE_MARKER24_DELTA_X);
}

/// `fFurnitureMarker24DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker24_delta_y() {
    initialize_setting(&FURNITURE_MARKER24_DELTA_Y);
}

/// `fFurnitureMarker24DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker24_delta_z() {
    initialize_setting(&FURNITURE_MARKER24_DELTA_Z);
}

/// `fFurnitureMarker25DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker25_delta_x() {
    initialize_setting(&FURNITURE_MARKER25_DELTA_X);
}

/// `fFurnitureMarker25DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker25_delta_y() {
    initialize_setting(&FURNITURE_MARKER25_DELTA_Y);
}

/// `fFurnitureMarker25DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker25_delta_z() {
    initialize_setting(&FURNITURE_MARKER25_DELTA_Z);
}

/// `fFurnitureMarker26DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker26_delta_x() {
    initialize_setting(&FURNITURE_MARKER26_DELTA_X);
}

/// `fFurnitureMarker26DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker26_delta_y() {
    initialize_setting(&FURNITURE_MARKER26_DELTA_Y);
}

/// `fFurnitureMarker26DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker26_delta_z() {
    initialize_setting(&FURNITURE_MARKER26_DELTA_Z);
}

/// `fFurnitureMarker27DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker27_delta_x() {
    initialize_setting(&FURNITURE_MARKER27_DELTA_X);
}

/// `fFurnitureMarker27DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker27_delta_y() {
    initialize_setting(&FURNITURE_MARKER27_DELTA_Y);
}

/// `fFurnitureMarker27DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker27_delta_z() {
    initialize_setting(&FURNITURE_MARKER27_DELTA_Z);
}

/// `fFurnitureMarker28DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker28_delta_x() {
    initialize_setting(&FURNITURE_MARKER28_DELTA_X);
}

/// `fFurnitureMarker28DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker28_delta_y() {
    initialize_setting(&FURNITURE_MARKER28_DELTA_Y);
}

/// `fFurnitureMarker28DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker28_delta_z() {
    initialize_setting(&FURNITURE_MARKER28_DELTA_Z);
}

/// `fFurnitureMarker29DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker29_delta_x() {
    initialize_setting(&FURNITURE_MARKER29_DELTA_X);
}

/// `fFurnitureMarker29DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker29_delta_y() {
    initialize_setting(&FURNITURE_MARKER29_DELTA_Y);
}

/// `fFurnitureMarker29DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker29_delta_z() {
    initialize_setting(&FURNITURE_MARKER29_DELTA_Z);
}

/// `fFurnitureMarker30DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker30_delta_x() {
    initialize_setting(&FURNITURE_MARKER30_DELTA_X);
}

/// `fFurnitureMarker30DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker30_delta_y() {
    initialize_setting(&FURNITURE_MARKER30_DELTA_Y);
}

/// `fFurnitureMarker30DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker30_delta_z() {
    initialize_setting(&FURNITURE_MARKER30_DELTA_Z);
}

/// `fFurnitureMarker31DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker31_delta_x() {
    initialize_setting(&FURNITURE_MARKER31_DELTA_X);
}

/// `fFurnitureMarker31DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker31_delta_y() {
    initialize_setting(&FURNITURE_MARKER31_DELTA_Y);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、15 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fFurnitureMarker31DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker31_delta_z() {
    initialize_setting(&FURNITURE_MARKER31_DELTA_Z);
}

/// `fFurnitureMarker32DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker32_delta_x() {
    initialize_setting(&FURNITURE_MARKER32_DELTA_X);
}

/// `fFurnitureMarker32DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker32_delta_y() {
    initialize_setting(&FURNITURE_MARKER32_DELTA_Y);
}

/// `fFurnitureMarker32DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker32_delta_z() {
    initialize_setting(&FURNITURE_MARKER32_DELTA_Z);
}

/// `fFurnitureMarker33DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker33_delta_x() {
    initialize_setting(&FURNITURE_MARKER33_DELTA_X);
}

/// `fFurnitureMarker33DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker33_delta_y() {
    initialize_setting(&FURNITURE_MARKER33_DELTA_Y);
}

/// `fFurnitureMarker33DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker33_delta_z() {
    initialize_setting(&FURNITURE_MARKER33_DELTA_Z);
}

/// `fFurnitureMarker34DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker34_delta_x() {
    initialize_setting(&FURNITURE_MARKER34_DELTA_X);
}

/// `fFurnitureMarker34DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker34_delta_y() {
    initialize_setting(&FURNITURE_MARKER34_DELTA_Y);
}

/// `fFurnitureMarker34DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker34_delta_z() {
    initialize_setting(&FURNITURE_MARKER34_DELTA_Z);
}

/// `fFurnitureMarker35DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker35_delta_x() {
    initialize_setting(&FURNITURE_MARKER35_DELTA_X);
}

/// `fFurnitureMarker35DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker35_delta_y() {
    initialize_setting(&FURNITURE_MARKER35_DELTA_Y);
}

/// `fFurnitureMarker35DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker35_delta_z() {
    initialize_setting(&FURNITURE_MARKER35_DELTA_Z);
}

/// `fFurnitureMarker36DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker36_delta_x() {
    initialize_setting(&FURNITURE_MARKER36_DELTA_X);
}

/// `fFurnitureMarker36DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker36_delta_y() {
    initialize_setting(&FURNITURE_MARKER36_DELTA_Y);
}

/// `fFurnitureMarker36DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker36_delta_z() {
    initialize_setting(&FURNITURE_MARKER36_DELTA_Z);
}

/// `fFurnitureMarker37DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker37_delta_x() {
    initialize_setting(&FURNITURE_MARKER37_DELTA_X);
}

/// `fFurnitureMarker37DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker37_delta_y() {
    initialize_setting(&FURNITURE_MARKER37_DELTA_Y);
}

/// `fFurnitureMarker37DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker37_delta_z() {
    initialize_setting(&FURNITURE_MARKER37_DELTA_Z);
}

/// `fFurnitureMarker38DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker38_delta_x() {
    initialize_setting(&FURNITURE_MARKER38_DELTA_X);
}

/// `fFurnitureMarker38DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker38_delta_y() {
    initialize_setting(&FURNITURE_MARKER38_DELTA_Y);
}

/// `fFurnitureMarker38DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker38_delta_z() {
    initialize_setting(&FURNITURE_MARKER38_DELTA_Z);
}

/// `fFurnitureMarker39DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker39_delta_x() {
    initialize_setting(&FURNITURE_MARKER39_DELTA_X);
}

/// `fFurnitureMarker39DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker39_delta_y() {
    initialize_setting(&FURNITURE_MARKER39_DELTA_Y);
}

/// `fFurnitureMarker39DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker39_delta_z() {
    initialize_setting(&FURNITURE_MARKER39_DELTA_Z);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、16 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fFurnitureMarker40DeltaX` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker40_delta_x() {
    initialize_setting(&FURNITURE_MARKER40_DELTA_X);
}

/// `fFurnitureMarker40DeltaY` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker40_delta_y() {
    initialize_setting(&FURNITURE_MARKER40_DELTA_Y);
}

/// `fFurnitureMarker40DeltaZ` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker40_delta_z() {
    initialize_setting(&FURNITURE_MARKER40_DELTA_Z);
}

/// `fFurnitureMarker01HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker01_heading_delta() {
    initialize_setting(&FURNITURE_MARKER01_HEADING_DELTA);
}

/// `fFurnitureMarker02HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker02_heading_delta() {
    initialize_setting(&FURNITURE_MARKER02_HEADING_DELTA);
}

/// `fFurnitureMarker03HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker03_heading_delta() {
    initialize_setting(&FURNITURE_MARKER03_HEADING_DELTA);
}

/// `fFurnitureMarker04HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker04_heading_delta() {
    initialize_setting(&FURNITURE_MARKER04_HEADING_DELTA);
}

/// `fFurnitureMarker05HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker05_heading_delta() {
    initialize_setting(&FURNITURE_MARKER05_HEADING_DELTA);
}

/// `fFurnitureMarker06HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker06_heading_delta() {
    initialize_setting(&FURNITURE_MARKER06_HEADING_DELTA);
}

/// `fFurnitureMarker07HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker07_heading_delta() {
    initialize_setting(&FURNITURE_MARKER07_HEADING_DELTA);
}

/// `fFurnitureMarker08HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker08_heading_delta() {
    initialize_setting(&FURNITURE_MARKER08_HEADING_DELTA);
}

/// `fFurnitureMarker09HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker09_heading_delta() {
    initialize_setting(&FURNITURE_MARKER09_HEADING_DELTA);
}

/// `fFurnitureMarker10HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker10_heading_delta() {
    initialize_setting(&FURNITURE_MARKER10_HEADING_DELTA);
}

/// `fFurnitureMarker11HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker11_heading_delta() {
    initialize_setting(&FURNITURE_MARKER11_HEADING_DELTA);
}

/// `fFurnitureMarker12HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker12_heading_delta() {
    initialize_setting(&FURNITURE_MARKER12_HEADING_DELTA);
}

/// `fFurnitureMarker13HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker13_heading_delta() {
    initialize_setting(&FURNITURE_MARKER13_HEADING_DELTA);
}

/// `fFurnitureMarker14HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker14_heading_delta() {
    initialize_setting(&FURNITURE_MARKER14_HEADING_DELTA);
}

/// `fFurnitureMarker15HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker15_heading_delta() {
    initialize_setting(&FURNITURE_MARKER15_HEADING_DELTA);
}

/// `fFurnitureMarker16HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker16_heading_delta() {
    initialize_setting(&FURNITURE_MARKER16_HEADING_DELTA);
}

/// `fFurnitureMarker17HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker17_heading_delta() {
    initialize_setting(&FURNITURE_MARKER17_HEADING_DELTA);
}

/// `fFurnitureMarker18HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker18_heading_delta() {
    initialize_setting(&FURNITURE_MARKER18_HEADING_DELTA);
}

/// `fFurnitureMarker19HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker19_heading_delta() {
    initialize_setting(&FURNITURE_MARKER19_HEADING_DELTA);
}

/// `fFurnitureMarker20HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker20_heading_delta() {
    initialize_setting(&FURNITURE_MARKER20_HEADING_DELTA);
}

/// `fFurnitureMarker21HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker21_heading_delta() {
    initialize_setting(&FURNITURE_MARKER21_HEADING_DELTA);
}

/// `fFurnitureMarker22HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker22_heading_delta() {
    initialize_setting(&FURNITURE_MARKER22_HEADING_DELTA);
}

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、17 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static FURNITURE_MARKER23_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker23HeadingDelta");

static FURNITURE_MARKER24_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker24HeadingDelta");

static FURNITURE_MARKER25_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker25HeadingDelta");

static FURNITURE_MARKER26_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker26HeadingDelta");

static FURNITURE_MARKER27_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker27HeadingDelta");

static FURNITURE_MARKER28_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker28HeadingDelta");

static FURNITURE_MARKER29_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker29HeadingDelta");

static FURNITURE_MARKER30_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker30HeadingDelta");

static FURNITURE_MARKER31_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker31HeadingDelta");

static FURNITURE_MARKER32_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker32HeadingDelta");

static FURNITURE_MARKER33_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker33HeadingDelta");

static FURNITURE_MARKER34_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker34HeadingDelta");

static FURNITURE_MARKER35_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker35HeadingDelta");

static FURNITURE_MARKER36_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker36HeadingDelta");

static FURNITURE_MARKER37_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker37HeadingDelta");

static FURNITURE_MARKER38_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker38HeadingDelta");

static FURNITURE_MARKER39_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker39HeadingDelta");

static FURNITURE_MARKER40_HEADING_DELTA: GameSetting = GameSetting::new(0x0000_0000, "fFurnitureMarker40HeadingDelta");

static LEV_CHAR_LEVEL_DIFFERENCE_MAX: GameSetting = GameSetting::new(0x0000_0000, "iLevCharLevelDifferenceMax");

static LEV_CREA_LEVEL_DIFFERENCE_MAX: GameSetting = GameSetting::new(0x0000_0000, "iLevCreaLevelDifferenceMax");

static LEV_ITEM_LEVEL_DIFFERENCE_MAX: GameSetting = GameSetting::new(0x0000_0000, "iLevItemLevelDifferenceMax");

static ARMOR_WEIGHT_LIGHT: GameSetting =
    GameSetting::new_string("Light", "sArmorWeightLight");

static ARMOR_WEIGHT_HEAVY: GameSetting =
    GameSetting::new_string("Heavy", "sArmorWeightHeavy");

static ARMOR_WEIGHT_HELMET: GameSetting = GameSetting::new(0x0000_0005, "iArmorWeightHelmet");

static ARMOR_WEIGHT_CUIRASS: GameSetting = GameSetting::new(0x0000_001e, "iArmorWeightCuirass");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、18 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static ARMOR_WEIGHT_GREAVES: GameSetting = GameSetting::new(0x0000_000f, "iArmorWeightGreaves");

static ARMOR_WEIGHT_GAUNTLETS: GameSetting = GameSetting::new(0x0000_0005, "iArmorWeightGauntlets");

static ARMOR_WEIGHT_BOOTS: GameSetting = GameSetting::new(0x0000_0014, "iArmorWeightBoots");

static ARMOR_WEIGHT_SHIELD: GameSetting = GameSetting::new(0x0000_000f, "iArmorWeightShield");

static RANDOM_DOOR_DISTANCE: GameSetting = GameSetting::new(0x4316_0000, "fRandomDoorDistance");

static AUTO_DOOR_ACTIVATE_DISTANCE: GameSetting = GameSetting::new(0x4396_0000, "fAutoDoorActivateDistance");

static RANDOM_DOOR_TELEPORT_FAILURE_MESSAGE: GameSetting =
    GameSetting::new_string("This door leads nowhere.", "sRandomDoorTeleportFailureMessage");

static LEVEL_SCALING_MULT: GameSetting = GameSetting::new(0x3f19_999a, "fLevelScalingMult");

static DEFAULT_CELL_NAME: GameSetting =
    GameSetting::new_string("Wilderness", "sDefaultCellName");

static SEEN_DATA_UPDATE_RADIUS: GameSetting = GameSetting::new(0x4480_0000, "fSeenDataUpdateRadius");

static HOURS_TO_RESPAWN_CELL: GameSetting = GameSetting::new(0x0000_0048, "iHoursToRespawnCell");

static CALC_LEVEL_ADJUST_DOWN: GameSetting = GameSetting::new(0x0000_0001, "iCalcLevelAdjustDown");

static CALC_LEVEL_ADJUST_UP: GameSetting = GameSetting::new(0x0000_0001, "iCalcLevelAdjustUp");

static VATS_CAMERA_DOLLY_TIME: GameSetting = GameSetting::new(0x3f80_0000, "fVATSCameraDollyTime");

static VATS_CAMERA_DOLLY_MIN: GameSetting = GameSetting::new(0x4380_0000, "fVATSCameraDollyMin");

static VATS_CAMERA_CUT_AWAY_DISTANCE: GameSetting = GameSetting::new(0x41c8_0000, "fVATSCameraCutAwayDistance");

static MESSAGE_BOX_MAX_ITEMS: GameSetting = GameSetting::new(0x0000_000a, "iMessageBoxMaxItems");

static COMBAT_SOUND_WEAPON_PCT: GameSetting = GameSetting::new(0x3f59_999a, "fCombatSoundWeaponPct");

static COMBAT_SOUND_ARMOR_PCT: GameSetting = GameSetting::new(0x3f66_6666, "fCombatSoundArmorPct");

static COMBAT_SOUND_FLESH_PCT: GameSetting = GameSetting::new(0x3f4c_cccd, "fCombatSoundFleshPct");

static CREATURE_CALC_DAMAGE: GameSetting = GameSetting::new(0x3f80_0000, "fCreatureCalcDamage");

static CREATURE_CALC_COMBAT: GameSetting = GameSetting::new(0x4000_0000, "fCreatureCalcCombat");

static CREATURE_CALC_MAGIC: GameSetting = GameSetting::new(0x4000_0000, "fCreatureCalcMagic");

static CREATURE_CALC_STEALTH: GameSetting = GameSetting::new(0x4000_0000, "fCreatureCalcStealth");

static NPC_GENETIC_VARIATION: GameSetting = GameSetting::new(0x3f00_0000, "fNPCGeneticVariation");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、19 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static VAMPIRISM_AGE_OFFSET: GameSetting = GameSetting::new(0x0000_0014, "iVampirismAgeOffset");

static ATTRIBUTE_CLASS_PRIMARY_BONUS: GameSetting = GameSetting::new(0x40a0_0000, "fAttributeClassPrimaryBonus");

static ATTRIBUTE_CLASS_SECONDARY_BONUS: GameSetting = GameSetting::new(0x40a0_0000, "fAttributeClassSecondaryBonus");

static RACE_GENETIC_VARIATION: GameSetting = GameSetting::new(0x3f00_0000, "fRaceGeneticVariation");

static STANDARD_EMOTION_VALUE: GameSetting = GameSetting::new(0x0000_0064, "iStandardEmotionValue");

static SPEC_NAME_COMBAT: GameSetting =
    GameSetting::new_string("Combat", "sSpecNameCombat");

static SPEC_NAME_MAGIC: GameSetting =
    GameSetting::new_string("Magic", "sSpecNameMagic");

static SPEC_NAME_STEALTH: GameSetting =
    GameSetting::new_string("Stealth", "sSpecNameStealth");

static NOVICE_SKILL_LEVEL_TEXT: GameSetting =
    GameSetting::new_string("You have a basic understanding of this skill.", "sNoviceSkillLevelText");

static SPEECH_CHALLENGE_DIFFICULTY_VERY_EASY: GameSetting = GameSetting::new(0x0000_0000, "iSpeechChallengeDifficultyVeryEasy");

static SPEECH_CHALLENGE_DIFFICULTY_EASY: GameSetting = GameSetting::new(0x0000_0019, "iSpeechChallengeDifficultyEasy");

static SPEECH_CHALLENGE_DIFFICULTY_AVERAGE: GameSetting = GameSetting::new(0x0000_0032, "iSpeechChallengeDifficultyAverage");

static SPEECH_CHALLENGE_DIFFICULTY_HARD: GameSetting = GameSetting::new(0x0000_004b, "iSpeechChallengeDifficultyHard");

static SPEECH_CHALLENGE_DIFFICULTY_VERY_HARD: GameSetting = GameSetting::new(0x0000_0064, "iSpeechChallengeDifficultyVeryHard");

static HIT_CASTER_SIZE_SMALL: GameSetting = GameSetting::new(0x4140_0000, "fHitCasterSizeSmall");

static HIT_CASTER_SIZE_LARGE: GameSetting = GameSetting::new(0x41c0_0000, "fHitCasterSizeLarge");

static WEATHER_CLOUD_SPEED_MAX: GameSetting = GameSetting::new(0x3dcc_cccd, "fWeatherCloudSpeedMax");

static MASSER_ANGLE_FADE_START: GameSetting = GameSetting::new(0x425c_0000, "fMasserAngleFadeStart");

static MASSER_ANGLE_FADE_END: GameSetting = GameSetting::new(0x4234_0000, "fMasserAngleFadeEnd");

static MASSER_ANGLE_SHADOW_EARLY_FADE: GameSetting = GameSetting::new(0x3f00_0000, "fMasserAngleShadowEarlyFade");

static MASSER_SPEED: GameSetting = GameSetting::new(0x3e80_0000, "fMasserSpeed");

static MASSER_Z_OFFSET: GameSetting = GameSetting::new(0x420c_0000, "fMasserZOffset");

static MASSER_SIZE: GameSetting = GameSetting::new(0x0000_005e, "iMasserSize");

static SECUNDA_ANGLE_FADE_START: GameSetting = GameSetting::new(0x425c_0000, "fSecundaAngleFadeStart");

static SECUNDA_ANGLE_FADE_END: GameSetting = GameSetting::new(0x4220_0000, "fSecundaAngleFadeEnd");

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、20 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static SECUNDA_ANGLE_SHADOW_EARLY_FADE: GameSetting = GameSetting::new(0x3f00_0000, "fSecundaAngleShadowEarlyFade");

static SECUNDA_SPEED: GameSetting = GameSetting::new(0x3e99_999a, "fSecundaSpeed");

static SECUNDA_Z_OFFSET: GameSetting = GameSetting::new(0x4248_0000, "fSecundaZOffset");

static SECUNDA_SIZE: GameSetting = GameSetting::new(0x0000_0028, "iSecundaSize");

static WEATHER_TRANS_MAX: GameSetting = GameSetting::new(0x3e80_0000, "fWeatherTransMax");

static WEATHER_TRANS_MIN: GameSetting = GameSetting::new(0x3c23_d70a, "fWeatherTransMin");

static WEATHER_TRANS_ACCEL: GameSetting = GameSetting::new(0x4080_0000, "fWeatherTransAccel");

static WEATHER_FLASH_DURATION: GameSetting = GameSetting::new(0x3e80_0000, "fWeatherFlashDuration");

static WEATHER_FLASH_DIRECTIONAL: GameSetting = GameSetting::new(0x3f80_0000, "fWeatherFlashDirectional");

static WEATHER_FLASH_AMBIENT: GameSetting = GameSetting::new(0x3e99_999a, "fWeatherFlashAmbient");

static SECONDS_BETWEEN_WINDOW_UPDATE: GameSetting = GameSetting::new(0x4120_0000, "fSecondsBetweenWindowUpdate");

static UNDERWATER_FULL_DEPTH: GameSetting = GameSetting::new(0x447a_0000, "fUnderwaterFullDepth");

static DAYTIME_COLOR_EXTENSION: GameSetting = GameSetting::new(0x3f00_0000, "fDaytimeColorExtension");

static STARS_ROTATE_DAYS: GameSetting = GameSetting::new(0x4080_0000, "fStarsRotateDays");

static STARS_ROTATE_X_AXIS: GameSetting = GameSetting::new(0x0000_0000, "fStarsRotateXAxis");

static STARS_ROTATE_Y_AXIS: GameSetting = GameSetting::new(0x0000_0000, "fStarsRotateYAxis");

static STARS_ROTATE_Z_AXIS: GameSetting = GameSetting::new(0x3f80_0000, "fStarsRotateZAxis");

static SUN_MINIMUM_GLARE_SCALE: GameSetting = GameSetting::new(0x3e80_0000, "fSunMinimumGlareScale");

static SUN_REDUCE_GLARE_SPEED: GameSetting = GameSetting::new(0x4080_0000, "fSunReduceGlareSpeed");

static SUN_ALPHA_TRANS_TIME: GameSetting = GameSetting::new(0x4000_0000, "fSunAlphaTransTime");

static SUN_X_EXTREME: GameSetting = GameSetting::new(0xc3c8_0000, "fSunXExtreme");

static SUN_Y_EXTREME: GameSetting = GameSetting::new(0x41c8_0000, "fSunYExtreme");

static SUN_Z_EXTREME: GameSetting = GameSetting::new(0xc2c8_0000, "fSunZExtreme");

static SNEAK_BASE_VALUE: GameSetting = GameSetting::new(0xc1c8_0000, "fSneakBaseValue");

static SNEAK_MAX_DISTANCE: GameSetting = GameSetting::new(0x44bb_8000, "fSneakMaxDistance");

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、17 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fFurnitureMarker23HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker23_heading_delta() {
    initialize_setting(&FURNITURE_MARKER23_HEADING_DELTA);
}

/// `fFurnitureMarker24HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker24_heading_delta() {
    initialize_setting(&FURNITURE_MARKER24_HEADING_DELTA);
}

/// `fFurnitureMarker25HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker25_heading_delta() {
    initialize_setting(&FURNITURE_MARKER25_HEADING_DELTA);
}

/// `fFurnitureMarker26HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker26_heading_delta() {
    initialize_setting(&FURNITURE_MARKER26_HEADING_DELTA);
}

/// `fFurnitureMarker27HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker27_heading_delta() {
    initialize_setting(&FURNITURE_MARKER27_HEADING_DELTA);
}

/// `fFurnitureMarker28HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker28_heading_delta() {
    initialize_setting(&FURNITURE_MARKER28_HEADING_DELTA);
}

/// `fFurnitureMarker29HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker29_heading_delta() {
    initialize_setting(&FURNITURE_MARKER29_HEADING_DELTA);
}

/// `fFurnitureMarker30HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker30_heading_delta() {
    initialize_setting(&FURNITURE_MARKER30_HEADING_DELTA);
}

/// `fFurnitureMarker31HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker31_heading_delta() {
    initialize_setting(&FURNITURE_MARKER31_HEADING_DELTA);
}

/// `fFurnitureMarker32HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker32_heading_delta() {
    initialize_setting(&FURNITURE_MARKER32_HEADING_DELTA);
}

/// `fFurnitureMarker33HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker33_heading_delta() {
    initialize_setting(&FURNITURE_MARKER33_HEADING_DELTA);
}

/// `fFurnitureMarker34HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker34_heading_delta() {
    initialize_setting(&FURNITURE_MARKER34_HEADING_DELTA);
}

/// `fFurnitureMarker35HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker35_heading_delta() {
    initialize_setting(&FURNITURE_MARKER35_HEADING_DELTA);
}

/// `fFurnitureMarker36HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker36_heading_delta() {
    initialize_setting(&FURNITURE_MARKER36_HEADING_DELTA);
}

/// `fFurnitureMarker37HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker37_heading_delta() {
    initialize_setting(&FURNITURE_MARKER37_HEADING_DELTA);
}

/// `fFurnitureMarker38HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker38_heading_delta() {
    initialize_setting(&FURNITURE_MARKER38_HEADING_DELTA);
}

/// `fFurnitureMarker39HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker39_heading_delta() {
    initialize_setting(&FURNITURE_MARKER39_HEADING_DELTA);
}

/// `fFurnitureMarker40HeadingDelta` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_furniture_marker40_heading_delta() {
    initialize_setting(&FURNITURE_MARKER40_HEADING_DELTA);
}

/// `iLevCharLevelDifferenceMax` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lev_char_level_difference_max() {
    initialize_setting(&LEV_CHAR_LEVEL_DIFFERENCE_MAX);
}

/// `iLevCreaLevelDifferenceMax` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lev_crea_level_difference_max() {
    initialize_setting(&LEV_CREA_LEVEL_DIFFERENCE_MAX);
}

/// `iLevItemLevelDifferenceMax` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_lev_item_level_difference_max() {
    initialize_setting(&LEV_ITEM_LEVEL_DIFFERENCE_MAX);
}

/// `sArmorWeightLight` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_light() {
    initialize_setting(&ARMOR_WEIGHT_LIGHT);
}

/// `sArmorWeightHeavy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_heavy() {
    initialize_setting(&ARMOR_WEIGHT_HEAVY);
}

/// `iArmorWeightHelmet` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_helmet() {
    initialize_setting(&ARMOR_WEIGHT_HELMET);
}

/// `iArmorWeightCuirass` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_cuirass() {
    initialize_setting(&ARMOR_WEIGHT_CUIRASS);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、18 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `iArmorWeightGreaves` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_greaves() {
    initialize_setting(&ARMOR_WEIGHT_GREAVES);
}

/// `iArmorWeightGauntlets` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_gauntlets() {
    initialize_setting(&ARMOR_WEIGHT_GAUNTLETS);
}

/// `iArmorWeightBoots` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_boots() {
    initialize_setting(&ARMOR_WEIGHT_BOOTS);
}

/// `iArmorWeightShield` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_armor_weight_shield() {
    initialize_setting(&ARMOR_WEIGHT_SHIELD);
}

/// `fRandomDoorDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_random_door_distance() {
    initialize_setting(&RANDOM_DOOR_DISTANCE);
}

/// `fAutoDoorActivateDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_auto_door_activate_distance() {
    initialize_setting(&AUTO_DOOR_ACTIVATE_DISTANCE);
}

/// `sRandomDoorTeleportFailureMessage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_random_door_teleport_failure_message() {
    initialize_setting(&RANDOM_DOOR_TELEPORT_FAILURE_MESSAGE);
}

/// `fLevelScalingMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_level_scaling_mult() {
    initialize_setting(&LEVEL_SCALING_MULT);
}

/// `sDefaultCellName` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_default_cell_name() {
    initialize_setting(&DEFAULT_CELL_NAME);
}

/// `fSeenDataUpdateRadius` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_seen_data_update_radius() {
    initialize_setting(&SEEN_DATA_UPDATE_RADIUS);
}

/// `iHoursToRespawnCell` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_hours_to_respawn_cell() {
    initialize_setting(&HOURS_TO_RESPAWN_CELL);
}

/// `iCalcLevelAdjustDown` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_calc_level_adjust_down() {
    initialize_setting(&CALC_LEVEL_ADJUST_DOWN);
}

/// `iCalcLevelAdjustUp` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_calc_level_adjust_up() {
    initialize_setting(&CALC_LEVEL_ADJUST_UP);
}

/// `fVATSCameraDollyTime` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_vats_camera_dolly_time() {
    initialize_setting(&VATS_CAMERA_DOLLY_TIME);
}

/// `fVATSCameraDollyMin` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_vats_camera_dolly_min() {
    initialize_setting(&VATS_CAMERA_DOLLY_MIN);
}

/// `fVATSCameraCutAwayDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_vats_camera_cut_away_distance() {
    initialize_setting(&VATS_CAMERA_CUT_AWAY_DISTANCE);
}

/// `iMessageBoxMaxItems` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_message_box_max_items() {
    initialize_setting(&MESSAGE_BOX_MAX_ITEMS);
}

/// `fCombatSoundWeaponPct` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_combat_sound_weapon_pct() {
    initialize_setting(&COMBAT_SOUND_WEAPON_PCT);
}

/// `fCombatSoundArmorPct` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_combat_sound_armor_pct() {
    initialize_setting(&COMBAT_SOUND_ARMOR_PCT);
}

/// `fCombatSoundFleshPct` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_combat_sound_flesh_pct() {
    initialize_setting(&COMBAT_SOUND_FLESH_PCT);
}

/// `fCreatureCalcDamage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_creature_calc_damage() {
    initialize_setting(&CREATURE_CALC_DAMAGE);
}

/// `fCreatureCalcCombat` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_creature_calc_combat() {
    initialize_setting(&CREATURE_CALC_COMBAT);
}

/// `fCreatureCalcMagic` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_creature_calc_magic() {
    initialize_setting(&CREATURE_CALC_MAGIC);
}

/// `fCreatureCalcStealth` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_creature_calc_stealth() {
    initialize_setting(&CREATURE_CALC_STEALTH);
}

/// `fNPCGeneticVariation` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_npc_genetic_variation() {
    initialize_setting(&NPC_GENETIC_VARIATION);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、19 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `iVampirismAgeOffset` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_vampirism_age_offset() {
    initialize_setting(&VAMPIRISM_AGE_OFFSET);
}

/// `fAttributeClassPrimaryBonus` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_attribute_class_primary_bonus() {
    initialize_setting(&ATTRIBUTE_CLASS_PRIMARY_BONUS);
}

/// `fAttributeClassSecondaryBonus` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_attribute_class_secondary_bonus() {
    initialize_setting(&ATTRIBUTE_CLASS_SECONDARY_BONUS);
}

/// `fRaceGeneticVariation` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_race_genetic_variation() {
    initialize_setting(&RACE_GENETIC_VARIATION);
}

/// `iStandardEmotionValue` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_standard_emotion_value() {
    initialize_setting(&STANDARD_EMOTION_VALUE);
}

/// `sSpecNameCombat` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_spec_name_combat() {
    initialize_setting(&SPEC_NAME_COMBAT);
}

/// `sSpecNameMagic` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_spec_name_magic() {
    initialize_setting(&SPEC_NAME_MAGIC);
}

/// `sSpecNameStealth` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_spec_name_stealth() {
    initialize_setting(&SPEC_NAME_STEALTH);
}

/// `sNoviceSkillLevelText` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_novice_skill_level_text() {
    initialize_setting(&NOVICE_SKILL_LEVEL_TEXT);
}

/// `iSpeechChallengeDifficultyVeryEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_speech_challenge_difficulty_very_easy() {
    initialize_setting(&SPEECH_CHALLENGE_DIFFICULTY_VERY_EASY);
}

/// `iSpeechChallengeDifficultyEasy` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_speech_challenge_difficulty_easy() {
    initialize_setting(&SPEECH_CHALLENGE_DIFFICULTY_EASY);
}

/// `iSpeechChallengeDifficultyAverage` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_speech_challenge_difficulty_average() {
    initialize_setting(&SPEECH_CHALLENGE_DIFFICULTY_AVERAGE);
}

/// `iSpeechChallengeDifficultyHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_speech_challenge_difficulty_hard() {
    initialize_setting(&SPEECH_CHALLENGE_DIFFICULTY_HARD);
}

/// `iSpeechChallengeDifficultyVeryHard` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_speech_challenge_difficulty_very_hard() {
    initialize_setting(&SPEECH_CHALLENGE_DIFFICULTY_VERY_HARD);
}

/// `fHitCasterSizeSmall` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_hit_caster_size_small() {
    initialize_setting(&HIT_CASTER_SIZE_SMALL);
}

/// `fHitCasterSizeLarge` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_hit_caster_size_large() {
    initialize_setting(&HIT_CASTER_SIZE_LARGE);
}

/// `fWeatherCloudSpeedMax` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_cloud_speed_max() {
    initialize_setting(&WEATHER_CLOUD_SPEED_MAX);
}

/// `fMasserAngleFadeStart` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_masser_angle_fade_start() {
    initialize_setting(&MASSER_ANGLE_FADE_START);
}

/// `fMasserAngleFadeEnd` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_masser_angle_fade_end() {
    initialize_setting(&MASSER_ANGLE_FADE_END);
}

/// `fMasserAngleShadowEarlyFade` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_masser_angle_shadow_early_fade() {
    initialize_setting(&MASSER_ANGLE_SHADOW_EARLY_FADE);
}

/// `fMasserSpeed` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_masser_speed() {
    initialize_setting(&MASSER_SPEED);
}

/// `fMasserZOffset` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_masser_z_offset() {
    initialize_setting(&MASSER_Z_OFFSET);
}

/// `iMasserSize` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_masser_size() {
    initialize_setting(&MASSER_SIZE);
}

/// `fSecundaAngleFadeStart` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_secunda_angle_fade_start() {
    initialize_setting(&SECUNDA_ANGLE_FADE_START);
}

/// `fSecundaAngleFadeEnd` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_secunda_angle_fade_end() {
    initialize_setting(&SECUNDA_ANGLE_FADE_END);
}

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、20 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `fSecundaAngleShadowEarlyFade` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_secunda_angle_shadow_early_fade() {
    initialize_setting(&SECUNDA_ANGLE_SHADOW_EARLY_FADE);
}

/// `fSecundaSpeed` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_secunda_speed() {
    initialize_setting(&SECUNDA_SPEED);
}

/// `fSecundaZOffset` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_secunda_z_offset() {
    initialize_setting(&SECUNDA_Z_OFFSET);
}

/// `iSecundaSize` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_secunda_size() {
    initialize_setting(&SECUNDA_SIZE);
}

/// `fWeatherTransMax` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_trans_max() {
    initialize_setting(&WEATHER_TRANS_MAX);
}

/// `fWeatherTransMin` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_trans_min() {
    initialize_setting(&WEATHER_TRANS_MIN);
}

/// `fWeatherTransAccel` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_trans_accel() {
    initialize_setting(&WEATHER_TRANS_ACCEL);
}

/// `fWeatherFlashDuration` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_flash_duration() {
    initialize_setting(&WEATHER_FLASH_DURATION);
}

/// `fWeatherFlashDirectional` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_flash_directional() {
    initialize_setting(&WEATHER_FLASH_DIRECTIONAL);
}

/// `fWeatherFlashAmbient` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_weather_flash_ambient() {
    initialize_setting(&WEATHER_FLASH_AMBIENT);
}

/// `fSecondsBetweenWindowUpdate` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_seconds_between_window_update() {
    initialize_setting(&SECONDS_BETWEEN_WINDOW_UPDATE);
}

/// `fUnderwaterFullDepth` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_underwater_full_depth() {
    initialize_setting(&UNDERWATER_FULL_DEPTH);
}

/// `fDaytimeColorExtension` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_daytime_color_extension() {
    initialize_setting(&DAYTIME_COLOR_EXTENSION);
}

/// `fStarsRotateDays` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_stars_rotate_days() {
    initialize_setting(&STARS_ROTATE_DAYS);
}

/// `fStarsRotateXAxis` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_stars_rotate_x_axis() {
    initialize_setting(&STARS_ROTATE_X_AXIS);
}

/// `fStarsRotateYAxis` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_stars_rotate_y_axis() {
    initialize_setting(&STARS_ROTATE_Y_AXIS);
}

/// `fStarsRotateZAxis` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_stars_rotate_z_axis() {
    initialize_setting(&STARS_ROTATE_Z_AXIS);
}

/// `fSunMinimumGlareScale` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sun_minimum_glare_scale() {
    initialize_setting(&SUN_MINIMUM_GLARE_SCALE);
}

/// `fSunReduceGlareSpeed` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sun_reduce_glare_speed() {
    initialize_setting(&SUN_REDUCE_GLARE_SPEED);
}

/// `fSunAlphaTransTime` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sun_alpha_trans_time() {
    initialize_setting(&SUN_ALPHA_TRANS_TIME);
}

/// `fSunXExtreme` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sun_x_extreme() {
    initialize_setting(&SUN_X_EXTREME);
}

/// `fSunYExtreme` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sun_y_extreme() {
    initialize_setting(&SUN_Y_EXTREME);
}

/// `fSunZExtreme` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sun_z_extreme() {
    initialize_setting(&SUN_Z_EXTREME);
}

/// `fSneakBaseValue` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_base_value() {
    initialize_setting(&SNEAK_BASE_VALUE);
}

/// `fSneakMaxDistance` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_max_distance() {
    initialize_setting(&SNEAK_MAX_DISTANCE);
}

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、21 番目の 22 件、最終)。
// 値と名前は Fallout3.exe の静的データ実測値。
// ---------------------------------------------------------------------------

static SNEAK_BOOT_WEIGHT_BASE: GameSetting = GameSetting::new(0x4160_0000, "fSneakBootWeightBase");

static SNEAK_BOOT_WEIGHT_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fSneakBootWeightMult");

static SNEAK_SKILL_MULT: GameSetting = GameSetting::new(0x3f00_0000, "fSneakSkillMult");

static SNEAK_SOUND_LOS_MULT: GameSetting = GameSetting::new(0x3e80_0000, "fSneakSoundLosMult");

static SNEAK_RUNNING_MULT: GameSetting = GameSetting::new(0x4000_0000, "fSneakRunningMult");

static SNEAK_LIGHT_MULT: GameSetting = GameSetting::new(0x3fb3_3333, "fSneakLightMult");

static SNEAK_SOUNDS_MULT: GameSetting = GameSetting::new(0x3fcc_cccd, "fSneakSoundsMult");

static SNEAK_SIZE_BASE: GameSetting = GameSetting::new(0x41a0_0000, "fSneakSizeBase");

static SNEAK_ACTION_MULT: GameSetting = GameSetting::new(0x3f80_0000, "fSneakActionMult");

static DETECTION_SNEAK_LIGHT_MOD: GameSetting = GameSetting::new(0x0000_0000, "fDetectionSneakLightMod");

static SNEAK_LIGHT_MOVE_MULT: GameSetting = GameSetting::new(0x3c23_d70a, "fSneakLightMoveMult");

static SNEAK_LIGHT_RUN_MULT: GameSetting = GameSetting::new(0x3e4c_cccd, "fSneakLightRunMult");

static SNEAK_SLEEP_BONUS: GameSetting = GameSetting::new(0xbe4c_cccd, "fSneakSleepBonus");

static SNEAK_ALERT_MOD: GameSetting = GameSetting::new(0x3e4c_cccd, "fSneakAlertMod");

static SNEAK_PERCEPTION_SKILL_MIN: GameSetting = GameSetting::new(0x4120_0000, "fSneakPerceptionSkillMin");

static SNEAK_PERCEPTION_SKILL_MAX: GameSetting = GameSetting::new(0x42b4_0000, "fSneakPerceptionSkillMax");

static SNEAK_EXTERIOR_DISTANCE_MULT: GameSetting = GameSetting::new(0x4000_0000, "fSneakExteriorDistanceMult");

static SNEAK_DISTANCE_ATTENUATION_EXPONENT: GameSetting = GameSetting::new(0x4000_0000, "fSneakDistanceAttenuationExponent");

static SNEAK_STEALTH_BOY_MULT: GameSetting = GameSetting::new(0x0000_0000, "fSneakStealthBoyMult");

static DETECTION_VIEW_CONE: GameSetting = GameSetting::new(0x433e_0000, "fDetectionViewCone");

static ACTOR_ALERT_SOUND_TIMER: GameSetting = GameSetting::new(0x40a0_0000, "fActorAlertSoundTimer");

static SOUND_LEVEL_SILENT: GameSetting = GameSetting::new(0x0000_0000, "iSoundLevelSilent");

// ---------------------------------------------------------------------------
// 初期化関数 (アドレス順、21 番目の 22 件、最終)。
// ---------------------------------------------------------------------------

/// `fSneakBootWeightBase` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_boot_weight_base() {
    initialize_setting(&SNEAK_BOOT_WEIGHT_BASE);
}

/// `fSneakBootWeightMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_boot_weight_mult() {
    initialize_setting(&SNEAK_BOOT_WEIGHT_MULT);
}

/// `fSneakSkillMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_skill_mult() {
    initialize_setting(&SNEAK_SKILL_MULT);
}

/// `fSneakSoundLosMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_sound_los_mult() {
    initialize_setting(&SNEAK_SOUND_LOS_MULT);
}

/// `fSneakRunningMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_running_mult() {
    initialize_setting(&SNEAK_RUNNING_MULT);
}

/// `fSneakLightMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_light_mult() {
    initialize_setting(&SNEAK_LIGHT_MULT);
}

/// `fSneakSoundsMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_sounds_mult() {
    initialize_setting(&SNEAK_SOUNDS_MULT);
}

/// `fSneakSizeBase` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_size_base() {
    initialize_setting(&SNEAK_SIZE_BASE);
}

/// `fSneakActionMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_action_mult() {
    initialize_setting(&SNEAK_ACTION_MULT);
}

/// `fDetectionSneakLightMod` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_detection_sneak_light_mod() {
    initialize_setting(&DETECTION_SNEAK_LIGHT_MOD);
}

/// `fSneakLightMoveMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_light_move_mult() {
    initialize_setting(&SNEAK_LIGHT_MOVE_MULT);
}

/// `fSneakLightRunMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_light_run_mult() {
    initialize_setting(&SNEAK_LIGHT_RUN_MULT);
}

/// `fSneakSleepBonus` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_sleep_bonus() {
    initialize_setting(&SNEAK_SLEEP_BONUS);
}

/// `fSneakAlertMod` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_alert_mod() {
    initialize_setting(&SNEAK_ALERT_MOD);
}

/// `fSneakPerceptionSkillMin` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_perception_skill_min() {
    initialize_setting(&SNEAK_PERCEPTION_SKILL_MIN);
}

/// `fSneakPerceptionSkillMax` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_perception_skill_max() {
    initialize_setting(&SNEAK_PERCEPTION_SKILL_MAX);
}

/// `fSneakExteriorDistanceMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_exterior_distance_mult() {
    initialize_setting(&SNEAK_EXTERIOR_DISTANCE_MULT);
}

/// `fSneakDistanceAttenuationExponent` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_distance_attenuation_exponent() {
    initialize_setting(&SNEAK_DISTANCE_ATTENUATION_EXPONENT);
}

/// `fSneakStealthBoyMult` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sneak_stealth_boy_mult() {
    initialize_setting(&SNEAK_STEALTH_BOY_MULT);
}

/// `fDetectionViewCone` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_detection_view_cone() {
    initialize_setting(&DETECTION_VIEW_CONE);
}

/// `fActorAlertSoundTimer` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_actor_alert_sound_timer() {
    initialize_setting(&ACTOR_ALERT_SOUND_TIMER);
}

/// `iSoundLevelSilent` の初期化関数: ensure → 登録 → 終了時クリーンアップ登録。
pub fn initialize_setting_sound_level_silent() {
    initialize_setting(&SOUND_LEVEL_SILENT);
}

// ---------------------------------------------------------------------------
// 値コンストラクタで構築される名前付き設定。
//
// 原典では、これらの設定オブジェクトは静的データではなく、初期化関数が
// 値コンストラクタを呼んで構築する。コンストラクタは名前と値を書き込み、
// 系統ごとの単一コレクションへ登録する。系統は 3 つあり、それぞれ独自の
// 単一コレクションを持つ (上のゲーム設定コレクションとは別物)。
// 終了時は系統コレクションから登録解除される。
// ---------------------------------------------------------------------------

/// 値コンストラクタの系統。系統ごとに登録先の単一コレクションが異なる。
/// 出現順に A / B / C と呼ぶ。系統 C の設定は全て文字列設定である。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueSettingFamily {
    A,
    B,
    C,
}

impl ValueSettingFamily {
    fn index(self) -> usize {
        match self {
            ValueSettingFamily::A => 0,
            ValueSettingFamily::B => 1,
            ValueSettingFamily::C => 2,
        }
    }
}

/// 系統ごとの単一コレクション (原典では系統ごとに 1 つずつ遅延生成)。
static VALUE_SETTING_COLLECTIONS: [Mutex<Option<SettingCollection>>; 3] = [
    Mutex::new(None),
    Mutex::new(None),
    Mutex::new(None),
];

/// 全系統共通の終了時クリーンアップ登録表 (登録順に保持する)。
static VALUE_SETTING_EXIT_CLEANUPS: Mutex<Vec<(ValueSettingFamily, &'static GameSetting)>> =
    Mutex::new(Vec::new());

/// 系統コレクションの遅延生成。原典の系統コレクションはバケット
/// 配列を持たず、先頭フィールドとノードチェーンで名前を管理する
/// 構造である。移植側は登録・解除の観測可能な振る舞いを共有機構
/// で再現する。
pub fn ensure_value_setting_collection(family: ValueSettingFamily) {
    let mut guard = VALUE_SETTING_COLLECTIONS[family.index()].lock().unwrap();
    if guard.is_none() {
        *guard = Some(SettingCollection::new_family());
    }
}

/// 生成済み系統コレクションへのアクセス。原典は生成の後に無条件で
/// 参照するため、欠けていれば panic する。
fn with_value_setting_collection<R>(
    family: ValueSettingFamily,
    body: impl FnOnce(&mut SettingCollection) -> R,
) -> R {
    let mut guard = VALUE_SETTING_COLLECTIONS[family.index()].lock().unwrap();
    let collection = guard
        .as_mut()
        .expect("value setting collection must exist after ensure");
    body(collection)
}

/// 系統コレクション経由の名前検索。コレクションが無ければ None。
pub fn lookup_value_setting(
    family: ValueSettingFamily,
    name: &'static str,
) -> Option<&'static GameSetting> {
    let guard = VALUE_SETTING_COLLECTIONS[family.index()].lock().unwrap();
    guard.as_ref().and_then(|collection| collection.lookup(name))
}

/// 終了時クリーンアップを 1 件登録する (原典の atexit 登録)。
fn register_value_setting_exit_cleanup(
    family: ValueSettingFamily,
    setting: &'static GameSetting,
) {
    VALUE_SETTING_EXIT_CLEANUPS
        .lock()
        .unwrap()
        .push((family, setting));
}

/// 登録済みの終了時クリーンアップを、登録と逆順 (atexit の LIFO 順) に
/// 実行する。各クリーンアップは、その設定の系統コレクションから
/// 登録解除する。
pub fn run_value_setting_exit_cleanups() {
    let cleanups = std::mem::take(&mut *VALUE_SETTING_EXIT_CLEANUPS.lock().unwrap());
    for (family, setting) in cleanups.iter().rev() {
        ensure_value_setting_collection(*family);
        with_value_setting_collection(*family, |collection| collection.remove(Some(setting)));
    }
}

/// 値コンストラクタによる 1 件の初期化関数の本体 (共通要素):
/// 系統コレクションの生成 → 登録 → 終了時クリーンアップ登録、の順。
fn initialize_value_setting(family: ValueSettingFamily, setting: &'static GameSetting) {
    ensure_value_setting_collection(family);
    with_value_setting_collection(family, |collection| collection.register(Some(setting)));
    register_value_setting_exit_cleanup(family, setting);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定オブジェクト (登録順、1 番目の 25 件)。
// 名前と値は Fallout3.exe の初期化関数の実測値。
// ---------------------------------------------------------------------------

static INTERIOR_CELL_BUFFER_GENERAL: GameSetting = GameSetting::new(0x0000_0003, "uInterior Cell Buffer:General");

static ENV_REDUCE_COLOR_WEATHER: GameSetting =
    GameSetting::new_string("255,255,255,255", "sEnvReduceColor:Weather");

static LERP_CLOSE_COLOR_WEATHER: GameSetting =
    GameSetting::new_string("255,255,255,255", "sLerpCloseColor:Weather");

static BUMP_FADE_COLOR_WEATHER: GameSetting =
    GameSetting::new_string("255,255,255,255", "sBumpFadeColor:Weather");

static ENTITY_BATCH_REMOVE_RATE_HAVOK: GameSetting = GameSetting::new(0x0000_0064, "iEntityBatchRemoveRate:HAVOK");

static LANGUAGE_GENERAL: GameSetting =
    GameSetting::new_string("ENGLISH", "sLanguage:General");

static FAILURE_MESSAGE_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sFailureMessage:LANGUAGE");

static SYS_UTIL_RETRY_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_Retry:LANGUAGE");

static SYS_UTIL_AUTO_SAVE_WARNING_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_AutoSaveWarning:LANGUAGE");

static SYS_UTIL_GAME_DATA_INSUFFICIENT_SPACE_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_GameDataInsufficientSpace:LANGUAGE");

static SYS_UTIL_GAME_DATA_CORRUPT_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_GameDataCorrupt:LANGUAGE");

static SYS_UTIL_SAVE_DATA_CREATE_NEW_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_SaveDataCreateNew:LANGUAGE");

static SYS_UTIL_SAVE_DATA_INSUFFICIENT_SPACE_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_SaveDataInsufficientSpace:LANGUAGE");

static SYS_UTIL_DISC_EJECT_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_DiscEject:LANGUAGE");

static SYS_UTIL_DIRTY_DISC_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sSysUtil_DirtyDisc:LANGUAGE");

static THUMBSTICK_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sThumbstick:LANGUAGE");

static D_PAD_LANGUAGE: GameSetting =
    GameSetting::new_string("No Default string.  Must be loaded from INIFile", "sDPad:LANGUAGE");

static LOCAL_MASTER_PATH_GENERAL: GameSetting =
    GameSetting::new_string("Data\\", "sLocalMasterPath:General");

static LOCAL_SAVE_PATH_GENERAL: GameSetting =
    GameSetting::new_string("Saves\\", "sLocalSavePath:General");

static MASTER_MISMATCH_WARNING_GENERAL_WARNINGS: GameSetting =
    GameSetting::new_string("One of the files that \"%s\" is dependent on has changed since the last save.", "sMasterMismatchWarning:GeneralWarnings");

static GENERAL_MASTER_MISMATCH_WARNING_GENERAL_WARNINGS: GameSetting =
    GameSetting::new_string("One or more plugins could not find the correct versions of the master files they depend on. Errors may occur during load or game play. Check the \"Warnings.txt\" file for more information.\r\n", "sGeneralMasterMismatchWarning:GeneralWarnings");

static MAX_DECALS_PER_FRAME_DISPLAY: GameSetting = GameSetting::new(0x0000_000a, "iMaxDecalsPerFrame:Display");

static MAX_SKIN_DECALS_PER_FRAME_DISPLAY: GameSetting = GameSetting::new(0x0000_0003, "iMaxSkinDecalsPerFrame:Display");

static MAX_DECALS_DECALS: GameSetting = GameSetting::new(0x0000_0064, "uMaxDecals:Decals");

static MAX_SKIN_DECALS_DECALS: GameSetting = GameSetting::new(0x0000_0018, "uMaxSkinDecals:Decals");

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の初期化関数 (登録順、1 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `uInterior Cell Buffer:General` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_interior_cell_buffer_general() {
    initialize_value_setting(ValueSettingFamily::A, &INTERIOR_CELL_BUFFER_GENERAL);
}

/// `sEnvReduceColor:Weather` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_env_reduce_color_weather() {
    initialize_value_setting(ValueSettingFamily::A, &ENV_REDUCE_COLOR_WEATHER);
}

/// `sLerpCloseColor:Weather` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_lerp_close_color_weather() {
    initialize_value_setting(ValueSettingFamily::A, &LERP_CLOSE_COLOR_WEATHER);
}

/// `sBumpFadeColor:Weather` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_bump_fade_color_weather() {
    initialize_value_setting(ValueSettingFamily::A, &BUMP_FADE_COLOR_WEATHER);
}

/// `iEntityBatchRemoveRate:HAVOK` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_entity_batch_remove_rate_havok() {
    initialize_value_setting(ValueSettingFamily::A, &ENTITY_BATCH_REMOVE_RATE_HAVOK);
}

/// `sLanguage:General` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_language_general() {
    initialize_value_setting(ValueSettingFamily::A, &LANGUAGE_GENERAL);
}

/// `sFailureMessage:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_failure_message_language() {
    initialize_value_setting(ValueSettingFamily::A, &FAILURE_MESSAGE_LANGUAGE);
}

/// `sSysUtil_Retry:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_retry_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_RETRY_LANGUAGE);
}

/// `sSysUtil_AutoSaveWarning:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_auto_save_warning_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_AUTO_SAVE_WARNING_LANGUAGE);
}

/// `sSysUtil_GameDataInsufficientSpace:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_game_data_insufficient_space_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_GAME_DATA_INSUFFICIENT_SPACE_LANGUAGE);
}

/// `sSysUtil_GameDataCorrupt:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_game_data_corrupt_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_GAME_DATA_CORRUPT_LANGUAGE);
}

/// `sSysUtil_SaveDataCreateNew:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_save_data_create_new_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_SAVE_DATA_CREATE_NEW_LANGUAGE);
}

/// `sSysUtil_SaveDataInsufficientSpace:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_save_data_insufficient_space_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_SAVE_DATA_INSUFFICIENT_SPACE_LANGUAGE);
}

/// `sSysUtil_DiscEject:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_disc_eject_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_DISC_EJECT_LANGUAGE);
}

/// `sSysUtil_DirtyDisc:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_sys_util_dirty_disc_language() {
    initialize_value_setting(ValueSettingFamily::A, &SYS_UTIL_DIRTY_DISC_LANGUAGE);
}

/// `sThumbstick:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_thumbstick_language() {
    initialize_value_setting(ValueSettingFamily::A, &THUMBSTICK_LANGUAGE);
}

/// `sDPad:LANGUAGE` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_d_pad_language() {
    initialize_value_setting(ValueSettingFamily::A, &D_PAD_LANGUAGE);
}

/// `sLocalMasterPath:General` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_local_master_path_general() {
    initialize_value_setting(ValueSettingFamily::A, &LOCAL_MASTER_PATH_GENERAL);
}

/// `sLocalSavePath:General` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_local_save_path_general() {
    initialize_value_setting(ValueSettingFamily::A, &LOCAL_SAVE_PATH_GENERAL);
}

/// `sMasterMismatchWarning:GeneralWarnings` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_master_mismatch_warning_general_warnings() {
    initialize_value_setting(ValueSettingFamily::A, &MASTER_MISMATCH_WARNING_GENERAL_WARNINGS);
}

/// `sGeneralMasterMismatchWarning:GeneralWarnings` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_general_master_mismatch_warning_general_warnings() {
    initialize_value_setting(ValueSettingFamily::A, &GENERAL_MASTER_MISMATCH_WARNING_GENERAL_WARNINGS);
}

/// `iMaxDecalsPerFrame:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_decals_per_frame_display() {
    initialize_value_setting(ValueSettingFamily::B, &MAX_DECALS_PER_FRAME_DISPLAY);
}

/// `iMaxSkinDecalsPerFrame:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_skin_decals_per_frame_display() {
    initialize_value_setting(ValueSettingFamily::B, &MAX_SKIN_DECALS_PER_FRAME_DISPLAY);
}

/// `uMaxDecals:Decals` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_decals_decals() {
    initialize_value_setting(ValueSettingFamily::B, &MAX_DECALS_DECALS);
}

/// `uMaxSkinDecals:Decals` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_skin_decals_decals() {
    initialize_value_setting(ValueSettingFamily::A, &MAX_SKIN_DECALS_DECALS);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定オブジェクト (登録順、2 番目の 25 件)。
// 名前と値は Fallout3.exe の初期化関数の実測値。
// ---------------------------------------------------------------------------

static MAX_SKIN_DECAL_PER_ACTOR_DECALS: GameSetting = GameSetting::new(0x0000_0003, "uMaxSkinDecalPerActor:Decals");

static REF_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_02bc, "uRefCount:BudgetCaps");

static ACTOR_REF_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0014, "uActorRefCount:BudgetCaps");

static ACTIVE_REF_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0064, "uActiveRefCount:BudgetCaps");

static ANIMATED_OBJECTS_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0032, "uAnimatedObjectsCount:BudgetCaps");

static PARTICLES_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_1388, "uParticlesCount:BudgetCaps");

static EMITTERS_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0032, "uEmittersCount:BudgetCaps");

static GEOMETRY_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_03e8, "uGeometryCount:BudgetCaps");

static TRIANGLE_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0001_86a0, "uTriangleCount:BudgetCaps");

static WATER_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_000a, "uWaterCount:BudgetCaps");

static GEOMETRY_MEMORY_BUDGET_CAPS: GameSetting = GameSetting::new(0x0050_0000, "uGeometryMemory:BudgetCaps");

static TEXTURE_MEMORY_BUDGET_CAPS: GameSetting = GameSetting::new(0x0140_0000, "uTextureMemory:BudgetCaps");

static WATER_MEMORY_BUDGET_CAPS: GameSetting = GameSetting::new(0x0050_0000, "uWaterMemory:BudgetCaps");

static LIGHT_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_000a, "uLightCount:BudgetCaps");

static LIGHT_EXCESS_GEOMETRY_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0064, "uLightExcessGeometry:BudgetCaps");

static DECAL_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_01f4, "uDecalCount:BudgetCaps");

static HAVOK_TRI_COUNT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_1388, "uHavokTriCount:BudgetCaps");

static REF_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_03e8, "uRefCountInterior:BudgetCaps");

static ACTOR_REF_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0014, "uActorRefCountInterior:BudgetCaps");

static ACTIVE_REF_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0064, "uActiveRefCountInterior:BudgetCaps");

static ANIMATED_OBJECTS_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0032, "uAnimatedObjectsCountInterior:BudgetCaps");

static PARTICLES_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_1388, "uParticlesCountInterior:BudgetCaps");

static EMITTERS_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_0032, "uEmittersCountInterior:BudgetCaps");

static GEOMETRY_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_03e8, "uGeometryCountInterior:BudgetCaps");

static TRIANGLE_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0001_86a0, "uTriangleCountInterior:BudgetCaps");

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の初期化関数 (登録順、2 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `uMaxSkinDecalPerActor:Decals` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_skin_decal_per_actor_decals() {
    initialize_value_setting(ValueSettingFamily::A, &MAX_SKIN_DECAL_PER_ACTOR_DECALS);
}

/// `uRefCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_ref_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &REF_COUNT_BUDGET_CAPS);
}

/// `uActorRefCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_actor_ref_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ACTOR_REF_COUNT_BUDGET_CAPS);
}

/// `uActiveRefCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_active_ref_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ACTIVE_REF_COUNT_BUDGET_CAPS);
}

/// `uAnimatedObjectsCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_animated_objects_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ANIMATED_OBJECTS_COUNT_BUDGET_CAPS);
}

/// `uParticlesCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_particles_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &PARTICLES_COUNT_BUDGET_CAPS);
}

/// `uEmittersCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_emitters_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &EMITTERS_COUNT_BUDGET_CAPS);
}

/// `uGeometryCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_geometry_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &GEOMETRY_COUNT_BUDGET_CAPS);
}

/// `uTriangleCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_triangle_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &TRIANGLE_COUNT_BUDGET_CAPS);
}

/// `uWaterCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &WATER_COUNT_BUDGET_CAPS);
}

/// `uGeometryMemory:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_geometry_memory_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &GEOMETRY_MEMORY_BUDGET_CAPS);
}

/// `uTextureMemory:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_texture_memory_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &TEXTURE_MEMORY_BUDGET_CAPS);
}

/// `uWaterMemory:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_memory_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &WATER_MEMORY_BUDGET_CAPS);
}

/// `uLightCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_light_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &LIGHT_COUNT_BUDGET_CAPS);
}

/// `uLightExcessGeometry:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_light_excess_geometry_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &LIGHT_EXCESS_GEOMETRY_BUDGET_CAPS);
}

/// `uDecalCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_decal_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &DECAL_COUNT_BUDGET_CAPS);
}

/// `uHavokTriCount:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_havok_tri_count_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &HAVOK_TRI_COUNT_BUDGET_CAPS);
}

/// `uRefCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_ref_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &REF_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uActorRefCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_actor_ref_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ACTOR_REF_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uActiveRefCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_active_ref_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ACTIVE_REF_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uAnimatedObjectsCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_animated_objects_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ANIMATED_OBJECTS_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uParticlesCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_particles_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &PARTICLES_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uEmittersCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_emitters_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &EMITTERS_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uGeometryCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_geometry_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &GEOMETRY_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uTriangleCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_triangle_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &TRIANGLE_COUNT_INTERIOR_BUDGET_CAPS);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定オブジェクト (登録順、3 番目の 25 件)。
// 名前と値は Fallout3.exe の初期化関数の実測値。
// ---------------------------------------------------------------------------

static WATER_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_000a, "uWaterCountInterior:BudgetCaps");

static GEOMETRY_MEMORY_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x00a0_0000, "uGeometryMemoryInterior:BudgetCaps");

static TEXTURE_MEMORY_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0640_0000, "uTextureMemoryInterior:BudgetCaps");

static WATER_MEMORY_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x00a0_0000, "uWaterMemoryInterior:BudgetCaps");

static LIGHT_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_000a, "uLightCountInterior:BudgetCaps");

static DECAL_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_01f4, "uDecalCountInterior:BudgetCaps");

static HAVOK_TRI_COUNT_INTERIOR_BUDGET_CAPS: GameSetting = GameSetting::new(0x0000_1388, "uHavokTriCountInterior:BudgetCaps");

static LOADED_AREA_NON_ACTOR_MEMORY_BUDGET_CAP_BUDGET_CAPS: GameSetting = GameSetting::new(0x0b10_0000, "uLoadedAreaNonActorMemoryBudgetCap:BudgetCaps");

static WASTELAND_LOD_BUDGET_ADJUSTMENT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0140_0000, "uWastelandLODBudgetAdjustment:BudgetCaps");

static CITY_LOD_BUDGET_ADJUSTMENT_BUDGET_CAPS: GameSetting = GameSetting::new(0x0050_0000, "uCityLODBudgetAdjustment:BudgetCaps");

static ACTOR_MEMORY_BUDGET_CAP_BUDGET_CAPS: GameSetting = GameSetting::new(0x00a0_0000, "uActorMemoryBudgetCap:BudgetCaps");

static SIZE_W_DISPLAY: GameSetting = GameSetting::new(0x0000_0280, "iSize W:Display");

static SIZE_H_DISPLAY: GameSetting = GameSetting::new(0x0000_01e0, "iSize H:Display");

static SHADOW_MODE_DISPLAY: GameSetting = GameSetting::new(0x0000_0003, "iShadowMode:Display");

static WATER_REFLECT_WIDTH_WATER: GameSetting = GameSetting::new(0x0000_0200, "iWaterReflectWidth:Water");

static WATER_REFLECT_HEIGHT_WATER: GameSetting = GameSetting::new(0x0000_0200, "iWaterReflectHeight:Water");

static BLEND_TYPE_BLUR_SHADER: GameSetting = GameSetting::new(0x0000_0002, "iBlendType:BlurShader");

static BLUR_TEX_SIZE_BLUR_SHADER: GameSetting = GameSetting::new(0x0000_0100, "iBlurTexSize:BlurShader");

static BLEND_TYPE_BLUR_SHADER_HDR: GameSetting = GameSetting::new(0x0000_0002, "iBlendType:BlurShaderHDR");

static NUM_BLURPASSES_BLUR_SHADER_HDR: GameSetting = GameSetting::new(0x0000_0002, "iNumBlurpasses:BlurShaderHDR");

static ACTOR_SHADOW_COUNT_EXT_DISPLAY: GameSetting = GameSetting::new(0x0000_0002, "iActorShadowCountExt:Display");

static SHADOW_MAP_RESOLUTION_DISPLAY: GameSetting = GameSetting::new(0x0000_0100, "iShadowMapResolution:Display");

static LAST_HDR_SETTING: GameSetting = GameSetting::new(0xffff_ffff, "iLastHDRSetting");

static D3_D_DEVICE_DISPLAY: GameSetting =
    GameSetting::new_string("", "sD3DDevice:Display");

static MAX_EXTERIOR_WATER_REFLECTIONS_WATER: GameSetting = GameSetting::new(0x0000_0002, "uMaxExteriorWaterReflections:Water");

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の初期化関数 (登録順、3 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `uWaterCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &WATER_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uGeometryMemoryInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_geometry_memory_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &GEOMETRY_MEMORY_INTERIOR_BUDGET_CAPS);
}

/// `uTextureMemoryInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_texture_memory_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &TEXTURE_MEMORY_INTERIOR_BUDGET_CAPS);
}

/// `uWaterMemoryInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_memory_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &WATER_MEMORY_INTERIOR_BUDGET_CAPS);
}

/// `uLightCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_light_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &LIGHT_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uDecalCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_decal_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &DECAL_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uHavokTriCountInterior:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_havok_tri_count_interior_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &HAVOK_TRI_COUNT_INTERIOR_BUDGET_CAPS);
}

/// `uLoadedAreaNonActorMemoryBudgetCap:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_loaded_area_non_actor_memory_budget_cap_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &LOADED_AREA_NON_ACTOR_MEMORY_BUDGET_CAP_BUDGET_CAPS);
}

/// `uWastelandLODBudgetAdjustment:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_wasteland_lod_budget_adjustment_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &WASTELAND_LOD_BUDGET_ADJUSTMENT_BUDGET_CAPS);
}

/// `uCityLODBudgetAdjustment:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_city_lod_budget_adjustment_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &CITY_LOD_BUDGET_ADJUSTMENT_BUDGET_CAPS);
}

/// `uActorMemoryBudgetCap:BudgetCaps` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_actor_memory_budget_cap_budget_caps() {
    initialize_value_setting(ValueSettingFamily::A, &ACTOR_MEMORY_BUDGET_CAP_BUDGET_CAPS);
}

/// `iSize W:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_size_w_display() {
    initialize_value_setting(ValueSettingFamily::B, &SIZE_W_DISPLAY);
}

/// `iSize H:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_size_h_display() {
    initialize_value_setting(ValueSettingFamily::B, &SIZE_H_DISPLAY);
}

/// `iShadowMode:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_shadow_mode_display() {
    initialize_value_setting(ValueSettingFamily::B, &SHADOW_MODE_DISPLAY);
}

/// `iWaterReflectWidth:Water` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_reflect_width_water() {
    initialize_value_setting(ValueSettingFamily::B, &WATER_REFLECT_WIDTH_WATER);
}

/// `iWaterReflectHeight:Water` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_reflect_height_water() {
    initialize_value_setting(ValueSettingFamily::B, &WATER_REFLECT_HEIGHT_WATER);
}

/// `iBlendType:BlurShader` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_blend_type_blur_shader() {
    initialize_value_setting(ValueSettingFamily::A, &BLEND_TYPE_BLUR_SHADER);
}

/// `iBlurTexSize:BlurShader` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_blur_tex_size_blur_shader() {
    initialize_value_setting(ValueSettingFamily::A, &BLUR_TEX_SIZE_BLUR_SHADER);
}

/// `iBlendType:BlurShaderHDR` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_blend_type_blur_shader_hdr() {
    initialize_value_setting(ValueSettingFamily::A, &BLEND_TYPE_BLUR_SHADER_HDR);
}

/// `iNumBlurpasses:BlurShaderHDR` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_num_blurpasses_blur_shader_hdr() {
    initialize_value_setting(ValueSettingFamily::A, &NUM_BLURPASSES_BLUR_SHADER_HDR);
}

/// `iActorShadowCountExt:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_actor_shadow_count_ext_display() {
    initialize_value_setting(ValueSettingFamily::B, &ACTOR_SHADOW_COUNT_EXT_DISPLAY);
}

/// `iShadowMapResolution:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_shadow_map_resolution_display() {
    initialize_value_setting(ValueSettingFamily::B, &SHADOW_MAP_RESOLUTION_DISPLAY);
}

/// `iLastHDRSetting` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_last_hdr_setting() {
    initialize_value_setting(ValueSettingFamily::A, &LAST_HDR_SETTING);
}

/// `sD3DDevice:Display` の初期化関数: 系統 B のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_d3_d_device_display() {
    initialize_value_setting(ValueSettingFamily::B, &D3_D_DEVICE_DISPLAY);
}

/// `uMaxExteriorWaterReflections:Water` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_exterior_water_reflections_water() {
    initialize_value_setting(ValueSettingFamily::A, &MAX_EXTERIOR_WATER_REFLECTIONS_WATER);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定オブジェクト (登録順、4 番目の 25 件)。
// 名前と値は Fallout3.exe の初期化関数の実測値。
// ---------------------------------------------------------------------------

static SURFACE_FPS_WATER: GameSetting = GameSetting::new(0x0000_000c, "uSurfaceFPS:Water");

static NEAR_WATER_RADIUS_WATER: GameSetting = GameSetting::new(0x0000_03e8, "uNearWaterRadius:Water");

static SURFACE_TEXTURE_WATER: GameSetting =
    GameSetting::new_string("water", "sSurfaceTexture:Water");

static QUADRATIC_METHOD_B_LIGHT_ATTENUATION: GameSetting = GameSetting::new(0x0000_0002, "uQuadraticMethod:bLightAttenuation");

static MAX_GRASS_TYPES_PER_TEXURE_GRASS: GameSetting = GameSetting::new(0x0000_0002, "iMaxGrassTypesPerTexure:Grass");

static GRASS_DENSITY_EVAL_SIZE_GRASS: GameSetting = GameSetting::new(0x0000_0002, "iGrassDensityEvalSize:Grass");

static LAND_BORDER1_R_LANDSCAPE: GameSetting = GameSetting::new(0x0000_00ff, "iLandBorder1R:Landscape");

static LAND_BORDER1_G_LANDSCAPE: GameSetting = GameSetting::new(0x0000_00ff, "iLandBorder1G:Landscape");

static DEFAULT_LAND_DIFFUSE_TEXTURE_LANDSCAPE: GameSetting =
    GameSetting::new_string("DirtWasteland01.dds", "sDefaultLandDiffuseTexture:Landscape");

static DEFAULT_LAND_NORMAL_TEXTURE_LANDSCAPE: GameSetting =
    GameSetting::new_string("DirtWasteland01_N.dds", "sDefaultLandNormalTexture:Landscape");

static MIN_GRASS_SIZE_GRASS: GameSetting = GameSetting::new(0x0000_0050, "iMinGrassSize:Grass");

static WATER_NOISE_RESOLUTION_WATER: GameSetting = GameSetting::new(0x0000_0100, "iWaterNoiseResolution:Water");

static FILE_TYPE_GAME_VOICE: GameSetting =
    GameSetting::new_string("mp3", "sFileTypeGame:Voice");

static FILE_TYPE_SOURCE_VOICE: GameSetting =
    GameSetting::new_string("wav", "sFileTypeSource:Voice");

static FILE_TYPE_LIP_VOICE: GameSetting =
    GameSetting::new_string("lip", "sFileTypeLip:Voice");

static FILE_TYPE_LTF_VOICE: GameSetting =
    GameSetting::new_string("ltf", "sFileTypeLTF:Voice");

static MAX_VIEW_CASTER_PICKS_HAVOK_INTERFACE: GameSetting = GameSetting::new(0x0000_000a, "iMaxViewCasterPicksHavok:Interface");

static MAX_VIEW_CASTER_PICKS_GAMEBRYO_INTERFACE: GameSetting = GameSetting::new(0x0000_000a, "iMaxViewCasterPicksGamebryo:Interface");

static HIT_SPOT_HIT: GameSetting =
    GameSetting::new_string("Bip01 Spine2", "sHitSpot:HIT");

static HIT_START_HIT: GameSetting =
    GameSetting::new_string("Bip01 Spine1", "sHitStart:HIT");

static R_HAND_HIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRHand:HIT");

static R_FORE_ARM_HIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRForeArm:HIT");

static R_UPPER_ARM_HIT: GameSetting =
    GameSetting::new_string("0.2, 0.5", "sRUpperArm:HIT");

static L_HAND_HIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLHand:HIT");

static L_FORE_ARM_HIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLForeArm:HIT");

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の初期化関数 (登録順、4 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `uSurfaceFPS:Water` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_surface_fps_water() {
    initialize_value_setting(ValueSettingFamily::A, &SURFACE_FPS_WATER);
}

/// `uNearWaterRadius:Water` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_near_water_radius_water() {
    initialize_value_setting(ValueSettingFamily::A, &NEAR_WATER_RADIUS_WATER);
}

/// `sSurfaceTexture:Water` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_surface_texture_water() {
    initialize_value_setting(ValueSettingFamily::A, &SURFACE_TEXTURE_WATER);
}

/// `uQuadraticMethod:bLightAttenuation` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_quadratic_method_b_light_attenuation() {
    initialize_value_setting(ValueSettingFamily::A, &QUADRATIC_METHOD_B_LIGHT_ATTENUATION);
}

/// `iMaxGrassTypesPerTexure:Grass` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_grass_types_per_texure_grass() {
    initialize_value_setting(ValueSettingFamily::A, &MAX_GRASS_TYPES_PER_TEXURE_GRASS);
}

/// `iGrassDensityEvalSize:Grass` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_grass_density_eval_size_grass() {
    initialize_value_setting(ValueSettingFamily::A, &GRASS_DENSITY_EVAL_SIZE_GRASS);
}

/// `iLandBorder1R:Landscape` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_land_border1_r_landscape() {
    initialize_value_setting(ValueSettingFamily::A, &LAND_BORDER1_R_LANDSCAPE);
}

/// `iLandBorder1G:Landscape` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_land_border1_g_landscape() {
    initialize_value_setting(ValueSettingFamily::A, &LAND_BORDER1_G_LANDSCAPE);
}

/// `sDefaultLandDiffuseTexture:Landscape` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_default_land_diffuse_texture_landscape() {
    initialize_value_setting(ValueSettingFamily::A, &DEFAULT_LAND_DIFFUSE_TEXTURE_LANDSCAPE);
}

/// `sDefaultLandNormalTexture:Landscape` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_default_land_normal_texture_landscape() {
    initialize_value_setting(ValueSettingFamily::A, &DEFAULT_LAND_NORMAL_TEXTURE_LANDSCAPE);
}

/// `iMinGrassSize:Grass` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_min_grass_size_grass() {
    initialize_value_setting(ValueSettingFamily::A, &MIN_GRASS_SIZE_GRASS);
}

/// `iWaterNoiseResolution:Water` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_water_noise_resolution_water() {
    initialize_value_setting(ValueSettingFamily::A, &WATER_NOISE_RESOLUTION_WATER);
}

/// `sFileTypeGame:Voice` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_file_type_game_voice() {
    initialize_value_setting(ValueSettingFamily::A, &FILE_TYPE_GAME_VOICE);
}

/// `sFileTypeSource:Voice` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_file_type_source_voice() {
    initialize_value_setting(ValueSettingFamily::A, &FILE_TYPE_SOURCE_VOICE);
}

/// `sFileTypeLip:Voice` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_file_type_lip_voice() {
    initialize_value_setting(ValueSettingFamily::A, &FILE_TYPE_LIP_VOICE);
}

/// `sFileTypeLTF:Voice` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_file_type_ltf_voice() {
    initialize_value_setting(ValueSettingFamily::A, &FILE_TYPE_LTF_VOICE);
}

/// `iMaxViewCasterPicksHavok:Interface` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_view_caster_picks_havok_interface() {
    initialize_value_setting(ValueSettingFamily::A, &MAX_VIEW_CASTER_PICKS_HAVOK_INTERFACE);
}

/// `iMaxViewCasterPicksGamebryo:Interface` の初期化関数: 系統 A のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_max_view_caster_picks_gamebryo_interface() {
    initialize_value_setting(ValueSettingFamily::A, &MAX_VIEW_CASTER_PICKS_GAMEBRYO_INTERFACE);
}

/// `sHitSpot:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_hit_spot_hit() {
    initialize_value_setting(ValueSettingFamily::C, &HIT_SPOT_HIT);
}

/// `sHitStart:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_hit_start_hit() {
    initialize_value_setting(ValueSettingFamily::C, &HIT_START_HIT);
}

/// `sRHand:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_hand_hit() {
    initialize_value_setting(ValueSettingFamily::C, &R_HAND_HIT);
}

/// `sRForeArm:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_fore_arm_hit() {
    initialize_value_setting(ValueSettingFamily::C, &R_FORE_ARM_HIT);
}

/// `sRUpperArm:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_upper_arm_hit() {
    initialize_value_setting(ValueSettingFamily::C, &R_UPPER_ARM_HIT);
}

/// `sLHand:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_hand_hit() {
    initialize_value_setting(ValueSettingFamily::C, &L_HAND_HIT);
}

/// `sLForeArm:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_fore_arm_hit() {
    initialize_value_setting(ValueSettingFamily::C, &L_FORE_ARM_HIT);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の一覧 (登録順、100 件)。系統と設定の組。
// ---------------------------------------------------------------------------

pub static VALUE_SETTINGS_SLICE7: &[(ValueSettingFamily, &'static GameSetting)] = &[
    (ValueSettingFamily::A, &INTERIOR_CELL_BUFFER_GENERAL),
    (ValueSettingFamily::A, &ENV_REDUCE_COLOR_WEATHER),
    (ValueSettingFamily::A, &LERP_CLOSE_COLOR_WEATHER),
    (ValueSettingFamily::A, &BUMP_FADE_COLOR_WEATHER),
    (ValueSettingFamily::A, &ENTITY_BATCH_REMOVE_RATE_HAVOK),
    (ValueSettingFamily::A, &LANGUAGE_GENERAL),
    (ValueSettingFamily::A, &FAILURE_MESSAGE_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_RETRY_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_AUTO_SAVE_WARNING_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_GAME_DATA_INSUFFICIENT_SPACE_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_GAME_DATA_CORRUPT_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_SAVE_DATA_CREATE_NEW_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_SAVE_DATA_INSUFFICIENT_SPACE_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_DISC_EJECT_LANGUAGE),
    (ValueSettingFamily::A, &SYS_UTIL_DIRTY_DISC_LANGUAGE),
    (ValueSettingFamily::A, &THUMBSTICK_LANGUAGE),
    (ValueSettingFamily::A, &D_PAD_LANGUAGE),
    (ValueSettingFamily::A, &LOCAL_MASTER_PATH_GENERAL),
    (ValueSettingFamily::A, &LOCAL_SAVE_PATH_GENERAL),
    (ValueSettingFamily::A, &MASTER_MISMATCH_WARNING_GENERAL_WARNINGS),
    (ValueSettingFamily::A, &GENERAL_MASTER_MISMATCH_WARNING_GENERAL_WARNINGS),
    (ValueSettingFamily::B, &MAX_DECALS_PER_FRAME_DISPLAY),
    (ValueSettingFamily::B, &MAX_SKIN_DECALS_PER_FRAME_DISPLAY),
    (ValueSettingFamily::B, &MAX_DECALS_DECALS),
    (ValueSettingFamily::A, &MAX_SKIN_DECALS_DECALS),
    (ValueSettingFamily::A, &MAX_SKIN_DECAL_PER_ACTOR_DECALS),
    (ValueSettingFamily::A, &REF_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &ACTOR_REF_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &ACTIVE_REF_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &ANIMATED_OBJECTS_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &PARTICLES_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &EMITTERS_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &GEOMETRY_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &TRIANGLE_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &WATER_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &GEOMETRY_MEMORY_BUDGET_CAPS),
    (ValueSettingFamily::A, &TEXTURE_MEMORY_BUDGET_CAPS),
    (ValueSettingFamily::A, &WATER_MEMORY_BUDGET_CAPS),
    (ValueSettingFamily::A, &LIGHT_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &LIGHT_EXCESS_GEOMETRY_BUDGET_CAPS),
    (ValueSettingFamily::A, &DECAL_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &HAVOK_TRI_COUNT_BUDGET_CAPS),
    (ValueSettingFamily::A, &REF_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &ACTOR_REF_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &ACTIVE_REF_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &ANIMATED_OBJECTS_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &PARTICLES_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &EMITTERS_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &GEOMETRY_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &TRIANGLE_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &WATER_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &GEOMETRY_MEMORY_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &TEXTURE_MEMORY_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &WATER_MEMORY_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &LIGHT_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &DECAL_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &HAVOK_TRI_COUNT_INTERIOR_BUDGET_CAPS),
    (ValueSettingFamily::A, &LOADED_AREA_NON_ACTOR_MEMORY_BUDGET_CAP_BUDGET_CAPS),
    (ValueSettingFamily::A, &WASTELAND_LOD_BUDGET_ADJUSTMENT_BUDGET_CAPS),
    (ValueSettingFamily::A, &CITY_LOD_BUDGET_ADJUSTMENT_BUDGET_CAPS),
    (ValueSettingFamily::A, &ACTOR_MEMORY_BUDGET_CAP_BUDGET_CAPS),
    (ValueSettingFamily::B, &SIZE_W_DISPLAY),
    (ValueSettingFamily::B, &SIZE_H_DISPLAY),
    (ValueSettingFamily::B, &SHADOW_MODE_DISPLAY),
    (ValueSettingFamily::B, &WATER_REFLECT_WIDTH_WATER),
    (ValueSettingFamily::B, &WATER_REFLECT_HEIGHT_WATER),
    (ValueSettingFamily::A, &BLEND_TYPE_BLUR_SHADER),
    (ValueSettingFamily::A, &BLUR_TEX_SIZE_BLUR_SHADER),
    (ValueSettingFamily::A, &BLEND_TYPE_BLUR_SHADER_HDR),
    (ValueSettingFamily::A, &NUM_BLURPASSES_BLUR_SHADER_HDR),
    (ValueSettingFamily::B, &ACTOR_SHADOW_COUNT_EXT_DISPLAY),
    (ValueSettingFamily::B, &SHADOW_MAP_RESOLUTION_DISPLAY),
    (ValueSettingFamily::A, &LAST_HDR_SETTING),
    (ValueSettingFamily::B, &D3_D_DEVICE_DISPLAY),
    (ValueSettingFamily::A, &MAX_EXTERIOR_WATER_REFLECTIONS_WATER),
    (ValueSettingFamily::A, &SURFACE_FPS_WATER),
    (ValueSettingFamily::A, &NEAR_WATER_RADIUS_WATER),
    (ValueSettingFamily::A, &SURFACE_TEXTURE_WATER),
    (ValueSettingFamily::A, &QUADRATIC_METHOD_B_LIGHT_ATTENUATION),
    (ValueSettingFamily::A, &MAX_GRASS_TYPES_PER_TEXURE_GRASS),
    (ValueSettingFamily::A, &GRASS_DENSITY_EVAL_SIZE_GRASS),
    (ValueSettingFamily::A, &LAND_BORDER1_R_LANDSCAPE),
    (ValueSettingFamily::A, &LAND_BORDER1_G_LANDSCAPE),
    (ValueSettingFamily::A, &DEFAULT_LAND_DIFFUSE_TEXTURE_LANDSCAPE),
    (ValueSettingFamily::A, &DEFAULT_LAND_NORMAL_TEXTURE_LANDSCAPE),
    (ValueSettingFamily::A, &MIN_GRASS_SIZE_GRASS),
    (ValueSettingFamily::A, &WATER_NOISE_RESOLUTION_WATER),
    (ValueSettingFamily::A, &FILE_TYPE_GAME_VOICE),
    (ValueSettingFamily::A, &FILE_TYPE_SOURCE_VOICE),
    (ValueSettingFamily::A, &FILE_TYPE_LIP_VOICE),
    (ValueSettingFamily::A, &FILE_TYPE_LTF_VOICE),
    (ValueSettingFamily::A, &MAX_VIEW_CASTER_PICKS_HAVOK_INTERFACE),
    (ValueSettingFamily::A, &MAX_VIEW_CASTER_PICKS_GAMEBRYO_INTERFACE),
    (ValueSettingFamily::C, &HIT_SPOT_HIT),
    (ValueSettingFamily::C, &HIT_START_HIT),
    (ValueSettingFamily::C, &R_HAND_HIT),
    (ValueSettingFamily::C, &R_FORE_ARM_HIT),
    (ValueSettingFamily::C, &R_UPPER_ARM_HIT),
    (ValueSettingFamily::C, &L_HAND_HIT),
    (ValueSettingFamily::C, &L_FORE_ARM_HIT),
];

// ---------------------------------------------------------------------------
// 値コンストラクタ設定オブジェクト (登録順、5 番目の 25 件)。
// 名前と値は Fallout3.exe の初期化関数の実測値。
// ---------------------------------------------------------------------------

static L_UPPER_ARM_HIT: GameSetting =
    GameSetting::new_string("0.2, 0.5", "sLUpperArm:HIT");

static SPINE2_HIT: GameSetting =
    GameSetting::new_string("0.5, 0.7", "sSpine2:HIT");

static SPINE1_HIT: GameSetting =
    GameSetting::new_string("0.6, 0.8", "sSpine1:HIT");

static BODY_HIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sBody:HIT");

static HEAD_HIT: GameSetting =
    GameSetting::new_string("0.4, 0.6", "sHead:HIT");

static HIT_SPOT_QUADHIT: GameSetting =
    GameSetting::new_string("Bip01 Head", "sHitSpot:QUADHIT");

static HIT_START_QUADHIT: GameSetting =
    GameSetting::new_string("Bip01 Head", "sHitStart:QUADHIT");

static R_CALF_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRCalf:QUADHIT");

static R_THIGH_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRThigh:QUADHIT");

static R_FORE_ARM_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRForeArm:QUADHIT");

static R_UPPER_ARM_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRUpperArm:QUADHIT");

static L_CALF_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLCalf:QUADHIT");

static L_THIGH_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLThigh:QUADHIT");

static L_FORE_ARM_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLForeArm:QUADHIT");

static L_UPPER_ARM_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLUpperArm:QUADHIT");

static SPINE2_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sSpine2:QUADHIT");

static SPINE1_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sSpine1:QUADHIT");

static BODY_QUADHIT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sBody:QUADHIT");

static HEAD_QUADHIT: GameSetting =
    GameSetting::new_string("0.3, 0.9", "sHead:QUADHIT");

static HEAD_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sHead:DEFAULT");

static BODY_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sBody:DEFAULT");

static SPINE1_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sSpine1:DEFAULT");

static SPINE2_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sSpine2:DEFAULT");

static L_UPPER_ARM_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLUpperArm:DEFAULT");

static L_FORE_ARM_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLForeArm:DEFAULT");

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の初期化関数 (登録順、5 番目の 25 件)。
// ---------------------------------------------------------------------------

/// `sLUpperArm:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_upper_arm_hit() {
    initialize_value_setting(ValueSettingFamily::C, &L_UPPER_ARM_HIT);
}

/// `sSpine2:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_spine2_hit() {
    initialize_value_setting(ValueSettingFamily::C, &SPINE2_HIT);
}

/// `sSpine1:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_spine1_hit() {
    initialize_value_setting(ValueSettingFamily::C, &SPINE1_HIT);
}

/// `sBody:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_body_hit() {
    initialize_value_setting(ValueSettingFamily::C, &BODY_HIT);
}

/// `sHead:HIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_head_hit() {
    initialize_value_setting(ValueSettingFamily::C, &HEAD_HIT);
}

/// `sHitSpot:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_hit_spot_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &HIT_SPOT_QUADHIT);
}

/// `sHitStart:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_hit_start_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &HIT_START_QUADHIT);
}

/// `sRCalf:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_calf_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &R_CALF_QUADHIT);
}

/// `sRThigh:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_thigh_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &R_THIGH_QUADHIT);
}

/// `sRForeArm:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_fore_arm_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &R_FORE_ARM_QUADHIT);
}

/// `sRUpperArm:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_upper_arm_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &R_UPPER_ARM_QUADHIT);
}

/// `sLCalf:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_calf_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &L_CALF_QUADHIT);
}

/// `sLThigh:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_thigh_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &L_THIGH_QUADHIT);
}

/// `sLForeArm:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_fore_arm_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &L_FORE_ARM_QUADHIT);
}

/// `sLUpperArm:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_upper_arm_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &L_UPPER_ARM_QUADHIT);
}

/// `sSpine2:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_spine2_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &SPINE2_QUADHIT);
}

/// `sSpine1:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_spine1_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &SPINE1_QUADHIT);
}

/// `sBody:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_body_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &BODY_QUADHIT);
}

/// `sHead:QUADHIT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_head_quadhit() {
    initialize_value_setting(ValueSettingFamily::C, &HEAD_QUADHIT);
}

/// `sHead:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_head_default() {
    initialize_value_setting(ValueSettingFamily::C, &HEAD_DEFAULT);
}

/// `sBody:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_body_default() {
    initialize_value_setting(ValueSettingFamily::C, &BODY_DEFAULT);
}

/// `sSpine1:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_spine1_default() {
    initialize_value_setting(ValueSettingFamily::C, &SPINE1_DEFAULT);
}

/// `sSpine2:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_spine2_default() {
    initialize_value_setting(ValueSettingFamily::C, &SPINE2_DEFAULT);
}

/// `sLUpperArm:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_upper_arm_default() {
    initialize_value_setting(ValueSettingFamily::C, &L_UPPER_ARM_DEFAULT);
}

/// `sLForeArm:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_fore_arm_default() {
    initialize_value_setting(ValueSettingFamily::C, &L_FORE_ARM_DEFAULT);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定オブジェクト (登録順、最終 14 件)。
// 名前と値は Fallout3.exe の初期化関数の実測値。
// ---------------------------------------------------------------------------

static L_HAND_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLHand:DEFAULT");

static L_THIGH_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLThigh:DEFAULT");

static L_CALF_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLCalf:DEFAULT");

static L_FOOT_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sLFoot:DEFAULT");

static R_UPPER_ARM_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRUpperArm:DEFAULT");

static R_FORE_ARM_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRForeArm:DEFAULT");

static R_HAND_DEFAULT: GameSetting =
    GameSetting::new_string("1.0f, 1.0", "sRHand:DEFAULT");

static R_THIGH_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRThigh:DEFAULT");

static R_CALF_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRCalf:DEFAULT");

static R_FOOT_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sRFoot:DEFAULT");

static TAIL_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sTail:DEFAULT");

static SHIELD_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sShield:DEFAULT");

static QUIVER_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sQuiver:DEFAULT");

static PONY_TAIL_DEFAULT: GameSetting =
    GameSetting::new_string("1.0, 1.0", "sPonyTail:DEFAULT");

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の初期化関数 (登録順、最終 14 件)。
// ---------------------------------------------------------------------------

/// `sLHand:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_hand_default() {
    initialize_value_setting(ValueSettingFamily::C, &L_HAND_DEFAULT);
}

/// `sLThigh:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_thigh_default() {
    initialize_value_setting(ValueSettingFamily::C, &L_THIGH_DEFAULT);
}

/// `sLCalf:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_calf_default() {
    initialize_value_setting(ValueSettingFamily::C, &L_CALF_DEFAULT);
}

/// `sLFoot:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_l_foot_default() {
    initialize_value_setting(ValueSettingFamily::C, &L_FOOT_DEFAULT);
}

/// `sRUpperArm:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_upper_arm_default() {
    initialize_value_setting(ValueSettingFamily::C, &R_UPPER_ARM_DEFAULT);
}

/// `sRForeArm:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_fore_arm_default() {
    initialize_value_setting(ValueSettingFamily::C, &R_FORE_ARM_DEFAULT);
}

/// `sRHand:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_hand_default() {
    initialize_value_setting(ValueSettingFamily::C, &R_HAND_DEFAULT);
}

/// `sRThigh:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_thigh_default() {
    initialize_value_setting(ValueSettingFamily::C, &R_THIGH_DEFAULT);
}

/// `sRCalf:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_calf_default() {
    initialize_value_setting(ValueSettingFamily::C, &R_CALF_DEFAULT);
}

/// `sRFoot:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_r_foot_default() {
    initialize_value_setting(ValueSettingFamily::C, &R_FOOT_DEFAULT);
}

/// `sTail:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_tail_default() {
    initialize_value_setting(ValueSettingFamily::C, &TAIL_DEFAULT);
}

/// `sShield:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_shield_default() {
    initialize_value_setting(ValueSettingFamily::C, &SHIELD_DEFAULT);
}

/// `sQuiver:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_quiver_default() {
    initialize_value_setting(ValueSettingFamily::C, &QUIVER_DEFAULT);
}

/// `sPonyTail:DEFAULT` の初期化関数: 系統 C のコレクションへ登録 →
/// 終了時クリーンアップ登録。
pub fn initialize_value_setting_pony_tail_default() {
    initialize_value_setting(ValueSettingFamily::C, &PONY_TAIL_DEFAULT);
}

// ---------------------------------------------------------------------------
// 値コンストラクタ設定の一覧 (登録順、最終 39 件)。系統と設定の組。
// ---------------------------------------------------------------------------

pub static VALUE_SETTINGS_SLICE8: &[(ValueSettingFamily, &'static GameSetting)] = &[
    (ValueSettingFamily::C, &L_UPPER_ARM_HIT),
    (ValueSettingFamily::C, &SPINE2_HIT),
    (ValueSettingFamily::C, &SPINE1_HIT),
    (ValueSettingFamily::C, &BODY_HIT),
    (ValueSettingFamily::C, &HEAD_HIT),
    (ValueSettingFamily::C, &HIT_SPOT_QUADHIT),
    (ValueSettingFamily::C, &HIT_START_QUADHIT),
    (ValueSettingFamily::C, &R_CALF_QUADHIT),
    (ValueSettingFamily::C, &R_THIGH_QUADHIT),
    (ValueSettingFamily::C, &R_FORE_ARM_QUADHIT),
    (ValueSettingFamily::C, &R_UPPER_ARM_QUADHIT),
    (ValueSettingFamily::C, &L_CALF_QUADHIT),
    (ValueSettingFamily::C, &L_THIGH_QUADHIT),
    (ValueSettingFamily::C, &L_FORE_ARM_QUADHIT),
    (ValueSettingFamily::C, &L_UPPER_ARM_QUADHIT),
    (ValueSettingFamily::C, &SPINE2_QUADHIT),
    (ValueSettingFamily::C, &SPINE1_QUADHIT),
    (ValueSettingFamily::C, &BODY_QUADHIT),
    (ValueSettingFamily::C, &HEAD_QUADHIT),
    (ValueSettingFamily::C, &HEAD_DEFAULT),
    (ValueSettingFamily::C, &BODY_DEFAULT),
    (ValueSettingFamily::C, &SPINE1_DEFAULT),
    (ValueSettingFamily::C, &SPINE2_DEFAULT),
    (ValueSettingFamily::C, &L_UPPER_ARM_DEFAULT),
    (ValueSettingFamily::C, &L_FORE_ARM_DEFAULT),
    (ValueSettingFamily::C, &L_HAND_DEFAULT),
    (ValueSettingFamily::C, &L_THIGH_DEFAULT),
    (ValueSettingFamily::C, &L_CALF_DEFAULT),
    (ValueSettingFamily::C, &L_FOOT_DEFAULT),
    (ValueSettingFamily::C, &R_UPPER_ARM_DEFAULT),
    (ValueSettingFamily::C, &R_FORE_ARM_DEFAULT),
    (ValueSettingFamily::C, &R_HAND_DEFAULT),
    (ValueSettingFamily::C, &R_THIGH_DEFAULT),
    (ValueSettingFamily::C, &R_CALF_DEFAULT),
    (ValueSettingFamily::C, &R_FOOT_DEFAULT),
    (ValueSettingFamily::C, &TAIL_DEFAULT),
    (ValueSettingFamily::C, &SHIELD_DEFAULT),
    (ValueSettingFamily::C, &QUIVER_DEFAULT),
    (ValueSettingFamily::C, &PONY_TAIL_DEFAULT),
];

// ---------------------------------------------------------------------------
// メッセージハンドラ単一オブジェクト。
//
// 原典では、名前を持たない単一オブジェクトが専用コンストラクタで構築
// される。コンストラクタは基底構築の後、オブジェクト先頭の vtable を
// 派生型のものへ差し替え、+0x04 のバイトへ引数 (1) を書き込み、
// オブジェクトへのポインタを専用のグローバル変数へ格納する。設定
// コレクションへの登録は行われない。終了時はグローバル変数がこの
// オブジェクトを指していればクリアされる (SEAM-GBPRIME1 参照:
// 原典デストラクタのディスパッチャ表に対する照会・除去は、対応する
// 表が移植側に無いため再現しない。vtable の差し戻しも再現しない)。
// ---------------------------------------------------------------------------

/// メッセージハンドラオブジェクト (原典レイアウト +0x04 にバイト 1 つ)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageHandlerObject {
    flag: u8,
}

impl MessageHandlerObject {
    /// フラグバイトを指定して構築する。
    pub const fn new(flag: u8) -> Self {
        Self { flag }
    }

    /// +0x04 のフラグバイト。
    pub fn flag(&self) -> u8 {
        self.flag
    }
}

/// メッセージハンドラ単一オブジェクト (フラグバイトは実測値 1)。
static MESSAGE_HANDLER_OBJECT: MessageHandlerObject = MessageHandlerObject::new(1);

/// 現在のメッセージハンドラへのポインタ (原典の専用グローバル変数)。
static CURRENT_MESSAGE_HANDLER: Mutex<Option<&'static MessageHandlerObject>> =
    Mutex::new(None);

/// メッセージハンドラの終了時クリーンアップ登録表。
static MESSAGE_HANDLER_EXIT_CLEANUPS: Mutex<Vec<&'static MessageHandlerObject>> =
    Mutex::new(Vec::new());

/// 現在のメッセージハンドラ。未初期化なら None。
pub fn current_message_handler() -> Option<&'static MessageHandlerObject> {
    *CURRENT_MESSAGE_HANDLER.lock().unwrap()
}

/// メッセージハンドラ単一オブジェクトの初期化関数: 現在ポインタへ
/// 格納 → 終了時クリーンアップ登録。
pub fn initialize_message_handler_object() {
    *CURRENT_MESSAGE_HANDLER.lock().unwrap() = Some(&MESSAGE_HANDLER_OBJECT);
    MESSAGE_HANDLER_EXIT_CLEANUPS
        .lock()
        .unwrap()
        .push(&MESSAGE_HANDLER_OBJECT);
}

/// 登録済みの終了時クリーンアップを、登録と逆順に実行する。各
/// クリーンアップは、現在ポインタがそのオブジェクトを指していれば
/// クリアする。
pub fn run_message_handler_exit_cleanups() {
    let cleanups = std::mem::take(&mut *MESSAGE_HANDLER_EXIT_CLEANUPS.lock().unwrap());
    for object in cleanups.iter().rev() {
        let mut guard = CURRENT_MESSAGE_HANDLER.lock().unwrap();
        if guard.map_or(false, |current| std::ptr::eq(current, *object)) {
            *guard = None;
        }
    }
}

// ---------------------------------------------------------------------------
// 静的配列の一括構築 (2 件)。
//
// 原典では、静的配列の全要素を 1 つの初期化関数が専用ヘルパーで
// 構築する。ヘルパーは要素を先頭から順にコンストラクタ呼び出しし、
// 構築が全て終わった場合にだけ完了を記録する (構築中の例外時は
// 構築済みの要素だけを逆順に破棄する巻き戻しが走る。SEAM-GE1:
// 移植側の構築は失敗しないため巻き戻し経路は再現しない)。
// 終了時は別のヘルパーが要素を末尾から逆順に破棄する。どちらの
// 配列も静的領域は全てゼロ初期化であり、要素はその場で構築される。
// ---------------------------------------------------------------------------

/// モデルオブジェクト (要素サイズ 24 バイト)。コンストラクタは
/// 文字列メンバ (+0x04) を空にし、フラグバイト (+0x0c / +0x14) と
/// 所有ポインタ (+0x10) をゼロにする。デストラクタは所有ポインタ
/// と文字列バッファを解放する (SEAM-GE2: 要素内部はコンストラクタ /
/// デストラクタから観測できるフィールドだけを再現する)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TesModelObject {
    /// +0x04 の文字列メンバ (構築時は空)。
    text: String,
    /// +0x0c のフラグバイト (構築時は false)。
    flag: bool,
    /// +0x10 の所有ポインタ (構築時は無し、破棄時に解放される)。
    owned: Option<String>,
    /// +0x14 のフラグバイト (構築時は false)。
    tail_flag: bool,
    /// 構築済みかどうか (原典では vtable の書き込みが相当する)。
    constructed: bool,
}

impl TesModelObject {
    /// ゼロ初期化状態 (構築前)。
    const fn zeroed() -> Self {
        Self {
            text: String::new(),
            flag: false,
            owned: None,
            tail_flag: false,
            constructed: false,
        }
    }

    /// コンストラクタの観測可能な書き込み (全フィールドの初期化)。
    fn construct(&mut self) {
        *self = Self {
            text: String::new(),
            flag: false,
            owned: None,
            tail_flag: false,
            constructed: true,
        };
    }

    /// デストラクタ: 所有物を解放し、ゼロ初期化状態へ戻す。
    fn destroy(&mut self) {
        *self = Self::zeroed();
    }

    /// 構築済みかどうか。
    pub fn is_constructed(&self) -> bool {
        self.constructed
    }

    /// 文字列メンバの内容 (構築直後は空)。
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// スクリプトオブジェクト (要素サイズ 84 バイト)。コンストラクタは
/// 基底構築の後、フラグバイト (+0x04) へ 0x11 を書き、数値
/// フィールド群 (+0x18 から +0x50) をゼロにし、浮動小数スロット
/// (+0x34 / +0x38 / +0x3c) へ 0.0 を書く。デストラクタは所有
/// ポインタ (+0x2c / +0x30) を解放し、部分オブジェクトの破棄と
/// リストの解体を行う (SEAM-GE2: 部分オブジェクトとリストの実体は
/// 移植側に対応物が無いため再現しない)。
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptObject {
    /// +0x04 のフラグバイト (構築時に 0x11 が書かれる)。
    flag: u8,
    /// +0x34 / +0x38 / +0x3c の浮動小数スロット (構築時に 0.0)。
    floats: [f32; 3],
    /// ゼロ初期化される数値フィールド群 (構築時に全て 0)。
    words: [u32; 12],
    /// 構築済みかどうか (原典では vtable の書き込みが相当する)。
    constructed: bool,
}

impl ScriptObject {
    /// ゼロ初期化状態 (構築前)。
    const fn zeroed() -> Self {
        Self {
            flag: 0,
            floats: [0.0; 3],
            words: [0; 12],
            constructed: false,
        }
    }

    /// コンストラクタの観測可能な書き込み。
    fn construct(&mut self) {
        *self = Self {
            flag: 0x11,
            floats: [0.0; 3],
            words: [0; 12],
            constructed: true,
        };
    }

    /// デストラクタ: 所有物を解放し、ゼロ初期化状態へ戻す。
    fn destroy(&mut self) {
        *self = Self::zeroed();
    }

    /// 構築済みかどうか。
    pub fn is_constructed(&self) -> bool {
        self.constructed
    }

    /// +0x04 のフラグバイト。
    pub fn flag(&self) -> u8 {
        self.flag
    }

    /// 浮動小数スロット (構築直後は全て 0.0)。
    pub fn floats(&self) -> [f32; 3] {
        self.floats
    }
}

/// 一括構築配列の種別 (終了時クリーンアップ登録表の要素)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StartupArray {
    TesModel,
    Script,
}

/// モデルオブジェクトの静的配列 (20 要素、ゼロ初期化)。
static TES_MODEL_ARRAY: Mutex<[TesModelObject; 20]> =
    Mutex::new([const { TesModelObject::zeroed() }; 20]);

/// スクリプトオブジェクトの静的配列 (2 要素、ゼロ初期化)。
static SCRIPT_ARRAY: Mutex<[ScriptObject; 2]> =
    Mutex::new([const { ScriptObject::zeroed() }; 2]);

/// 一括構築配列の終了時クリーンアップ登録表 (登録順に保持する)。
static STARTUP_ARRAY_EXIT_CLEANUPS: Mutex<Vec<StartupArray>> = Mutex::new(Vec::new());

/// モデル配列の初期化関数: 全要素を先頭から順に構築し、終了時
/// クリーンアップを登録する。
pub fn initialize_tes_model_array() {
    {
        let mut array = TES_MODEL_ARRAY.lock().unwrap();
        for element in array.iter_mut() {
            element.construct();
        }
    }
    STARTUP_ARRAY_EXIT_CLEANUPS
        .lock()
        .unwrap()
        .push(StartupArray::TesModel);
}

/// スクリプト配列の初期化関数: 全要素を先頭から順に構築し、終了時
/// クリーンアップを登録する。
pub fn initialize_script_array() {
    {
        let mut array = SCRIPT_ARRAY.lock().unwrap();
        for element in array.iter_mut() {
            element.construct();
        }
    }
    STARTUP_ARRAY_EXIT_CLEANUPS
        .lock()
        .unwrap()
        .push(StartupArray::Script);
}

/// 登録済みの配列クリーンアップを、登録と逆順 (atexit の LIFO 順)
/// に実行する。各配列は要素を末尾から逆順に破棄する。
pub fn run_startup_array_exit_cleanups() {
    let cleanups = std::mem::take(&mut *STARTUP_ARRAY_EXIT_CLEANUPS.lock().unwrap());
    for array_kind in cleanups.iter().rev() {
        match array_kind {
            StartupArray::TesModel => {
                let mut array = TES_MODEL_ARRAY.lock().unwrap();
                for element in array.iter_mut().rev() {
                    element.destroy();
                }
            }
            StartupArray::Script => {
                let mut array = SCRIPT_ARRAY.lock().unwrap();
                for element in array.iter_mut().rev() {
                    element.destroy();
                }
            }
        }
    }
}

/// モデル配列の構築済み要素数。
pub fn tes_model_array_constructed_count() -> usize {
    TES_MODEL_ARRAY
        .lock()
        .unwrap()
        .iter()
        .filter(|element| element.is_constructed())
        .count()
}

/// スクリプト配列の構築済み要素数。
pub fn script_array_constructed_count() -> usize {
    SCRIPT_ARRAY
        .lock()
        .unwrap()
        .iter()
        .filter(|element| element.is_constructed())
        .count()
}

// ---------------------------------------------------------------------------
// 個別実装の初期化関数 3 件 (機械生成できない行)。
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 計算で求まる既定値を持つ値設定 1 件。
//
// 原典の初期化関数は、別の設定オブジェクトの値スロット (+0x04) を
// ライブに読み、(v + 2) * v + 1 を計算し、その結果を既定値として
// 系統 A の値コンストラクタで登録する。読み取り先は `uGridsToLoad`
// 設定の値セルであり、ゼロ初期化領域にある。
//
// SEAM-BESPOKE1-INIT-ORDER: 結果は初期化順序に依存する。原典の
// 初期化テーブルでは本初期化関数は uGridsToLoad 自身の登録より前に
// 並ぶため、実行時点のセルはまだ 0 であり、登録される既定値は 1 に
// なる。本移植でもセルをライブに読む形を保ち、定数へは潰さない。
// uGridsToLoad 自身の登録は別ユニットの行 (本モジュールにはまだ
// 無い) であり、到着時は write_grids_to_load_value 経由でセルへ
// 書き込み、本初期化との前後関係を原典どおりに保つこと。
// ---------------------------------------------------------------------------

/// `uGridsToLoad` 設定オブジェクトの値スロットのライブセル
/// (ゼロ初期化。所有側の登録が 5 を書き込むまでは 0)。
static GRIDS_TO_LOAD_VALUE: Mutex<i32> = Mutex::new(0);

/// ライブセルの現在値。
pub fn grids_to_load_value() -> i32 {
    *GRIDS_TO_LOAD_VALUE.lock().unwrap()
}

/// ライブセルへの書き込み (原典では所有側設定の値コンストラクタが
/// 登録時に行う書き込みに相当する)。
pub fn write_grids_to_load_value(value: i32) {
    *GRIDS_TO_LOAD_VALUE.lock().unwrap() = value;
}

/// 既定値の計算: (v + 2) * v + 1。原典の加算・乗算は 32 ビット
/// 符号付きでラップアラウンドする。
fn exterior_cell_buffer_default(value: i32) -> i32 {
    value.wrapping_add(2).wrapping_mul(value).wrapping_add(1)
}

/// 計算で構築された `uExterior Cell Buffer:General` 設定 (構築前は
/// None)。値は実行時に決まるため、原典と同様に静的定数にはならない。
static EXTERIOR_CELL_BUFFER_GENERAL: Mutex<Option<&'static GameSetting>> = Mutex::new(None);

/// 構築済みの `uExterior Cell Buffer:General` 設定。未初期化なら None。
pub fn exterior_cell_buffer_general_setting() -> Option<&'static GameSetting> {
    *EXTERIOR_CELL_BUFFER_GENERAL.lock().unwrap()
}

/// `uExterior Cell Buffer:General` の初期化関数: ライブセルを読み →
/// 既定値を計算 → 系統 A のコレクションへ登録 → 終了時クリーン
/// アップ登録 (SEAM-BESPOKE1-INIT-ORDER 参照)。
pub fn initialize_value_setting_exterior_cell_buffer_general() {
    let value = exterior_cell_buffer_default(grids_to_load_value());
    let setting: &'static GameSetting = Box::leak(Box::new(GameSetting::new(
        value as u32,
        "uExterior Cell Buffer:General",
    )));
    *EXTERIOR_CELL_BUFFER_GENERAL.lock().unwrap() = Some(setting);
    initialize_value_setting(ValueSettingFamily::A, setting);
}

// ---------------------------------------------------------------------------
// 呼び出し結果のバイトを格納するだけの初期化関数 1 件。
//
// 原典の初期化関数は引数なし関数を 1 回呼び、その戻り値のバイトを
// 専用のフラグバイトへ格納して戻る。登録やクリーンアップ登録は
// 一切行わない。呼び出し先は、能力ビットマスクの算出・2 つの数値の
// 範囲丸め・2 つの浮動小数の補正を行う関数で、戻り値はどちらの
// 出口でも無条件に真である。フラグバイトは呼び出し先と同じ
// グローバル領域に属し (ビットマスクバイトの直後)、原典内で読み
// 出される箇所は無い。
//
// SEAM-BESPOKE2-CALLEE: 呼び出し先の副作用 (ビットマスクバイト、
// 範囲丸め、浮動小数補正) は呼び出し先自身の行 (別台帳) の担当で
// あり、ここでは再現しない。本関数は戻り値 (無条件に真) と格納
// だけを再現する。呼び出し先の行が実装されたら、本初期化関数は
// 実物を呼ぶ形へ差し替えてこのシームを閉じる。
// ---------------------------------------------------------------------------

/// 起動時照会の結果バイトを保持する専用フラグ (ゼロ初期化)。
static STARTUP_CAPABILITY_FLAG: Mutex<u8> = Mutex::new(0);

/// フラグバイトの現在値。初期化前は 0。
pub fn startup_capability_flag() -> u8 {
    *STARTUP_CAPABILITY_FLAG.lock().unwrap()
}

/// 起動時照会のモデル: 原典の呼び出し先は戻り値が無条件に真
/// (SEAM-BESPOKE2-CALLEE 参照)。
fn run_startup_capability_query() -> bool {
    true
}

/// フラグバイトの初期化関数: 照会を呼び、戻り値のバイトを格納する。
pub fn initialize_startup_capability_flag() {
    *STARTUP_CAPABILITY_FLAG.lock().unwrap() = run_startup_capability_query() as u8;
}

// ---------------------------------------------------------------------------
// パーク特典のエントリポイント記述子表 (37 件) のパラメータ配線。
//
// 原典では、名前を持つ記述子 37 件が静的表として並び、パラメータ
// リストだけがゼロ初期化のまま残る。初期化関数は呼び出しを一切
// 含まず、9 つの共有パラメータリストの内容 (件数と名前配列) を
// 各記述子のパラメータ欄へ順にコピーする。本節はその表データと
// 配線を再現する。記述子の +0x0c ワードは原典の静的データのまま
// 保持する (21 番が 1、27 番が 2、他は 0)。
// ---------------------------------------------------------------------------

/// 共有パラメータリスト (件数は名前配列の長さそのもの)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerkEntryPointParameterList {
    names: &'static [&'static str],
}

impl PerkEntryPointParameterList {
    /// パラメータ名の配列。
    pub fn names(&self) -> &'static [&'static str] {
        self.names
    }

    /// パラメータ件数。
    pub fn count(&self) -> usize {
        self.names.len()
    }
}

/// 共有リスト: 所有者のみ。
static PARAMETER_LIST_PERK_OWNER: PerkEntryPointParameterList = PerkEntryPointParameterList {
    names: &["Perk Owner"],
};

/// 共有リスト: 所有者と武器。
static PARAMETER_LIST_PERK_OWNER_WEAPON: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Weapon"],
    };

/// 共有リスト: 所有者と武器と対象。
static PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Weapon", "Target"],
    };

/// 共有リスト: 所有者と対象。
static PARAMETER_LIST_PERK_OWNER_TARGET: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Target"],
    };

/// 共有リスト: 所有者と攻撃者。
static PARAMETER_LIST_PERK_OWNER_ATTACKER: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Attacker"],
    };

/// 共有リスト: 所有者と攻撃者と攻撃者の武器。
static PARAMETER_LIST_PERK_OWNER_ATTACKER_WEAPON: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Attacker", "Attacker Weapon"],
    };

/// 共有リスト: 所有者と攻撃者と被攻撃者。
static PARAMETER_LIST_PERK_OWNER_ATTACKER_TARGET: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Attacker", "Attackee"],
    };

/// 共有リスト: 所有者とアイテム (1 つ目の実体)。
static PARAMETER_LIST_PERK_OWNER_ITEM_FIRST: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Item"],
    };

/// 共有リスト: 所有者とアイテム (2 つ目の実体。原典では 1 つ目と
/// 名前配列を共有するが、リスト自体は別実体である)。
static PARAMETER_LIST_PERK_OWNER_ITEM_SECOND: PerkEntryPointParameterList =
    PerkEntryPointParameterList {
        names: &["Perk Owner", "Item"],
    };

/// エントリポイント記述子 1 件。パラメータ欄は初期化前は None
/// (原典のゼロ初期化に相当する)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerkEntryPointDescriptor {
    name: &'static str,
    parameters: Option<&'static PerkEntryPointParameterList>,
    unknown_word: u32,
}

impl PerkEntryPointDescriptor {
    /// ゼロ初期化状態の記述子 (名前と +0x0c ワードのみ静的データ)。
    const fn new(name: &'static str, unknown_word: u32) -> Self {
        Self {
            name,
            parameters: None,
            unknown_word,
        }
    }

    /// 記述子名。
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// 配線済みのパラメータリスト。初期化前は None。
    pub fn parameters(&self) -> Option<&'static PerkEntryPointParameterList> {
        self.parameters
    }

    /// +0x0c のワード (原典の静的データ)。
    pub fn unknown_word(&self) -> u32 {
        self.unknown_word
    }
}

/// 記述子表 (37 件、原典の並び順)。パラメータ欄は初期化関数が配線する。
static PERK_ENTRY_POINT_DESCRIPTORS: Mutex<[PerkEntryPointDescriptor; 37]> = Mutex::new([
    PerkEntryPointDescriptor::new("Calculate Weapon Damage", 0),
    PerkEntryPointDescriptor::new("Calculate My Critical Hit Chance", 0),
    PerkEntryPointDescriptor::new("Calculate My Critical Hit Damage", 0),
    PerkEntryPointDescriptor::new("Calculate Weapon Attack AP Cost", 0),
    PerkEntryPointDescriptor::new("Calculate Mine Explode Chance", 0),
    PerkEntryPointDescriptor::new("Adjust Range Penalty", 0),
    PerkEntryPointDescriptor::new("Adjust Limb Damage", 0),
    PerkEntryPointDescriptor::new("Calculate Weapon Range", 0),
    PerkEntryPointDescriptor::new("Calculate To Hit Chance", 0),
    PerkEntryPointDescriptor::new("Adjust Experience Points", 0),
    PerkEntryPointDescriptor::new("Adjust Gained Skill Points", 0),
    PerkEntryPointDescriptor::new("Adjust Book Skill Points", 0),
    PerkEntryPointDescriptor::new("Modify Recovered Health", 0),
    PerkEntryPointDescriptor::new("Calculate Inventory AP Cost", 0),
    PerkEntryPointDescriptor::new("Get Disposition", 0),
    PerkEntryPointDescriptor::new("Get Should Attack", 0),
    PerkEntryPointDescriptor::new("Get Should Assist", 0),
    PerkEntryPointDescriptor::new("Calculate Buy Price", 0),
    PerkEntryPointDescriptor::new("Get Bad Karma", 0),
    PerkEntryPointDescriptor::new("Get Good Karma", 0),
    PerkEntryPointDescriptor::new("Ignore Locked Terminal", 0),
    PerkEntryPointDescriptor::new("Add Leveled List On Death", 1),
    PerkEntryPointDescriptor::new("Get Max Carry Weight", 0),
    PerkEntryPointDescriptor::new("Modify Addiction Chance", 0),
    PerkEntryPointDescriptor::new("Modify Addiction Duration", 0),
    PerkEntryPointDescriptor::new("Modify Positive Chem Duration", 0),
    PerkEntryPointDescriptor::new("Adjust Drinking Radiation", 0),
    PerkEntryPointDescriptor::new("Activate", 2),
    PerkEntryPointDescriptor::new("Mysterious Stranger", 0),
    PerkEntryPointDescriptor::new("Has Paralyzing Palm", 0),
    PerkEntryPointDescriptor::new("Hacking Science Bonus", 0),
    PerkEntryPointDescriptor::new("Ignore Running During Detection", 0),
    PerkEntryPointDescriptor::new("Ignore Broken Lock", 0),
    PerkEntryPointDescriptor::new("Has Concentrated Fire", 0),
    PerkEntryPointDescriptor::new("Calculate Gun Spread", 0),
    PerkEntryPointDescriptor::new("Player Kill AP Reward", 0),
    PerkEntryPointDescriptor::new("Modify Enemy Critical Hit Chance", 0),
]);

/// 配線表: 記述子 i 件目へコピーされる共有リスト (原典の格納順)。
const PERK_ENTRY_POINT_PARAMETER_WIRING: [&'static PerkEntryPointParameterList; 37] = [
    &PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET,
    &PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET,
    &PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET,
    &PARAMETER_LIST_PERK_OWNER_WEAPON,
    &PARAMETER_LIST_PERK_OWNER_ITEM_SECOND,
    &PARAMETER_LIST_PERK_OWNER_WEAPON,
    &PARAMETER_LIST_PERK_OWNER_ATTACKER_WEAPON,
    &PARAMETER_LIST_PERK_OWNER_WEAPON,
    &PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER_TARGET,
    &PARAMETER_LIST_PERK_OWNER_ATTACKER,
    &PARAMETER_LIST_PERK_OWNER_ATTACKER_TARGET,
    &PARAMETER_LIST_PERK_OWNER_ITEM_FIRST,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER_TARGET,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER_TARGET,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER,
    &PARAMETER_LIST_PERK_OWNER_WEAPON,
    &PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET,
    &PARAMETER_LIST_PERK_OWNER_WEAPON_TARGET,
];

/// 記述子表の初期化関数: 全 37 件のパラメータ欄へ配線表の共有
/// リストを順にコピーする。呼び出しは一切行わない。
pub fn initialize_perk_entry_point_descriptors() {
    let mut table = PERK_ENTRY_POINT_DESCRIPTORS.lock().unwrap();
    for (descriptor, list) in table
        .iter_mut()
        .zip(PERK_ENTRY_POINT_PARAMETER_WIRING.iter())
    {
        descriptor.parameters = Some(*list);
    }
}

/// 記述子表の現在状態のコピー (37 件)。
pub fn perk_entry_point_descriptors() -> [PerkEntryPointDescriptor; 37] {
    *PERK_ENTRY_POINT_DESCRIPTORS.lock().unwrap()
}


#[cfg(test)]
mod tests {
    use super::*;

    static UNNAMED_SETTING: GameSetting = GameSetting::without_name(7);

    #[test]
    fn static_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iSoundLevelNormal", 0x0000_0032),
            ("iSoundLevelLoud", 0x0000_0064),
            ("fPickUpWeaponDelay", 0x3f4c_cccd),
            ("fCrimeSoundBase", 0x3f80_0000),
            ("fCrimeSoundMult", 0x3f80_0000),
            ("fSneakNoticedMin", 0xc1a0_0000),
            ("fSneakSeenMin", 0x0000_0000),
            ("fSneakUnseenMin", 0x0000_0000),
            ("fSneakLostMin", 0xc1a0_0000),
            ("iSneakSkillUseDistance", 0x0000_03e8),
            ("iSpeakSoundLipDistance", 0x0000_02ee),
            ("iBoneLODDistMult", 0x0000_03e8),
            ("fActorTeleportFadeSeconds", 0x3f00_0000),
            ("fPlayerTeleportFadeSeconds", 0x3a83_126f),
            ("fDrinkRepeatRate", 0x3f80_0000),
            ("fDispActorCharBase", 0xc1f0_0000),
            ("fDispActorCharMult", 0x4120_0000),
            ("fDispTargetCharBase", 0x0000_0000),
            ("fDispTargetCharMult", 0x40a0_0000),
            ("fDispTargetKarmaMult", 0x3b03_126f),
            ("fDispActorRespBase", 0xc248_0000),
            ("fDispActorRespMult", 0x3f80_0000),
            ("fDispTargetRaceMult", 0x3f80_0000),
            ("fDispTargetFactionMult", 0x3f80_0000),
            ("fDispTargetFactionRankBase", 0x3f80_0000),
        ];
        for (setting, (name, bits)) in FIRST_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(SOUND_LEVEL_NORMAL.value_as_i32(), 50);
        assert_eq!(SNEAK_SKILL_USE_DISTANCE.value_as_i32(), 1000);
        assert_eq!(PICK_UP_WEAPON_DELAY.value_as_f32(), 0.8);
        assert_eq!(SNEAK_NOTICED_MIN.value_as_f32(), -20.0);
        assert_eq!(PLAYER_TELEPORT_FADE_SECONDS.value_as_f32(), 0.001);
    }

    #[test]
    fn second_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fDispTargetFactionRankMult", 0x3f00_0000),
            ("fDispTargetWeaponBase", 0xc120_0000),
            ("fDispTargetDiseaseBase", 0x0000_0000),
            ("fDispTargetCharOffset", 0x40a0_0000),
            ("fFightDispBase", 0x4248_0000),
            ("fFightDispMult", 0xbf80_0000),
            ("fFightAggrBase", 0xc2a0_0000),
            ("fFightAggrMult", 0x3f80_0000),
            ("fFightDistanceBase", 0x3f80_0000),
            ("fFightDistanceMult", 0xbba3_d70a),
            ("fFightFriendDispBase", 0xc248_0000),
            ("fFightFriendDispMult", 0x3f80_0000),
            ("fFightAbleToDetectTimer", 0x4040_0000),
            ("iAIFriendlyHitMinDisposition", 0x0000_000f),
            ("fSearchPackageTimer", 0x4120_0000),
            ("fSearchPackageDistanceToTarget", 0x43af_0000),
            ("fAiAcquireStealBase", 0x0000_0000),
            ("fAiAcquireStealMult", 0xbf80_0000),
            ("fAiAcquirePickBase", 0x0000_0000),
            ("fAiAcquirePickMult", 0xbf80_0000),
            ("fAiAcquireKillBase", 0x4248_0000),
            ("fAiAcquireKillMult", 0xbf80_0000),
            ("fFriendHitTimer", 0x4120_0000),
            ("fFriendMinimumLastHitTime", 0x3f00_0000),
            ("iFriendHitCombatAllowed", 0x0000_0003),
        ];
        for (setting, (name, bits)) in SECOND_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(AI_FRIENDLY_HIT_MIN_DISPOSITION.value_as_i32(), 15);
        assert_eq!(FRIEND_HIT_COMBAT_ALLOWED.value_as_i32(), 3);
        assert_eq!(DISP_TARGET_FACTION_RANK_MULT.value_as_f32(), 0.5);
        assert_eq!(DISP_TARGET_WEAPON_BASE.value_as_f32(), -10.0);
        assert_eq!(FIGHT_AGGR_BASE.value_as_f32(), -80.0);
        assert_eq!(FIGHT_DISTANCE_MULT.value_as_f32(), -0.005);
        assert_eq!(SEARCH_PACKAGE_DISTANCE_TO_TARGET.value_as_f32(), 350.0);
    }

    #[test]
    fn register_inserts_each_second_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in SECOND_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in SECOND_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in SECOND_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn third_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iFriendHitNonCombatAllowed", 0x0000_0000),
            ("iAllyHitCombatAllowed", 0x0000_03e8),
            ("iAllyHitNonCombatAllowed", 0x0000_0003),
            ("fAIAcquireObjectDistance", 0x457a_0000),
            ("fAIFindBedChairsDistance", 0x45fa_0000),
            ("fAISocialRadiusToTriggerConversation", 0x44fa_0000),
            ("fAISocialRadiusToTriggerConversationInterior", 0x43fa_0000),
            ("fAISocialchanceForConversation", 0x4270_0000),
            ("fAISocialchanceForConversationInterior", 0x41c8_0000),
            ("fAISocialTimerForConversationsMax", 0x41f0_0000),
            ("fAISocialTimerForConversationsMin", 0x40a0_0000),
            ("fAIFurnitureDestinationRadius", 0x40a0_0000),
            ("fAIRadiusToRunDetectionExterior", 0x44fa_0000),
            ("fAIRadiusToRunDetectionInterior", 0x4448_0000),
            ("fAISpectatorCommentTimer", 0x41a0_0000),
            ("fAISpectatorRememberThreatTimer", 0x41a0_0000),
            ("fDetectionCommentTimer", 0x41a0_0000),
            ("fDistancetoPlayerforConversations", 0x453b_8000),
            ("iDistancetoAttackedTarget", 0x0000_0180),
            ("fIdleChatterCommentTimer", 0x40a0_0000),
            ("fIdleChatterCommentTimerMax", 0x41f0_0000),
            ("fDistanceProjectileExplosionDetection", 0x43c8_0000),
            ("fSneakCombatMod", 0xbecc_cccd),
            ("fSneakAmbushTargetMod", 0x4020_0000),
            ("fSneakAmbushNonTargetMod", 0xbe80_0000),
        ];
        for (setting, (name, bits)) in THIRD_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(FRIEND_HIT_NON_COMBAT_ALLOWED.value_as_i32(), 0);
        assert_eq!(ALLY_HIT_COMBAT_ALLOWED.value_as_i32(), 1000);
        assert_eq!(ALLY_HIT_NON_COMBAT_ALLOWED.value_as_i32(), 3);
        assert_eq!(DISTANCE_TO_ATTACKED_TARGET.value_as_i32(), 384);
        assert_eq!(AI_ACQUIRE_OBJECT_DISTANCE.value_as_f32(), 4000.0);
        assert_eq!(AI_FIND_BED_CHAIRS_DISTANCE.value_as_f32(), 8000.0);
        assert_eq!(
            AI_SOCIAL_RADIUS_TO_TRIGGER_CONVERSATION_INTERIOR.value_as_f32(),
            500.0
        );
        assert_eq!(SNEAK_COMBAT_MOD.value_as_f32(), -0.4);
        assert_eq!(SNEAK_AMBUSH_TARGET_MOD.value_as_f32(), 2.5);
        assert_eq!(SNEAK_AMBUSH_NON_TARGET_MOD.value_as_f32(), -0.25);
    }

    #[test]
    fn register_inserts_each_third_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRD_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRD_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRD_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn fourth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iChanceFleeDialog", 0x0000_0019),
            ("fPickPocketActorSkillBase", 0x0000_0000),
            ("fPickPocketActorSkillMult", 0x3f80_0000),
            ("fPickPocketTargetSkillBase", 0x0000_0000),
            ("fPickPocketTargetSkillMult", 0xbf80_0000),
            ("fPickPocketAmountBase", 0x0000_0000),
            ("fPickPocketAmountMult", 0xc040_0000),
            ("fAIEnergyLevelBase", 0x0000_0000),
            ("fAIEngergyLevelMult", 0x3f80_0000),
            ("fAIMaxWanderTime", 0x42c8_0000),
            ("fAIIdleWaitTime", 0x3f80_0000),
            ("fPickPocketMinChance", 0x40a0_0000),
            ("fPickPocketMaxChance", 0x4296_0000),
            ("fPickNumBase", 0x3f80_0000),
            ("fPickNumMult", 0x3dcc_cccd),
            ("fPickSpring1", 0x40a0_0000),
            ("fPickSpring2", 0x4080_0000),
            ("fPickSpring3", 0x4040_0000),
            ("fPickSpring4", 0x4000_0000),
            ("fPickSpring5", 0x3f80_0000),
            ("fPickLevelBase", 0x0000_0000),
            ("fPickLevelMult", 0x0000_0000),
            ("fLockSkillMult", 0x3f80_0000),
            ("fLockLevelBase", 0x0000_0000),
            ("fLockLevelMult", 0xbf80_0000),
        ];
        for (setting, (name, bits)) in FOURTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(CHANCE_FLEE_DIALOG.value_as_i32(), 25);
        assert_eq!(PICK_POCKET_AMOUNT_MULT.value_as_f32(), -3.0);
        assert_eq!(AI_MAX_WANDER_TIME.value_as_f32(), 100.0);
        assert_eq!(PICK_POCKET_MAX_CHANCE.value_as_f32(), 75.0);
        assert_eq!(PICK_NUM_MULT.value_as_f32(), 0.1);
        assert_eq!(PICK_SPRING1.value_as_f32(), 5.0);
        assert_eq!(PICK_SPRING5.value_as_f32(), 1.0);
        assert_eq!(LOCK_LEVEL_MULT.value_as_f32(), -1.0);
    }

    #[test]
    fn register_inserts_each_fourth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FOURTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FOURTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FOURTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn fifth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fLockPickQualityBase", 0x3f80_0000),
            ("fLockPickQualityMult", 0x3ca3_d70a),
            ("fLockPickBreakBase", 0x3d4c_cccd),
            ("fLockPickBreakMult", 0xba83_126f),
            ("fLockTrapGoOffBase", 0x3ca3_d70a),
            ("fLockTrapGoOffMult", 0xbb03_126f),
            ("iAlertAgressionMin", 0x0000_0032),
            ("iCrimeAlarmRecDistance", 0x0000_2710),
            ("fCrimeAlarmRespMult", 0x3fd9_999a),
            ("iNumberGuardsCrimeResponse", 0x0000_0004),
            ("iNumberActorsInCombatPlayer", 0x0000_0014),
            ("iNumberActorsAllowedToFollowPlayer", 0x0000_0006),
            ("fAIMoveDistanceToRecalcFollowPath", 0x4396_0000),
            ("fAIPursueDistanceLineOfSight", 0x451c_4000),
            ("fAIEscortWaitDistanceExterior", 0x4000_0000),
            ("fAIEscortWaitDistanceInterior", 0x4400_0000),
            ("fAIEscortHysteresisWidth", 0x4248_0000),
            ("fAItalktosameNPCtimer", 0x42f0_0000),
            ("fAItalktoNPCtimer", 0x4270_0000),
            ("fAIMaxHeadTrackDistanceFromPC", 0x44fa_0000),
            ("fAIMaxHeadTrackDistance", 0x43c8_0000),
            ("fAIBestHeadTrackDistance", 0x43fa_0000),
            ("fAIInteriorHeadTrackMult", 0x3f00_0000),
            ("fAIMinGreetingDistance", 0x4316_0000),
            ("fAIMaxSmileDistance", 0x4348_0000),
        ];
        for (setting, (name, bits)) in FIFTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(ALERT_AGGRESSION_MIN.value_as_i32(), 50);
        assert_eq!(CRIME_ALARM_REC_DISTANCE.value_as_i32(), 10000);
        assert_eq!(NUMBER_GUARDS_CRIME_RESPONSE.value_as_i32(), 4);
        assert_eq!(NUMBER_ACTORS_IN_COMBAT_PLAYER.value_as_i32(), 20);
        assert_eq!(NUMBER_ACTORS_ALLOWED_TO_FOLLOW_PLAYER.value_as_i32(), 6);
        assert_eq!(LOCK_PICK_QUALITY_BASE.value_as_f32(), 1.0);
        assert_eq!(LOCK_PICK_BREAK_MULT.value_as_f32(), -0.001);
        assert_eq!(CRIME_ALARM_RESP_MULT.value_as_f32(), 1.7);
        assert_eq!(AI_PURSUE_DISTANCE_LINE_OF_SIGHT.value_as_f32(), 2500.0);
        assert_eq!(AI_ESCORT_WAIT_DISTANCE_INTERIOR.value_as_f32(), 512.0);
        assert_eq!(AI_INTERIOR_HEAD_TRACK_MULT.value_as_f32(), 0.5);
    }

    #[test]
    fn register_inserts_each_fifth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn sixth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fAIGreetingTimer", 0x41a0_0000),
            ("fAIDefaultSpeechMult", 0x3d4c_cccd),
            ("fAIHoldDefaultHeadTrackTimer", 0x4120_0000),
            ("fAIExteriorSpectatorDetection", 0x447a_0000),
            ("fAIExteriorSpectatorDistance", 0x43e1_0000),
            ("fAIInteriorSpectatorDetection", 0x4416_0000),
            ("fAIInteriorSpectatorDistance", 0x4348_0000),
            ("iAIDistanceRadiusMinLocation", 0x0000_0064),
            ("fAITrespassWarningTimer", 0x4120_0000),
            ("fAIAwareofPlayerTimer", 0x40a0_0000),
            ("fAIConversationExploreTime", 0x3e80_0000),
            ("fPowerAttackDelay", 0x3e99_999a),
            ("fVanityModeDelay", 0x3e80_0000),
            ("fVanityModeWheelInMult", 0x3d4c_cccd),
            ("fVanityModeWheelOutMult", 0x3dcc_cccd),
            ("fVanityModeWheelMin", 0x41f0_0000),
            ("fVanityModeWheelMax", 0x4416_0000),
            ("fVanityModeWheelDefault", 0x4270_0000),
            ("fVanityModeForceDefault", 0x4396_0000),
            ("fVanityModeWheelDeadMin", 0x4296_0000),
            ("fVanityModeXMult", 0x41f0_0000),
            ("fVanityModeYMult", 0x4120_0000),
            ("fVanityModeXBoxXMult", 0x4080_0000),
            ("fVanityModeAutoDelay", 0x41f0_0000),
            ("fVanityModeAutoXSpeed", 0x40e0_0000),
        ];
        for (setting, (name, bits)) in SIXTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(AI_DISTANCE_RADIUS_MIN_LOCATION.value_as_i32(), 100);
        assert_eq!(AI_GREETING_TIMER.value_as_f32(), 20.0);
        assert_eq!(AI_DEFAULT_SPEECH_MULT.value_as_f32(), 0.05);
        assert_eq!(AI_EXTERIOR_SPECTATOR_DETECTION.value_as_f32(), 1000.0);
        assert_eq!(AI_CONVERSATION_EXPLORE_TIME.value_as_f32(), 0.25);
        assert_eq!(POWER_ATTACK_DELAY.value_as_f32(), 0.3);
        assert_eq!(VANITY_MODE_WHEEL_MAX.value_as_f32(), 600.0);
        assert_eq!(VANITY_MODE_AUTO_X_SPEED.value_as_f32(), 7.0);
    }

    #[test]
    fn register_inserts_each_sixth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in SIXTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in SIXTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in SIXTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn seventh_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fVanityModeAutoYSpeed", 0x4000_0000),
            ("fVanityModeAutoYDegrees", 0x41b0_0000),
            ("sFirstPersonSkeleton", 0x00de_9180),
            ("fFirstPersonZoomMinMult", 0x3e80_0000),
            ("fFirstPersonZoomMaxMult", 0x40a0_0000),
            ("fFirstPersonHandFollowMult", 0x3f59_999a),
            ("fFirstPersonHandChaseSeconds", 0x4000_0000),
            ("fFirstPersonHandChaseSecondsAttack", 0x3d4c_cccd),
            ("fFirstPersonCameraMult", 0x3f80_0000),
            ("fChase3rdPersonVanityXYMult", 0x3f00_0000),
            ("fChase3rdPersonZUnitsPerSecond", 0x4396_0000),
            ("iInventoryMenuIdleDelay", 0x0000_000a),
            ("fCharacterDefaultTurningSpeed", 0x42b4_0000),
            ("fPCTurnAnimDeltaThreshold", 0x3e19_999a),
            ("fPCTurnAnimMinTime", 0x3dcc_cccd),
            ("fActorTurnAnimMinTime", 0x3e99_999a),
            ("iActorTurnDegree", 0x0000_0064),
            ("iActorKeepTurnDegree", 0x0000_000a),
            ("iActorTorsoMaxRotation", 0x0000_002d),
            ("fOverShoulderStartBlendDist", 0x0000_0000),
            ("fOverShoulderPosX", 0x4220_0000),
            ("fOverShoulderPosZ", 0xc120_0000),
            ("fOverShoulderRotMult", 0x3f19_999a),
            ("fOverShoulderOffsetPointZoomingX", 0x0000_0000),
            ("fOverShoulderOffsetPointZoomingY", 0x461c_4000),
        ];
        for (setting, (name, bits)) in SEVENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系、文字列ポインタ系)。
        assert_eq!(INVENTORY_MENU_IDLE_DELAY.value_as_i32(), 10);
        assert_eq!(ACTOR_TURN_DEGREE.value_as_i32(), 100);
        assert_eq!(ACTOR_TORSO_MAX_ROTATION.value_as_i32(), 45);
        assert_eq!(FIRST_PERSON_SKELETON.value_bits(), 0x00de_9180);
        assert_eq!(VANITY_MODE_AUTO_Y_SPEED.value_as_f32(), 2.0);
        assert_eq!(VANITY_MODE_AUTO_Y_DEGREES.value_as_f32(), 22.0);
        assert_eq!(FIRST_PERSON_HAND_FOLLOW_MULT.value_as_f32(), 0.85);
        assert_eq!(CHASE_3RD_PERSON_Z_UNITS_PER_SECOND.value_as_f32(), 300.0);
        assert_eq!(OVER_SHOULDER_POS_Z.value_as_f32(), -10.0);
        assert_eq!(OVER_SHOULDER_OFFSET_POINT_ZOOMING_Y.value_as_f32(), 10000.0);
    }

    #[test]
    fn register_inserts_each_seventh_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in SEVENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in SEVENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in SEVENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn eighth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fOverShoulderOffsetPointZoomingZ", 0xc120_0000),
            ("fOverShoulderOffsetPointX", 0x42c4_cccd),
            ("fOverShoulderOffsetPointY", 0x4180_0000),
            ("fOverShoulderOffsetPointZ", 0xc1c6_6666),
            ("fMountedMaxLookingDown", 0x4220_0000),
            ("fSittingMaxLookingDown", 0x4220_0000),
            ("iLowResponsiblityLevel", 0x0000_0024),
            ("iMediumResponsiblityLevel", 0x0000_0032),
            ("iHighResponsibility", 0x0000_005a),
            ("fDistanceExteriorReactCombat", 0x4416_0000),
            ("fDistanceInteriorReactCombat", 0x4396_0000),
            ("fFleeIsSafeTimer", 0x41f0_0000),
            ("fBowHoldTimer", 0x3f4c_cccd),
            ("fCombatRoundAmount", 0x4040_0000),
            ("iCurrentTargetBonus", 0x0000_0032),
            ("fRemoteCombatMissedAttack", 0x4080_0000),
            ("fDyingTimer", 0x4000_0000),
            ("fReEquipArmorTime", 0x3f80_0000),
            ("fPlayerDeathReloadTime", 0x40a0_0000),
            ("fPlayerWeaponReloadTimer", 0x3f00_0000),
            ("fPlayerPipBoyLightTimer", 0x3f4c_cccd),
            ("fObjectWeightPickupDetectionMult", 0x3f80_0000),
            ("fSpellCastingDetectionMod", 0x4120_0000),
            ("fSpellCastingDetectionHitActorMod", 0x4220_0000),
            ("fDetectionActionTimer", 0x3f99_999a),
        ];
        for (setting, (name, bits)) in EIGHTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(LOW_RESPONSIBLITY_LEVEL.value_as_i32(), 36);
        assert_eq!(MEDIUM_RESPONSIBLITY_LEVEL.value_as_i32(), 50);
        assert_eq!(HIGH_RESPONSIBILITY.value_as_i32(), 90);
        assert_eq!(CURRENT_TARGET_BONUS.value_as_i32(), 50);
        assert_eq!(OVER_SHOULDER_OFFSET_POINT_ZOOMING_Z.value_as_f32(), -10.0);
        assert_eq!(OVER_SHOULDER_OFFSET_POINT_X.value_as_f32(), 98.4);
        assert_eq!(OVER_SHOULDER_OFFSET_POINT_Z.value_as_f32(), -24.8);
        assert_eq!(DISTANCE_EXTERIOR_REACT_COMBAT.value_as_f32(), 600.0);
        assert_eq!(BOW_HOLD_TIMER.value_as_f32(), 0.8);
        assert_eq!(DETECTION_ACTION_TIMER.value_as_f32(), 1.2);
    }

    #[test]
    fn register_inserts_each_eighth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in EIGHTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in EIGHTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in EIGHTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn ninth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCheckDeadBodyTimer", 0x41a0_0000),
            ("fAIIdleAnimationDistance", 0x44fa_0000),
            ("fAIUseWeaponDistance", 0x459c_4000),
            ("iAINumberActorsComplexScene", 0x0000_0014),
            ("fShaderShadowUpdateDistance", 0x453b_8000),
            ("fSortActorDistanceListTimer", 0x4040_0000),
            ("iDispKaramMax", 0x0000_0014),
            ("iStealWarnings", 0x0000_0002),
            ("iPickPocketWarnings", 0x0000_0002),
            ("iGuardWarnings", 0x0000_0002),
            ("fWarningTimer", 0x40a0_0000),
            ("fTakeBackTimerSetting", 0x41a0_0000),
            ("iCoolDownTimerSetting", 0x0000_0003),
            ("fPerceptionMult", 0x43c8_0000),
            ("fGuardPackageAttackRadiusMult", 0x3e80_0000),
            ("fAmbushOverRideRadiusforPlayerDetection", 0x447a_0000),
            ("fSandBoxSearchRadius", 0x45bb_8000),
            ("fSandBoxExtraDialogueRange", 0x43c0_0000),
            ("iSandBoxPreventRepeatedActionTime", 0x0000_001e),
            ("iMinSandboxRescanSeconds", 0x0000_0003),
            ("iMaxSandboxRescanSeconds", 0x0000_0006),
            ("fSandboxSleepStartMin", 0x4198_0000),
            ("fSandboxSleepStartMax", 0x3f80_0000),
            ("fSandboxSleepDurationMin", 0x40c0_0000),
            ("fSandboxSleepDurationMax", 0x4120_0000),
        ];
        for (setting, (name, bits)) in NINTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(AI_NUMBER_ACTORS_COMPLEX_SCENE.value_as_i32(), 20);
        assert_eq!(DISP_KARAM_MAX.value_as_i32(), 20);
        assert_eq!(STEAL_WARNINGS.value_as_i32(), 2);
        assert_eq!(COOL_DOWN_TIMER_SETTING.value_as_i32(), 3);
        assert_eq!(SAND_BOX_PREVENT_REPEATED_ACTION_TIME.value_as_i32(), 30);
        assert_eq!(MAX_SANDBOX_RESCAN_SECONDS.value_as_i32(), 6);
        assert_eq!(CHECK_DEAD_BODY_TIMER.value_as_f32(), 20.0);
        assert_eq!(AI_USE_WEAPON_DISTANCE.value_as_f32(), 5000.0);
        assert_eq!(GUARD_PACKAGE_ATTACK_RADIUS_MULT.value_as_f32(), 0.25);
        assert_eq!(AMBUSH_OVER_RIDE_RADIUS_FOR_PLAYER_DETECTION.value_as_f32(), 1000.0);
        assert_eq!(SAND_BOX_SEARCH_RADIUS.value_as_f32(), 6000.0);
        assert_eq!(SANDBOX_SLEEP_START_MIN.value_as_f32(), 19.0);
    }

    #[test]
    fn register_inserts_each_ninth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in NINTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in NINTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in NINTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn tenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fSandboxBreakfastMin", 0x40c0_0000),
            ("fSandboxBreakfastMax", 0x4110_0000),
            ("fSandboxLunchMin", 0x4130_0000),
            ("fSandboxLunchMax", 0x4160_0000),
            ("fSandboxDinnerMin", 0x4188_0000),
            ("fSandboxDinnerMax", 0x41a0_0000),
            ("fSandboxMealDurationMin", 0x3f00_0000),
            ("fSandboxMealDurationMax", 0x4000_0000),
            ("fSandboxDurationBase", 0x4120_0000),
            ("fSandboxDurationMultFurniture", 0x4000_0000),
            ("fSandboxDurationMultIdleMarker", 0x3f80_0000),
            ("fSandboxDurationMultEating", 0x3f40_0000),
            ("fSandboxDurationMultWandering", 0x3f00_0000),
            ("fSandboxEnergyMult", 0x3d4c_cccd),
            ("fSandboxEnergyMultFurniture", 0xbdcc_cccd),
            ("fSandboxEnergyMultIdleMarker", 0x3d4c_cccd),
            ("fSandboxEnergyMultEating", 0xbd4c_cccd),
            ("fSandboxEnergyMultWandering", 0x3e4c_cccd),
            ("fSandboxDurationRangeMult", 0x3e80_0000),
            ("fRadiationResistanceAvoidLevel", 0x4120_0000),
            ("iSkillPointsTagSkillMult", 0x0000_0001),
            ("fKarmaModKillingEvilActor", 0x3f80_0000),
            ("fKarmaModMurderingNonEvilNPC", 0xc2c8_0000),
            ("fKarmaModMurderingNonEvilCreature", 0xc1c8_0000),
            ("fKarmaModStealing", 0xc0a0_0000),
        ];
        for (setting, (name, bits)) in TENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(SKILL_POINTS_TAG_SKILL_MULT.value_as_i32(), 1);
        assert_eq!(SANDBOX_BREAKFAST_MIN.value_as_f32(), 6.0);
        assert_eq!(SANDBOX_DINNER_MAX.value_as_f32(), 20.0);
        assert_eq!(SANDBOX_DURATION_MULT_EATING.value_as_f32(), 0.75);
        assert_eq!(SANDBOX_ENERGY_MULT.value_as_f32(), 0.05);
        assert_eq!(SANDBOX_ENERGY_MULT_FURNITURE.value_as_f32(), -0.1);
        assert_eq!(SANDBOX_DURATION_RANGE_MULT.value_as_f32(), 0.25);
        assert_eq!(KARMA_MOD_MURDERING_NON_EVIL_NPC.value_as_f32(), -100.0);
        assert_eq!(KARMA_MOD_MURDERING_NON_EVIL_CREATURE.value_as_f32(), -25.0);
        assert_eq!(KARMA_MOD_STEALING.value_as_f32(), -5.0);
    }

    #[test]
    fn register_inserts_each_tenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn eleventh_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iKarmaMin", 0xffff_fc18),
            ("iKarmaMax", 0x0000_03e8),
            ("fFollowWalkMaxSpeedupMultiplier", 0x3fc0_0000),
            ("fFollowWalkMinSlowdownMultiplier", 0x3f40_0000),
            ("fFollowRunMaxSpeedupMultiplier", 0x3fa0_0000),
            ("fFollowRunMinSlowdownMultiplier", 0x3f66_6666),
            ("fFollowSlowdownZoneWidth", 0x4316_0000),
            ("fFollowStopZoneMinMult", 0x3f00_0000),
            ("fFollowWalkZoneMult", 0x3f80_0000),
            ("fFollowMatchSpeedZoneWidth", 0x4300_0000),
            ("fFollowExtraCatchUpSpeedMult", 0x3e4c_cccd),
            ("fFollowSpaceBetweenFollowers", 0x42c8_0000),
            ("fRadiationAvoidThreshold", 0x4248_0000),
            ("fDetectionLargeActorThreshold", 0x4307_0000),
            ("fDetectionLargeActorSizeMult", 0x3f80_0000),
            ("fAVDHealthEnduranceMult", 0x40a0_0000),
            ("fAVDHealthEnduranceOffset", 0xbf80_0000),
            ("fAVDHealthLevelMult", 0x41a0_0000),
            ("fAVDNPCHealthEnduranceMult", 0x40a0_0000),
            ("fAVDNPCHealthEnduranceOffset", 0xbf80_0000),
            ("fAVDNPCHealthLevelMult", 0x41a0_0000),
            ("fAVDActionPointsMult", 0x4000_0000),
            ("fAVDActionPointsBase", 0x4282_0000),
            ("fAVDCarryWeightMult", 0x41c8_0000),
            ("fAVDCarryWeightsBase", 0x4316_0000),
        ];
        for (setting, (name, bits)) in ELEVENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (int 系と float 系)。
        assert_eq!(KARMA_MIN.value_as_i32(), -1000);
        assert_eq!(KARMA_MAX.value_as_i32(), 1000);
        assert_eq!(FOLLOW_WALK_MAX_SPEEDUP_MULTIPLIER.value_as_f32(), 1.5);
        assert_eq!(FOLLOW_WALK_MIN_SLOWDOWN_MULTIPLIER.value_as_f32(), 0.75);
        assert_eq!(FOLLOW_RUN_MAX_SPEEDUP_MULTIPLIER.value_as_f32(), 1.25);
        assert_eq!(FOLLOW_SLOWDOWN_ZONE_WIDTH.value_as_f32(), 150.0);
        assert_eq!(FOLLOW_MATCH_SPEED_ZONE_WIDTH.value_as_f32(), 128.0);
        assert_eq!(FOLLOW_EXTRA_CATCH_UP_SPEED_MULT.value_as_f32(), 0.2);
        assert_eq!(DETECTION_LARGE_ACTOR_THRESHOLD.value_as_f32(), 135.0);
        assert_eq!(AVD_HEALTH_ENDURANCE_OFFSET.value_as_f32(), -1.0);
        assert_eq!(AVD_ACTION_POINTS_BASE.value_as_f32(), 65.0);
        assert_eq!(AVD_CARRY_WEIGHT_MULT.value_as_f32(), 25.0);
    }

    #[test]
    fn register_inserts_each_eleventh_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in ELEVENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in ELEVENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in ELEVENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twelfth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fAVDDefaultBodyPartCondition", 0x42c8_0000),
            ("fAVDHealRateEndurance6Bonus", 0x3f80_0000),
            ("fAVDHealRateEndurance7Bonus", 0x3f80_0000),
            ("fAVDHealRateEndurance8Bonus", 0x3f80_0000),
            ("fAVDHealRateEndurance9Bonus", 0x4000_0000),
            ("fAVDHealRateEndurance10Bonus", 0x4000_0000),
            ("fAVDCritLuckBase", 0x0000_0000),
            ("fAVDCritLuckMult", 0x3f80_0000),
            ("fAVDMeleeDamageStrengthOffset", 0xc0c0_0000),
            ("fAVDMeleeDamageStrengthMult", 0x3f80_0000),
            ("fAVDSkillLuckBonusMult", 0x3f00_0000),
            ("fAVDSkillBarterBase", 0x4040_0000),
            ("fAVDSkillBigGunsBase", 0x0000_0000),
            ("fAVDSkillEnergyWeaponsBase", 0x0000_0000),
            ("fAVDSkillExplosivesBase", 0x4040_0000),
            ("fAVDSkillLockpickBase", 0x4040_0000),
            ("fAVDSkillMedicineBase", 0x4080_0000),
            ("fAVDSkillMeleeWeaponsBase", 0x4140_0000),
            ("fAVDSkillRepairBase", 0x4040_0000),
            ("fAVDSkillScienceBase", 0x4080_0000),
            ("fAVDSkillSmallGunsBase", 0x40e0_0000),
            ("fAVDSkillSneakBase", 0x4080_0000),
            ("fAVDSkillSpeechBase", 0x4080_0000),
            ("fAVDSkillUnarmedBase", 0x4170_0000),
            ("fAVDSkillPrimaryBonusMult", 0x4000_0000),
        ];
        for (setting, (name, bits)) in TWELFTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (float 系)。
        assert_eq!(AVD_DEFAULT_BODY_PART_CONDITION.value_as_f32(), 100.0);
        assert_eq!(AVD_HEAL_RATE_ENDURANCE_6_BONUS.value_as_f32(), 1.0);
        assert_eq!(AVD_HEAL_RATE_ENDURANCE_9_BONUS.value_as_f32(), 2.0);
        assert_eq!(AVD_HEAL_RATE_ENDURANCE_10_BONUS.value_as_f32(), 2.0);
        assert_eq!(AVD_CRIT_LUCK_BASE.value_as_f32(), 0.0);
        assert_eq!(AVD_MELEE_DAMAGE_STRENGTH_OFFSET.value_as_f32(), -6.0);
        assert_eq!(AVD_SKILL_LUCK_BONUS_MULT.value_as_f32(), 0.5);
        assert_eq!(AVD_SKILL_BARTER_BASE.value_as_f32(), 3.0);
        assert_eq!(AVD_SKILL_MELEE_WEAPONS_BASE.value_as_f32(), 12.0);
        assert_eq!(AVD_SKILL_SMALL_GUNS_BASE.value_as_f32(), 7.0);
        assert_eq!(AVD_SKILL_UNARMED_BASE.value_as_f32(), 15.0);
        assert_eq!(AVD_SKILL_PRIMARY_BONUS_MULT.value_as_f32(), 2.0);
    }

    #[test]
    fn register_inserts_each_twelfth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWELFTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWELFTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWELFTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn thirteenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fAVDTagSkillBonus", 0x4120_0000),
            ("fAVDPoisonResistEnduranceMult", 0x40a0_0000),
            ("fAVDPoisonResistEnduranceOffset", 0xbf80_0000),
            ("fAVDRadResistEnduranceMult", 0x4000_0000),
            ("fAVDRadResistEnduranceOffset", 0xbf80_0000),
            ("fAVDUnarmedDamageMult", 0x3e19_999a),
            ("fAVDUnarmedDamageBase", 0x4000_0000),
            ("fAIMeleeWeaponMult", 0x4000_0000),
            ("fAIMeleeArmorMult", 0x3f80_0000),
            ("fAIMeleeHandMult", 0x3fa6_6666),
            ("fAIRangedWeaponMult", 0x40a0_0000),
            ("fAIMagicSpellMult", 0x4040_0000),
            ("fAIRangMagicSpellMult", 0x40a0_0000),
            ("fAIFleeHealthMult", 0x41a0_0000),
            ("fAIFleeConfBase", 0x4220_0000),
            ("fAIFleeConfMult", 0xbf00_0000),
            ("iAIFleeMaxHitCount", 0x0000_0003),
            ("fAIFleeSuccessTimeout", 0x42f0_0000),
            ("fAIDodgeFavorLeftRightMult", 0x4000_0000),
            ("fAIDodgeDecisionBase", 0x4120_0000),
            ("fAIDodgeWalkChance", 0x4296_0000),
            ("fAIDodgeVerticalRangedAttackMult", 0x3dcc_cccd),
            ("fDetectionEventExpireTime", 0x4120_0000),
            ("fAIFaceTargetAnimationAngle", 0x420c_0000),
            ("fPlayerTargetCombatDistance", 0x453b_8000),
        ];
        for (setting, (name, bits)) in THIRTEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (float 系と int 系)。
        assert_eq!(AVD_TAG_SKILL_BONUS.value_as_f32(), 10.0);
        assert_eq!(AVD_POISON_RESIST_ENDURANCE_MULT.value_as_f32(), 5.0);
        assert_eq!(AVD_POISON_RESIST_ENDURANCE_OFFSET.value_as_f32(), -1.0);
        assert_eq!(AVD_RAD_RESIST_ENDURANCE_MULT.value_as_f32(), 2.0);
        assert_eq!(AVD_UNARMED_DAMAGE_MULT.value_as_f32(), 0.15);
        assert_eq!(AI_MELEE_ARMOR_MULT.value_as_f32(), 1.0);
        assert_eq!(AI_MELEE_HAND_MULT.value_as_f32(), 1.3);
        assert_eq!(AI_MAGIC_SPELL_MULT.value_as_f32(), 3.0);
        assert_eq!(AI_FLEE_HEALTH_MULT.value_as_f32(), 20.0);
        assert_eq!(AI_FLEE_CONF_BASE.value_as_f32(), 40.0);
        assert_eq!(AI_FLEE_CONF_MULT.value_as_f32(), -0.5);
        assert_eq!(AI_FLEE_MAX_HIT_COUNT.value_as_i32(), 3);
        assert_eq!(AI_FLEE_SUCCESS_TIMEOUT.value_as_f32(), 120.0);
        assert_eq!(AI_DODGE_WALK_CHANCE.value_as_f32(), 75.0);
        assert_eq!(AI_DODGE_VERTICAL_RANGED_ATTACK_MULT.value_as_f32(), 0.1);
        assert_eq!(AI_FACE_TARGET_ANIMATION_ANGLE.value_as_f32(), 35.0);
        assert_eq!(PLAYER_TARGET_COMBAT_DISTANCE.value_as_f32(), 3000.0);
    }

    #[test]
    fn register_inserts_each_thirteenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn fourteenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iCombatTargetPlayerSoftCap", 0x0000_000f),
            ("fCombatSplashDamageMinRadius", 0x4248_0000),
            ("fCombatSplashDamageMinDamage", 0x41a0_0000),
            ("fCombatSplashDamageMaxSpeed", 0x453b_8000),
            ("iAvoidHurtingNonTargetsResponsibility", 0x0000_0032),
            ("fDangerousProjectileExplosionDamage", 0x40a0_0000),
            ("fDangerousProjectileExplosionRadius", 0x41f0_0000),
            ("fDangerousObjectExplosionDamage", 0x41c8_0000),
            ("fDangerousObjectExplosionRadius", 0x42c8_0000),
            ("fCombatAvoidThreatsChance", 0x3f00_0000),
            ("fExplosiveProjectileBlockedWaitTime", 0x4020_0000),
            ("fExplosiveProjectileBlockedResetTime", 0x40a0_0000),
            ("fCombatFindBetterWeaponTime", 0x40a0_0000),
            ("fCombatDisarmedFindBetterWeaponTime", 0x4020_0000),
            ("fCombatDisarmedFindBetterWeaponInitialTime", 0x3f80_0000),
            ("fPickupWeaponMinDPSImprovementPercent", 0x3f00_0000),
            ("fPickupWeaponUnarmedDistanceMin", 0x4380_0000),
            ("fPickupWeaponUnarmedDistanceMax", 0x4500_0000),
            ("fPickupWeaponMeleeDistanceMin", 0x4380_0000),
            ("fPickupWeaponMeleeDistanceMax", 0x4480_0000),
            ("fPickupWeaponRangedDistanceMin", 0x4400_0000),
            ("fPickupWeaponRangedDistanceMax", 0x4500_0000),
            ("fDisarmedPickupWeaponDistanceMult", 0x4000_0000),
            ("fPickupWeaponTargetUnreachableDistanceMult", 0x4080_0000),
            ("fPickupWeaponRangedMeleeDPSRatioThreshold", 0x3f00_0000),
        ];
        for (setting, (name, bits)) in FOURTEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (float 系と int 系)。
        assert_eq!(COMBAT_TARGET_PLAYER_SOFT_CAP.value_as_i32(), 15);
        assert_eq!(COMBAT_SPLASH_DAMAGE_MIN_RADIUS.value_as_f32(), 50.0);
        assert_eq!(COMBAT_SPLASH_DAMAGE_MIN_DAMAGE.value_as_f32(), 20.0);
        assert_eq!(COMBAT_SPLASH_DAMAGE_MAX_SPEED.value_as_f32(), 3000.0);
        assert_eq!(AVOID_HURTING_NON_TARGETS_RESPONSIBILITY.value_as_i32(), 50);
        assert_eq!(DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE.value_as_f32(), 5.0);
        assert_eq!(DANGEROUS_PROJECTILE_EXPLOSION_RADIUS.value_as_f32(), 30.0);
        assert_eq!(DANGEROUS_OBJECT_EXPLOSION_DAMAGE.value_as_f32(), 25.0);
        assert_eq!(DANGEROUS_OBJECT_EXPLOSION_RADIUS.value_as_f32(), 100.0);
        assert_eq!(COMBAT_AVOID_THREATS_CHANCE.value_as_f32(), 0.5);
        assert_eq!(EXPLOSIVE_PROJECTILE_BLOCKED_WAIT_TIME.value_as_f32(), 2.5);
        assert_eq!(COMBAT_DISARMED_FIND_BETTER_WEAPON_INITIAL_TIME.value_as_f32(), 1.0);
        assert_eq!(PICKUP_WEAPON_UNARMED_DISTANCE_MIN.value_as_f32(), 256.0);
        assert_eq!(PICKUP_WEAPON_UNARMED_DISTANCE_MAX.value_as_f32(), 2048.0);
        assert_eq!(PICKUP_WEAPON_MELEE_DISTANCE_MAX.value_as_f32(), 1024.0);
        assert_eq!(PICKUP_WEAPON_RANGED_DISTANCE_MIN.value_as_f32(), 512.0);
        assert_eq!(DISARMED_PICKUP_WEAPON_DISTANCE_MULT.value_as_f32(), 2.0);
        assert_eq!(PICKUP_WEAPON_TARGET_UNREACHABLE_DISTANCE_MULT.value_as_f32(), 4.0);
    }

    #[test]
    fn register_inserts_each_fourteenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FOURTEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FOURTEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FOURTEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn fifteenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPickupWeaponDistanceMinMaxDPSMult", 0x40a0_0000),
            ("fPickupWeaponMeleeWeaponDPSMult", 0x3f00_0000),
            ("fPickupItemDistanceFudge", 0x4200_0000),
            ("fGrenadeHighArcSpeedPercentage", 0x3f2b_851f),
            ("fCoverEvaluationLastSeenExpireTime", 0x40a0_0000),
            ("fCoverFiredProjectileExpireTime", 0x40a0_0000),
            ("fCoverWaitReloadClipPercent", 0x3ea8_f5c3),
            ("fCoverFiringReloadClipPercent", 0x3e80_0000),
            ("fEmbeddedWeaponSwitchChance", 0x3f00_0000),
            ("fEmbeddedWeaponSwitchTime", 0x40a0_0000),
            ("fMovementTargetAvoidRadiusMult", 0x3fa0_0000),
            ("fMovementTargetAvoidRadius", 0x4400_0000),
            ("fMovementTargetAvoidCost", 0x41c8_0000),
            ("fMovementNearTargetAvoidRadius", 0x4280_0000),
            ("fMovementNearTargetAvoidCost", 0x41c8_0000),
            ("fCombatIronSightsDistance", 0x4400_0000),
            ("fCombatIronSightsRangeMult", 0x40a0_0000),
            ("fTargetMovedRepathLength", 0x4280_0000),
            ("fTargetMovedCoveredMoveRepathLength", 0x4380_0000),
            ("fTargetMovedRepathLengthLow", 0x4500_0000),
            ("iBallisticProjectilePathPickSegments", 0x0000_0004),
            ("fGrenadeThrowHitFractionThreshold", 0x3f4c_cccd),
            ("fNPCMaxGunWobbleAngle", 0x40a0_0000),
            ("fMeleeMovementRestrictionsUpdateTime", 0x3f80_0000),
            ("fAutomaticWeaponBurstFireTime", 0x3f80_0000),
        ];
        for (setting, (name, bits)) in FIFTEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (float 系と int 系)。
        assert_eq!(PICKUP_WEAPON_DISTANCE_MIN_MAX_DPS_MULT.value_as_f32(), 5.0);
        assert_eq!(PICKUP_WEAPON_MELEE_WEAPON_DPS_MULT.value_as_f32(), 0.5);
        assert_eq!(PICKUP_ITEM_DISTANCE_FUDGE.value_as_f32(), 32.0);
        assert_eq!(GRENADE_HIGH_ARC_SPEED_PERCENTAGE.value_as_f32(), 0.67);
        assert_eq!(COVER_WAIT_RELOAD_CLIP_PERCENT.value_as_f32(), 0.33);
        assert_eq!(COVER_FIRING_RELOAD_CLIP_PERCENT.value_as_f32(), 0.25);
        assert_eq!(MOVEMENT_TARGET_AVOID_RADIUS_MULT.value_as_f32(), 1.25);
        assert_eq!(MOVEMENT_TARGET_AVOID_RADIUS.value_as_f32(), 512.0);
        assert_eq!(MOVEMENT_TARGET_AVOID_COST.value_as_f32(), 25.0);
        assert_eq!(MOVEMENT_NEAR_TARGET_AVOID_RADIUS.value_as_f32(), 64.0);
        assert_eq!(TARGET_MOVED_COVERED_MOVE_REPATH_LENGTH.value_as_f32(), 256.0);
        assert_eq!(TARGET_MOVED_REPATH_LENGTH_LOW.value_as_f32(), 2048.0);
        assert_eq!(BALLISTIC_PROJECTILE_PATH_PICK_SEGMENTS.value_as_i32(), 4);
        assert_eq!(GRENADE_THROW_HIT_FRACTION_THRESHOLD.value_as_f32(), 0.8);
        assert_eq!(MELEE_MOVEMENT_RESTRICTIONS_UPDATE_TIME.value_as_f32(), 1.0);
    }

    #[test]
    fn register_inserts_each_fifteenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn sixteenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fAutomaticWeaponBurstCooldownTime", 0x3f80_0000),
            ("fCombatAbsoluteMaxRangeMult", 0x3fc0_0000),
            ("fCombatCurrentWeaponAbsoluteMaxRangeMult", 0x3fc0_0000),
            ("fCombatProjectileMaxRangeOptimalMult", 0x3f59_999a),
            ("fCombatCoverMaxRangeMult", 0x3fc0_0000),
            ("fCombatMissileStickDepth", 0x4120_0000),
            ("fCombatMissileImpaleDepth", 0x4140_0000),
            ("fCombatPathingLookAheadDelta", 0x3f00_0000),
            ("fCoveredAdvanceMinAdvanceDistanceMin", 0x4380_0000),
            ("fCoveredAdvanceMinAdvanceDistanceMax", 0x4400_0000),
            ("fCombatGroupFleeingTargetLostRemoveTime", 0x41f0_0000),
            ("fCombatGroupFleeingTargetLostRemoveDistanceTime", 0x4170_0000),
            ("fCombatGroupFleeingTargetLostRemoveDistance", 0x4540_0000),
            ("fCombatTargetLostRemoveTime", 0x41f0_0000),
            ("fCombatTargetLostRemoveDistanceTime", 0x4270_0000),
            ("fCombatTargetLostRemoveDistance", 0x4580_0000),
            ("iCombatTargetLostRemoveSearchCount", 0x0000_0002),
            ("fCombatSearchTargetHiddenRemoveTime", 0x4120_0000),
            ("fCombatSearchTargetHiddenMaxTime", 0x41a0_0000),
            ("fCombatLOSBufferTime", 0x40a0_0000),
            ("fCombatDetectionBufferTime", 0x4120_0000),
            ("fCombatDetectionLostTime", 0x4170_0000),
            ("fCombatFollowSneakFollowRadius", 0x4400_0000),
            ("fCombatFollowRadiusMult", 0x4040_0000),
            ("fCombatFollowRadiusMin", 0x4400_0000),
        ];
        for (setting, (name, bits)) in SIXTEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        // 値スロットの読み分け (float 系と int 系)。
        assert_eq!(AUTOMATIC_WEAPON_BURST_COOLDOWN_TIME.value_as_f32(), 1.0);
        assert_eq!(COMBAT_ABSOLUTE_MAX_RANGE_MULT.value_as_f32(), 1.5);
        assert_eq!(COMBAT_PROJECTILE_MAX_RANGE_OPTIMAL_MULT.value_as_f32(), 0.85);
        assert_eq!(COMBAT_MISSILE_STICK_DEPTH.value_as_f32(), 10.0);
        assert_eq!(COMBAT_MISSILE_IMPALE_DEPTH.value_as_f32(), 12.0);
        assert_eq!(COMBAT_PATHING_LOOK_AHEAD_DELTA.value_as_f32(), 0.5);
        assert_eq!(COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MIN.value_as_f32(), 256.0);
        assert_eq!(COVERED_ADVANCE_MIN_ADVANCE_DISTANCE_MAX.value_as_f32(), 512.0);
        assert_eq!(COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_TIME.value_as_f32(), 30.0);
        assert_eq!(COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE_TIME.value_as_f32(), 15.0);
        assert_eq!(COMBAT_GROUP_FLEEING_TARGET_LOST_REMOVE_DISTANCE.value_as_f32(), 3072.0);
        assert_eq!(COMBAT_TARGET_LOST_REMOVE_DISTANCE_TIME.value_as_f32(), 60.0);
        assert_eq!(COMBAT_TARGET_LOST_REMOVE_DISTANCE.value_as_f32(), 4096.0);
        assert_eq!(COMBAT_TARGET_LOST_REMOVE_SEARCH_COUNT.value_as_i32(), 2);
        assert_eq!(COMBAT_SEARCH_TARGET_HIDDEN_MAX_TIME.value_as_f32(), 20.0);
        assert_eq!(COMBAT_LOS_BUFFER_TIME.value_as_f32(), 5.0);
        assert_eq!(COMBAT_FOLLOW_RADIUS_MULT.value_as_f32(), 3.0);
    }

    #[test]
    fn register_inserts_each_sixteenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in SIXTEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in SIXTEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in SIXTEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn seventeenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCombatFollowRadiusBase", 0x4400_0000),
            ("fCombatTeammateFollowRadiusMult", 0x4040_0000),
            ("fCombatTeammateFollowRadiusMin", 0x4400_0000),
            ("fCombatTeammateFollowRadiusBase", 0x4400_0000),
            ("fCombatGuardRadiusMult", 0x3fc0_0000),
            ("fCombatGuardRadiusMin", 0x43c0_0000),
            ("fCombatLocationTargetRadiusMin", 0x4120_0000),
            ("fCombatGuardFollowBufferDistance", 0x43c0_0000),
            ("fCombatItemRestoreTimer", 0x41f0_0000),
            ("fCombatItemBuffTimer", 0x4234_0000),
            ("fCombatInventoryUpdateTimer", 0x40a0_0000),
            ("fCombatFiringArcStationaryTurnMult", 0x3f40_0000),
            ("fCombatRadiusMinMult", 0x3f66_6666),
            ("fCombatMoveToActorBufferDistance", 0x4280_0000),
            ("fCombatHideFailedTargetDistance", 0x43c0_0000),
            ("fCombatFleeWaitTime", 0x4270_0000),
            ("fCombatFleeMinAllyDistance", 0x44c0_0000),
            ("fCombatFleeMaxAllyDistance", 0x4580_0000),
            ("fCombatFleeMaxDoorDistance", 0x4480_0000),
            ("fCombatFleeMinCoverDistance", 0x44c0_0000),
            ("fCombatFleeMaxCoverDistance", 0x4540_0000),
            ("fCombatFleeNormalDistance", 0x4500_0000),
            ("fCombatFleeBoostConfidenceTargetRadius", 0x4400_0000),
            ("fCombatFleeTargetAvoidRadius", 0x4500_0000),
            ("fCombatFleeTargetGatherRadius", 0x4540_0000),
        ];
        for (setting, (name, bits)) in SEVENTEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(COMBAT_FOLLOW_RADIUS_BASE.value_as_f32(), 512.0);
        assert_eq!(COMBAT_TEAMMATE_FOLLOW_RADIUS_MULT.value_as_f32(), 3.0);
        assert_eq!(COMBAT_GUARD_RADIUS_MULT.value_as_f32(), 1.5);
        assert_eq!(COMBAT_GUARD_RADIUS_MIN.value_as_f32(), 384.0);
        assert_eq!(COMBAT_LOCATION_TARGET_RADIUS_MIN.value_as_f32(), 10.0);
        assert_eq!(COMBAT_ITEM_RESTORE_TIMER.value_as_f32(), 30.0);
        assert_eq!(COMBAT_ITEM_BUFF_TIMER.value_as_f32(), 45.0);
        assert_eq!(COMBAT_INVENTORY_UPDATE_TIMER.value_as_f32(), 5.0);
        assert_eq!(COMBAT_FIRING_ARC_STATIONARY_TURN_MULT.value_as_f32(), 0.75);
        assert_eq!(COMBAT_RADIUS_MIN_MULT.value_as_f32(), 0.9);
        assert_eq!(COMBAT_MOVE_TO_ACTOR_BUFFER_DISTANCE.value_as_f32(), 64.0);
        assert_eq!(COMBAT_FLEE_WAIT_TIME.value_as_f32(), 60.0);
        assert_eq!(COMBAT_FLEE_MIN_ALLY_DISTANCE.value_as_f32(), 1536.0);
        assert_eq!(COMBAT_FLEE_MAX_ALLY_DISTANCE.value_as_f32(), 4096.0);
        assert_eq!(COMBAT_FLEE_MAX_DOOR_DISTANCE.value_as_f32(), 1024.0);
        assert_eq!(COMBAT_FLEE_MAX_COVER_DISTANCE.value_as_f32(), 3072.0);
        assert_eq!(COMBAT_FLEE_NORMAL_DISTANCE.value_as_f32(), 2048.0);
    }

    #[test]
    fn register_inserts_each_seventeenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in SEVENTEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in SEVENTEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in SEVENTEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn eighteenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCombatFleeTargetAvoidCost", 0x40a0_0000),
            ("fCombatFleeLastDoorRestrictTime", 0x41f0_0000),
            ("fCombatFleeUseDoorRestrictTime", 0x4170_0000),
            ("fCombatFleeInitialDoorRestrictChance", 0x3f40_0000),
            ("fCombatFleeDoorTargetCheckDistance", 0x4300_0000),
            ("fCombatSearchUpdateTime", 0x3f80_0000),
            ("fCombatSearchAreaUpdateTime", 0x40a0_0000),
            ("fCombatSearchSightRadius", 0x44c0_0000),
            ("fCombatSearchExteriorMinRadius", 0x4480_0000),
            ("fCombatSearchExteriorMediumRadius", 0x4500_0000),
            ("fCombatSearchExteriorMaxRadius", 0x4580_0000),
            ("fCombatSearchInteriorMinRadius", 0x4400_0000),
            ("fCombatSearchInteriorMediumRadius", 0x4480_0000),
            ("fCombatSearchInteriorMaxRadius", 0x4500_0000),
            ("fCombatSearchBufferDistance", 0x4380_0000),
            ("fCombatSearchLocationRemoveDistance", 0x4380_0000),
            ("iCombatSearchMaxSearchDoorFailure", 0x0000_0005),
            ("fCombatSearchLookTime", 0x3f80_0000),
            ("fCombatSearchCheckDestinationMaxDistance", 0x4400_0000),
            ("fCombatSearchCheckDestinationMidDistance", 0x43c0_0000),
            ("fCombatSearchCheckDestinationMinDistance", 0x4380_0000),
            ("fCombatSearchCheckDestinationTime", 0x3f80_0000),
            ("fCombatSearchCheckInvestigateMaxDistance", 0x4400_0000),
            ("fCombatSearchCheckInvestigateTime", 0x3f80_0000),
            ("fCombatSearchCheckInvestigateInitialTime", 0x4000_0000),
        ];
        for (setting, (name, bits)) in EIGHTEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(COMBAT_FLEE_TARGET_AVOID_COST.value_as_f32(), 5.0);
        assert_eq!(COMBAT_FLEE_LAST_DOOR_RESTRICT_TIME.value_as_f32(), 30.0);
        assert_eq!(COMBAT_FLEE_USE_DOOR_RESTRICT_TIME.value_as_f32(), 15.0);
        assert_eq!(COMBAT_FLEE_INITIAL_DOOR_RESTRICT_CHANCE.value_as_f32(), 0.75);
        assert_eq!(COMBAT_FLEE_DOOR_TARGET_CHECK_DISTANCE.value_as_f32(), 128.0);
        assert_eq!(COMBAT_SEARCH_UPDATE_TIME.value_as_f32(), 1.0);
        assert_eq!(COMBAT_SEARCH_AREA_UPDATE_TIME.value_as_f32(), 5.0);
        assert_eq!(COMBAT_SEARCH_SIGHT_RADIUS.value_as_f32(), 1536.0);
        assert_eq!(COMBAT_SEARCH_EXTERIOR_MIN_RADIUS.value_as_f32(), 1024.0);
        assert_eq!(COMBAT_SEARCH_EXTERIOR_MEDIUM_RADIUS.value_as_f32(), 2048.0);
        assert_eq!(COMBAT_SEARCH_EXTERIOR_MAX_RADIUS.value_as_f32(), 4096.0);
        assert_eq!(COMBAT_SEARCH_INTERIOR_MIN_RADIUS.value_as_f32(), 512.0);
        assert_eq!(COMBAT_SEARCH_BUFFER_DISTANCE.value_as_f32(), 256.0);
        assert_eq!(COMBAT_SEARCH_MAX_SEARCH_DOOR_FAILURE.value_as_i32(), 5);
        assert_eq!(COMBAT_SEARCH_LOOK_TIME.value_as_f32(), 1.0);
        assert_eq!(COMBAT_SEARCH_CHECK_DESTINATION_MAX_DISTANCE.value_as_f32(), 512.0);
        assert_eq!(COMBAT_SEARCH_CHECK_DESTINATION_MID_DISTANCE.value_as_f32(), 384.0);
        assert_eq!(COMBAT_SEARCH_CHECK_DESTINATION_TIME.value_as_f32(), 1.0);
        assert_eq!(COMBAT_SEARCH_CHECK_INVESTIGATE_INITIAL_TIME.value_as_f32(), 2.0);
    }

    #[test]
    fn register_inserts_each_eighteenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in EIGHTEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in EIGHTEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in EIGHTEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn nineteenth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCombatSearchCheckDoorDistance", 0x44c0_0000),
            ("fCombatSearchCheckDoorMovingDistance", 0x4480_0000),
            ("fCombatSearchCheckDoorLowDistance", 0x4580_0000),
            ("fCombatSearchCheckDoorMovingTime", 0x40a0_0000),
            ("fCombatDialogueAttackMinElapsedTime", 0x3f80_0000),
            ("fCombatDialogueAttackMaxElapsedTime", 0x40a0_0000),
            ("fCombatDialogueFireExplosiveMinElapsedTime", 0x3f80_0000),
            ("fCombatDialogueFireExplosiveMaxElapsedTime", 0x40a0_0000),
            ("fCombatDialogueAvoidThreatMinElapsedTime", 0x4040_0000),
            ("fCombatDialogueAvoidThreatMaxElapsedTime", 0x40a0_0000),
            ("fCombatDialogueFleeMinElapsedTime", 0x4040_0000),
            ("fCombatDialogueFleeMaxElapsedTime", 0x40a0_0000),
            ("fCombatDetectionDialogueMinElapsedTime", 0x3f80_0000),
            ("fCombatDetectionDialogueMaxElapsedTime", 0x4040_0000),
            ("fCombatDetectionDialogueIdleMinElapsedTime", 0x4040_0000),
            ("fCombatDetectionDialogueIdleMaxElapsedTime", 0x4120_0000),
            ("fCombatThreatExtrudeVelocityThreshold", 0x4000_0000),
            ("fCombatThreatExtrudeTime", 0x4000_0000),
            ("fCombatThreatNegativeExtrudeTime", 0x3f00_0000),
            ("fCombatThreatTimedExplosionLength", 0x40a0_0000),
            ("fCombatThreatExplosiveObjectThreatTime", 0x4040_0000),
            ("fCombatThreatDangerousObjectHealth", 0x41f0_0000),
            ("fCombatThreatSignificantScore", 0x3d4c_cccd),
            ("fCombatThreatAvoidCost", 0x3f80_0000),
            ("fCombatThreatProximityExplosionAvoidTime", 0x4120_0000),
        ];
        for (setting, (name, bits)) in NINETEENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(COMBAT_SEARCH_CHECK_DOOR_DISTANCE.value_as_f32(), 1536.0);
        assert_eq!(COMBAT_SEARCH_CHECK_DOOR_MOVING_DISTANCE.value_as_f32(), 1024.0);
        assert_eq!(COMBAT_SEARCH_CHECK_DOOR_LOW_DISTANCE.value_as_f32(), 4096.0);
        assert_eq!(COMBAT_SEARCH_CHECK_DOOR_MOVING_TIME.value_as_f32(), 5.0);
        assert_eq!(COMBAT_DIALOGUE_ATTACK_MIN_ELAPSED_TIME.value_as_f32(), 1.0);
        assert_eq!(COMBAT_DIALOGUE_AVOID_THREAT_MIN_ELAPSED_TIME.value_as_f32(), 3.0);
        assert_eq!(COMBAT_DETECTION_DIALOGUE_IDLE_MAX_ELAPSED_TIME.value_as_f32(), 10.0);
        assert_eq!(COMBAT_THREAT_EXTRUDE_VELOCITY_THRESHOLD.value_as_f32(), 2.0);
        assert_eq!(COMBAT_THREAT_NEGATIVE_EXTRUDE_TIME.value_as_f32(), 0.5);
        assert_eq!(COMBAT_THREAT_DANGEROUS_OBJECT_HEALTH.value_as_f32(), 30.0);
        assert_eq!(COMBAT_THREAT_SIGNIFICANT_SCORE.value_as_f32(), 0.05);
        assert_eq!(COMBAT_THREAT_AVOID_COST.value_as_f32(), 1.0);
        assert_eq!(COMBAT_THREAT_PROXIMITY_EXPLOSION_AVOID_TIME.value_as_f32(), 10.0);
    }

    #[test]
    fn register_inserts_each_nineteenth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in NINETEENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in NINETEENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in NINETEENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twentieth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCombatMusicUpdateTime", 0x3f80_0000),
            ("fCombatMusicStopTime", 0x40a0_0000),
            ("fCombatMusicNearCombatInnerRadius", 0x451c_4000),
            ("fCombatMusicNearCombatOuterRadius", 0x455a_c000),
            ("fCombatMusicPlayerTargetedThreatRatio", 0x4000_0000),
            ("fCombatMusicGroupThreatRatioTimer", 0x3f80_0000),
            ("fCombatMusicGroupThreatRatioMin", 0x3f00_0000),
            ("fCombatMusicGroupThreatRatioMax", 0x4000_0000),
            ("fCombatMusicPlayerNearStrengthMult", 0x3f80_0000),
            ("fCombatMusicPlayerCombatStrengthCap", 0x4708_b800),
            ("fCombatClusterUpdateTime", 0x3f80_0000),
            ("fCombatYieldTime", 0x4120_0000),
            ("fCombatYieldRetryTime", 0x4416_0000),
            ("fCombatStrengthUpdateTime", 0x3f80_0000),
            ("fCombatThreatRatioUpdateTime", 0x40a0_0000),
            ("fCombatGroupCombatStrengthUpdateTime", 0x4000_0000),
            ("fCombatConfidenceModifierMin", 0xbf00_0000),
            ("fCombatConfidenceModifierMax", 0x3f00_0000),
            ("fCombatLowTargetHitPercent", 0x3f00_0000),
            ("fCombatLowFleeingTargetHitPercent", 0x3e80_0000),
            ("fCombatLowMaxAttackDistance", 0x4500_0000),
            ("fAIPowerAttackCreatureChance", 0x4296_0000),
            ("fAIPowerAttackNPCChance", 0x41a0_0000),
            ("fAIPowerAttackRecoilBonus", 0x4120_0000),
            ("fAIPowerAttackKnockdownBonus", 0x4170_0000),
        ];
        for (setting, (name, bits)) in TWENTIETH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(COMBAT_MUSIC_UPDATE_TIME.value_as_f32(), 1.0);
        assert_eq!(COMBAT_MUSIC_STOP_TIME.value_as_f32(), 5.0);
        assert_eq!(COMBAT_MUSIC_NEAR_COMBAT_INNER_RADIUS.value_as_f32(), 2500.0);
        assert_eq!(COMBAT_MUSIC_NEAR_COMBAT_OUTER_RADIUS.value_as_f32(), 3500.0);
        assert_eq!(COMBAT_MUSIC_PLAYER_TARGETED_THREAT_RATIO.value_as_f32(), 2.0);
        assert_eq!(COMBAT_MUSIC_GROUP_THREAT_RATIO_MIN.value_as_f32(), 0.5);
        assert_eq!(COMBAT_MUSIC_PLAYER_COMBAT_STRENGTH_CAP.value_as_f32(), 35000.0);
        assert_eq!(COMBAT_YIELD_TIME.value_as_f32(), 10.0);
        assert_eq!(COMBAT_YIELD_RETRY_TIME.value_as_f32(), 600.0);
        assert_eq!(COMBAT_CONFIDENCE_MODIFIER_MIN.value_as_f32(), -0.5);
        assert_eq!(COMBAT_CONFIDENCE_MODIFIER_MAX.value_as_f32(), 0.5);
        assert_eq!(COMBAT_LOW_FLEEING_TARGET_HIT_PERCENT.value_as_f32(), 0.25);
        assert_eq!(COMBAT_LOW_MAX_ATTACK_DISTANCE.value_as_f32(), 2048.0);
        assert_eq!(AI_POWER_ATTACK_CREATURE_CHANCE.value_as_f32(), 75.0);
        assert_eq!(AI_POWER_ATTACK_NPC_CHANCE.value_as_f32(), 20.0);
        assert_eq!(AI_POWER_ATTACK_KNOCKDOWN_BONUS.value_as_f32(), 15.0);
    }

    #[test]
    fn register_inserts_each_twentieth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTIETH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTIETH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTIETH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twenty_first_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fAIPowerAttackFatigueBase", 0x4170_0000),
            ("fAIPowerAttackFatigueMult", 0xc170_0000),
            ("fDamageWeaponMult", 0x3f80_0000),
            ("fDamageSkillBase", 0x3e4c_cccd),
            ("fDamageSkillMult", 0x3fe6_6666),
            ("fDamageGunWeapCondBase", 0x0000_0000),
            ("fDamageGunWeapCondMult", 0x3f80_0000),
            ("fDamageMeleeWeapCondBase", 0x0000_0000),
            ("fDamageMeleeWeapCondMult", 0x3f80_0000),
            ("fDamageStrengthBase", 0x3f00_0000),
            ("fDamageStrengthMult", 0x3f80_0000),
            ("fDamageToArmorPercentage", 0x3f00_0000),
            ("fDamagePowerAttackBonus", 0x4040_0000),
            ("fDamagePowerAttackStandBonus", 0x4080_0000),
            ("fDamagePowerAttackSideBonus", 0x4040_0000),
            ("fDamagePowerAttackBackBonus", 0x4040_0000),
            ("fDamagePowerAttackForwardBonus", 0x4040_0000),
            ("fDamageSneakAttackMult", 0x4080_0000),
            ("fAutoAimMaxDistance", 0x4480_0000),
            ("fAutoAimScreenPercentage", 0x4040_0000),
            ("fAutoAimMaxDegrees", 0x4120_0000),
            ("fAutoAimMaxDegrees3rdPerson", 0x4120_0000),
            ("fAutoAimMaxDegreesVATS", 0x4170_0000),
            ("fAutoAimMaxDegreesMelee", 0x42b4_0000),
            ("fAutoAimMaxDegreesMiss", 0x4040_0000),
        ];
        for (setting, (name, bits)) in TWENTY_FIRST_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(AI_POWER_ATTACK_FATIGUE_BASE.value_as_f32(), 15.0);
        assert_eq!(AI_POWER_ATTACK_FATIGUE_MULT.value_as_f32(), -15.0);
        assert_eq!(DAMAGE_WEAPON_MULT.value_as_f32(), 1.0);
        assert_eq!(DAMAGE_SKILL_BASE.value_as_f32(), 0.2);
        assert_eq!(DAMAGE_SKILL_MULT.value_as_f32(), 1.8);
        assert_eq!(DAMAGE_GUN_WEAP_COND_BASE.value_as_f32(), 0.0);
        assert_eq!(DAMAGE_STRENGTH_BASE.value_as_f32(), 0.5);
        assert_eq!(DAMAGE_POWER_ATTACK_BONUS.value_as_f32(), 3.0);
        assert_eq!(DAMAGE_POWER_ATTACK_STAND_BONUS.value_as_f32(), 4.0);
        assert_eq!(DAMAGE_SNEAK_ATTACK_MULT.value_as_f32(), 4.0);
        assert_eq!(AUTO_AIM_MAX_DISTANCE.value_as_f32(), 1024.0);
        assert_eq!(AUTO_AIM_MAX_DEGREES.value_as_f32(), 10.0);
        assert_eq!(AUTO_AIM_MAX_DEGREES_VATS.value_as_f32(), 15.0);
        assert_eq!(AUTO_AIM_MAX_DEGREES_MELEE.value_as_f32(), 90.0);
        assert_eq!(AUTO_AIM_MAX_DEGREES_MISS.value_as_f32(), 3.0);
    }

    #[test]
    fn register_inserts_each_twenty_first_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_FIRST_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_FIRST_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_FIRST_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twenty_second_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fAutoAimMeleeChaseMult", 0x3f80_0000),
            ("fAutoAimMissRatioLow", 0x3f5c_28f6),
            ("fAutoAimMissRatioHigh", 0x3f93_3333),
            ("fDOFDistanceMult", 0x40a0_0000),
            ("fIronSightsDOFSwitchSeconds", 0x3e19_999a),
            ("fIronSightsDOFStrengthCap", 0x3fd9_999a),
            ("fIronSightsDOFDistance", 0x439b_0000),
            ("fIronSightsDOFRange", 0x4416_0000),
            ("fVATSDOFSwitchSeconds", 0x3e19_999a),
            ("fVATSDOFStrengthCap", 0x3f80_0000),
            ("fVATSDOFRange", 0x4396_0000),
            ("fVATSRadialStrength", 0x3e80_0000),
            ("fVATSRadialRampup", 0x40a0_0000),
            ("fVATSRadialStart", 0x3e99_999a),
            ("fIronSightsMotionBlur", 0x3e19_999a),
            ("fIronSightsGunMotionBlur", 0x3dcc_cccd),
            ("fMotionBlur", 0x0000_0000),
            ("fObjectMotionBlur", 0x42c8_0000),
            ("fVATSPlayerTimeUpdateMult", 0x4040_0000),
            ("fVATSTargetTimeUpdateMult", 0x3f80_0000),
            ("fVATSShotBurstTime", 0x3edc_28f6),
            ("fVATSShotLongBurstTime", 0x3f40_0000),
            ("iVATSCameraHitDist", 0x0000_0064),
            ("fVATSCameraMaxTime", 0x41a0_0000),
            ("fVATSCameraMinTime", 0x0000_0000),
        ];
        for (setting, (name, bits)) in TWENTY_SECOND_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(AUTO_AIM_MELEE_CHASE_MULT.value_as_f32(), 1.0);
        assert_eq!(AUTO_AIM_MISS_RATIO_LOW.value_as_f32(), 0.86);
        assert_eq!(AUTO_AIM_MISS_RATIO_HIGH.value_as_f32(), 1.15);
        assert_eq!(DOF_DISTANCE_MULT.value_as_f32(), 5.0);
        assert_eq!(IRON_SIGHTS_DOF_SWITCH_SECONDS.value_as_f32(), 0.15);
        assert_eq!(IRON_SIGHTS_DOF_STRENGTH_CAP.value_as_f32(), 1.7);
        assert_eq!(IRON_SIGHTS_DOF_DISTANCE.value_as_f32(), 310.0);
        assert_eq!(IRON_SIGHTS_DOF_RANGE.value_as_f32(), 600.0);
        assert_eq!(VATS_DOF_RANGE.value_as_f32(), 300.0);
        assert_eq!(VATS_RADIAL_STRENGTH.value_as_f32(), 0.25);
        assert_eq!(VATS_RADIAL_START.value_as_f32(), 0.3);
        assert_eq!(IRON_SIGHTS_GUN_MOTION_BLUR.value_as_f32(), 0.1);
        assert_eq!(MOTION_BLUR.value_as_f32(), 0.0);
        assert_eq!(OBJECT_MOTION_BLUR.value_as_f32(), 100.0);
        assert_eq!(VATS_PLAYER_TIME_UPDATE_MULT.value_as_f32(), 3.0);
        assert_eq!(VATS_SHOT_BURST_TIME.value_as_f32(), 0.43);
        assert_eq!(VATS_SHOT_LONG_BURST_TIME.value_as_f32(), 0.75);
        assert_eq!(VATS_CAMERA_HIT_DIST.value_as_i32(), 100);
        assert_eq!(VATS_CAMERA_MAX_TIME.value_as_f32(), 20.0);
        assert_eq!(VATS_CAMERA_MIN_TIME.value_as_f32(), 0.0);
    }

    #[test]
    fn register_inserts_each_twenty_second_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_SECOND_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_SECOND_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_SECOND_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twenty_third_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fVATSGrenadeDistAimZMult", 0x3ecc_cccd),
            ("fVATSImageSpaceTransitionTime", 0x3e19_999a),
            ("fVATSPlaybackDelay", 0x4040_0000),
            ("fVATSCamTransRBStrengthCap", 0x3f00_0000),
            ("fVATSCamTransRBRampup", 0x4000_0000),
            ("fVATSCamTransRBStart", 0x0000_0000),
            ("fVATSCamTransRBRampDown", 0x0000_0000),
            ("fVATSCamTransRBDownStart", 0x0000_0000),
            ("fVATSPlayerDamageMult", 0x3f80_0000),
            ("fVATSMeleeMaxDistance", 0x4396_0000),
            ("fVATSMeleeReachMult", 0x4000_0000),
            ("fVATSStrangerDistance", 0x4340_0000),
            ("fVATSStrangerOdds", 0x3dcc_cccd),
            ("iVATSStrangerMaxHP", 0x0000_0032),
            ("fVatsShotgunSpreadRatio", 0x3f80_0000),
            ("fVATSParalyzePalmChance", 0x3dcc_cccd),
            ("fVATSGrenadeSuccessExplodeTimer", 0x0000_0000),
            ("fVATSGrenadeSuccessMaxDistance", 0x4296_0000),
            ("fVATSCriticalChanceBonus", 0x4170_0000),
            ("fVATSH2HWarpDistanceMult", 0x3f00_0000),
            ("fVATSMeleeWarpDistanceMult", 0x3f00_0000),
            ("fVATSAutomaticMeleeDamageMult", 0x4000_0000),
            ("fWeaponConditionJam1", 0x3ecc_cccd),
            ("fWeaponConditionJam2", 0x3e4c_cccd),
            ("fWeaponConditionJam3", 0x3dcc_cccd),
        ];
        for (setting, (name, bits)) in TWENTY_THIRD_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(VATS_GRENADE_DIST_AIM_Z_MULT.value_as_f32(), 0.4);
        assert_eq!(VATS_IMAGE_SPACE_TRANSITION_TIME.value_as_f32(), 0.15);
        assert_eq!(VATS_PLAYBACK_DELAY.value_as_f32(), 3.0);
        assert_eq!(VATS_CAM_TRANS_RB_STRENGTH_CAP.value_as_f32(), 0.5);
        assert_eq!(VATS_CAM_TRANS_RB_RAMPUP.value_as_f32(), 2.0);
        assert_eq!(VATS_CAM_TRANS_RB_START.value_as_f32(), 0.0);
        assert_eq!(VATS_PLAYER_DAMAGE_MULT.value_as_f32(), 1.0);
        assert_eq!(VATS_MELEE_MAX_DISTANCE.value_as_f32(), 300.0);
        assert_eq!(VATS_STRANGER_DISTANCE.value_as_f32(), 192.0);
        assert_eq!(VATS_STRANGER_ODDS.value_as_f32(), 0.1);
        assert_eq!(VATS_STRANGER_MAX_HP.value_as_i32(), 50);
        assert_eq!(VATS_GRENADE_SUCCESS_MAX_DISTANCE.value_as_f32(), 75.0);
        assert_eq!(VATS_CRITICAL_CHANCE_BONUS.value_as_f32(), 15.0);
        assert_eq!(VATS_H2H_WARP_DISTANCE_MULT.value_as_f32(), 0.5);
        assert_eq!(WEAPON_CONDITION_JAM1.value_as_f32(), 0.4);
        assert_eq!(WEAPON_CONDITION_JAM2.value_as_f32(), 0.2);
        assert_eq!(WEAPON_CONDITION_JAM3.value_as_f32(), 0.1);
    }

    #[test]
    fn register_inserts_each_twenty_third_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_THIRD_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_THIRD_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_THIRD_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twenty_fourth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fWeaponConditionJam4", 0x3d4c_cccd),
            ("fWeaponConditionJam5", 0x0000_0000),
            ("fWeaponConditionJam6", 0x0000_0000),
            ("fWeaponConditionJam7", 0x0000_0000),
            ("fWeaponConditionJam8", 0x0000_0000),
            ("fWeaponConditionJam9", 0x0000_0000),
            ("fWeaponConditionJam10", 0x0000_0000),
            ("fWeaponConditionRateOfFire1", 0x3f00_0000),
            ("fWeaponConditionRateOfFire2", 0x3f0c_cccd),
            ("fWeaponConditionRateOfFire3", 0x3f19_999a),
            ("fWeaponConditionRateOfFire4", 0x3f26_6666),
            ("fWeaponConditionRateOfFire5", 0x3f33_3333),
            ("fWeaponConditionRateOfFire6", 0x3f40_0000),
            ("fWeaponConditionRateOfFire7", 0x3f4c_cccd),
            ("fWeaponConditionRateOfFire8", 0x3f59_999a),
            ("fWeaponConditionRateOfFire9", 0x3f66_6666),
            ("fWeaponConditionRateOfFire10", 0x3f80_0000),
            ("fWeaponConditionReloadJam1", 0x3f80_0000),
            ("fWeaponConditionReloadJam2", 0x3f40_0000),
            ("fWeaponConditionReloadJam3", 0x3f00_0000),
            ("fWeaponConditionReloadJam4", 0x3e80_0000),
            ("fWeaponConditionReloadJam5", 0x3dcc_cccd),
            ("fWeaponConditionReloadJam6", 0x0000_0000),
            ("fWeaponConditionReloadJam7", 0x0000_0000),
            ("fWeaponConditionReloadJam8", 0x0000_0000),
        ];
        for (setting, (name, bits)) in TWENTY_FOURTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(WEAPON_CONDITION_JAM4.value_as_f32(), 0.05);
        assert_eq!(WEAPON_CONDITION_JAM5.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_JAM6.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_JAM7.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_JAM8.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_JAM9.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_JAM10.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE1.value_as_f32(), 0.5);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE2.value_as_f32(), 0.55);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE3.value_as_f32(), 0.6);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE4.value_as_f32(), 0.65);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE5.value_as_f32(), 0.7);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE6.value_as_f32(), 0.75);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE7.value_as_f32(), 0.8);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE8.value_as_f32(), 0.85);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE9.value_as_f32(), 0.9);
        assert_eq!(WEAPON_CONDITION_RATE_OF_FIRE10.value_as_f32(), 1.0);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM1.value_as_f32(), 1.0);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM2.value_as_f32(), 0.75);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM3.value_as_f32(), 0.5);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM4.value_as_f32(), 0.25);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM5.value_as_f32(), 0.1);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM6.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM7.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM8.value_as_f32(), 0.0);
    }

    #[test]
    fn register_inserts_each_twenty_fourth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_FOURTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_FOURTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_FOURTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twenty_fifth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fWeaponConditionReloadJam9", 0x0000_0000),
            ("fWeaponConditionReloadJam10", 0x0000_0000),
            ("fWeaponConditionCriticalChanceMult", 0x3dcc_cccd),
            ("fWeaponConditionSpread1", 0x3f80_0000),
            ("fWeaponConditionSpread2", 0x3f4c_cccd),
            ("fWeaponConditionSpread3", 0x3f33_3333),
            ("fWeaponConditionSpread4", 0x3f19_999a),
            ("fWeaponConditionSpread5", 0x3f00_0000),
            ("fWeaponConditionSpread6", 0x3ecc_cccd),
            ("fWeaponConditionSpread7", 0x3e99_999a),
            ("fWeaponConditionSpread8", 0x3e4c_cccd),
            ("fWeaponConditionSpread9", 0x3dcc_cccd),
            ("fWeaponConditionSpread10", 0x0000_0000),
            ("fHandDamageSkillBase", 0x0000_0000),
            ("fHandDamageSkillMult", 0x3f80_0000),
            ("fHandDamageStrengthBase", 0x0000_0000),
            ("fHandDamageStrengthMult", 0x3f40_0000),
            ("fHandHealthMin", 0x3f80_0000),
            ("fHandHealthMax", 0x41a0_0000),
            ("fHandFatigueDamageMult", 0x40a0_0000),
            ("fHandFatigueDamageBase", 0x0000_0000),
            ("fHandReachMult", 0x3f00_0000),
            ("iArmorDamageCuirassChance", 0x0000_0019),
            ("iArmorDamageGreavesChance", 0x0000_000f),
            ("iArmorDamageHelmChance", 0x0000_000a),
        ];
        for (setting, (name, bits)) in TWENTY_FIFTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM9.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_RELOAD_JAM10.value_as_f32(), 0.0);
        assert_eq!(WEAPON_CONDITION_CRITICAL_CHANCE_MULT.value_as_f32(), 0.1);
        assert_eq!(WEAPON_CONDITION_SPREAD1.value_as_f32(), 1.0);
        assert_eq!(WEAPON_CONDITION_SPREAD2.value_as_f32(), 0.8);
        assert_eq!(WEAPON_CONDITION_SPREAD3.value_as_f32(), 0.7);
        assert_eq!(WEAPON_CONDITION_SPREAD4.value_as_f32(), 0.6);
        assert_eq!(WEAPON_CONDITION_SPREAD5.value_as_f32(), 0.5);
        assert_eq!(WEAPON_CONDITION_SPREAD6.value_as_f32(), 0.4);
        assert_eq!(WEAPON_CONDITION_SPREAD7.value_as_f32(), 0.3);
        assert_eq!(WEAPON_CONDITION_SPREAD8.value_as_f32(), 0.2);
        assert_eq!(WEAPON_CONDITION_SPREAD9.value_as_f32(), 0.1);
        assert_eq!(WEAPON_CONDITION_SPREAD10.value_as_f32(), 0.0);
        assert_eq!(HAND_DAMAGE_SKILL_BASE.value_as_f32(), 0.0);
        assert_eq!(HAND_DAMAGE_SKILL_MULT.value_as_f32(), 1.0);
        assert_eq!(HAND_DAMAGE_STRENGTH_BASE.value_as_f32(), 0.0);
        assert_eq!(HAND_DAMAGE_STRENGTH_MULT.value_as_f32(), 0.75);
        assert_eq!(HAND_HEALTH_MIN.value_as_f32(), 1.0);
        assert_eq!(HAND_HEALTH_MAX.value_as_f32(), 20.0);
        assert_eq!(HAND_FATIGUE_DAMAGE_MULT.value_as_f32(), 5.0);
        assert_eq!(HAND_FATIGUE_DAMAGE_BASE.value_as_f32(), 0.0);
        assert_eq!(HAND_REACH_MULT.value_as_f32(), 0.5);
        assert_eq!(ARMOR_DAMAGE_CUIRASS_CHANCE.value_as_i32(), 25);
        assert_eq!(ARMOR_DAMAGE_GREAVES_CHANCE.value_as_i32(), 15);
        assert_eq!(ARMOR_DAMAGE_HELM_CHANCE.value_as_i32(), 10);
    }

    #[test]
    fn register_inserts_each_twenty_fifth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_FIFTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_FIFTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_FIFTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn twenty_sixth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iArmorDamageGauntletsChance", 0x0000_000a),
            ("iArmorDamageBootsChance", 0x0000_000a),
            ("iArmorDamageShieldChance", 0x0000_001e),
            ("fBlockSkillBase", 0x0000_0000),
            ("fBlockSkillMult", 0x3f80_0000),
            ("fBlockMax", 0x3f40_0000),
            ("fBlockAmountWeaponMult", 0x3f00_0000),
            ("fBlockAmountHandToHandMult", 0x3e80_0000),
            ("fBlockScoreNoShieldMult", 0x3f00_0000),
            ("fCombatMinEngageDistance", 0x4280_0000),
            ("fCombatDistance", 0x4300_0000),
            ("fCombatHitConeAngle", 0x420c_0000),
            ("fCombatDeadActorHitConeMult", 0x4000_0000),
            ("fCombatStepAdvanceDistance", 0x4300_0000),
            ("fCombatSpeakAttackChance", 0x3dcc_cccd),
            ("fCombatSpeakPowerAttackChance", 0x3f00_0000),
            ("fCombatSpeakTauntChance", 0x3c23_d70a),
            ("fCombatSpeakHitChance", 0x3eb3_3333),
            ("fCombatSpeakHitThreshold", 0x3dcc_cccd),
            ("fCombatForwardAttackChance", 0x3e80_0000),
            ("fCombatAdvanceNormalAttackChance", 0x0000_0000),
            ("fCombatBetweenAdvanceTimer", 0x4000_0000),
            ("fCombatStaffTimer", 0x4000_0000),
            ("fKnockdownAgilBase", 0x0000_0000),
            ("fKnockdownAgilMult", 0x3f80_0000),
        ];
        for (setting, (name, bits)) in TWENTY_SIXTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(ARMOR_DAMAGE_GAUNTLETS_CHANCE.value_as_i32(), 10);
        assert_eq!(ARMOR_DAMAGE_BOOTS_CHANCE.value_as_i32(), 10);
        assert_eq!(ARMOR_DAMAGE_SHIELD_CHANCE.value_as_i32(), 30);
        assert_eq!(BLOCK_SKILL_BASE.value_as_f32(), 0.0);
        assert_eq!(BLOCK_SKILL_MULT.value_as_f32(), 1.0);
        assert_eq!(BLOCK_MAX.value_as_f32(), 0.75);
        assert_eq!(BLOCK_AMOUNT_WEAPON_MULT.value_as_f32(), 0.5);
        assert_eq!(BLOCK_AMOUNT_HAND_TO_HAND_MULT.value_as_f32(), 0.25);
        assert_eq!(BLOCK_SCORE_NO_SHIELD_MULT.value_as_f32(), 0.5);
        assert_eq!(COMBAT_MIN_ENGAGE_DISTANCE.value_as_f32(), 64.0);
        assert_eq!(COMBAT_DISTANCE.value_as_f32(), 128.0);
        assert_eq!(COMBAT_HIT_CONE_ANGLE.value_as_f32(), 35.0);
        assert_eq!(COMBAT_DEAD_ACTOR_HIT_CONE_MULT.value_as_f32(), 2.0);
        assert_eq!(COMBAT_STEP_ADVANCE_DISTANCE.value_as_f32(), 128.0);
        assert_eq!(COMBAT_SPEAK_ATTACK_CHANCE.value_as_f32(), 0.1);
        assert_eq!(COMBAT_SPEAK_POWER_ATTACK_CHANCE.value_as_f32(), 0.5);
        assert_eq!(COMBAT_SPEAK_TAUNT_CHANCE.value_as_f32(), 0.01);
        assert_eq!(COMBAT_SPEAK_HIT_CHANCE.value_as_f32(), 0.35);
        assert_eq!(COMBAT_SPEAK_HIT_THRESHOLD.value_as_f32(), 0.1);
        assert_eq!(COMBAT_FORWARD_ATTACK_CHANCE.value_as_f32(), 0.25);
        assert_eq!(COMBAT_ADVANCE_NORMAL_ATTACK_CHANCE.value_as_f32(), 0.0);
        assert_eq!(COMBAT_BETWEEN_ADVANCE_TIMER.value_as_f32(), 2.0);
        assert_eq!(COMBAT_STAFF_TIMER.value_as_f32(), 2.0);
        assert_eq!(KNOCKDOWN_AGIL_BASE.value_as_f32(), 0.0);
        assert_eq!(KNOCKDOWN_AGIL_MULT.value_as_f32(), 1.0);
    }

    #[test]
    fn register_inserts_each_twenty_sixth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_SIXTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_SIXTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_SIXTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn twenty_seventh_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fKnockdownDamageBase", 0x0000_0000),
            ("fKnockdownDamageMult", 0x3e99_999a),
            ("fKnockdownChance", 0x3e80_0000),
            ("fKnockbackAgilBase", 0x3f80_0000),
            ("fKnockbackAgilMult", 0xbc03_126f),
            ("fKnockbackDamageBase", 0x4248_0000),
            ("fKnockbackDamageMult", 0x4120_0000),
            ("fKnockbackForceMax", 0x4400_0000),
            ("fKnockbackTime", 0x3f80_0000),
            ("fFatigueAttackWeaponBase", 0x4100_0000),
            ("fFatigueAttackWeaponMult", 0x3dcc_cccd),
            ("fPowerAttackFatiguePenalty", 0x40a0_0000),
            ("fFatigueBlockBase", 0x0000_0000),
            ("fFatigueBlockMult", 0x3f80_0000),
            ("fFatigueBlockSkillBase", 0x40a0_0000),
            ("fFatigueBlockSkillMult", 0xbd23_d70a),
            ("fMarksmanFatigueBurnPerSecond", 0x4170_0000),
            ("iMarksmanFatigueBurnPerSecondSkill", 0x0000_0014),
            ("fMarksmanFatigueBurnPerShot", 0x40a0_0000),
            ("fFleeDistanceExterior", 0x44fa_0000),
            ("fFleeDistanceInterior", 0x4396_0000),
            ("fFleeDoneDistanceExterior", 0x451c_4000),
            ("fFleeDoneDistanceInterior", 0x4416_0000),
            ("fAICombatFleeScoreThreshold", 0x4120_0000),
            ("fGunSpreadCondBase", 0x3f80_0000),
        ];
        for (setting, (name, bits)) in TWENTY_SEVENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(KNOCKDOWN_DAMAGE_BASE.value_as_f32(), 0.0);
        assert_eq!(KNOCKDOWN_DAMAGE_MULT.value_as_f32(), 0.3);
        assert_eq!(KNOCKDOWN_CHANCE.value_as_f32(), 0.25);
        assert_eq!(KNOCKBACK_AGIL_BASE.value_as_f32(), 1.0);
        assert_eq!(KNOCKBACK_AGIL_MULT.value_as_f32(), -0.008);
        assert_eq!(KNOCKBACK_DAMAGE_BASE.value_as_f32(), 50.0);
        assert_eq!(KNOCKBACK_DAMAGE_MULT.value_as_f32(), 10.0);
        assert_eq!(KNOCKBACK_FORCE_MAX.value_as_f32(), 512.0);
        assert_eq!(KNOCKBACK_TIME.value_as_f32(), 1.0);
        assert_eq!(FATIGUE_ATTACK_WEAPON_BASE.value_as_f32(), 8.0);
        assert_eq!(FATIGUE_ATTACK_WEAPON_MULT.value_as_f32(), 0.1);
        assert_eq!(POWER_ATTACK_FATIGUE_PENALTY.value_as_f32(), 5.0);
        assert_eq!(FATIGUE_BLOCK_BASE.value_as_f32(), 0.0);
        assert_eq!(FATIGUE_BLOCK_MULT.value_as_f32(), 1.0);
        assert_eq!(FATIGUE_BLOCK_SKILL_BASE.value_as_f32(), 5.0);
        assert_eq!(FATIGUE_BLOCK_SKILL_MULT.value_as_f32(), -0.04);
        assert_eq!(MARKSMAN_FATIGUE_BURN_PER_SECOND.value_as_f32(), 15.0);
        assert_eq!(MARKSMAN_FATIGUE_BURN_PER_SECOND_SKILL.value_as_i32(), 20);
        assert_eq!(MARKSMAN_FATIGUE_BURN_PER_SHOT.value_as_f32(), 5.0);
        assert_eq!(FLEE_DISTANCE_EXTERIOR.value_as_f32(), 2000.0);
        assert_eq!(FLEE_DISTANCE_INTERIOR.value_as_f32(), 300.0);
        assert_eq!(FLEE_DONE_DISTANCE_EXTERIOR.value_as_f32(), 2500.0);
        assert_eq!(FLEE_DONE_DISTANCE_INTERIOR.value_as_f32(), 600.0);
        assert_eq!(AI_COMBAT_FLEE_SCORE_THRESHOLD.value_as_f32(), 10.0);
        assert_eq!(GUN_SPREAD_COND_BASE.value_as_f32(), 1.0);
    }

    #[test]
    fn register_inserts_each_twenty_seventh_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_SEVENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_SEVENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_SEVENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn twenty_eighth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fGunSpreadCondMult", 0xbf80_0000),
            ("fGunSpreadSkillBase", 0x3f80_0000),
            ("fGunSpreadSkillMult", 0xbc23_d70a),
            ("fGunSpreadArmBase", 0x3f80_0000),
            ("fGunSpreadArmMult", 0xbf80_0000),
            ("fGunSpreadNPCArmBase", 0x3f00_0000),
            ("fGunSpreadNPCArmMult", 0x3f80_0000),
            ("fGunSpreadHeadBase", 0x3f80_0000),
            ("fGunSpreadHeadMult", 0xbf80_0000),
            ("fGunSpreadDriftBase", 0x0000_0000),
            ("fGunSpreadDriftMult", 0x3dcc_cccd),
            ("fGunSpreadIronSightsBase", 0x3f80_0000),
            ("fGunSpreadIronSightsMult", 0xbf26_6666),
            ("fGunSpreadCrouchBase", 0x3f80_0000),
            ("fGunSpreadCrouchMult", 0xbecc_cccd),
            ("fGunSpreadWalkBase", 0x3f80_0000),
            ("fGunSpreadWalkMult", 0x0000_0000),
            ("fGunSpreadRunBase", 0x3f80_0000),
            ("fGunSpreadRunMult", 0x3f80_0000),
            ("fGunShellRotateSpeed", 0x4396_0000),
            ("fGunShellEjectSpeed", 0x42c8_0000),
            ("fGunShellLifetime", 0x40a0_0000),
            ("fGunShellDirectionRandomize", 0x3dcc_cccd),
            ("fGunShellRotateRandomize", 0x3dcc_cccd),
            ("fGunShellCameraDistance", 0x4400_0000),
        ];
        for (setting, (name, bits)) in TWENTY_EIGHTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(GUN_SPREAD_COND_MULT.value_as_f32(), -1.0);
        assert_eq!(GUN_SPREAD_SKILL_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_SKILL_MULT.value_as_f32(), -0.01);
        assert_eq!(GUN_SPREAD_ARM_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_ARM_MULT.value_as_f32(), -1.0);
        assert_eq!(GUN_SPREAD_NPC_ARM_BASE.value_as_f32(), 0.5);
        assert_eq!(GUN_SPREAD_NPC_ARM_MULT.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_HEAD_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_HEAD_MULT.value_as_f32(), -1.0);
        assert_eq!(GUN_SPREAD_DRIFT_BASE.value_as_f32(), 0.0);
        assert_eq!(GUN_SPREAD_DRIFT_MULT.value_as_f32(), 0.1);
        assert_eq!(GUN_SPREAD_IRON_SIGHTS_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_IRON_SIGHTS_MULT.value_as_f32(), -0.65);
        assert_eq!(GUN_SPREAD_CROUCH_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_CROUCH_MULT.value_as_f32(), -0.4);
        assert_eq!(GUN_SPREAD_WALK_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_WALK_MULT.value_as_f32(), 0.0);
        assert_eq!(GUN_SPREAD_RUN_BASE.value_as_f32(), 1.0);
        assert_eq!(GUN_SPREAD_RUN_MULT.value_as_f32(), 1.0);
        assert_eq!(GUN_SHELL_ROTATE_SPEED.value_as_f32(), 300.0);
        assert_eq!(GUN_SHELL_EJECT_SPEED.value_as_f32(), 100.0);
        assert_eq!(GUN_SHELL_LIFETIME.value_as_f32(), 5.0);
        assert_eq!(GUN_SHELL_DIRECTION_RANDOMIZE.value_as_f32(), 0.1);
        assert_eq!(GUN_SHELL_ROTATE_RANDOMIZE.value_as_f32(), 0.1);
        assert_eq!(GUN_SHELL_CAMERA_DISTANCE.value_as_f32(), 512.0);
    }

    #[test]
    fn register_inserts_each_twenty_eighth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_EIGHTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_EIGHTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_EIGHTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn twenty_ninth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fGunDecalCameraDistance", 0x4500_0000),
            ("fGunParticleCameraDistance", 0x4480_0000),
            ("fGunReferenceSkill", 0x0000_0000),
            ("fDebrisFadeTime", 0x3f80_0000),
            ("iDebrisMaxCount", 0x0000_0019),
            ("fNonAttackGunWobbleMult", 0x3e80_0000),
            ("fGunWobbleMultScope", 0x3e4c_cccd),
            ("fGunWobbleChaseDriftTime", 0x3f40_0000),
            ("fGrenadeAgeMax", 0x42b4_0000),
            ("fMineAgeMax", 0x0000_0000),
            ("fArrowSpeedMult", 0x44bb_8000),
            ("fArrowAgeMax", 0x42b4_0000),
            ("fArrowBounceRotateSpeed", 0x40f0_0000),
            ("fArrowBounceLinearSpeed", 0x3dcc_cccd),
            ("fArrowBounceBlockPercentage", 0x3f73_3333),
            ("fArrowGravityBase", 0x3e99_999a),
            ("fArrowGravityMult", 0x3b03_126f),
            ("fArrowGravityMin", 0x3d4c_cccd),
            ("fArrowBowTimerBase", 0x3e80_0000),
            ("fArrowBowTimerMult", 0x3ecc_cccd),
            ("fArrowWeakSpeed", 0x3c23_d70a),
            ("fArrowWeakGravity", 0x3fe0_0000),
            ("fIronSightsFOVTimeChange", 0x3e80_0000),
            ("fVATSTargetFOVMultNear", 0x4238_0000),
            ("fVATSTargetFOVMultFar", 0x41f0_0000),
        ];
        for (setting, (name, bits)) in TWENTY_NINTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(GUN_DECAL_CAMERA_DISTANCE.value_as_f32(), 2048.0);
        assert_eq!(GUN_PARTICLE_CAMERA_DISTANCE.value_as_f32(), 1024.0);
        assert_eq!(GUN_REFERENCE_SKILL.value_as_f32(), 0.0);
        assert_eq!(DEBRIS_FADE_TIME.value_as_f32(), 1.0);
        assert_eq!(DEBRIS_MAX_COUNT.value_as_i32(), 25);
        assert_eq!(NON_ATTACK_GUN_WOBBLE_MULT.value_as_f32(), 0.25);
        assert_eq!(GUN_WOBBLE_MULT_SCOPE.value_as_f32(), 0.2);
        assert_eq!(GUN_WOBBLE_CHASE_DRIFT_TIME.value_as_f32(), 0.75);
        assert_eq!(GRENADE_AGE_MAX.value_as_f32(), 90.0);
        assert_eq!(MINE_AGE_MAX.value_as_f32(), 0.0);
        assert_eq!(ARROW_SPEED_MULT.value_as_f32(), 1500.0);
        assert_eq!(ARROW_AGE_MAX.value_as_f32(), 90.0);
        assert_eq!(ARROW_BOUNCE_ROTATE_SPEED.value_as_f32(), 7.5);
        assert_eq!(ARROW_BOUNCE_LINEAR_SPEED.value_as_f32(), 0.1);
        assert_eq!(ARROW_BOUNCE_BLOCK_PERCENTAGE.value_as_f32(), 0.95);
        assert_eq!(ARROW_GRAVITY_BASE.value_as_f32(), 0.3);
        assert_eq!(ARROW_GRAVITY_MULT.value_as_f32(), 0.002);
        assert_eq!(ARROW_GRAVITY_MIN.value_as_f32(), 0.05);
        assert_eq!(ARROW_BOW_TIMER_BASE.value_as_f32(), 0.25);
        assert_eq!(ARROW_BOW_TIMER_MULT.value_as_f32(), 0.4);
        assert_eq!(ARROW_WEAK_SPEED.value_as_f32(), 0.01);
        assert_eq!(ARROW_WEAK_GRAVITY.value_as_f32(), 1.75);
        assert_eq!(IRON_SIGHTS_FOV_TIME_CHANGE.value_as_f32(), 0.25);
        assert_eq!(VATS_TARGET_FOV_MULT_NEAR.value_as_f32(), 46.0);
        assert_eq!(VATS_TARGET_FOV_MULT_FAR.value_as_f32(), 30.0);
    }

    #[test]
    fn register_inserts_each_twenty_ninth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in TWENTY_NINTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in TWENTY_NINTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in TWENTY_NINTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirtieth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fVATSTargetFOVMultFarDist", 0x44da_c000),
            ("fVATSTargetFOVMinDist", 0x4316_0000),
            ("fVATSTargetFOVMinFOV", 0x3fc0_0000),
            ("fVATSTargetRotateMult", 0x3ecc_cccd),
            ("fVATSTargetScanRotateMult", 0x3f33_3333),
            ("fVATSTargetActorZMultNear", 0x3f4c_cccd),
            ("fVATSTargetActorZMultFar", 0x3e4c_cccd),
            ("fVATSTargetActorZMultFarDist", 0x432f_0000),
            ("fVATSTargetActorHeightPanMult", 0x3e4c_cccd),
            ("fVATSMoveCameraXPercent", 0x0000_0000),
            ("fVATSMoveCameraYPercent", 0x3e19_999a),
            ("fVATSMoveCameraMaxSpeed", 0x469c_4000),
            ("fVATSMoveCameraLimbPercent", 0x3dcc_cccd),
            ("fVATSMoveCameraLimbMult", 0x3eb3_3333),
            ("fProjectileMaxDistance", 0x4700_0000),
            ("iAimingNumIterations", 0x0000_000a),
            ("iArrowInventoryChance", 0x0000_0032),
            ("iArrowMaxRefCount", 0x0000_000f),
            ("fArrowFakeMass", 0x3e80_0000),
            ("fProjectileCollisionImpulseScale", 0x3f80_0000),
            ("fProjectileKnockMultClutter", 0x3e19_999a),
            ("fProjectileKnockMultProp", 0x3f80_0000),
            ("fProjectileKnockMultBiped", 0x3fe0_0000),
            ("fProjectileKnockMultTrap", 0x3d4c_cccd),
            ("fProjectileKnockMinMass", 0x40a0_0000),
        ];
        for (setting, (name, bits)) in THIRTIETH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(VATS_TARGET_FOV_MULT_FAR_DIST.value_as_f32(), 1750.0);
        assert_eq!(VATS_TARGET_FOV_MIN_DIST.value_as_f32(), 150.0);
        assert_eq!(VATS_TARGET_FOV_MIN_FOV.value_as_f32(), 1.5);
        assert_eq!(VATS_TARGET_ROTATE_MULT.value_as_f32(), 0.4);
        assert_eq!(VATS_TARGET_SCAN_ROTATE_MULT.value_as_f32(), 0.7);
        assert_eq!(VATS_TARGET_ACTOR_Z_MULT_NEAR.value_as_f32(), 0.8);
        assert_eq!(VATS_TARGET_ACTOR_Z_MULT_FAR.value_as_f32(), 0.2);
        assert_eq!(VATS_TARGET_ACTOR_Z_MULT_FAR_DIST.value_as_f32(), 175.0);
        assert_eq!(VATS_TARGET_ACTOR_HEIGHT_PAN_MULT.value_as_f32(), 0.2);
        assert_eq!(VATS_MOVE_CAMERA_X_PERCENT.value_as_f32(), 0.0);
        assert_eq!(VATS_MOVE_CAMERA_Y_PERCENT.value_as_f32(), 0.15);
        assert_eq!(VATS_MOVE_CAMERA_MAX_SPEED.value_as_f32(), 20000.0);
        assert_eq!(VATS_MOVE_CAMERA_LIMB_PERCENT.value_as_f32(), 0.1);
        assert_eq!(VATS_MOVE_CAMERA_LIMB_MULT.value_as_f32(), 0.35);
        assert_eq!(PROJECTILE_MAX_DISTANCE.value_as_f32(), 32768.0);
        assert_eq!(AIMING_NUM_ITERATIONS.value_as_i32(), 10);
        assert_eq!(ARROW_INVENTORY_CHANCE.value_as_i32(), 50);
        assert_eq!(ARROW_MAX_REF_COUNT.value_as_i32(), 15);
        assert_eq!(ARROW_FAKE_MASS.value_as_f32(), 0.25);
        assert_eq!(PROJECTILE_COLLISION_IMPULSE_SCALE.value_as_f32(), 1.0);
        assert_eq!(PROJECTILE_KNOCK_MULT_CLUTTER.value_as_f32(), 0.15);
        assert_eq!(PROJECTILE_KNOCK_MULT_PROP.value_as_f32(), 1.0);
        assert_eq!(PROJECTILE_KNOCK_MULT_BIPED.value_as_f32(), 1.75);
        assert_eq!(PROJECTILE_KNOCK_MULT_TRAP.value_as_f32(), 0.05);
        assert_eq!(PROJECTILE_KNOCK_MIN_MASS.value_as_f32(), 5.0);
    }

    #[test]
    fn register_inserts_each_thirtieth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTIETH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTIETH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTIETH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_first_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fMineExteriorRadiusMult", 0x3f80_0000),
            ("iMineDisarmExperience", 0x0000_0000),
            ("fArrowOptimalDistance", 0x447a_0000),
            ("fArrowMaxDistance", 0x44fa_0000),
            ("fGrenadeRestitution", 0x0000_0000),
            ("fGrenadeFriction", 0x0000_0000),
            ("fProjectileInventoryGrenadeTimer", 0x4000_0000),
            ("fProjectileInventoryGrenadeFreakoutTime", 0x3f00_0000),
            ("iProjectileMineShooterCanTrigger", 0x0000_0000),
            ("fRockitDamageBonusWeightMult", 0x0000_0000),
            ("fRockitDamageBonusWeightMin", 0x0000_0000),
            ("fMinesDelayMin", 0x3dcc_cccd),
            ("fMinesBlinkMax", 0x4000_0000),
            ("fMinesBlinkSlow", 0x3e80_0000),
            ("fMinesBlinkFast", 0x3dcc_cccd),
            ("fEnemyHealthBarTimer", 0x40b0_0000),
            ("fCombatMaxHoldScore", 0x41f0_0000),
            ("fWeaponClutterKnockMult", 0x443b_8000),
            ("fWeaponClutterKnockMaxWeaponMass", 0x40a0_0000),
            ("fWeaponClutterKnockMinClutterMass", 0x4170_0000),
            ("fWeaponClutterKnockBipedScale", 0x40a0_0000),
            ("sBloodParticleDefault", 0x00de_d580),
            ("sDismemberParticleDefault", 0x00de_d5b0),
            ("sDismemberRobotParticleDefault", 0x00de_d5e8),
            ("sBloodTextureDefault", 0x00de_d624),
        ];
        for (setting, (name, bits)) in THIRTY_FIRST_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(MINE_EXTERIOR_RADIUS_MULT.value_as_f32(), 1.0);
        assert_eq!(MINE_DISARM_EXPERIENCE.value_as_i32(), 0);
        assert_eq!(ARROW_OPTIMAL_DISTANCE.value_as_f32(), 1000.0);
        assert_eq!(ARROW_MAX_DISTANCE.value_as_f32(), 2000.0);
        assert_eq!(GRENADE_RESTITUTION.value_as_f32(), 0.0);
        assert_eq!(GRENADE_FRICTION.value_as_f32(), 0.0);
        assert_eq!(PROJECTILE_INVENTORY_GRENADE_TIMER.value_as_f32(), 2.0);
        assert_eq!(PROJECTILE_INVENTORY_GRENADE_FREAKOUT_TIME.value_as_f32(), 0.5);
        assert_eq!(PROJECTILE_MINE_SHOOTER_CAN_TRIGGER.value_as_i32(), 0);
        assert_eq!(ROCKIT_DAMAGE_BONUS_WEIGHT_MULT.value_as_f32(), 0.0);
        assert_eq!(ROCKIT_DAMAGE_BONUS_WEIGHT_MIN.value_as_f32(), 0.0);
        assert_eq!(MINES_DELAY_MIN.value_as_f32(), 0.1);
        assert_eq!(MINES_BLINK_MAX.value_as_f32(), 2.0);
        assert_eq!(MINES_BLINK_SLOW.value_as_f32(), 0.25);
        assert_eq!(MINES_BLINK_FAST.value_as_f32(), 0.1);
        assert_eq!(ENEMY_HEALTH_BAR_TIMER.value_as_f32(), 5.5);
        assert_eq!(COMBAT_MAX_HOLD_SCORE.value_as_f32(), 30.0);
        assert_eq!(WEAPON_CLUTTER_KNOCK_MULT.value_as_f32(), 750.0);
        assert_eq!(WEAPON_CLUTTER_KNOCK_MAX_WEAPON_MASS.value_as_f32(), 5.0);
        assert_eq!(WEAPON_CLUTTER_KNOCK_MIN_CLUTTER_MASS.value_as_f32(), 15.0);
        assert_eq!(WEAPON_CLUTTER_KNOCK_BIPED_SCALE.value_as_f32(), 5.0);
        assert_eq!(BLOOD_PARTICLE_DEFAULT.value_bits(), 0x00de_d580);
        assert_eq!(DISMEMBER_PARTICLE_DEFAULT.value_bits(), 0x00de_d5b0);
        assert_eq!(DISMEMBER_ROBOT_PARTICLE_DEFAULT.value_bits(), 0x00de_d5e8);
        assert_eq!(BLOOD_TEXTURE_DEFAULT.value_bits(), 0x00de_d624);
    }

    #[test]
    fn register_inserts_each_thirty_first_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_FIRST_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_FIRST_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_FIRST_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_second_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("sBloodParticleMeleeDefault", 0x00de_d654),
            ("sImpactParticleMetalDefault", 0x00de_d694),
            ("sImpactParticleConcreteDefault", 0x00de_d6d4),
            ("sImpactParticleWoodDefault", 0x00de_d71c),
            ("fDeathForceForceMin", 0x420c_0000),
            ("fDeathForceForceMax", 0x42aa_0000),
            ("fDeathForceDamageMin", 0x0000_0000),
            ("fDeathForceDamageMax", 0x4248_0000),
            ("fDeathForceRangedForceMin", 0x41a0_0000),
            ("fDeathForceRangedForceMax", 0x4220_0000),
            ("fDeathForceRangedDamageMin", 0x3dcc_cccd),
            ("fDeathForceRangedDamageMax", 0x4120_0000),
            ("iAINPCRacePowerChance", 0x0000_0005),
            ("sNormalWeaponsResisted", 0x00de_d83c),
            ("iCombatHighPriorityModifier", 0x0000_0064),
            ("fAICombatUnreachableTargetPriorityMult", 0x3f66_6666),
            ("fAICombatNoTargetLOSPriorityMult", 0x3f80_0000),
            ("iPerkAttackDisarmChance", 0x0000_0005),
            ("iPerkBlockDisarmChance", 0x0000_0005),
            ("iPerkBlockStaggerChance", 0x0000_0005),
            ("iPerkMarksmanKnockdownChance", 0x0000_0005),
            ("iPerkMarksmanParalyzeChance", 0x0000_0005),
            ("iPerkHandToHandBlockRecoilChance", 0x0000_0019),
            ("fPerkLightArmorMasterRatingMult", 0x3fc0_0000),
            ("iPerkLightArmorMasterMinSum", 0x0000_0005),
        ];
        for (setting, (name, bits)) in THIRTY_SECOND_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(BLOOD_PARTICLE_MELEE_DEFAULT.value_bits(), 0x00de_d654);
        assert_eq!(IMPACT_PARTICLE_METAL_DEFAULT.value_bits(), 0x00de_d694);
        assert_eq!(IMPACT_PARTICLE_CONCRETE_DEFAULT.value_bits(), 0x00de_d6d4);
        assert_eq!(IMPACT_PARTICLE_WOOD_DEFAULT.value_bits(), 0x00de_d71c);
        assert_eq!(DEATH_FORCE_FORCE_MIN.value_as_f32(), 35.0);
        assert_eq!(DEATH_FORCE_FORCE_MAX.value_as_f32(), 85.0);
        assert_eq!(DEATH_FORCE_DAMAGE_MIN.value_as_f32(), 0.0);
        assert_eq!(DEATH_FORCE_DAMAGE_MAX.value_as_f32(), 50.0);
        assert_eq!(DEATH_FORCE_RANGED_FORCE_MIN.value_as_f32(), 20.0);
        assert_eq!(DEATH_FORCE_RANGED_FORCE_MAX.value_as_f32(), 40.0);
        assert_eq!(DEATH_FORCE_RANGED_DAMAGE_MIN.value_as_f32(), 0.1);
        assert_eq!(DEATH_FORCE_RANGED_DAMAGE_MAX.value_as_f32(), 10.0);
        assert_eq!(AINPC_RACE_POWER_CHANCE.value_as_i32(), 5);
        assert_eq!(NORMAL_WEAPONS_RESISTED.value_bits(), 0x00de_d83c);
        assert_eq!(COMBAT_HIGH_PRIORITY_MODIFIER.value_as_i32(), 100);
        assert_eq!(AI_COMBAT_UNREACHABLE_TARGET_PRIORITY_MULT.value_as_f32(), 0.9);
        assert_eq!(AI_COMBAT_NO_TARGET_LOS_PRIORITY_MULT.value_as_f32(), 1.0);
        assert_eq!(PERK_ATTACK_DISARM_CHANCE.value_as_i32(), 5);
        assert_eq!(PERK_BLOCK_DISARM_CHANCE.value_as_i32(), 5);
        assert_eq!(PERK_BLOCK_STAGGER_CHANCE.value_as_i32(), 5);
        assert_eq!(PERK_MARKSMAN_KNOCKDOWN_CHANCE.value_as_i32(), 5);
        assert_eq!(PERK_MARKSMAN_PARALYZE_CHANCE.value_as_i32(), 5);
        assert_eq!(PERK_HAND_TO_HAND_BLOCK_RECOIL_CHANCE.value_as_i32(), 25);
        assert_eq!(PERK_LIGHT_ARMOR_MASTER_RATING_MULT.value_as_f32(), 1.5);
        assert_eq!(PERK_LIGHT_ARMOR_MASTER_MIN_SUM.value_as_i32(), 5);
    }

    #[test]
    fn register_inserts_each_thirty_second_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_SECOND_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_SECOND_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_SECOND_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_third_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCombatGiantCreatureReachMult", 0x4000_0000),
            ("fCreatureDefaultTurningSpeed", 0x4234_0000),
            ("iCombatCastDrainMinimumValue", 0x0000_0001),
            ("fCombatLineOfSightTimer", 0x3e80_0000),
            ("fCombatCollectAlliesTimer", 0x3f80_0000),
            ("fCombatMonitorBuffsTimer", 0x4040_0000),
            ("fCombatInTheWayTimer", 0x3f80_0000),
            ("fCombatBuffStandoffTimer", 0x4040_0000),
            ("fCombatBuffMaxTimer", 0x40c0_0000),
            ("fCombatRangedStandoffTimer", 0x40c0_0000),
            ("iAICombatMaxAllySummonCount", 0x0000_0003),
            ("fAICombatNoAreaEffectAllyDistance", 0x43af_0000),
            ("fAICombatTargetUnreachablePriorityMult", 0x3e80_0000),
            ("fAIUpdateMovementRestrictionsDistance", 0x4240_0000),
            ("iAICombatRestoreHealthPercentage", 0x0000_001e),
            ("iAICombatRestoreMagickaPercentage", 0x0000_001e),
            ("iAICombatRestoreFatiguePercentage", 0x0000_001e),
            ("fAIMagicTimer", 0x4040_0000),
            ("iAICombatMinDetection", 0xffff_ffce),
            ("sActivateNPCCalmed", 0x00de_dbf4),
            ("sActivateCreatureCalmed", 0x00de_dc28),
            ("fCombatVulnerabilityMod", 0x3dcc_cccd),
            ("fCombatRelativeDamageMod", 0x42c8_0000),
            ("fCombatDamageScale", 0x3f00_0000),
            ("fCombatDistanceMin", 0x43c8_0000),
        ];
        for (setting, (name, bits)) in THIRTY_THIRD_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(COMBAT_GIANT_CREATURE_REACH_MULT.value_as_f32(), 2.0);
        assert_eq!(CREATURE_DEFAULT_TURNING_SPEED.value_as_f32(), 45.0);
        assert_eq!(COMBAT_CAST_DRAIN_MINIMUM_VALUE.value_as_i32(), 1);
        assert_eq!(COMBAT_LINE_OF_SIGHT_TIMER.value_as_f32(), 0.25);
        assert_eq!(COMBAT_COLLECT_ALLIES_TIMER.value_as_f32(), 1.0);
        assert_eq!(COMBAT_MONITOR_BUFFS_TIMER.value_as_f32(), 3.0);
        assert_eq!(COMBAT_IN_THE_WAY_TIMER.value_as_f32(), 1.0);
        assert_eq!(COMBAT_BUFF_STANDOFF_TIMER.value_as_f32(), 3.0);
        assert_eq!(COMBAT_BUFF_MAX_TIMER.value_as_f32(), 6.0);
        assert_eq!(COMBAT_RANGED_STANDOFF_TIMER.value_as_f32(), 6.0);
        assert_eq!(AI_COMBAT_MAX_ALLY_SUMMON_COUNT.value_as_i32(), 3);
        assert_eq!(AI_COMBAT_NO_AREA_EFFECT_ALLY_DISTANCE.value_as_f32(), 350.0);
        assert_eq!(AI_COMBAT_TARGET_UNREACHABLE_PRIORITY_MULT.value_as_f32(), 0.25);
        assert_eq!(AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE.value_as_f32(), 48.0);
        assert_eq!(AI_COMBAT_RESTORE_HEALTH_PERCENTAGE.value_as_i32(), 30);
        assert_eq!(AI_COMBAT_RESTORE_MAGICKA_PERCENTAGE.value_as_i32(), 30);
        assert_eq!(AI_COMBAT_RESTORE_FATIGUE_PERCENTAGE.value_as_i32(), 30);
        assert_eq!(AI_MAGIC_TIMER.value_as_f32(), 3.0);
        assert_eq!(AI_COMBAT_MIN_DETECTION.value_as_i32(), -50);
        assert_eq!(ACTIVATE_NPC_CALMED.value_bits(), 0x00de_dbf4);
        assert_eq!(ACTIVATE_CREATURE_CALMED.value_bits(), 0x00de_dc28);
        assert_eq!(COMBAT_VULNERABILITY_MOD.value_as_f32(), 0.1);
        assert_eq!(COMBAT_RELATIVE_DAMAGE_MOD.value_as_f32(), 100.0);
        assert_eq!(COMBAT_DAMAGE_SCALE.value_as_f32(), 0.5);
        assert_eq!(COMBAT_DISTANCE_MIN.value_as_f32(), 400.0);
    }

    #[test]
    fn register_inserts_each_thirty_third_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_THIRD_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_THIRD_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_THIRD_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_fourth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCheckPositionFallDistance", 0x4290_0000),
            ("fAICombatSlopeDifference", 0x4240_0000),
            ("fPhysicsDamage1Mass", 0x4120_0000),
            ("fPhysicsDamage2Mass", 0x4248_0000),
            ("fPhysicsDamage3Mass", 0x42c8_0000),
            ("fPhysicsDamage1Damage", 0x3f80_0000),
            ("fPhysicsDamage2Damage", 0x40a0_0000),
            ("fPhysicsDamage3Damage", 0x4120_0000),
            ("fPhysicsDamageSpeedBase", 0x3f80_0000),
            ("fPhysicsDamageSpeedMult", 0x38d1_b717),
            ("fPhysicsDamageSpeedMin", 0x43fa_0000),
            ("fGetHitPainMult", 0x3fc0_0000),
            ("fBeamWidthDefault", 0x40a0_0000),
            ("iMessIntactLimbDismemberChance", 0x0000_004b),
            ("iMessIntactLimbExplodeBonus", 0x0000_0032),
            ("iMessCrippledLimbExplodeBonus", 0x0000_0032),
            ("iMessTargetedLimbExplodeBonus", 0x0000_0032),
            ("iMessTorsoExplodeChance", 0x0000_0032),
            ("iCombatCrippledTorsoHitStaggerChance", 0x0000_0032),
            ("iDismemberBloodDecalCount", 0x0000_000a),
            ("fExplodeLimbRemovalDelay", 0x3e80_0000),
            ("fExplodeLimbRemovalDelayVATS", 0x3e80_0000),
            ("fBloodSplatterDuration", 0x40a0_0000),
            ("fBloodSplatterFadeStart", 0x3f4c_cccd),
            ("fBloodSplatterMinSize", 0x3ccc_cccd),
        ];
        for (setting, (name, bits)) in THIRTY_FOURTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(CHECK_POSITION_FALL_DISTANCE.value_as_f32(), 72.0);
        assert_eq!(AI_COMBAT_SLOPE_DIFFERENCE.value_as_f32(), 48.0);
        assert_eq!(PHYSICS_DAMAGE1_MASS.value_as_f32(), 10.0);
        assert_eq!(PHYSICS_DAMAGE2_MASS.value_as_f32(), 50.0);
        assert_eq!(PHYSICS_DAMAGE3_MASS.value_as_f32(), 100.0);
        assert_eq!(PHYSICS_DAMAGE1_DAMAGE.value_as_f32(), 1.0);
        assert_eq!(PHYSICS_DAMAGE2_DAMAGE.value_as_f32(), 5.0);
        assert_eq!(PHYSICS_DAMAGE3_DAMAGE.value_as_f32(), 10.0);
        assert_eq!(PHYSICS_DAMAGE_SPEED_BASE.value_as_f32(), 1.0);
        assert_eq!(PHYSICS_DAMAGE_SPEED_MULT.value_as_f32(), 0.0001);
        assert_eq!(PHYSICS_DAMAGE_SPEED_MIN.value_as_f32(), 500.0);
        assert_eq!(GET_HIT_PAIN_MULT.value_as_f32(), 1.5);
        assert_eq!(BEAM_WIDTH_DEFAULT.value_as_f32(), 5.0);
        assert_eq!(MESS_INTACT_LIMB_DISMEMBER_CHANCE.value_as_i32(), 75);
        assert_eq!(MESS_INTACT_LIMB_EXPLODE_BONUS.value_as_i32(), 50);
        assert_eq!(MESS_CRIPPLED_LIMB_EXPLODE_BONUS.value_as_i32(), 50);
        assert_eq!(MESS_TARGETED_LIMB_EXPLODE_BONUS.value_as_i32(), 50);
        assert_eq!(MESS_TORSO_EXPLODE_CHANCE.value_as_i32(), 50);
        assert_eq!(COMBAT_CRIPPLED_TORSO_HIT_STAGGER_CHANCE.value_as_i32(), 50);
        assert_eq!(DISMEMBER_BLOOD_DECAL_COUNT.value_as_i32(), 10);
        assert_eq!(EXPLODE_LIMB_REMOVAL_DELAY.value_as_f32(), 0.25);
        assert_eq!(EXPLODE_LIMB_REMOVAL_DELAY_VATS.value_as_f32(), 0.25);
        assert_eq!(BLOOD_SPLATTER_DURATION.value_as_f32(), 5.0);
        assert_eq!(BLOOD_SPLATTER_FADE_START.value_as_f32(), 0.8);
        assert_eq!(BLOOD_SPLATTER_MIN_SIZE.value_as_f32(), 0.025);
    }

    #[test]
    fn register_inserts_each_thirty_fourth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_FOURTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_FOURTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_FOURTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_fifth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fBloodSplatterMaxSize", 0x3e00_0000),
            ("fBloodSplatterMinOpacity", 0x3dcc_cccd),
            ("fBloodSplatterMaxOpacity", 0x3f80_0000),
            ("fBloodSplatterMinOpacity2", 0x3dcc_cccd),
            ("fBloodSplatterMaxOpacity2", 0x3f80_0000),
            ("fBloodSplatterOpacityChance", 0x3f4c_cccd),
            ("fBloodSplatterFlareOffsetScale", 0x3edc_28f6),
            ("fBloodSplatterFlareSize", 0x3d85_1eb8),
            ("fBloodSplatterFlareMult", 0x3f80_0000),
            ("iBloodSplatterMaxCount", 0x0000_000a),
            ("sBloodSplatterAlpha01OPTFilename", 0x00de_e058),
            ("sBloodSplatterColor01OPTFilename", 0x00de_e0a4),
            ("sBloodSplatterFlare01Filename", 0x00de_e0f0),
            ("fBloodSplatterCountBase", 0x4000_0000),
            ("fBloodSplatterCountDamageBase", 0x0000_0000),
            ("fBloodSplatterCountDamageMult", 0x3dcc_cccd),
            ("fBloodSplatterCountRandomMargin", 0x3f80_0000),
            ("fCombatEnvironmentBloodChance", 0x3f40_0000),
            ("fCombatSneakAttackBonusMult", 0x4040_0000),
            ("fCombatDamageBonusSneakingMult", 0x3f80_0000),
            ("fCombatDamageBonusMeleeSneakingMult", 0x40a0_0000),
            ("fMinimumFatigue", 0xc1c8_0000),
            ("iWeaponCriticalHitDropChance", 0x0000_0064),
            ("fCombatPlayerLimbDamageMult", 0x3f00_0000),
            ("fCombatDismemberedLimbVelocity", 0x4120_0000),
        ];
        for (setting, (name, bits)) in THIRTY_FIFTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(BLOOD_SPLATTER_MAX_SIZE.value_as_f32(), 0.125);
        assert_eq!(BLOOD_SPLATTER_MIN_OPACITY.value_as_f32(), 0.1);
        assert_eq!(BLOOD_SPLATTER_MAX_OPACITY.value_as_f32(), 1.0);
        assert_eq!(BLOOD_SPLATTER_MIN_OPACITY2.value_as_f32(), 0.1);
        assert_eq!(BLOOD_SPLATTER_MAX_OPACITY2.value_as_f32(), 1.0);
        assert_eq!(BLOOD_SPLATTER_OPACITY_CHANCE.value_as_f32(), 0.8);
        assert_eq!(BLOOD_SPLATTER_FLARE_OFFSET_SCALE.value_as_f32(), 0.43);
        assert_eq!(BLOOD_SPLATTER_FLARE_SIZE.value_as_f32(), 0.065);
        assert_eq!(BLOOD_SPLATTER_FLARE_MULT.value_as_f32(), 1.0);
        assert_eq!(BLOOD_SPLATTER_MAX_COUNT.value_as_i32(), 10);
        assert_eq!(BLOOD_SPLATTER_ALPHA01_OPT_FILENAME.value_bits(), 0x00de_e058);
        assert_eq!(BLOOD_SPLATTER_COLOR01_OPT_FILENAME.value_bits(), 0x00de_e0a4);
        assert_eq!(BLOOD_SPLATTER_FLARE01_FILENAME.value_bits(), 0x00de_e0f0);
        assert_eq!(BLOOD_SPLATTER_COUNT_BASE.value_as_f32(), 2.0);
        assert_eq!(BLOOD_SPLATTER_COUNT_DAMAGE_BASE.value_as_f32(), 0.0);
        assert_eq!(BLOOD_SPLATTER_COUNT_DAMAGE_MULT.value_as_f32(), 0.1);
        assert_eq!(BLOOD_SPLATTER_COUNT_RANDOM_MARGIN.value_as_f32(), 1.0);
        assert_eq!(COMBAT_ENVIRONMENT_BLOOD_CHANCE.value_as_f32(), 0.75);
        assert_eq!(COMBAT_SNEAK_ATTACK_BONUS_MULT.value_as_f32(), 3.0);
        assert_eq!(COMBAT_DAMAGE_BONUS_SNEAKING_MULT.value_as_f32(), 1.0);
        assert_eq!(COMBAT_DAMAGE_BONUS_MELEE_SNEAKING_MULT.value_as_f32(), 5.0);
        assert_eq!(MINIMUM_FATIGUE.value_as_f32(), -25.0);
        assert_eq!(WEAPON_CRITICAL_HIT_DROP_CHANCE.value_as_i32(), 100);
        assert_eq!(COMBAT_PLAYER_LIMB_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(COMBAT_DISMEMBERED_LIMB_VELOCITY.value_as_f32(), 10.0);
    }

    #[test]
    fn register_inserts_each_thirty_fifth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_FIFTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_FIFTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_FIFTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_sixth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCombatUnarmedCritDamageMult", 0x3f00_0000),
            ("fAIExplosiveWeaponDamageMult", 0x3f80_0000),
            ("fAIExplosiveWeaponRangeMult", 0x3f80_0000),
            ("fDamageArmConditionMult", 0x3f4c_cccd),
            ("fDamageArmConditionBase", 0x3e4c_cccd),
            ("iMinClipSizeToAddReloadDelay", 0x0000_0002),
            ("fUnarmedNPCDPSMult", 0x3fc8_f5c3),
            ("fUnarmedCreatureDPSMult", 0x3f80_0000),
            ("fUnarmedDamageMult", 0x3f00_0000),
            ("fVATSDamageToWeaponMult", 0x4000_0000),
            ("fDamageToWeaponGunMult", 0x3c23_d70a),
            ("fDamageToWeaponEnergyMult", 0x3c23_d70a),
            ("fDamageToWeaponLauncherMult", 0x3c23_d70a),
            ("fDamageToWeaponMeleeMult", 0x3c23_d70a),
            ("fArmorRatingMax", 0x3f80_0000),
            ("fArmorRatingBase", 0x3eb3_3333),
            ("fArmorRatingMult", 0x3f80_0000),
            ("fArmorRatingConditionBase", 0x0000_0000),
            ("fArmorRatingConditionMult", 0x3f80_0000),
            ("fKnockdownBaseHealthThreshold", 0x4296_0000),
            ("fKnockdownCurrentHealthThreshold", 0x41c8_0000),
            ("fPerkSneakAttackMeleeNoviceMult", 0x4080_0000),
            ("fPerkSneakAttackMarksmanNoviceMult", 0x40c0_0000),
            ("fPerkSneakAttackMeleeApprenticeMult", 0x40c0_0000),
            ("fPerkSneakAttackMarksmanApprenticeMult", 0x4100_0000),
        ];
        for (setting, (name, bits)) in THIRTY_SIXTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(COMBAT_UNARMED_CRIT_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(AI_EXPLOSIVE_WEAPON_DAMAGE_MULT.value_as_f32(), 1.0);
        assert_eq!(AI_EXPLOSIVE_WEAPON_RANGE_MULT.value_as_f32(), 1.0);
        assert_eq!(DAMAGE_ARM_CONDITION_MULT.value_as_f32(), 0.8);
        assert_eq!(DAMAGE_ARM_CONDITION_BASE.value_as_f32(), 0.2);
        assert_eq!(MIN_CLIP_SIZE_TO_ADD_RELOAD_DELAY.value_as_i32(), 2);
        assert_eq!(UNARMED_NPCDPS_MULT.value_as_f32(), 1.57);
        assert_eq!(UNARMED_CREATURE_DPS_MULT.value_as_f32(), 1.0);
        assert_eq!(UNARMED_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(VATS_DAMAGE_TO_WEAPON_MULT.value_as_f32(), 2.0);
        assert_eq!(DAMAGE_TO_WEAPON_GUN_MULT.value_as_f32(), 0.01);
        assert_eq!(DAMAGE_TO_WEAPON_ENERGY_MULT.value_as_f32(), 0.01);
        assert_eq!(DAMAGE_TO_WEAPON_LAUNCHER_MULT.value_as_f32(), 0.01);
        assert_eq!(DAMAGE_TO_WEAPON_MELEE_MULT.value_as_f32(), 0.01);
        assert_eq!(ARMOR_RATING_MAX.value_as_f32(), 1.0);
        assert_eq!(ARMOR_RATING_BASE.value_as_f32(), 0.35);
        assert_eq!(ARMOR_RATING_MULT.value_as_f32(), 1.0);
        assert_eq!(ARMOR_RATING_CONDITION_BASE.value_as_f32(), 0.0);
        assert_eq!(ARMOR_RATING_CONDITION_MULT.value_as_f32(), 1.0);
        assert_eq!(KNOCKDOWN_BASE_HEALTH_THRESHOLD.value_as_f32(), 75.0);
        assert_eq!(KNOCKDOWN_CURRENT_HEALTH_THRESHOLD.value_as_f32(), 25.0);
        assert_eq!(PERK_SNEAK_ATTACK_MELEE_NOVICE_MULT.value_as_f32(), 4.0);
        assert_eq!(PERK_SNEAK_ATTACK_MARKSMAN_NOVICE_MULT.value_as_f32(), 6.0);
        assert_eq!(PERK_SNEAK_ATTACK_MELEE_APPRENTICE_MULT.value_as_f32(), 6.0);
        assert_eq!(PERK_SNEAK_ATTACK_MARKSMAN_APPRENTICE_MULT.value_as_f32(), 8.0);
    }

    #[test]
    fn register_inserts_each_thirty_sixth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_SIXTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_SIXTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_SIXTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_seventh_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPerkSneakAttackMeleeJourneymanMult", 0x40c0_0000),
            ("fPerkSneakAttackMarksmanJourneymanMult", 0x4100_0000),
            ("fPerkSneakAttackMeleeExpertMult", 0x40c0_0000),
            ("fPerkSneakAttackMarksmanExpertMult", 0x4100_0000),
            ("fPerkSneakAttackMeleeMasterMult", 0x40c0_0000),
            ("fPerkSneakAttackMarksmanMasterMult", 0x4100_0000),
            ("iCombatDismemberPartChance", 0x0000_0019),
            ("iCombatExplodePartChance", 0x0000_0005),
            ("fVATSThrownWeaponRangeMult", 0x4000_0000),
            ("fVATSMaxChance", 0x42be_0000),
            ("fVATSRangeSpreadMax", 0x4000_0000),
            ("fVATSHitChanceMult", 0x3f80_0000),
            ("fVATSDistanceFactor", 0x4000_0000),
            ("fVATSSpreadMult", 0x3f80_0000),
            ("fVATSScreenPercentFactor", 0x3f80_0000),
            ("fVATSMeleeChanceMult", 0x3f80_0000),
            ("fVATSSkillFactor", 0x3f80_0000),
            ("fVATSMeleeArmConditionMult", 0x3f4c_cccd),
            ("fVATSMeleeArmConditionBase", 0x3e4c_cccd),
            ("fVATSStealthMult", 0x3f00_0000),
            ("fVATSGrenadeTargetArea", 0x41c8_0000),
            ("fVATSGrenadeTargetMelee", 0x3f40_0000),
            ("fVATSDestructibleMult", 0x3fa0_0000),
            ("fVATSGrenadeChanceMult", 0x3f80_0000),
            ("fVATSGrenadeRangeMult", 0x4000_0000),
        ];
        for (setting, (name, bits)) in THIRTY_SEVENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PERK_SNEAK_ATTACK_MELEE_JOURNEYMAN_MULT.value_as_f32(), 6.0);
        assert_eq!(PERK_SNEAK_ATTACK_MARKSMAN_JOURNEYMAN_MULT.value_as_f32(), 8.0);
        assert_eq!(PERK_SNEAK_ATTACK_MELEE_EXPERT_MULT.value_as_f32(), 6.0);
        assert_eq!(PERK_SNEAK_ATTACK_MARKSMAN_EXPERT_MULT.value_as_f32(), 8.0);
        assert_eq!(PERK_SNEAK_ATTACK_MELEE_MASTER_MULT.value_as_f32(), 6.0);
        assert_eq!(PERK_SNEAK_ATTACK_MARKSMAN_MASTER_MULT.value_as_f32(), 8.0);
        assert_eq!(COMBAT_DISMEMBER_PART_CHANCE.value_as_i32(), 25);
        assert_eq!(COMBAT_EXPLODE_PART_CHANCE.value_as_i32(), 5);
        assert_eq!(VATS_THROWN_WEAPON_RANGE_MULT.value_as_f32(), 2.0);
        assert_eq!(VATS_MAX_CHANCE.value_as_f32(), 95.0);
        assert_eq!(VATS_RANGE_SPREAD_MAX.value_as_f32(), 2.0);
        assert_eq!(VATS_HIT_CHANCE_MULT.value_as_f32(), 1.0);
        assert_eq!(VATS_DISTANCE_FACTOR.value_as_f32(), 2.0);
        assert_eq!(VATS_SPREAD_MULT.value_as_f32(), 1.0);
        assert_eq!(VATS_SCREEN_PERCENT_FACTOR.value_as_f32(), 1.0);
        assert_eq!(VATS_MELEE_CHANCE_MULT.value_as_f32(), 1.0);
        assert_eq!(VATS_SKILL_FACTOR.value_as_f32(), 1.0);
        assert_eq!(VATS_MELEE_ARM_CONDITION_MULT.value_as_f32(), 0.8);
        assert_eq!(VATS_MELEE_ARM_CONDITION_BASE.value_as_f32(), 0.2);
        assert_eq!(VATS_STEALTH_MULT.value_as_f32(), 0.5);
        assert_eq!(VATS_GRENADE_TARGET_AREA.value_as_f32(), 25.0);
        assert_eq!(VATS_GRENADE_TARGET_MELEE.value_as_f32(), 0.75);
        assert_eq!(VATS_DESTRUCTIBLE_MULT.value_as_f32(), 1.25);
        assert_eq!(VATS_GRENADE_CHANCE_MULT.value_as_f32(), 1.0);
        assert_eq!(VATS_GRENADE_RANGE_MULT.value_as_f32(), 2.0);
    }

    #[test]
    fn register_inserts_each_thirty_seventh_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_SEVENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_SEVENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_SEVENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_eighth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fVATSGrenadeRangeMin", 0x4300_0000),
            ("fVATSGrenadeSkillFactor", 0x3ecc_cccd),
            ("fVATSRangeSpreadUncertainty", 0x3e4c_cccd),
            ("fCombatGrenadeBounceTimeMin", 0x3f00_0000),
            ("fCombatGrenadeBounceTimeMax", 0x40a0_0000),
            ("fBSUnitsPerFoot", 0x41b0_0000),
            ("iActorLuckSkillBase", 0xffff_ffec),
            ("fActorLuckSkillMult", 0x3ecc_cccd),
            ("fArmorWeightLightMaxMod", 0x3f19_999a),
            ("iArmorBaseSkill", 0x0000_0032),
            ("fActorWeaponDesirabilityDamageMult", 0x3f00_0000),
            ("fActorWeaponDesirabilitySkillMult", 0x4120_0000),
            ("fActorArmorDesirabilityDamageMult", 0x3f00_0000),
            ("fActorArmorDesirabilitySkillMult", 0x4120_0000),
            ("fValueofItemForNoOwnership", 0x4234_0000),
            ("fMoveEncumEffect", 0x3ecc_cccd),
            ("fMoveEncumEffectNoWea", 0x3e99_999a),
            ("fMoveRunMult", 0x4080_0000),
            ("fMoveWeightMin", 0x0000_0000),
            ("fMoveWeightMax", 0x4316_0000),
            ("fMoveNoWeaponMult", 0x3f8c_cccd),
            ("fMoveSneakMult", 0x3f19_999a),
            ("fMoveBaseSpeed", 0x42aa_0000),
            ("fMoveLegConditionMult", 0x3f66_6666),
            ("fMoveSwimWalkBase", 0x3f00_0000),
        ];
        for (setting, (name, bits)) in THIRTY_EIGHTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(VATS_GRENADE_RANGE_MIN.value_as_f32(), 128.0);
        assert_eq!(VATS_GRENADE_SKILL_FACTOR.value_as_f32(), 0.4);
        assert_eq!(VATS_RANGE_SPREAD_UNCERTAINTY.value_as_f32(), 0.2);
        assert_eq!(COMBAT_GRENADE_BOUNCE_TIME_MIN.value_as_f32(), 0.5);
        assert_eq!(COMBAT_GRENADE_BOUNCE_TIME_MAX.value_as_f32(), 5.0);
        assert_eq!(BS_UNITS_PER_FOOT.value_as_f32(), 22.0);
        assert_eq!(ACTOR_LUCK_SKILL_BASE.value_as_i32(), -20);
        assert_eq!(ACTOR_LUCK_SKILL_MULT.value_as_f32(), 0.4);
        assert_eq!(ARMOR_WEIGHT_LIGHT_MAX_MOD.value_as_f32(), 0.6);
        assert_eq!(ARMOR_BASE_SKILL.value_as_i32(), 50);
        assert_eq!(ACTOR_WEAPON_DESIRABILITY_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(ACTOR_WEAPON_DESIRABILITY_SKILL_MULT.value_as_f32(), 10.0);
        assert_eq!(ACTOR_ARMOR_DESIRABILITY_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(ACTOR_ARMOR_DESIRABILITY_SKILL_MULT.value_as_f32(), 10.0);
        assert_eq!(VALUEOF_ITEM_FOR_NO_OWNERSHIP.value_as_f32(), 45.0);
        assert_eq!(MOVE_ENCUM_EFFECT.value_as_f32(), 0.4);
        assert_eq!(MOVE_ENCUM_EFFECT_NO_WEA.value_as_f32(), 0.3);
        assert_eq!(MOVE_RUN_MULT.value_as_f32(), 4.0);
        assert_eq!(MOVE_WEIGHT_MIN.value_as_f32(), 0.0);
        assert_eq!(MOVE_WEIGHT_MAX.value_as_f32(), 150.0);
        assert_eq!(MOVE_NO_WEAPON_MULT.value_as_f32(), 1.1);
        assert_eq!(MOVE_SNEAK_MULT.value_as_f32(), 0.6);
        assert_eq!(MOVE_BASE_SPEED.value_as_f32(), 85.0);
        assert_eq!(MOVE_LEG_CONDITION_MULT.value_as_f32(), 0.9);
        assert_eq!(MOVE_SWIM_WALK_BASE.value_as_f32(), 0.5);
    }

    #[test]
    fn register_inserts_each_thirty_eighth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_EIGHTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_EIGHTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_EIGHTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn thirty_ninth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fMoveSwimWalkAthleticsMult", 0x3ca3_d70a),
            ("fMoveSwimRunBase", 0x3f00_0000),
            ("fMoveSwimRunAthleticsMult", 0x3dcc_cccd),
            ("fMoveMinFlySpeed", 0x40a0_0000),
            ("fMoveMaxFlySpeed", 0x4396_0000),
            ("fJumpFallHeightMin", 0x4380_0000),
            ("fJumpFallHeightExponent", 0x4000_0000),
            ("fJumpFallHeightMult", 0x3ccc_cccd),
            ("fJumpFallVelocityMin", 0x4416_0000),
            ("fJumpFallSkillBase", 0x3fa0_0000),
            ("fJumpFallSkillMult", 0xbc23_d70a),
            ("fJumpFallRiderMult", 0x0000_0000),
            ("fJumpHeightMin", 0x4280_0000),
            ("fJumpSwimmingMult", 0x4000_0000),
            ("fJumpDoubleMult", 0x3f00_0000),
            ("fJumpMoveBase", 0x0000_0000),
            ("fJumpMoveMult", 0x3e99_999a),
            ("iPerkHeavyArmorJumpSum", 0x0000_0023),
            ("iPerkHeavyArmorSinkSum", 0x0000_0023),
            ("fPerkHeavyArmorSinkGravityMult", 0x4170_0000),
            ("fPerkHeavyArmorExpertSpeedMult", 0x3f00_0000),
            ("fPerkHeavyArmorMasterSpeedMult", 0x0000_0000),
            ("fPerkLightArmorExpertSpeedMult", 0x0000_0000),
            ("fPerkLightArmorNoviceDamageMult", 0x3fc0_0000),
            ("fPerkHeavyArmorNoviceDamageMult", 0x3fc0_0000),
        ];
        for (setting, (name, bits)) in THIRTY_NINTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(MOVE_SWIM_WALK_ATHLETICS_MULT.value_as_f32(), 0.02);
        assert_eq!(MOVE_SWIM_RUN_BASE.value_as_f32(), 0.5);
        assert_eq!(MOVE_SWIM_RUN_ATHLETICS_MULT.value_as_f32(), 0.1);
        assert_eq!(MOVE_MIN_FLY_SPEED.value_as_f32(), 5.0);
        assert_eq!(MOVE_MAX_FLY_SPEED.value_as_f32(), 300.0);
        assert_eq!(JUMP_FALL_HEIGHT_MIN.value_as_f32(), 256.0);
        assert_eq!(JUMP_FALL_HEIGHT_EXPONENT.value_as_f32(), 2.0);
        assert_eq!(JUMP_FALL_HEIGHT_MULT.value_as_f32(), 0.025);
        assert_eq!(JUMP_FALL_VELOCITY_MIN.value_as_f32(), 600.0);
        assert_eq!(JUMP_FALL_SKILL_BASE.value_as_f32(), 1.25);
        assert_eq!(JUMP_FALL_SKILL_MULT.value_as_f32(), -0.01);
        assert_eq!(JUMP_FALL_RIDER_MULT.value_as_f32(), 0.0);
        assert_eq!(JUMP_HEIGHT_MIN.value_as_f32(), 64.0);
        assert_eq!(JUMP_SWIMMING_MULT.value_as_f32(), 2.0);
        assert_eq!(JUMP_DOUBLE_MULT.value_as_f32(), 0.5);
        assert_eq!(JUMP_MOVE_BASE.value_as_f32(), 0.0);
        assert_eq!(JUMP_MOVE_MULT.value_as_f32(), 0.3);
        assert_eq!(PERK_HEAVY_ARMOR_JUMP_SUM.value_as_i32(), 35);
        assert_eq!(PERK_HEAVY_ARMOR_SINK_SUM.value_as_i32(), 35);
        assert_eq!(PERK_HEAVY_ARMOR_SINK_GRAVITY_MULT.value_as_f32(), 15.0);
        assert_eq!(PERK_HEAVY_ARMOR_EXPERT_SPEED_MULT.value_as_f32(), 0.5);
        assert_eq!(PERK_HEAVY_ARMOR_MASTER_SPEED_MULT.value_as_f32(), 0.0);
        assert_eq!(PERK_LIGHT_ARMOR_EXPERT_SPEED_MULT.value_as_f32(), 0.0);
        assert_eq!(PERK_LIGHT_ARMOR_NOVICE_DAMAGE_MULT.value_as_f32(), 1.5);
        assert_eq!(PERK_HEAVY_ARMOR_NOVICE_DAMAGE_MULT.value_as_f32(), 1.5);
    }

    #[test]
    fn register_inserts_each_thirty_ninth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in THIRTY_NINTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in THIRTY_NINTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in THIRTY_NINTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fortieth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPerkHeavyArmorJourneymanDamageMult", 0x3f00_0000),
            ("fPerkLightArmorJourneymanDamageMult", 0x3f00_0000),
            ("fPerkJumpFatigueExpertMult", 0x3f00_0000),
            ("iHorseTurnDegreesPerSecond", 0x0000_002d),
            ("iHorseTurnDegreesRampUpPerSecond", 0x0000_0050),
            ("fMinDistanceUseHorse", 0x461c_4000),
            ("fFallLegDamageMult", 0x3f00_0000),
            ("iFallLegDamageChance", 0x0000_0032),
            ("fFatigueReturnBase", 0x3f80_0000),
            ("fFatigueReturnMult", 0x0000_0000),
            ("fActorStrengthEncumbranceMult", 0x40a0_0000),
            ("fActorSwimBreathBase", 0x4120_0000),
            ("fActorSwimBreathMult", 0x3f00_0000),
            ("fActorSwimBreathDamage", 0x3e4c_cccd),
            ("fBarterBuyBase", 0x3fc0_0000),
            ("fBarterSellBase", 0x3f00_0000),
            ("fBarterBuyMult", 0xbf00_0000),
            ("fBarterSellMult", 0x3f00_0000),
            ("fItemConditionValueMult", 0x3d01_83f9),
            ("fItemConditionValueExp", 0x3fc0_0000),
            ("fItemConditionValueBase", 0x3e80_0000),
            ("fBarterDispBase", 0x3fc0_0000),
            ("fBarterHaggleDispMult", 0x3f00_0000),
            ("fBarterHaggleBase", 0x3f0c_cccd),
            ("fBarterHaggleMax", 0x4220_0000),
        ];
        for (setting, (name, bits)) in FORTIETH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PERK_HEAVY_ARMOR_JOURNEYMAN_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(PERK_LIGHT_ARMOR_JOURNEYMAN_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(PERK_JUMP_FATIGUE_EXPERT_MULT.value_as_f32(), 0.5);
        assert_eq!(HORSE_TURN_DEGREES_PER_SECOND.value_as_i32(), 45);
        assert_eq!(HORSE_TURN_DEGREES_RAMP_UP_PER_SECOND.value_as_i32(), 80);
        assert_eq!(MIN_DISTANCE_USE_HORSE.value_as_f32(), 10000.0);
        assert_eq!(FALL_LEG_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(FALL_LEG_DAMAGE_CHANCE.value_as_i32(), 50);
        assert_eq!(FATIGUE_RETURN_BASE.value_as_f32(), 1.0);
        assert_eq!(FATIGUE_RETURN_MULT.value_as_f32(), 0.0);
        assert_eq!(ACTOR_STRENGTH_ENCUMBRANCE_MULT.value_as_f32(), 5.0);
        assert_eq!(ACTOR_SWIM_BREATH_BASE.value_as_f32(), 10.0);
        assert_eq!(ACTOR_SWIM_BREATH_MULT.value_as_f32(), 0.5);
        assert_eq!(ACTOR_SWIM_BREATH_DAMAGE.value_as_f32(), 0.2);
        assert_eq!(BARTER_BUY_BASE.value_as_f32(), 1.5);
        assert_eq!(BARTER_SELL_BASE.value_as_f32(), 0.5);
        assert_eq!(BARTER_BUY_MULT.value_as_f32(), -0.5);
        assert_eq!(BARTER_SELL_MULT.value_as_f32(), 0.5);
        assert_eq!(ITEM_CONDITION_VALUE_MULT.value_as_f32(), 0.03162);
        assert_eq!(ITEM_CONDITION_VALUE_EXP.value_as_f32(), 1.5);
        assert_eq!(ITEM_CONDITION_VALUE_BASE.value_as_f32(), 0.25);
        assert_eq!(BARTER_DISP_BASE.value_as_f32(), 1.5);
        assert_eq!(BARTER_HAGGLE_DISP_MULT.value_as_f32(), 0.5);
        assert_eq!(BARTER_HAGGLE_BASE.value_as_f32(), 0.55);
        assert_eq!(BARTER_HAGGLE_MAX.value_as_f32(), 40.0);
    }

    #[test]
    fn register_inserts_each_fortieth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTIETH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTIETH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTIETH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_first_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fBarterHaggleCurve", 0x3f80_0000),
            ("fBarterDispositionMod", 0x3c23_d70a),
            ("iBarterDispositionPenalty", 0xffff_ffff),
            ("iPerkExtraBarterGoldMaster", 0x0000_00c8),
            ("fPerkAthleticsNoviceFatigueMult", 0x3f80_0000),
            ("fPerkAthleticsApprenticeFatigueMult", 0x3f40_0000),
            ("fPerkAthleticsJourneymanFatigueMult", 0x3f00_0000),
            ("fPerkAthleticsExpertFatigueMult", 0x3e80_0000),
            ("fPerkAthleticsMasterFatigueMult", 0x0000_0000),
            ("iLevelUpSkillCount", 0x0000_000a),
            ("iLevelUp01Mult", 0x0000_0002),
            ("iLevelUp02Mult", 0x0000_0002),
            ("iLevelUp03Mult", 0x0000_0002),
            ("iLevelUp04Mult", 0x0000_0002),
            ("iLevelUp05Mult", 0x0000_0003),
            ("iLevelUp06Mult", 0x0000_0003),
            ("iLevelUp07Mult", 0x0000_0003),
            ("iLevelUp08Mult", 0x0000_0004),
            ("iLevelUp09Mult", 0x0000_0004),
            ("iLevelUp10Mult", 0x0000_0005),
            ("fSkillUseSpecMult", 0x3f40_0000),
            ("fSkillUseMajorMult", 0x3f40_0000),
            ("fSkillUseMinorMult", 0x3fa0_0000),
            ("iCrimeGoldAttack", 0x0000_0028),
            ("iCrimeGoldMurder", 0x0000_03e8),
        ];
        for (setting, (name, bits)) in FORTY_FIRST_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(BARTER_HAGGLE_CURVE.value_as_f32(), 1.0);
        assert_eq!(BARTER_DISPOSITION_MOD.value_as_f32(), 0.01);
        assert_eq!(BARTER_DISPOSITION_PENALTY.value_as_i32(), -1);
        assert_eq!(PERK_EXTRA_BARTER_GOLD_MASTER.value_as_i32(), 200);
        assert_eq!(PERK_ATHLETICS_NOVICE_FATIGUE_MULT.value_as_f32(), 1.0);
        assert_eq!(PERK_ATHLETICS_APPRENTICE_FATIGUE_MULT.value_as_f32(), 0.75);
        assert_eq!(PERK_ATHLETICS_JOURNEYMAN_FATIGUE_MULT.value_as_f32(), 0.5);
        assert_eq!(PERK_ATHLETICS_EXPERT_FATIGUE_MULT.value_as_f32(), 0.25);
        assert_eq!(PERK_ATHLETICS_MASTER_FATIGUE_MULT.value_as_f32(), 0.0);
        assert_eq!(LEVEL_UP_SKILL_COUNT.value_as_i32(), 10);
        assert_eq!(LEVEL_UP01_MULT.value_as_i32(), 2);
        assert_eq!(LEVEL_UP02_MULT.value_as_i32(), 2);
        assert_eq!(LEVEL_UP03_MULT.value_as_i32(), 2);
        assert_eq!(LEVEL_UP04_MULT.value_as_i32(), 2);
        assert_eq!(LEVEL_UP05_MULT.value_as_i32(), 3);
        assert_eq!(LEVEL_UP06_MULT.value_as_i32(), 3);
        assert_eq!(LEVEL_UP07_MULT.value_as_i32(), 3);
        assert_eq!(LEVEL_UP08_MULT.value_as_i32(), 4);
        assert_eq!(LEVEL_UP09_MULT.value_as_i32(), 4);
        assert_eq!(LEVEL_UP10_MULT.value_as_i32(), 5);
        assert_eq!(SKILL_USE_SPEC_MULT.value_as_f32(), 0.75);
        assert_eq!(SKILL_USE_MAJOR_MULT.value_as_f32(), 0.75);
        assert_eq!(SKILL_USE_MINOR_MULT.value_as_f32(), 1.25);
        assert_eq!(CRIME_GOLD_ATTACK.value_as_i32(), 40);
        assert_eq!(CRIME_GOLD_MURDER.value_as_i32(), 1000);
    }

    #[test]
    fn register_inserts_each_forty_first_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_FIRST_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_FIRST_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_FIRST_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_second_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fCrimeGoldSteal", 0x3f00_0000),
            ("iCrimeGoldPickpocket", 0x0000_0019),
            ("iCrimeGoldTresspass", 0x0000_0005),
            ("iCrimeGoldStealHorse", 0x0000_0019),
            ("iCrimeGoldMinValue", 0x0000_000a),
            ("fCrimeDispAttack", 0xc120_0000),
            ("fCrimeDispMurder", 0xc248_0000),
            ("fCrimeDispSteal", 0xbf00_0000),
            ("fCrimeDispPickpocket", 0xc1c8_0000),
            ("fCrimeDispTresspass", 0xc1a0_0000),
            ("fCrimeDispPersonal", 0x4000_0000),
            ("iCrimeDaysInPrisonMod", 0x0000_0064),
            ("fMaximumWind", 0x4380_0000),
            ("fStatsHealthStartMult", 0x3f00_0000),
            ("fStatsHealthLevelMult", 0x3dcc_cccd),
            ("fPCBaseMagickaMult", 0x3f00_0000),
            ("fNPCBaseMagickaMult", 0x3e4c_cccd),
            ("fPCBaseHealthMult", 0x4000_0000),
            ("iTrainingSkills", 0x0000_0005),
            ("fTorchLightLevelMorning", 0x3f19_999a),
            ("fTorchLightLevelNight", 0x3f99_999a),
            ("fTorchLightLevelInterior", 0x4220_0000),
            ("fTrainingCostMult", 0x3f80_0000),
            ("fPersAdmireAggr", 0xc0a0_0000),
            ("fPersAdmireConf", 0x3f80_0000),
        ];
        for (setting, (name, bits)) in FORTY_SECOND_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(CRIME_GOLD_STEAL.value_as_f32(), 0.5);
        assert_eq!(CRIME_GOLD_PICKPOCKET.value_as_i32(), 25);
        assert_eq!(CRIME_GOLD_TRESSPASS.value_as_i32(), 5);
        assert_eq!(CRIME_GOLD_STEAL_HORSE.value_as_i32(), 25);
        assert_eq!(CRIME_GOLD_MIN_VALUE.value_as_i32(), 10);
        assert_eq!(CRIME_DISP_ATTACK.value_as_f32(), -10.0);
        assert_eq!(CRIME_DISP_MURDER.value_as_f32(), -50.0);
        assert_eq!(CRIME_DISP_STEAL.value_as_f32(), -0.5);
        assert_eq!(CRIME_DISP_PICKPOCKET.value_as_f32(), -25.0);
        assert_eq!(CRIME_DISP_TRESSPASS.value_as_f32(), -20.0);
        assert_eq!(CRIME_DISP_PERSONAL.value_as_f32(), 2.0);
        assert_eq!(CRIME_DAYS_IN_PRISON_MOD.value_as_i32(), 100);
        assert_eq!(MAXIMUM_WIND.value_as_f32(), 256.0);
        assert_eq!(STATS_HEALTH_START_MULT.value_as_f32(), 0.5);
        assert_eq!(STATS_HEALTH_LEVEL_MULT.value_as_f32(), 0.1);
        assert_eq!(PC_BASE_MAGICKA_MULT.value_as_f32(), 0.5);
        assert_eq!(NPC_BASE_MAGICKA_MULT.value_as_f32(), 0.2);
        assert_eq!(PC_BASE_HEALTH_MULT.value_as_f32(), 2.0);
        assert_eq!(TRAINING_SKILLS.value_as_i32(), 5);
        assert_eq!(TORCH_LIGHT_LEVEL_MORNING.value_as_f32(), 0.6);
        assert_eq!(TORCH_LIGHT_LEVEL_NIGHT.value_as_f32(), 1.2);
        assert_eq!(TORCH_LIGHT_LEVEL_INTERIOR.value_as_f32(), 40.0);
        assert_eq!(TRAINING_COST_MULT.value_as_f32(), 1.0);
        assert_eq!(PERS_ADMIRE_AGGR.value_as_f32(), -5.0);
        assert_eq!(PERS_ADMIRE_CONF.value_as_f32(), 1.0);
    }

    #[test]
    fn register_inserts_each_forty_second_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_SECOND_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_SECOND_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_SECOND_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_third_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPersAdmireEner", 0xc000_0000),
            ("fPersAdmireResp", 0x4000_0000),
            ("fPersAdmireStre", 0x3f80_0000),
            ("fPersAdmireIntel", 0xbf80_0000),
            ("fPersAdmireWillp", 0xc000_0000),
            ("fPersAdmirePers", 0xbf80_0000),
            ("fPersJokeAggr", 0x40a0_0000),
            ("fPersJokeConf", 0xbf80_0000),
            ("fPersJokeEner", 0x4000_0000),
            ("fPersJokeResp", 0xc000_0000),
            ("fPersJokeStre", 0x3f80_0000),
            ("fPersJokeIntel", 0xc000_0000),
            ("fPersJokeWillp", 0x4000_0000),
            ("fPersJokePers", 0x3f80_0000),
            ("fPersBullyAggr", 0xc120_0000),
            ("fPersBullyConf", 0x4000_0000),
            ("fPersBullyEner", 0x3f80_0000),
            ("fPersBullyResp", 0xbf80_0000),
            ("fPersBullyStre", 0x4000_0000),
            ("fPersBullyIntel", 0xbf80_0000),
            ("fPersBullyWillp", 0x3f80_0000),
            ("fPersBullyPers", 0xc000_0000),
            ("fPersBoastAggr", 0x4120_0000),
            ("fPersBoastConf", 0xc000_0000),
            ("fPersBoastEner", 0xbf80_0000),
        ];
        for (setting, (name, bits)) in FORTY_THIRD_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PERS_ADMIRE_ENER.value_as_f32(), -2.0);
        assert_eq!(PERS_ADMIRE_RESP.value_as_f32(), 2.0);
        assert_eq!(PERS_ADMIRE_STRE.value_as_f32(), 1.0);
        assert_eq!(PERS_ADMIRE_INTEL.value_as_f32(), -1.0);
        assert_eq!(PERS_ADMIRE_WILLP.value_as_f32(), -2.0);
        assert_eq!(PERS_ADMIRE_PERS.value_as_f32(), -1.0);
        assert_eq!(PERS_JOKE_AGGR.value_as_f32(), 5.0);
        assert_eq!(PERS_JOKE_CONF.value_as_f32(), -1.0);
        assert_eq!(PERS_JOKE_ENER.value_as_f32(), 2.0);
        assert_eq!(PERS_JOKE_RESP.value_as_f32(), -2.0);
        assert_eq!(PERS_JOKE_STRE.value_as_f32(), 1.0);
        assert_eq!(PERS_JOKE_INTEL.value_as_f32(), -2.0);
        assert_eq!(PERS_JOKE_WILLP.value_as_f32(), 2.0);
        assert_eq!(PERS_JOKE_PERS.value_as_f32(), 1.0);
        assert_eq!(PERS_BULLY_AGGR.value_as_f32(), -10.0);
        assert_eq!(PERS_BULLY_CONF.value_as_f32(), 2.0);
        assert_eq!(PERS_BULLY_ENER.value_as_f32(), 1.0);
        assert_eq!(PERS_BULLY_RESP.value_as_f32(), -1.0);
        assert_eq!(PERS_BULLY_STRE.value_as_f32(), 2.0);
        assert_eq!(PERS_BULLY_INTEL.value_as_f32(), -1.0);
        assert_eq!(PERS_BULLY_WILLP.value_as_f32(), 1.0);
        assert_eq!(PERS_BULLY_PERS.value_as_f32(), -2.0);
        assert_eq!(PERS_BOAST_AGGR.value_as_f32(), 10.0);
        assert_eq!(PERS_BOAST_CONF.value_as_f32(), -2.0);
        assert_eq!(PERS_BOAST_ENER.value_as_f32(), -1.0);
    }

    #[test]
    fn register_inserts_each_forty_third_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_THIRD_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_THIRD_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_THIRD_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_fourth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPersBoastResp", 0x3f80_0000),
            ("fPersBoastStre", 0x3f80_0000),
            ("fPersBoastIntel", 0x4000_0000),
            ("fPersBoastWillp", 0xbf80_0000),
            ("fPersBoastPers", 0xc000_0000),
            ("iPersuasionPower1", 0x0000_0005),
            ("iPersuasionPower2", 0x0000_0014),
            ("iPersuasionPower3", 0x0000_0028),
            ("iPersuasionAngleMin", 0x0000_000a),
            ("iPersuasionAngleMax", 0x0000_005a),
            ("iPersuasionBribeGold", 0x0000_000a),
            ("iPersuasionDemandGold", 0x0000_000a),
            ("iPersuasionOuter", 0x0000_0032),
            ("iPersuasionMiddle", 0x0000_0019),
            ("iPersuasionInner", 0x0000_000f),
            ("iPersuasionDemandDisposition", 0xffff_fffe),
            ("fDetectionTimerSetting", 0x3e99_999a),
            ("iDeathDropWeaponChance", 0x0000_0000),
            ("fSpeechCraftBase", 0x42c8_0000),
            ("fSpeechCraftMult", 0x3f80_0000),
            ("fBribeBase", 0x4120_0000),
            ("fBribeMult", 0x3e99_999a),
            ("fDemandBase", 0x4120_0000),
            ("fDemandMult", 0x3e99_999a),
            ("fPersuasionShape", 0x4120_0000),
        ];
        for (setting, (name, bits)) in FORTY_FOURTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PERS_BOAST_RESP.value_as_f32(), 1.0);
        assert_eq!(PERS_BOAST_STRE.value_as_f32(), 1.0);
        assert_eq!(PERS_BOAST_INTEL.value_as_f32(), 2.0);
        assert_eq!(PERS_BOAST_WILLP.value_as_f32(), -1.0);
        assert_eq!(PERS_BOAST_PERS.value_as_f32(), -2.0);
        assert_eq!(PERSUASION_POWER1.value_as_i32(), 5);
        assert_eq!(PERSUASION_POWER2.value_as_i32(), 20);
        assert_eq!(PERSUASION_POWER3.value_as_i32(), 40);
        assert_eq!(PERSUASION_ANGLE_MIN.value_as_i32(), 10);
        assert_eq!(PERSUASION_ANGLE_MAX.value_as_i32(), 90);
        assert_eq!(PERSUASION_BRIBE_GOLD.value_as_i32(), 10);
        assert_eq!(PERSUASION_DEMAND_GOLD.value_as_i32(), 10);
        assert_eq!(PERSUASION_OUTER.value_as_i32(), 50);
        assert_eq!(PERSUASION_MIDDLE.value_as_i32(), 25);
        assert_eq!(PERSUASION_INNER.value_as_i32(), 15);
        assert_eq!(PERSUASION_DEMAND_DISPOSITION.value_as_i32(), -2);
        assert_eq!(DETECTION_TIMER_SETTING.value_as_f32(), 0.3);
        assert_eq!(DEATH_DROP_WEAPON_CHANCE.value_as_i32(), 0);
        assert_eq!(SPEECH_CRAFT_BASE.value_as_f32(), 100.0);
        assert_eq!(SPEECH_CRAFT_MULT.value_as_f32(), 1.0);
        assert_eq!(BRIBE_BASE.value_as_f32(), 10.0);
        assert_eq!(BRIBE_MULT.value_as_f32(), 0.3);
        assert_eq!(DEMAND_BASE.value_as_f32(), 10.0);
        assert_eq!(DEMAND_MULT.value_as_f32(), 0.3);
        assert_eq!(PERSUASION_SHAPE.value_as_f32(), 10.0);
    }

    #[test]
    fn register_inserts_each_forty_fourth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_FOURTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_FOURTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_FOURTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_fifth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPersuasionMinDispostion", 0x40a0_0000),
            ("fPersuasionMaxDisposition", 0x4248_0000),
            ("fPersuasionBaseValueShape", 0x4168_0000),
            ("fPersuasionBaseValueMinDispostion", 0x3ecc_cccd),
            ("fPersuasionBaseValueMaxDisposition", 0x40a0_0000),
            ("fPersuasionAccuracyMinDispostion", 0x3d4c_cccd),
            ("fPersuasionAccuracyMaxDisposition", 0x3f80_0000),
            ("fPersuasionAccuracyMinSelect", 0x0000_0000),
            ("fPersuasionAccuracyMaxSelect", 0x42c8_0000),
            ("fPersuasionBaseValueMinSelect", 0x0000_0000),
            ("fPersuasionBaseValueMaxSelect", 0x42c8_0000),
            ("fPersuasionMinSelect", 0x0000_0000),
            ("fPersuasionMaxSelect", 0x42c8_0000),
            ("iPersuasionBribeScale", 0x0000_0005),
            ("iPersuasionBribeRefuse", 0x0000_003c),
            ("iPersuasionBribeCrime", 0x0000_005a),
            ("iPersuasionDemandScale", 0x0000_0005),
            ("iPersuasionDemandRefuse", 0x0000_004b),
            ("fPersuasionMaxInput", 0x42c8_0000),
            ("fPersuasionMinInput", 0x0000_0000),
            ("fPersuasionMinPercentCircle", 0x41c8_0000),
            ("fRepairMin", 0x3f00_0000),
            ("fRepairMax", 0x4000_0000),
            ("fRepairScavengeMult", 0x3d4c_cccd),
            ("fRepairSkillBase", 0x4080_0000),
        ];
        for (setting, (name, bits)) in FORTY_FIFTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PERSUASION_MIN_DISPOSTION.value_as_f32(), 5.0);
        assert_eq!(PERSUASION_MAX_DISPOSITION.value_as_f32(), 50.0);
        assert_eq!(PERSUASION_BASE_VALUE_SHAPE.value_as_f32(), 14.5);
        assert_eq!(PERSUASION_BASE_VALUE_MIN_DISPOSTION.value_as_f32(), 0.4);
        assert_eq!(PERSUASION_BASE_VALUE_MAX_DISPOSITION.value_as_f32(), 5.0);
        assert_eq!(PERSUASION_ACCURACY_MIN_DISPOSTION.value_as_f32(), 0.05);
        assert_eq!(PERSUASION_ACCURACY_MAX_DISPOSITION.value_as_f32(), 1.0);
        assert_eq!(PERSUASION_ACCURACY_MIN_SELECT.value_as_f32(), 0.0);
        assert_eq!(PERSUASION_ACCURACY_MAX_SELECT.value_as_f32(), 100.0);
        assert_eq!(PERSUASION_BASE_VALUE_MIN_SELECT.value_as_f32(), 0.0);
        assert_eq!(PERSUASION_BASE_VALUE_MAX_SELECT.value_as_f32(), 100.0);
        assert_eq!(PERSUASION_MIN_SELECT.value_as_f32(), 0.0);
        assert_eq!(PERSUASION_MAX_SELECT.value_as_f32(), 100.0);
        assert_eq!(PERSUASION_BRIBE_SCALE.value_as_i32(), 5);
        assert_eq!(PERSUASION_BRIBE_REFUSE.value_as_i32(), 60);
        assert_eq!(PERSUASION_BRIBE_CRIME.value_as_i32(), 90);
        assert_eq!(PERSUASION_DEMAND_SCALE.value_as_i32(), 5);
        assert_eq!(PERSUASION_DEMAND_REFUSE.value_as_i32(), 75);
        assert_eq!(PERSUASION_MAX_INPUT.value_as_f32(), 100.0);
        assert_eq!(PERSUASION_MIN_INPUT.value_as_f32(), 0.0);
        assert_eq!(PERSUASION_MIN_PERCENT_CIRCLE.value_as_f32(), 25.0);
        assert_eq!(REPAIR_MIN.value_as_f32(), 0.5);
        assert_eq!(REPAIR_MAX.value_as_f32(), 2.0);
        assert_eq!(REPAIR_SCAVENGE_MULT.value_as_f32(), 0.05);
        assert_eq!(REPAIR_SKILL_BASE.value_as_f32(), 4.0);
    }

    #[test]
    fn register_inserts_each_forty_fifth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_FIFTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_FIFTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_FIFTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_sixth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fRepairSkillMax", 0x4110_0000),
            ("fItemRepairCostMult", 0x3f80_0000),
            ("fRechargeGoldMult", 0x4000_0000),
            ("fPotionMortPestleMult", 0x3e80_0000),
            ("fPotionT1MagMult", 0x4020_0000),
            ("fPotionT1RetMagMult", 0x3ba3_d70a),
            ("fPotionT1RetDurMult", 0x3b44_9ba6),
            ("fPotionT1CalMagMult", 0x3b65_6042),
            ("fPotionT1CalDurMult", 0x3b23_d70a),
            ("fPotionT1AleMagMult", 0xbc23_d70a),
            ("fPotionT1AleDurMult", 0xbc23_d70a),
            ("fPotionT2RetDurMult", 0x3b65_6042),
            ("fPotionT2CalDurMult", 0x3b23_d70a),
            ("fPotionT2AleDurMult", 0xbca3_d70a),
            ("fPotionT3RetMagMult", 0x3ba3_d70a),
            ("fPotionT3CalMagMult", 0x3b44_9ba6),
            ("fPotionT3AleMagMult", 0xbc23_d70a),
            ("fPotionGoldValueMult", 0x3f80_0000),
            ("fDetectionNightEyeBonus", 0x4040_0000),
            ("fTorchEvaluationTimer", 0x40a0_0000),
            ("fEnchantmentPointsMult", 0x3ecc_cccd),
            ("fEnchantmentEffectPointsMult", 0x3ecc_cccd),
            ("iPCStartSpellSkillLevel", 0x0000_001e),
            ("fBuoyancyStone", 0xbf40_0000),
            ("fBuoyancySodaCan", 0x3f40_0000),
        ];
        for (setting, (name, bits)) in FORTY_SIXTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(REPAIR_SKILL_MAX.value_as_f32(), 9.0);
        assert_eq!(ITEM_REPAIR_COST_MULT.value_as_f32(), 1.0);
        assert_eq!(RECHARGE_GOLD_MULT.value_as_f32(), 2.0);
        assert_eq!(POTION_MORT_PESTLE_MULT.value_as_f32(), 0.25);
        assert_eq!(POTION_T1_MAG_MULT.value_as_f32(), 2.5);
        assert_eq!(POTION_T1_RET_MAG_MULT.value_as_f32(), 0.005);
        assert_eq!(POTION_T1_RET_DUR_MULT.value_as_f32(), 0.003);
        assert_eq!(POTION_T1_CAL_MAG_MULT.value_as_f32(), 0.0035);
        assert_eq!(POTION_T1_CAL_DUR_MULT.value_as_f32(), 0.0025);
        assert_eq!(POTION_T1_ALE_MAG_MULT.value_as_f32(), -0.01);
        assert_eq!(POTION_T1_ALE_DUR_MULT.value_as_f32(), -0.01);
        assert_eq!(POTION_T2_RET_DUR_MULT.value_as_f32(), 0.0035);
        assert_eq!(POTION_T2_CAL_DUR_MULT.value_as_f32(), 0.0025);
        assert_eq!(POTION_T2_ALE_DUR_MULT.value_as_f32(), -0.02);
        assert_eq!(POTION_T3_RET_MAG_MULT.value_as_f32(), 0.005);
        assert_eq!(POTION_T3_CAL_MAG_MULT.value_as_f32(), 0.003);
        assert_eq!(POTION_T3_ALE_MAG_MULT.value_as_f32(), -0.01);
        assert_eq!(POTION_GOLD_VALUE_MULT.value_as_f32(), 1.0);
        assert_eq!(DETECTION_NIGHT_EYE_BONUS.value_as_f32(), 3.0);
        assert_eq!(TORCH_EVALUATION_TIMER.value_as_f32(), 5.0);
        assert_eq!(ENCHANTMENT_POINTS_MULT.value_as_f32(), 0.4);
        assert_eq!(ENCHANTMENT_EFFECT_POINTS_MULT.value_as_f32(), 0.4);
        assert_eq!(PC_START_SPELL_SKILL_LEVEL.value_as_i32(), 30);
        assert_eq!(BUOYANCY_STONE.value_as_f32(), -0.75);
        assert_eq!(BUOYANCY_SODA_CAN.value_as_f32(), 0.75);
    }

    #[test]
    fn register_inserts_each_forty_sixth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_SIXTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_SIXTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_SIXTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_seventh_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fBuoyancyBottle", 0x3f40_0000),
            ("fBuoyancyCloth", 0x3f40_0000),
            ("fBuoyancyDirt", 0x3e80_0000),
            ("fBuoyancyGlass", 0xbe4c_cccd),
            ("fBuoyancyGrass", 0x3e80_0000),
            ("fBuoyancyMetal", 0xbf80_0000),
            ("fBuoyancyOrganic", 0x3f40_0000),
            ("fBuoyancySkin", 0x3f40_0000),
            ("fBuoyancyWater", 0x0000_0000),
            ("fBuoyancyWood", 0x3f80_0000),
            ("fBuoyancyMultBody", 0x3f80_0000),
            ("fBuoyancyMultExtremity", 0xbe99_999a),
            ("fSubmergedMaxSpeed", 0x4000_0000),
            ("fSubmergedLODDistance", 0x43c0_0000),
            ("fSubmergedMaxWaterDistance", 0x4240_0000),
            ("fSubmergedLinearDampingH", 0x4000_0000),
            ("fSubmergedLinearDampingV", 0x4080_0000),
            ("fSubmergedAngularDamping", 0x3f40_0000),
            ("fSplashSoundHeavy", 0x4248_0000),
            ("fSplashSoundMedium", 0x41c8_0000),
            ("fSplashSoundLight", 0x40a0_0000),
            ("fSplashSoundTimer", 0x3e80_0000),
            ("fSplashSoundVelocityMult", 0x3d4c_cccd),
            ("fSplashSoundOutMult", 0x3f00_0000),
            ("sSplashParticles", 0x00de_fd04),
        ];
        for (setting, (name, bits)) in FORTY_SEVENTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(BUOYANCY_BOTTLE.value_as_f32(), 0.75);
        assert_eq!(BUOYANCY_CLOTH.value_as_f32(), 0.75);
        assert_eq!(BUOYANCY_DIRT.value_as_f32(), 0.25);
        assert_eq!(BUOYANCY_GLASS.value_as_f32(), -0.2);
        assert_eq!(BUOYANCY_GRASS.value_as_f32(), 0.25);
        assert_eq!(BUOYANCY_METAL.value_as_f32(), -1.0);
        assert_eq!(BUOYANCY_ORGANIC.value_as_f32(), 0.75);
        assert_eq!(BUOYANCY_SKIN.value_as_f32(), 0.75);
        assert_eq!(BUOYANCY_WATER.value_as_f32(), 0.0);
        assert_eq!(BUOYANCY_WOOD.value_as_f32(), 1.0);
        assert_eq!(BUOYANCY_MULT_BODY.value_as_f32(), 1.0);
        assert_eq!(BUOYANCY_MULT_EXTREMITY.value_as_f32(), -0.3);
        assert_eq!(SUBMERGED_MAX_SPEED.value_as_f32(), 2.0);
        assert_eq!(SUBMERGED_LOD_DISTANCE.value_as_f32(), 384.0);
        assert_eq!(SUBMERGED_MAX_WATER_DISTANCE.value_as_f32(), 48.0);
        assert_eq!(SUBMERGED_LINEAR_DAMPING_H.value_as_f32(), 2.0);
        assert_eq!(SUBMERGED_LINEAR_DAMPING_V.value_as_f32(), 4.0);
        assert_eq!(SUBMERGED_ANGULAR_DAMPING.value_as_f32(), 0.75);
        assert_eq!(SPLASH_SOUND_HEAVY.value_as_f32(), 50.0);
        assert_eq!(SPLASH_SOUND_MEDIUM.value_as_f32(), 25.0);
        assert_eq!(SPLASH_SOUND_LIGHT.value_as_f32(), 5.0);
        assert_eq!(SPLASH_SOUND_TIMER.value_as_f32(), 0.25);
        assert_eq!(SPLASH_SOUND_VELOCITY_MULT.value_as_f32(), 0.05);
        assert_eq!(SPLASH_SOUND_OUT_MULT.value_as_f32(), 0.5);
        assert_eq!(SPLASH_PARTICLES.value_bits(), 0x00de_fd04);
    }

    #[test]
    fn register_inserts_each_forty_seventh_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_SEVENTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_SEVENTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_SEVENTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_eighth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fSplashScale1", 0x3f80_0000),
            ("fSplashScale2", 0x3f40_0000),
            ("fSplashScale3", 0x3ecc_cccd),
            ("fGrabMaxWeightWalking", 0x42c8_0000),
            ("fGrabMaxWeightRunning", 0x4248_0000),
            ("fHostileActorInteriorDistance", 0x44fa_0000),
            ("fHostileActorExteriorDistance", 0x453b_8000),
            ("fDifficultyMinValue", 0xc000_0000),
            ("fDifficultyMaxValue", 0x4000_0000),
            ("fDifficultyDefaultValue", 0x0000_0000),
            ("fDifficultyDamageMultiplier", 0x4120_0000),
            ("fClothingJewelryBase", 0x40a0_0000),
            ("fClothingJewelryScale", 0x3d4c_cccd),
            ("fClothingBase", 0x0000_0000),
            ("fClothingClassScale", 0x4000_0000),
            ("fClothingArmorScale", 0x3e80_0000),
            ("fClothingArmorBase", 0x0000_0000),
            ("iMapMarkerRevealDistance", 0x0000_03e8),
            ("iMapMarkerVisibleDistance", 0x0000_4e20),
            ("fLowLevelNPCBaseHealthMult", 0x3e80_0000),
            ("iLowLevelNPCMaxLevel", 0x0000_0003),
            ("iNPCBasePerLevelHealthMult", 0x0000_0004),
            ("fNPCAttributeHealthMult", 0x3f00_0000),
            ("fPlayerHealthHeartbeatSlow", 0x3e4c_cccd),
            ("fPlayerHealthHeartbeatFast", 0x3dcc_cccd),
        ];
        for (setting, (name, bits)) in FORTY_EIGHTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(SPLASH_SCALE1.value_as_f32(), 1.0);
        assert_eq!(SPLASH_SCALE2.value_as_f32(), 0.75);
        assert_eq!(SPLASH_SCALE3.value_as_f32(), 0.4);
        assert_eq!(GRAB_MAX_WEIGHT_WALKING.value_as_f32(), 100.0);
        assert_eq!(GRAB_MAX_WEIGHT_RUNNING.value_as_f32(), 50.0);
        assert_eq!(HOSTILE_ACTOR_INTERIOR_DISTANCE.value_as_f32(), 2000.0);
        assert_eq!(HOSTILE_ACTOR_EXTERIOR_DISTANCE.value_as_f32(), 3000.0);
        assert_eq!(DIFFICULTY_MIN_VALUE.value_as_f32(), -2.0);
        assert_eq!(DIFFICULTY_MAX_VALUE.value_as_f32(), 2.0);
        assert_eq!(DIFFICULTY_DEFAULT_VALUE.value_as_f32(), 0.0);
        assert_eq!(DIFFICULTY_DAMAGE_MULTIPLIER.value_as_f32(), 10.0);
        assert_eq!(CLOTHING_JEWELRY_BASE.value_as_f32(), 5.0);
        assert_eq!(CLOTHING_JEWELRY_SCALE.value_as_f32(), 0.05);
        assert_eq!(CLOTHING_BASE.value_as_f32(), 0.0);
        assert_eq!(CLOTHING_CLASS_SCALE.value_as_f32(), 2.0);
        assert_eq!(CLOTHING_ARMOR_SCALE.value_as_f32(), 0.25);
        assert_eq!(CLOTHING_ARMOR_BASE.value_as_f32(), 0.0);
        assert_eq!(MAP_MARKER_REVEAL_DISTANCE.value_as_i32(), 1000);
        assert_eq!(MAP_MARKER_VISIBLE_DISTANCE.value_as_i32(), 20000);
        assert_eq!(LOW_LEVEL_NPC_BASE_HEALTH_MULT.value_as_f32(), 0.25);
        assert_eq!(LOW_LEVEL_NPC_MAX_LEVEL.value_as_i32(), 3);
        assert_eq!(NPC_BASE_PER_LEVEL_HEALTH_MULT.value_as_i32(), 4);
        assert_eq!(NPC_ATTRIBUTE_HEALTH_MULT.value_as_f32(), 0.5);
        assert_eq!(PLAYER_HEALTH_HEARTBEAT_SLOW.value_as_f32(), 0.2);
        assert_eq!(PLAYER_HEALTH_HEARTBEAT_FAST.value_as_f32(), 0.1);
    }

    #[test]
    fn register_inserts_each_forty_eighth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_EIGHTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_EIGHTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_EIGHTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn forty_ninth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPainDelay", 0x3fc0_0000),
            ("fRumblePainTime", 0x3f00_0000),
            ("fRumblePainStrength", 0x3f40_0000),
            ("fRumbleStruckTime", 0x3e99_999a),
            ("fRumbleStruckStrength", 0x3f40_0000),
            ("fRumbleBlockTime", 0x3e99_999a),
            ("fRumbleBlockStrength", 0x3f00_0000),
            ("fRumbleHitBlockedTime", 0x3e99_999a),
            ("fRumbleHitBlockedStrength", 0x3f80_0000),
            ("fRumbleHitTime", 0x3e99_999a),
            ("fRumbleHitStrength", 0x3f00_0000),
            ("fRumbleShakeRadiusMult", 0x3f80_0000),
            ("fRumbleShakeTimeMult", 0x3f80_0000),
            ("iClassAcrobat", 0x0002_37a8),
            ("iClassAgent", 0x0002_3792),
            ("iClassAssassin", 0x0002_3793),
            ("iClassPilgrim", 0x0000_0832),
            ("iClassKnight", 0x0000_0836),
            ("iClassHealer", 0x0000_0910),
            ("iClassMage", 0x0001_05d6),
            ("iClassBard", 0x0001_c824),
            ("iPlayerCustomClass", 0x0002_2843),
            ("iClassPriest", 0x0002_3785),
            ("iClassWarrior", 0x0002_3787),
            ("iClassBarbarian", 0x0002_3788),
        ];
        for (setting, (name, bits)) in FORTY_NINTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PAIN_DELAY.value_as_f32(), 1.5);
        assert_eq!(RUMBLE_PAIN_TIME.value_as_f32(), 0.5);
        assert_eq!(RUMBLE_PAIN_STRENGTH.value_as_f32(), 0.75);
        assert_eq!(RUMBLE_STRUCK_TIME.value_as_f32(), 0.3);
        assert_eq!(RUMBLE_STRUCK_STRENGTH.value_as_f32(), 0.75);
        assert_eq!(RUMBLE_BLOCK_TIME.value_as_f32(), 0.3);
        assert_eq!(RUMBLE_BLOCK_STRENGTH.value_as_f32(), 0.5);
        assert_eq!(RUMBLE_HIT_BLOCKED_TIME.value_as_f32(), 0.3);
        assert_eq!(RUMBLE_HIT_BLOCKED_STRENGTH.value_as_f32(), 1.0);
        assert_eq!(RUMBLE_HIT_TIME.value_as_f32(), 0.3);
        assert_eq!(RUMBLE_HIT_STRENGTH.value_as_f32(), 0.5);
        assert_eq!(RUMBLE_SHAKE_RADIUS_MULT.value_as_f32(), 1.0);
        assert_eq!(RUMBLE_SHAKE_TIME_MULT.value_as_f32(), 1.0);
        assert_eq!(CLASS_ACROBAT.value_as_i32(), 145320);
        assert_eq!(CLASS_AGENT.value_as_i32(), 145298);
        assert_eq!(CLASS_ASSASSIN.value_as_i32(), 145299);
        assert_eq!(CLASS_PILGRIM.value_as_i32(), 2098);
        assert_eq!(CLASS_KNIGHT.value_as_i32(), 2102);
        assert_eq!(CLASS_HEALER.value_as_i32(), 2320);
        assert_eq!(CLASS_MAGE.value_as_i32(), 67030);
        assert_eq!(CLASS_BARD.value_as_i32(), 116772);
        assert_eq!(PLAYER_CUSTOM_CLASS.value_as_i32(), 141379);
        assert_eq!(CLASS_PRIEST.value_as_i32(), 145285);
        assert_eq!(CLASS_WARRIOR.value_as_i32(), 145287);
        assert_eq!(CLASS_BARBARIAN.value_as_i32(), 145288);
    }

    #[test]
    fn register_inserts_each_forty_ninth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FORTY_NINTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FORTY_NINTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FORTY_NINTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fiftieth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iClassCrusader", 0x0002_3789),
            ("iClassScout", 0x0002_378a),
            ("iClassArcher", 0x0002_378b),
            ("iClassRogue", 0x0002_378c),
            ("iClassThief", 0x0002_378f),
            ("iClassMonk", 0x0002_37a9),
            ("iClassSorcerer", 0x0002_37ac),
            ("iClassBattlemage", 0x0002_3997),
            ("iClassWitchhunter", 0x0002_3998),
            ("iClassSpellsword", 0x0002_3c07),
            ("iClassNightblade", 0x0002_3c08),
            ("iClassCharactergenClass", 0x0002_30e6),
            ("fEssentialDeathTime", 0x4120_0000),
            ("fEssentialHealthPercentReGain", 0x3e99_999a),
            ("iNumberActorsGoThroughLoadDoorInCombat", 0x0000_0002),
            ("fMaxArmorRating", 0x42b4_0000),
            ("fPlayerMaxResistance", 0x42aa_0000),
            ("fPlayerDropDistance", 0x42c8_0000),
            ("iActivatePickLength", 0x0000_0096),
            ("fObjectHitWeaponReach", 0x4316_0000),
            ("fObjectHitH2HReach", 0x4280_0000),
            ("fObjectHitOneHandReach", 0x42a0_0000),
            ("fObjectHitTwoHandReach", 0x42e0_0000),
            ("fRemoveExcessDeadTime", 0x4120_0000),
            ("iRemoveExcessDeadCount", 0x0000_000f),
        ];
        for (setting, (name, bits)) in FIFTIETH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(CLASS_CRUSADER.value_as_i32(), 145289);
        assert_eq!(CLASS_SCOUT.value_as_i32(), 145290);
        assert_eq!(CLASS_ARCHER.value_as_i32(), 145291);
        assert_eq!(CLASS_ROGUE.value_as_i32(), 145292);
        assert_eq!(CLASS_THIEF.value_as_i32(), 145295);
        assert_eq!(CLASS_MONK.value_as_i32(), 145321);
        assert_eq!(CLASS_SORCERER.value_as_i32(), 145324);
        assert_eq!(CLASS_BATTLEMAGE.value_as_i32(), 145815);
        assert_eq!(CLASS_WITCHHUNTER.value_as_i32(), 145816);
        assert_eq!(CLASS_SPELLSWORD.value_as_i32(), 146439);
        assert_eq!(CLASS_NIGHTBLADE.value_as_i32(), 146440);
        assert_eq!(CLASS_CHARACTERGEN_CLASS.value_as_i32(), 143590);
        assert_eq!(ESSENTIAL_DEATH_TIME.value_as_f32(), 10.0);
        assert_eq!(ESSENTIAL_HEALTH_PERCENT_RE_GAIN.value_as_f32(), 0.3);
        assert_eq!(NUMBER_ACTORS_GO_THROUGH_LOAD_DOOR_IN_COMBAT.value_as_i32(), 2);
        assert_eq!(MAX_ARMOR_RATING.value_as_f32(), 90.0);
        assert_eq!(PLAYER_MAX_RESISTANCE.value_as_f32(), 85.0);
        assert_eq!(PLAYER_DROP_DISTANCE.value_as_f32(), 100.0);
        assert_eq!(ACTIVATE_PICK_LENGTH.value_as_i32(), 150);
        assert_eq!(OBJECT_HIT_WEAPON_REACH.value_as_f32(), 150.0);
        assert_eq!(OBJECT_HIT_H2_H_REACH.value_as_f32(), 64.0);
        assert_eq!(OBJECT_HIT_ONE_HAND_REACH.value_as_f32(), 80.0);
        assert_eq!(OBJECT_HIT_TWO_HAND_REACH.value_as_f32(), 112.0);
        assert_eq!(REMOVE_EXCESS_DEAD_TIME.value_as_f32(), 10.0);
        assert_eq!(REMOVE_EXCESS_DEAD_COUNT.value_as_i32(), 15);
    }

    #[test]
    fn register_inserts_each_fiftieth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTIETH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTIETH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTIETH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fifty_first_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("iRemoveExcessDeadTotalActorCount", 0x0000_0014),
            ("fRemoveExcessComplexDeadTime", 0x4020_0000),
            ("iRemoveExcessDeadComplexCount", 0x0000_0003),
            ("iRemoveExcessDeadComplexTotalActorCount", 0x0000_0014),
            ("fActorAnimZAdjust", 0x3fe6_6666),
            ("fDeathSoundMaxDistance", 0x447a_0000),
            ("iMerchantRespawnDay1", 0x0000_0000),
            ("iMerchantRespawnDay2", 0x0000_0003),
            ("fExplosionForceKnockdownMinimum", 0x3e19_999a),
            ("fExplosionForceClutterUpBias", 0x3f00_0000),
            ("fExplosionForceMultLinear", 0x3f80_0000),
            ("fExplosionForceMultAngular", 0x3f80_0000),
            ("fExplosionLOSBuffer", 0x4040_0000),
            ("fExplosionImageSpaceSwapPower", 0x3f19_999a),
            ("sExplosionSplashParticles", 0x00df_04dc),
            ("fExplosionSplashRadius", 0x3f80_0000),
            ("fExplosionMaxImpulse", 0x45fa_0000),
            ("fExplosionLOSBufferDistance", 0x41c0_0000),
            ("fExplosionWaterRadiusRatio", 0x3f40_0000),
            ("fExplosionSourceRefMult", 0x3f80_0000),
            ("iNumExplosionDecalCDPoint", 0x0000_00fa),
            ("fGameplayImpulseScale", 0x4316_0000),
            ("fGameplayImpulseMultTrap", 0x3e19_999a),
            ("fGameplayImpulseMultBiped", 0x3e4c_cccd),
            ("fGameplayImpulseMultProp", 0x3dcc_cccd),
        ];
        for (setting, (name, bits)) in FIFTY_FIRST_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(REMOVE_EXCESS_DEAD_TOTAL_ACTOR_COUNT.value_as_i32(), 20);
        assert_eq!(REMOVE_EXCESS_COMPLEX_DEAD_TIME.value_as_f32(), 2.5);
        assert_eq!(REMOVE_EXCESS_DEAD_COMPLEX_COUNT.value_as_i32(), 3);
        assert_eq!(REMOVE_EXCESS_DEAD_COMPLEX_TOTAL_ACTOR_COUNT.value_as_i32(), 20);
        assert_eq!(ACTOR_ANIM_Z_ADJUST.value_as_f32(), 1.8);
        assert_eq!(DEATH_SOUND_MAX_DISTANCE.value_as_f32(), 1000.0);
        assert_eq!(MERCHANT_RESPAWN_DAY1.value_as_i32(), 0);
        assert_eq!(MERCHANT_RESPAWN_DAY2.value_as_i32(), 3);
        assert_eq!(EXPLOSION_FORCE_KNOCKDOWN_MINIMUM.value_as_f32(), 0.15);
        assert_eq!(EXPLOSION_FORCE_CLUTTER_UP_BIAS.value_as_f32(), 0.5);
        assert_eq!(EXPLOSION_FORCE_MULT_LINEAR.value_as_f32(), 1.0);
        assert_eq!(EXPLOSION_FORCE_MULT_ANGULAR.value_as_f32(), 1.0);
        assert_eq!(EXPLOSION_LOS_BUFFER.value_as_f32(), 3.0);
        assert_eq!(EXPLOSION_IMAGE_SPACE_SWAP_POWER.value_as_f32(), 0.6);
        assert_eq!(EXPLOSION_SPLASH_PARTICLES.value_bits(), 0x00df_04dc);
        assert_eq!(EXPLOSION_SPLASH_RADIUS.value_as_f32(), 1.0);
        assert_eq!(EXPLOSION_MAX_IMPULSE.value_as_f32(), 8000.0);
        assert_eq!(EXPLOSION_LOS_BUFFER_DISTANCE.value_as_f32(), 24.0);
        assert_eq!(EXPLOSION_WATER_RADIUS_RATIO.value_as_f32(), 0.75);
        assert_eq!(EXPLOSION_SOURCE_REF_MULT.value_as_f32(), 1.0);
        assert_eq!(NUM_EXPLOSION_DECAL_CD_POINT.value_as_i32(), 250);
        assert_eq!(GAMEPLAY_IMPULSE_SCALE.value_as_f32(), 150.0);
        assert_eq!(GAMEPLAY_IMPULSE_MULT_TRAP.value_as_f32(), 0.15);
        assert_eq!(GAMEPLAY_IMPULSE_MULT_BIPED.value_as_f32(), 0.2);
        assert_eq!(GAMEPLAY_IMPULSE_MULT_PROP.value_as_f32(), 0.1);
    }

    #[test]
    fn register_inserts_each_fifty_first_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTY_FIRST_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTY_FIRST_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTY_FIRST_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fifty_second_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fGameplayImpulseMultClutter", 0x3f80_0000),
            ("fGameplayImpulseMinMass", 0x40a0_0000),
            ("fGameplayImpulseMultDebrisLarge", 0x3f80_0000),
            ("fExplosionShudderPowerMin", 0x3f00_0000),
            ("fExplosionShudderDurationX", 0x43fa_0000),
            ("fExplosionShudderDurationY", 0x443b_8000),
            ("fExplosionShudderIntensityX", 0x3d4c_cccd),
            ("fExplosionShudderIntensityY", 0x3dcc_cccd),
            ("fExplosionShudderFrequencyX", 0x3e99_999a),
            ("fExplosionShudderFrequencyY", 0x3f80_0000),
            ("fRadiationReevaluationRate", 0x4000_0000),
            ("fRadiationAccumulationRate", 0x3c23_d70a),
            ("fRadiationDecayRate", 0x3f80_0000),
            ("fSwimRadiationDamageMult", 0x3f00_0000),
            ("fWadeRadiationDamageMult", 0x3dcc_cccd),
            ("iXPRewardKillOpponent", 0x0000_0014),
            ("iXPRewardPickLock", 0x0000_000a),
            ("iXPRewardHackComputer", 0x0000_000a),
            ("iXPRewardDiscoverMapMarker", 0x0000_000a),
            ("iXPRewardDiscoverSecretArea", 0x0000_000a),
            ("iDialogueDispositionFriendValue", 0x0000_0032),
            ("fZKeySpringDamping", 0x3f00_0000),
            ("fZKeySpringElasticity", 0x3e4c_cccd),
            ("fZKeyObjectDamping", 0x3f40_0000),
            ("fZKeyMaxForce", 0x443b_8000),
        ];
        for (setting, (name, bits)) in FIFTY_SECOND_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(GAMEPLAY_IMPULSE_MULT_CLUTTER.value_as_f32(), 1.0);
        assert_eq!(GAMEPLAY_IMPULSE_MIN_MASS.value_as_f32(), 5.0);
        assert_eq!(GAMEPLAY_IMPULSE_MULT_DEBRIS_LARGE.value_as_f32(), 1.0);
        assert_eq!(EXPLOSION_SHUDDER_POWER_MIN.value_as_f32(), 0.5);
        assert_eq!(EXPLOSION_SHUDDER_DURATION_X.value_as_f32(), 500.0);
        assert_eq!(EXPLOSION_SHUDDER_DURATION_Y.value_as_f32(), 750.0);
        assert_eq!(EXPLOSION_SHUDDER_INTENSITY_X.value_as_f32(), 0.05);
        assert_eq!(EXPLOSION_SHUDDER_INTENSITY_Y.value_as_f32(), 0.1);
        assert_eq!(EXPLOSION_SHUDDER_FREQUENCY_X.value_as_f32(), 0.3);
        assert_eq!(EXPLOSION_SHUDDER_FREQUENCY_Y.value_as_f32(), 1.0);
        assert_eq!(RADIATION_REEVALUATION_RATE.value_as_f32(), 2.0);
        assert_eq!(RADIATION_ACCUMULATION_RATE.value_as_f32(), 0.01);
        assert_eq!(RADIATION_DECAY_RATE.value_as_f32(), 1.0);
        assert_eq!(SWIM_RADIATION_DAMAGE_MULT.value_as_f32(), 0.5);
        assert_eq!(WADE_RADIATION_DAMAGE_MULT.value_as_f32(), 0.1);
        assert_eq!(XP_REWARD_KILL_OPPONENT.value_as_i32(), 20);
        assert_eq!(XP_REWARD_PICK_LOCK.value_as_i32(), 10);
        assert_eq!(XP_REWARD_HACK_COMPUTER.value_as_i32(), 10);
        assert_eq!(XP_REWARD_DISCOVER_MAP_MARKER.value_as_i32(), 10);
        assert_eq!(XP_REWARD_DISCOVER_SECRET_AREA.value_as_i32(), 10);
        assert_eq!(DIALOGUE_DISPOSITION_FRIEND_VALUE.value_as_i32(), 50);
        assert_eq!(Z_KEY_SPRING_DAMPING.value_as_f32(), 0.5);
        assert_eq!(Z_KEY_SPRING_ELASTICITY.value_as_f32(), 0.2);
        assert_eq!(Z_KEY_OBJECT_DAMPING.value_as_f32(), 0.75);
        assert_eq!(Z_KEY_MAX_FORCE.value_as_f32(), 750.0);
    }

    #[test]
    fn register_inserts_each_fifty_second_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTY_SECOND_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTY_SECOND_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTY_SECOND_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fifty_third_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fZKeyMaxForceScaleHigh", 0x3f80_0000),
            ("fZKeyMaxForceScaleLow", 0x3e4c_cccd),
            ("fZKeyMaxForceWeightHigh", 0x443b_8000),
            ("fZKeyMaxForceWeightLow", 0x0000_0000),
            ("fZKeyMaxContactMassRatio", 0x4080_0000),
            ("fZKeyMaxContactDistance", 0x4120_0000),
            ("fZKeyComplexHelperMinDistance", 0x40c0_0000),
            ("fZKeyComplexHelperScale", 0x4000_0000),
            ("fZKeyComplexHelperWeightMax", 0x42c8_0000),
            ("fZKeyComplexHelperWeightMin", 0x0000_0000),
            ("fCommentOnPlayerActionsTimer", 0x4120_0000),
            ("fSayOncePerDayInfoTimer", 0x4140_0000),
            ("fCommentOnPlayerKnockingThings", 0x41a0_0000),
            ("sRagdollDataDefault", 0x00df_0a00),
            ("fCameraShakeTime", 0x3fa0_0000),
            ("fCameraShakeFadeTime", 0x3e80_0000),
            ("fCameraShakeMultMin", 0x0000_0000),
            ("fCameraShakeDistMin", 0x4396_0000),
            ("fCameraShakeDistFadeStart", 0x44fa_0000),
            ("fCameraShakeDistFadeDelta", 0x451c_4000),
            ("fCameraShakeExplosionDistMult", 0x3a83_126f),
            ("fLockSkillBase", 0x4120_0000),
            ("fVATSSmartCameraCheckStepDistance", 0x4300_0000),
            ("fVATSSmartCameraCheckStepCount", 0x40a0_0000),
            ("fVATSSmartCameraCheckHeight", 0x42c0_0000),
        ];
        for (setting, (name, bits)) in FIFTY_THIRD_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(Z_KEY_MAX_FORCE_SCALE_HIGH.value_as_f32(), 1.0);
        assert_eq!(Z_KEY_MAX_FORCE_SCALE_LOW.value_as_f32(), 0.2);
        assert_eq!(Z_KEY_MAX_FORCE_WEIGHT_HIGH.value_as_f32(), 750.0);
        assert_eq!(Z_KEY_MAX_FORCE_WEIGHT_LOW.value_as_f32(), 0.0);
        assert_eq!(Z_KEY_MAX_CONTACT_MASS_RATIO.value_as_f32(), 4.0);
        assert_eq!(Z_KEY_MAX_CONTACT_DISTANCE.value_as_f32(), 10.0);
        assert_eq!(Z_KEY_COMPLEX_HELPER_MIN_DISTANCE.value_as_f32(), 6.0);
        assert_eq!(Z_KEY_COMPLEX_HELPER_SCALE.value_as_f32(), 2.0);
        assert_eq!(Z_KEY_COMPLEX_HELPER_WEIGHT_MAX.value_as_f32(), 100.0);
        assert_eq!(Z_KEY_COMPLEX_HELPER_WEIGHT_MIN.value_as_f32(), 0.0);
        assert_eq!(COMMENT_ON_PLAYER_ACTIONS_TIMER.value_as_f32(), 10.0);
        assert_eq!(SAY_ONCE_PER_DAY_INFO_TIMER.value_as_f32(), 12.0);
        assert_eq!(COMMENT_ON_PLAYER_KNOCKING_THINGS.value_as_f32(), 20.0);
        assert_eq!(RAGDOLL_DATA_DEFAULT.value_bits(), 0x00df_0a00);
        assert_eq!(CAMERA_SHAKE_TIME.value_as_f32(), 1.25);
        assert_eq!(CAMERA_SHAKE_FADE_TIME.value_as_f32(), 0.25);
        assert_eq!(CAMERA_SHAKE_MULT_MIN.value_as_f32(), 0.0);
        assert_eq!(CAMERA_SHAKE_DIST_MIN.value_as_f32(), 300.0);
        assert_eq!(CAMERA_SHAKE_DIST_FADE_START.value_as_f32(), 2000.0);
        assert_eq!(CAMERA_SHAKE_DIST_FADE_DELTA.value_as_f32(), 2500.0);
        assert_eq!(CAMERA_SHAKE_EXPLOSION_DIST_MULT.value_as_f32(), 0.001);
        assert_eq!(LOCK_SKILL_BASE.value_as_f32(), 10.0);
        assert_eq!(VATS_SMART_CAMERA_CHECK_STEP_DISTANCE.value_as_f32(), 128.0);
        assert_eq!(VATS_SMART_CAMERA_CHECK_STEP_COUNT.value_as_f32(), 5.0);
        assert_eq!(VATS_SMART_CAMERA_CHECK_HEIGHT.value_as_f32(), 96.0);
    }

    #[test]
    fn register_inserts_each_fifty_third_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTY_THIRD_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTY_THIRD_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTY_THIRD_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fifty_fourth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 25] = [
            ("fPlayerDetectActorValue", 0xc20c_0000),
            ("fMoveOneCrippledLegSpeedMult", 0x3f59_999a),
            ("fMoveTwoCrippledLegsSpeedMult", 0x3f40_0000),
            ("fSkillUseExp", 0x3f80_0000),
            ("fSkillUseFactor", 0x3f80_0000),
            ("fImpactShaderMaxDistance", 0x459c_4000),
            ("fImpactShaderMinMagnitude", 0x3dcc_cccd),
            ("fImpactShaderMaxMagnitude", 0x40a0_0000),
            ("fHealingRateSleepingBase", 0x4000_0000),
            ("fHealingRateSleepingMult", 0x4000_0000),
            ("iMaxCharacterLevel", 0x0000_0014),
            ("iXPBase", 0x0000_00c8),
            ("iXPBumpBase", 0x0000_0064),
            ("iLevelUpSkillPointsBase", 0x0000_0007),
            ("iLevelUpSkillPointsInterval", 0x0000_0002),
            ("fDiffMultHPToPCVE", 0x3f00_0000),
            ("fDiffMultHPToPCE", 0x3f40_0000),
            ("fDiffMultHPToPCN", 0x3f80_0000),
            ("fDiffMultHPToPCH", 0x3fc0_0000),
            ("fDiffMultHPToPCVH", 0x4000_0000),
            ("fDiffMultHPByPCVE", 0x4000_0000),
            ("fDiffMultHPByPCE", 0x3fc0_0000),
            ("fDiffMultHPByPCN", 0x3f80_0000),
            ("fDiffMultHPByPCH", 0x3f40_0000),
            ("fDiffMultHPByPCVH", 0x3f00_0000),
        ];
        for (setting, (name, bits)) in FIFTY_FOURTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(PLAYER_DETECT_ACTOR_VALUE.value_as_f32(), -35.0);
        assert_eq!(MOVE_ONE_CRIPPLED_LEG_SPEED_MULT.value_as_f32(), 0.85);
        assert_eq!(MOVE_TWO_CRIPPLED_LEGS_SPEED_MULT.value_as_f32(), 0.75);
        assert_eq!(SKILL_USE_EXP.value_as_f32(), 1.0);
        assert_eq!(SKILL_USE_FACTOR.value_as_f32(), 1.0);
        assert_eq!(IMPACT_SHADER_MAX_DISTANCE.value_as_f32(), 5000.0);
        assert_eq!(IMPACT_SHADER_MIN_MAGNITUDE.value_as_f32(), 0.1);
        assert_eq!(IMPACT_SHADER_MAX_MAGNITUDE.value_as_f32(), 5.0);
        assert_eq!(HEALING_RATE_SLEEPING_BASE.value_as_f32(), 2.0);
        assert_eq!(HEALING_RATE_SLEEPING_MULT.value_as_f32(), 2.0);
        assert_eq!(MAX_CHARACTER_LEVEL.value_as_i32(), 20);
        assert_eq!(XP_BASE.value_as_i32(), 200);
        assert_eq!(XP_BUMP_BASE.value_as_i32(), 100);
        assert_eq!(LEVEL_UP_SKILL_POINTS_BASE.value_as_i32(), 7);
        assert_eq!(LEVEL_UP_SKILL_POINTS_INTERVAL.value_as_i32(), 2);
        assert_eq!(DIFF_MULT_HP_TO_PCVE.value_as_f32(), 0.5);
        assert_eq!(DIFF_MULT_HP_TO_PCE.value_as_f32(), 0.75);
        assert_eq!(DIFF_MULT_HP_TO_PCN.value_as_f32(), 1.0);
        assert_eq!(DIFF_MULT_HP_TO_PCH.value_as_f32(), 1.5);
        assert_eq!(DIFF_MULT_HP_TO_PCVH.value_as_f32(), 2.0);
        assert_eq!(DIFF_MULT_HP_BY_PCVE.value_as_f32(), 2.0);
        assert_eq!(DIFF_MULT_HP_BY_PCE.value_as_f32(), 1.5);
        assert_eq!(DIFF_MULT_HP_BY_PCN.value_as_f32(), 1.0);
        assert_eq!(DIFF_MULT_HP_BY_PCH.value_as_f32(), 0.75);
        assert_eq!(DIFF_MULT_HP_BY_PCVH.value_as_f32(), 0.5);
    }

    #[test]
    fn register_inserts_each_fifty_fourth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTY_FOURTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTY_FOURTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTY_FOURTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }


    #[test]
    fn fifty_fifth_block_settings_carry_measured_names_and_value_bits() {
        let expected: [(&str, u32); 10] = [
            ("fDiffMultXPVE", 0x3f00_0000),
            ("fDiffMultXPE", 0x3f40_0000),
            ("fDiffMultXPN", 0x3f80_0000),
            ("fDiffMultXPH", 0x3fc0_0000),
            ("fDiffMultXPVH", 0x4000_0000),
            ("fSpeechAutoSuccessThreshold", 0x3f4c_cccd),
            ("fSpeechChallengeMultiplier", 0x3f80_0000),
            ("fSpeechChallengeDispositionMultiplier", 0x4000_0000),
            ("fSpeechChallengeSpeechBase", 0x4248_0000),
            ("fSpeechChallengeDispositionBase", 0x4248_0000),
        ];
        for (setting, (name, bits)) in FIFTY_FIFTH_BLOCK_SETTINGS.iter().zip(expected.iter()) {
            assert_eq!(setting.name(), Some(*name));
            assert_eq!(setting.value_bits(), *bits);
        }
        assert_eq!(DIFF_MULT_XPVE.value_as_f32(), 0.5);
        assert_eq!(DIFF_MULT_XPE.value_as_f32(), 0.75);
        assert_eq!(DIFF_MULT_XPN.value_as_f32(), 1.0);
        assert_eq!(DIFF_MULT_XPH.value_as_f32(), 1.5);
        assert_eq!(DIFF_MULT_XPVH.value_as_f32(), 2.0);
        assert_eq!(SPEECH_AUTO_SUCCESS_THRESHOLD.value_as_f32(), 0.8);
        assert_eq!(SPEECH_CHALLENGE_MULTIPLIER.value_as_f32(), 1.0);
        assert_eq!(SPEECH_CHALLENGE_DISPOSITION_MULTIPLIER.value_as_f32(), 2.0);
        assert_eq!(SPEECH_CHALLENGE_SPEECH_BASE.value_as_f32(), 50.0);
        assert_eq!(SPEECH_CHALLENGE_DISPOSITION_BASE.value_as_f32(), 50.0);
    }

    #[test]
    fn register_inserts_each_fifty_fifth_block_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIFTY_FIFTH_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 10);
        assert!(collection.diagnostics().is_empty());
        for setting in FIFTY_FIFTH_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
        for setting in FIFTY_FIFTH_BLOCK_SETTINGS {
            collection.remove(Some(setting));
        }
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn register_inserts_each_setting_once_and_lookup_finds_it() {
        let mut collection = SettingCollection::new();
        for setting in FIRST_BLOCK_SETTINGS {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 25);
        assert!(collection.diagnostics().is_empty());
        for setting in FIRST_BLOCK_SETTINGS {
            let found = collection.lookup(setting.name().unwrap());
            assert_eq!(found, Some(setting));
        }
    }

    #[test]
    fn duplicate_registration_logs_the_verbatim_diagnostic_and_keeps_the_first() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&SOUND_LEVEL_NORMAL));
        collection.register(Some(&SOUND_LEVEL_NORMAL));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(
            collection.diagnostics(),
            ["DEFAULT: Setting key 'iSoundLevelNormal' already used in map.\nSetting keys must be unique.\n"]
        );
    }

    #[test]
    fn register_ignores_missing_setting_and_missing_name() {
        let mut collection = SettingCollection::new();
        collection.register(None);
        collection.register(Some(&UNNAMED_SETTING));
        assert_eq!(collection.registered_count(), 0);
        assert!(collection.diagnostics().is_empty());
    }

    #[test]
    fn remove_ignores_missing_setting_and_missing_name() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&SOUND_LEVEL_LOUD));
        collection.remove(None);
        collection.remove(Some(&UNNAMED_SETTING));
        assert_eq!(collection.registered_count(), 1);
        collection.remove(Some(&SOUND_LEVEL_LOUD));
        assert_eq!(collection.registered_count(), 0);
        // 二度目の解除も無害 (原典 erase は不在キーで false を返すだけ)。
        collection.remove(Some(&SOUND_LEVEL_LOUD));
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn map_is_keyed_by_name_pointer_identity_not_content() {
        // 同じ内容でも別の割り当ての文字列は、原典では別キーとして扱われる。
        let same_content_other_allocation: &'static str =
            Box::leak("iSoundLevelNormal".to_string().into_boxed_str());
        let mut collection = SettingCollection::new();
        collection.register(Some(&SOUND_LEVEL_NORMAL));
        assert!(collection.lookup(same_content_other_allocation).is_none());
        // 内容が同じ別ポインタの設定は重複と判定されず、別エントリになる。
        let other = GameSetting::new(0x0000_0032, same_content_other_allocation);
        collection.register(Some(Box::leak(Box::new(other))));
        assert_eq!(collection.registered_count(), 2);
        assert!(collection.diagnostics().is_empty());
    }

    #[test]
    fn global_initializers_populate_the_singleton_and_cleanups_empty_it() {
        let initializers: [fn(); 1360] = [
            initialize_setting_sound_level_normal,
            initialize_setting_sound_level_loud,
            initialize_setting_pick_up_weapon_delay,
            initialize_setting_crime_sound_base,
            initialize_setting_crime_sound_mult,
            initialize_setting_sneak_noticed_min,
            initialize_setting_sneak_seen_min,
            initialize_setting_sneak_unseen_min,
            initialize_setting_sneak_lost_min,
            initialize_setting_sneak_skill_use_distance,
            initialize_setting_speak_sound_lip_distance,
            initialize_setting_bone_lod_dist_mult,
            initialize_setting_actor_teleport_fade_seconds,
            initialize_setting_player_teleport_fade_seconds,
            initialize_setting_drink_repeat_rate,
            initialize_setting_disp_actor_char_base,
            initialize_setting_disp_actor_char_mult,
            initialize_setting_disp_target_char_base,
            initialize_setting_disp_target_char_mult,
            initialize_setting_disp_target_karma_mult,
            initialize_setting_disp_actor_resp_base,
            initialize_setting_disp_actor_resp_mult,
            initialize_setting_disp_target_race_mult,
            initialize_setting_disp_target_faction_mult,
            initialize_setting_disp_target_faction_rank_base,
            initialize_setting_disp_target_faction_rank_mult,
            initialize_setting_disp_target_weapon_base,
            initialize_setting_disp_target_disease_base,
            initialize_setting_disp_target_char_offset,
            initialize_setting_fight_disp_base,
            initialize_setting_fight_disp_mult,
            initialize_setting_fight_aggr_base,
            initialize_setting_fight_aggr_mult,
            initialize_setting_fight_distance_base,
            initialize_setting_fight_distance_mult,
            initialize_setting_fight_friend_disp_base,
            initialize_setting_fight_friend_disp_mult,
            initialize_setting_fight_able_to_detect_timer,
            initialize_setting_ai_friendly_hit_min_disposition,
            initialize_setting_search_package_timer,
            initialize_setting_search_package_distance_to_target,
            initialize_setting_ai_acquire_steal_base,
            initialize_setting_ai_acquire_steal_mult,
            initialize_setting_ai_acquire_pick_base,
            initialize_setting_ai_acquire_pick_mult,
            initialize_setting_ai_acquire_kill_base,
            initialize_setting_ai_acquire_kill_mult,
            initialize_setting_friend_hit_timer,
            initialize_setting_friend_minimum_last_hit_time,
            initialize_setting_friend_hit_combat_allowed,
            initialize_setting_friend_hit_non_combat_allowed,
            initialize_setting_ally_hit_combat_allowed,
            initialize_setting_ally_hit_non_combat_allowed,
            initialize_setting_ai_acquire_object_distance,
            initialize_setting_ai_find_bed_chairs_distance,
            initialize_setting_ai_social_radius_to_trigger_conversation,
            initialize_setting_ai_social_radius_to_trigger_conversation_interior,
            initialize_setting_ai_social_chance_for_conversation,
            initialize_setting_ai_social_chance_for_conversation_interior,
            initialize_setting_ai_social_timer_for_conversations_max,
            initialize_setting_ai_social_timer_for_conversations_min,
            initialize_setting_ai_furniture_destination_radius,
            initialize_setting_ai_radius_to_run_detection_exterior,
            initialize_setting_ai_radius_to_run_detection_interior,
            initialize_setting_ai_spectator_comment_timer,
            initialize_setting_ai_spectator_remember_threat_timer,
            initialize_setting_detection_comment_timer,
            initialize_setting_distance_to_player_for_conversations,
            initialize_setting_distance_to_attacked_target,
            initialize_setting_idle_chatter_comment_timer,
            initialize_setting_idle_chatter_comment_timer_max,
            initialize_setting_distance_projectile_explosion_detection,
            initialize_setting_sneak_combat_mod,
            initialize_setting_sneak_ambush_target_mod,
            initialize_setting_sneak_ambush_non_target_mod,
            initialize_setting_chance_flee_dialog,
            initialize_setting_pick_pocket_actor_skill_base,
            initialize_setting_pick_pocket_actor_skill_mult,
            initialize_setting_pick_pocket_target_skill_base,
            initialize_setting_pick_pocket_target_skill_mult,
            initialize_setting_pick_pocket_amount_base,
            initialize_setting_pick_pocket_amount_mult,
            initialize_setting_ai_energy_level_base,
            initialize_setting_ai_energy_level_mult,
            initialize_setting_ai_max_wander_time,
            initialize_setting_ai_idle_wait_time,
            initialize_setting_pick_pocket_min_chance,
            initialize_setting_pick_pocket_max_chance,
            initialize_setting_pick_num_base,
            initialize_setting_pick_num_mult,
            initialize_setting_pick_spring1,
            initialize_setting_pick_spring2,
            initialize_setting_pick_spring3,
            initialize_setting_pick_spring4,
            initialize_setting_pick_spring5,
            initialize_setting_pick_level_base,
            initialize_setting_pick_level_mult,
            initialize_setting_lock_skill_mult,
            initialize_setting_lock_level_base,
            initialize_setting_lock_level_mult,
            initialize_setting_lock_pick_quality_base,
            initialize_setting_lock_pick_quality_mult,
            initialize_setting_lock_pick_break_base,
            initialize_setting_lock_pick_break_mult,
            initialize_setting_lock_trap_go_off_base,
            initialize_setting_lock_trap_go_off_mult,
            initialize_setting_alert_aggression_min,
            initialize_setting_crime_alarm_rec_distance,
            initialize_setting_crime_alarm_resp_mult,
            initialize_setting_number_guards_crime_response,
            initialize_setting_number_actors_in_combat_player,
            initialize_setting_number_actors_allowed_to_follow_player,
            initialize_setting_ai_move_distance_to_recalc_follow_path,
            initialize_setting_ai_pursue_distance_line_of_sight,
            initialize_setting_ai_escort_wait_distance_exterior,
            initialize_setting_ai_escort_wait_distance_interior,
            initialize_setting_ai_escort_hysteresis_width,
            initialize_setting_ai_talk_to_same_npc_timer,
            initialize_setting_ai_talk_to_npc_timer,
            initialize_setting_ai_max_head_track_distance_from_pc,
            initialize_setting_ai_max_head_track_distance,
            initialize_setting_ai_best_head_track_distance,
            initialize_setting_ai_interior_head_track_mult,
            initialize_setting_ai_min_greeting_distance,
            initialize_setting_ai_max_smile_distance,
            initialize_setting_ai_greeting_timer,
            initialize_setting_ai_default_speech_mult,
            initialize_setting_ai_hold_default_head_track_timer,
            initialize_setting_ai_exterior_spectator_detection,
            initialize_setting_ai_exterior_spectator_distance,
            initialize_setting_ai_interior_spectator_detection,
            initialize_setting_ai_interior_spectator_distance,
            initialize_setting_ai_distance_radius_min_location,
            initialize_setting_ai_trespass_warning_timer,
            initialize_setting_ai_aware_of_player_timer,
            initialize_setting_ai_conversation_explore_time,
            initialize_setting_power_attack_delay,
            initialize_setting_vanity_mode_delay,
            initialize_setting_vanity_mode_wheel_in_mult,
            initialize_setting_vanity_mode_wheel_out_mult,
            initialize_setting_vanity_mode_wheel_min,
            initialize_setting_vanity_mode_wheel_max,
            initialize_setting_vanity_mode_wheel_default,
            initialize_setting_vanity_mode_force_default,
            initialize_setting_vanity_mode_wheel_dead_min,
            initialize_setting_vanity_mode_x_mult,
            initialize_setting_vanity_mode_y_mult,
            initialize_setting_vanity_mode_xbox_x_mult,
            initialize_setting_vanity_mode_auto_delay,
            initialize_setting_vanity_mode_auto_x_speed,
            initialize_setting_vanity_mode_auto_y_speed,
            initialize_setting_vanity_mode_auto_y_degrees,
            initialize_setting_first_person_skeleton,
            initialize_setting_first_person_zoom_min_mult,
            initialize_setting_first_person_zoom_max_mult,
            initialize_setting_first_person_hand_follow_mult,
            initialize_setting_first_person_hand_chase_seconds,
            initialize_setting_first_person_hand_chase_seconds_attack,
            initialize_setting_first_person_camera_mult,
            initialize_setting_chase_3rd_person_vanity_xy_mult,
            initialize_setting_chase_3rd_person_z_units_per_second,
            initialize_setting_inventory_menu_idle_delay,
            initialize_setting_character_default_turning_speed,
            initialize_setting_pc_turn_anim_delta_threshold,
            initialize_setting_pc_turn_anim_min_time,
            initialize_setting_actor_turn_anim_min_time,
            initialize_setting_actor_turn_degree,
            initialize_setting_actor_keep_turn_degree,
            initialize_setting_actor_torso_max_rotation,
            initialize_setting_over_shoulder_start_blend_dist,
            initialize_setting_over_shoulder_pos_x,
            initialize_setting_over_shoulder_pos_z,
            initialize_setting_over_shoulder_rot_mult,
            initialize_setting_over_shoulder_offset_point_zooming_x,
            initialize_setting_over_shoulder_offset_point_zooming_y,
            initialize_setting_over_shoulder_offset_point_zooming_z,
            initialize_setting_over_shoulder_offset_point_x,
            initialize_setting_over_shoulder_offset_point_y,
            initialize_setting_over_shoulder_offset_point_z,
            initialize_setting_mounted_max_looking_down,
            initialize_setting_sitting_max_looking_down,
            initialize_setting_low_responsiblity_level,
            initialize_setting_medium_responsiblity_level,
            initialize_setting_high_responsibility,
            initialize_setting_distance_exterior_react_combat,
            initialize_setting_distance_interior_react_combat,
            initialize_setting_flee_is_safe_timer,
            initialize_setting_bow_hold_timer,
            initialize_setting_combat_round_amount,
            initialize_setting_current_target_bonus,
            initialize_setting_remote_combat_missed_attack,
            initialize_setting_dying_timer,
            initialize_setting_re_equip_armor_time,
            initialize_setting_player_death_reload_time,
            initialize_setting_player_weapon_reload_timer,
            initialize_setting_player_pip_boy_light_timer,
            initialize_setting_object_weight_pickup_detection_mult,
            initialize_setting_spell_casting_detection_mod,
            initialize_setting_spell_casting_detection_hit_actor_mod,
            initialize_setting_detection_action_timer,
            initialize_setting_check_dead_body_timer,
            initialize_setting_ai_idle_animation_distance,
            initialize_setting_ai_use_weapon_distance,
            initialize_setting_ai_number_actors_complex_scene,
            initialize_setting_shader_shadow_update_distance,
            initialize_setting_sort_actor_distance_list_timer,
            initialize_setting_disp_karam_max,
            initialize_setting_steal_warnings,
            initialize_setting_pick_pocket_warnings,
            initialize_setting_guard_warnings,
            initialize_setting_warning_timer,
            initialize_setting_take_back_timer_setting,
            initialize_setting_cool_down_timer_setting,
            initialize_setting_perception_mult,
            initialize_setting_guard_package_attack_radius_mult,
            initialize_setting_ambush_over_ride_radius_for_player_detection,
            initialize_setting_sand_box_search_radius,
            initialize_setting_sand_box_extra_dialogue_range,
            initialize_setting_sand_box_prevent_repeated_action_time,
            initialize_setting_min_sandbox_rescan_seconds,
            initialize_setting_max_sandbox_rescan_seconds,
            initialize_setting_sandbox_sleep_start_min,
            initialize_setting_sandbox_sleep_start_max,
            initialize_setting_sandbox_sleep_duration_min,
            initialize_setting_sandbox_sleep_duration_max,
            initialize_setting_sandbox_breakfast_min,
            initialize_setting_sandbox_breakfast_max,
            initialize_setting_sandbox_lunch_min,
            initialize_setting_sandbox_lunch_max,
            initialize_setting_sandbox_dinner_min,
            initialize_setting_sandbox_dinner_max,
            initialize_setting_sandbox_meal_duration_min,
            initialize_setting_sandbox_meal_duration_max,
            initialize_setting_sandbox_duration_base,
            initialize_setting_sandbox_duration_mult_furniture,
            initialize_setting_sandbox_duration_mult_idle_marker,
            initialize_setting_sandbox_duration_mult_eating,
            initialize_setting_sandbox_duration_mult_wandering,
            initialize_setting_sandbox_energy_mult,
            initialize_setting_sandbox_energy_mult_furniture,
            initialize_setting_sandbox_energy_mult_idle_marker,
            initialize_setting_sandbox_energy_mult_eating,
            initialize_setting_sandbox_energy_mult_wandering,
            initialize_setting_sandbox_duration_range_mult,
            initialize_setting_radiation_resistance_avoid_level,
            initialize_setting_skill_points_tag_skill_mult,
            initialize_setting_karma_mod_killing_evil_actor,
            initialize_setting_karma_mod_murdering_non_evil_npc,
            initialize_setting_karma_mod_murdering_non_evil_creature,
            initialize_setting_karma_mod_stealing,
            initialize_setting_karma_min,
            initialize_setting_karma_max,
            initialize_setting_follow_walk_max_speedup_multiplier,
            initialize_setting_follow_walk_min_slowdown_multiplier,
            initialize_setting_follow_run_max_speedup_multiplier,
            initialize_setting_follow_run_min_slowdown_multiplier,
            initialize_setting_follow_slowdown_zone_width,
            initialize_setting_follow_stop_zone_min_mult,
            initialize_setting_follow_walk_zone_mult,
            initialize_setting_follow_match_speed_zone_width,
            initialize_setting_follow_extra_catch_up_speed_mult,
            initialize_setting_follow_space_between_followers,
            initialize_setting_radiation_avoid_threshold,
            initialize_setting_detection_large_actor_threshold,
            initialize_setting_detection_large_actor_size_mult,
            initialize_setting_avd_health_endurance_mult,
            initialize_setting_avd_health_endurance_offset,
            initialize_setting_avd_health_level_mult,
            initialize_setting_avd_npc_health_endurance_mult,
            initialize_setting_avd_npc_health_endurance_offset,
            initialize_setting_avd_npc_health_level_mult,
            initialize_setting_avd_action_points_mult,
            initialize_setting_avd_action_points_base,
            initialize_setting_avd_carry_weight_mult,
            initialize_setting_avd_carry_weights_base,
            initialize_setting_avd_default_body_part_condition,
            initialize_setting_avd_heal_rate_endurance_6_bonus,
            initialize_setting_avd_heal_rate_endurance_7_bonus,
            initialize_setting_avd_heal_rate_endurance_8_bonus,
            initialize_setting_avd_heal_rate_endurance_9_bonus,
            initialize_setting_avd_heal_rate_endurance_10_bonus,
            initialize_setting_avd_crit_luck_base,
            initialize_setting_avd_crit_luck_mult,
            initialize_setting_avd_melee_damage_strength_offset,
            initialize_setting_avd_melee_damage_strength_mult,
            initialize_setting_avd_skill_luck_bonus_mult,
            initialize_setting_avd_skill_barter_base,
            initialize_setting_avd_skill_big_guns_base,
            initialize_setting_avd_skill_energy_weapons_base,
            initialize_setting_avd_skill_explosives_base,
            initialize_setting_avd_skill_lockpick_base,
            initialize_setting_avd_skill_medicine_base,
            initialize_setting_avd_skill_melee_weapons_base,
            initialize_setting_avd_skill_repair_base,
            initialize_setting_avd_skill_science_base,
            initialize_setting_avd_skill_small_guns_base,
            initialize_setting_avd_skill_sneak_base,
            initialize_setting_avd_skill_speech_base,
            initialize_setting_avd_skill_unarmed_base,
            initialize_setting_avd_skill_primary_bonus_mult,
            initialize_setting_avd_tag_skill_bonus,
            initialize_setting_avd_poison_resist_endurance_mult,
            initialize_setting_avd_poison_resist_endurance_offset,
            initialize_setting_avd_rad_resist_endurance_mult,
            initialize_setting_avd_rad_resist_endurance_offset,
            initialize_setting_avd_unarmed_damage_mult,
            initialize_setting_avd_unarmed_damage_base,
            initialize_setting_ai_melee_weapon_mult,
            initialize_setting_ai_melee_armor_mult,
            initialize_setting_ai_melee_hand_mult,
            initialize_setting_ai_ranged_weapon_mult,
            initialize_setting_ai_magic_spell_mult,
            initialize_setting_ai_rang_magic_spell_mult,
            initialize_setting_ai_flee_health_mult,
            initialize_setting_ai_flee_conf_base,
            initialize_setting_ai_flee_conf_mult,
            initialize_setting_ai_flee_max_hit_count,
            initialize_setting_ai_flee_success_timeout,
            initialize_setting_ai_dodge_favor_left_right_mult,
            initialize_setting_ai_dodge_decision_base,
            initialize_setting_ai_dodge_walk_chance,
            initialize_setting_ai_dodge_vertical_ranged_attack_mult,
            initialize_setting_detection_event_expire_time,
            initialize_setting_ai_face_target_animation_angle,
            initialize_setting_player_target_combat_distance,
            initialize_setting_combat_target_player_soft_cap,
            initialize_setting_combat_splash_damage_min_radius,
            initialize_setting_combat_splash_damage_min_damage,
            initialize_setting_combat_splash_damage_max_speed,
            initialize_setting_avoid_hurting_non_targets_responsibility,
            initialize_setting_dangerous_projectile_explosion_damage,
            initialize_setting_dangerous_projectile_explosion_radius,
            initialize_setting_dangerous_object_explosion_damage,
            initialize_setting_dangerous_object_explosion_radius,
            initialize_setting_combat_avoid_threats_chance,
            initialize_setting_explosive_projectile_blocked_wait_time,
            initialize_setting_explosive_projectile_blocked_reset_time,
            initialize_setting_combat_find_better_weapon_time,
            initialize_setting_combat_disarmed_find_better_weapon_time,
            initialize_setting_combat_disarmed_find_better_weapon_initial_time,
            initialize_setting_pickup_weapon_min_dps_improvement_percent,
            initialize_setting_pickup_weapon_unarmed_distance_min,
            initialize_setting_pickup_weapon_unarmed_distance_max,
            initialize_setting_pickup_weapon_melee_distance_min,
            initialize_setting_pickup_weapon_melee_distance_max,
            initialize_setting_pickup_weapon_ranged_distance_min,
            initialize_setting_pickup_weapon_ranged_distance_max,
            initialize_setting_disarmed_pickup_weapon_distance_mult,
            initialize_setting_pickup_weapon_target_unreachable_distance_mult,
            initialize_setting_pickup_weapon_ranged_melee_dps_ratio_threshold,
            initialize_setting_pickup_weapon_distance_min_max_dps_mult,
            initialize_setting_pickup_weapon_melee_weapon_dps_mult,
            initialize_setting_pickup_item_distance_fudge,
            initialize_setting_grenade_high_arc_speed_percentage,
            initialize_setting_cover_evaluation_last_seen_expire_time,
            initialize_setting_cover_fired_projectile_expire_time,
            initialize_setting_cover_wait_reload_clip_percent,
            initialize_setting_cover_firing_reload_clip_percent,
            initialize_setting_embedded_weapon_switch_chance,
            initialize_setting_embedded_weapon_switch_time,
            initialize_setting_movement_target_avoid_radius_mult,
            initialize_setting_movement_target_avoid_radius,
            initialize_setting_movement_target_avoid_cost,
            initialize_setting_movement_near_target_avoid_radius,
            initialize_setting_movement_near_target_avoid_cost,
            initialize_setting_combat_iron_sights_distance,
            initialize_setting_combat_iron_sights_range_mult,
            initialize_setting_target_moved_repath_length,
            initialize_setting_target_moved_covered_move_repath_length,
            initialize_setting_target_moved_repath_length_low,
            initialize_setting_ballistic_projectile_path_pick_segments,
            initialize_setting_grenade_throw_hit_fraction_threshold,
            initialize_setting_npc_max_gun_wobble_angle,
            initialize_setting_melee_movement_restrictions_update_time,
            initialize_setting_automatic_weapon_burst_fire_time,
            initialize_setting_automatic_weapon_burst_cooldown_time,
            initialize_setting_combat_absolute_max_range_mult,
            initialize_setting_combat_current_weapon_absolute_max_range_mult,
            initialize_setting_combat_projectile_max_range_optimal_mult,
            initialize_setting_combat_cover_max_range_mult,
            initialize_setting_combat_missile_stick_depth,
            initialize_setting_combat_missile_impale_depth,
            initialize_setting_combat_pathing_look_ahead_delta,
            initialize_setting_covered_advance_min_advance_distance_min,
            initialize_setting_covered_advance_min_advance_distance_max,
            initialize_setting_combat_group_fleeing_target_lost_remove_time,
            initialize_setting_combat_group_fleeing_target_lost_remove_distance_time,
            initialize_setting_combat_group_fleeing_target_lost_remove_distance,
            initialize_setting_combat_target_lost_remove_time,
            initialize_setting_combat_target_lost_remove_distance_time,
            initialize_setting_combat_target_lost_remove_distance,
            initialize_setting_combat_target_lost_remove_search_count,
            initialize_setting_combat_search_target_hidden_remove_time,
            initialize_setting_combat_search_target_hidden_max_time,
            initialize_setting_combat_los_buffer_time,
            initialize_setting_combat_detection_buffer_time,
            initialize_setting_combat_detection_lost_time,
            initialize_setting_combat_follow_sneak_follow_radius,
            initialize_setting_combat_follow_radius_mult,
            initialize_setting_combat_follow_radius_min,
            initialize_setting_combat_follow_radius_base,
            initialize_setting_combat_teammate_follow_radius_mult,
            initialize_setting_combat_teammate_follow_radius_min,
            initialize_setting_combat_teammate_follow_radius_base,
            initialize_setting_combat_guard_radius_mult,
            initialize_setting_combat_guard_radius_min,
            initialize_setting_combat_location_target_radius_min,
            initialize_setting_combat_guard_follow_buffer_distance,
            initialize_setting_combat_item_restore_timer,
            initialize_setting_combat_item_buff_timer,
            initialize_setting_combat_inventory_update_timer,
            initialize_setting_combat_firing_arc_stationary_turn_mult,
            initialize_setting_combat_radius_min_mult,
            initialize_setting_combat_move_to_actor_buffer_distance,
            initialize_setting_combat_hide_failed_target_distance,
            initialize_setting_combat_flee_wait_time,
            initialize_setting_combat_flee_min_ally_distance,
            initialize_setting_combat_flee_max_ally_distance,
            initialize_setting_combat_flee_max_door_distance,
            initialize_setting_combat_flee_min_cover_distance,
            initialize_setting_combat_flee_max_cover_distance,
            initialize_setting_combat_flee_normal_distance,
            initialize_setting_combat_flee_boost_confidence_target_radius,
            initialize_setting_combat_flee_target_avoid_radius,
            initialize_setting_combat_flee_target_gather_radius,
            initialize_setting_combat_flee_target_avoid_cost,
            initialize_setting_combat_flee_last_door_restrict_time,
            initialize_setting_combat_flee_use_door_restrict_time,
            initialize_setting_combat_flee_initial_door_restrict_chance,
            initialize_setting_combat_flee_door_target_check_distance,
            initialize_setting_combat_search_update_time,
            initialize_setting_combat_search_area_update_time,
            initialize_setting_combat_search_sight_radius,
            initialize_setting_combat_search_exterior_min_radius,
            initialize_setting_combat_search_exterior_medium_radius,
            initialize_setting_combat_search_exterior_max_radius,
            initialize_setting_combat_search_interior_min_radius,
            initialize_setting_combat_search_interior_medium_radius,
            initialize_setting_combat_search_interior_max_radius,
            initialize_setting_combat_search_buffer_distance,
            initialize_setting_combat_search_location_remove_distance,
            initialize_setting_combat_search_max_search_door_failure,
            initialize_setting_combat_search_look_time,
            initialize_setting_combat_search_check_destination_max_distance,
            initialize_setting_combat_search_check_destination_mid_distance,
            initialize_setting_combat_search_check_destination_min_distance,
            initialize_setting_combat_search_check_destination_time,
            initialize_setting_combat_search_check_investigate_max_distance,
            initialize_setting_combat_search_check_investigate_time,
            initialize_setting_combat_search_check_investigate_initial_time,
            initialize_setting_combat_search_check_door_distance,
            initialize_setting_combat_search_check_door_moving_distance,
            initialize_setting_combat_search_check_door_low_distance,
            initialize_setting_combat_search_check_door_moving_time,
            initialize_setting_combat_dialogue_attack_min_elapsed_time,
            initialize_setting_combat_dialogue_attack_max_elapsed_time,
            initialize_setting_combat_dialogue_fire_explosive_min_elapsed_time,
            initialize_setting_combat_dialogue_fire_explosive_max_elapsed_time,
            initialize_setting_combat_dialogue_avoid_threat_min_elapsed_time,
            initialize_setting_combat_dialogue_avoid_threat_max_elapsed_time,
            initialize_setting_combat_dialogue_flee_min_elapsed_time,
            initialize_setting_combat_dialogue_flee_max_elapsed_time,
            initialize_setting_combat_detection_dialogue_min_elapsed_time,
            initialize_setting_combat_detection_dialogue_max_elapsed_time,
            initialize_setting_combat_detection_dialogue_idle_min_elapsed_time,
            initialize_setting_combat_detection_dialogue_idle_max_elapsed_time,
            initialize_setting_combat_threat_extrude_velocity_threshold,
            initialize_setting_combat_threat_extrude_time,
            initialize_setting_combat_threat_negative_extrude_time,
            initialize_setting_combat_threat_timed_explosion_length,
            initialize_setting_combat_threat_explosive_object_threat_time,
            initialize_setting_combat_threat_dangerous_object_health,
            initialize_setting_combat_threat_significant_score,
            initialize_setting_combat_threat_avoid_cost,
            initialize_setting_combat_threat_proximity_explosion_avoid_time,
            initialize_setting_combat_music_update_time,
            initialize_setting_combat_music_stop_time,
            initialize_setting_combat_music_near_combat_inner_radius,
            initialize_setting_combat_music_near_combat_outer_radius,
            initialize_setting_combat_music_player_targeted_threat_ratio,
            initialize_setting_combat_music_group_threat_ratio_timer,
            initialize_setting_combat_music_group_threat_ratio_min,
            initialize_setting_combat_music_group_threat_ratio_max,
            initialize_setting_combat_music_player_near_strength_mult,
            initialize_setting_combat_music_player_combat_strength_cap,
            initialize_setting_combat_cluster_update_time,
            initialize_setting_combat_yield_time,
            initialize_setting_combat_yield_retry_time,
            initialize_setting_combat_strength_update_time,
            initialize_setting_combat_threat_ratio_update_time,
            initialize_setting_combat_group_combat_strength_update_time,
            initialize_setting_combat_confidence_modifier_min,
            initialize_setting_combat_confidence_modifier_max,
            initialize_setting_combat_low_target_hit_percent,
            initialize_setting_combat_low_fleeing_target_hit_percent,
            initialize_setting_combat_low_max_attack_distance,
            initialize_setting_ai_power_attack_creature_chance,
            initialize_setting_ai_power_attack_npc_chance,
            initialize_setting_ai_power_attack_recoil_bonus,
            initialize_setting_ai_power_attack_knockdown_bonus,
            initialize_setting_ai_power_attack_fatigue_base,
            initialize_setting_ai_power_attack_fatigue_mult,
            initialize_setting_damage_weapon_mult,
            initialize_setting_damage_skill_base,
            initialize_setting_damage_skill_mult,
            initialize_setting_damage_gun_weap_cond_base,
            initialize_setting_damage_gun_weap_cond_mult,
            initialize_setting_damage_melee_weap_cond_base,
            initialize_setting_damage_melee_weap_cond_mult,
            initialize_setting_damage_strength_base,
            initialize_setting_damage_strength_mult,
            initialize_setting_damage_to_armor_percentage,
            initialize_setting_damage_power_attack_bonus,
            initialize_setting_damage_power_attack_stand_bonus,
            initialize_setting_damage_power_attack_side_bonus,
            initialize_setting_damage_power_attack_back_bonus,
            initialize_setting_damage_power_attack_forward_bonus,
            initialize_setting_damage_sneak_attack_mult,
            initialize_setting_auto_aim_max_distance,
            initialize_setting_auto_aim_screen_percentage,
            initialize_setting_auto_aim_max_degrees,
            initialize_setting_auto_aim_max_degrees_3rd_person,
            initialize_setting_auto_aim_max_degrees_vats,
            initialize_setting_auto_aim_max_degrees_melee,
            initialize_setting_auto_aim_max_degrees_miss,
            initialize_setting_auto_aim_melee_chase_mult,
            initialize_setting_auto_aim_miss_ratio_low,
            initialize_setting_auto_aim_miss_ratio_high,
            initialize_setting_dof_distance_mult,
            initialize_setting_iron_sights_dof_switch_seconds,
            initialize_setting_iron_sights_dof_strength_cap,
            initialize_setting_iron_sights_dof_distance,
            initialize_setting_iron_sights_dof_range,
            initialize_setting_vats_dof_switch_seconds,
            initialize_setting_vats_dof_strength_cap,
            initialize_setting_vats_dof_range,
            initialize_setting_vats_radial_strength,
            initialize_setting_vats_radial_rampup,
            initialize_setting_vats_radial_start,
            initialize_setting_iron_sights_motion_blur,
            initialize_setting_iron_sights_gun_motion_blur,
            initialize_setting_motion_blur,
            initialize_setting_object_motion_blur,
            initialize_setting_vats_player_time_update_mult,
            initialize_setting_vats_target_time_update_mult,
            initialize_setting_vats_shot_burst_time,
            initialize_setting_vats_shot_long_burst_time,
            initialize_setting_vats_camera_hit_dist,
            initialize_setting_vats_camera_max_time,
            initialize_setting_vats_camera_min_time,
            initialize_setting_vats_grenade_dist_aim_z_mult,
            initialize_setting_vats_image_space_transition_time,
            initialize_setting_vats_playback_delay,
            initialize_setting_vats_cam_trans_rb_strength_cap,
            initialize_setting_vats_cam_trans_rb_rampup,
            initialize_setting_vats_cam_trans_rb_start,
            initialize_setting_vats_cam_trans_rb_ramp_down,
            initialize_setting_vats_cam_trans_rb_down_start,
            initialize_setting_vats_player_damage_mult,
            initialize_setting_vats_melee_max_distance,
            initialize_setting_vats_melee_reach_mult,
            initialize_setting_vats_stranger_distance,
            initialize_setting_vats_stranger_odds,
            initialize_setting_vats_stranger_max_hp,
            initialize_setting_vats_shotgun_spread_ratio,
            initialize_setting_vats_paralyze_palm_chance,
            initialize_setting_vats_grenade_success_explode_timer,
            initialize_setting_vats_grenade_success_max_distance,
            initialize_setting_vats_critical_chance_bonus,
            initialize_setting_vats_h2h_warp_distance_mult,
            initialize_setting_vats_melee_warp_distance_mult,
            initialize_setting_vats_automatic_melee_damage_mult,
            initialize_setting_weapon_condition_jam1,
            initialize_setting_weapon_condition_jam2,
            initialize_setting_weapon_condition_jam3,
            initialize_setting_weapon_condition_jam4,
            initialize_setting_weapon_condition_jam5,
            initialize_setting_weapon_condition_jam6,
            initialize_setting_weapon_condition_jam7,
            initialize_setting_weapon_condition_jam8,
            initialize_setting_weapon_condition_jam9,
            initialize_setting_weapon_condition_jam10,
            initialize_setting_weapon_condition_rate_of_fire1,
            initialize_setting_weapon_condition_rate_of_fire2,
            initialize_setting_weapon_condition_rate_of_fire3,
            initialize_setting_weapon_condition_rate_of_fire4,
            initialize_setting_weapon_condition_rate_of_fire5,
            initialize_setting_weapon_condition_rate_of_fire6,
            initialize_setting_weapon_condition_rate_of_fire7,
            initialize_setting_weapon_condition_rate_of_fire8,
            initialize_setting_weapon_condition_rate_of_fire9,
            initialize_setting_weapon_condition_rate_of_fire10,
            initialize_setting_weapon_condition_reload_jam1,
            initialize_setting_weapon_condition_reload_jam2,
            initialize_setting_weapon_condition_reload_jam3,
            initialize_setting_weapon_condition_reload_jam4,
            initialize_setting_weapon_condition_reload_jam5,
            initialize_setting_weapon_condition_reload_jam6,
            initialize_setting_weapon_condition_reload_jam7,
            initialize_setting_weapon_condition_reload_jam8,
            initialize_setting_weapon_condition_reload_jam9,
            initialize_setting_weapon_condition_reload_jam10,
            initialize_setting_weapon_condition_critical_chance_mult,
            initialize_setting_weapon_condition_spread1,
            initialize_setting_weapon_condition_spread2,
            initialize_setting_weapon_condition_spread3,
            initialize_setting_weapon_condition_spread4,
            initialize_setting_weapon_condition_spread5,
            initialize_setting_weapon_condition_spread6,
            initialize_setting_weapon_condition_spread7,
            initialize_setting_weapon_condition_spread8,
            initialize_setting_weapon_condition_spread9,
            initialize_setting_weapon_condition_spread10,
            initialize_setting_hand_damage_skill_base,
            initialize_setting_hand_damage_skill_mult,
            initialize_setting_hand_damage_strength_base,
            initialize_setting_hand_damage_strength_mult,
            initialize_setting_hand_health_min,
            initialize_setting_hand_health_max,
            initialize_setting_hand_fatigue_damage_mult,
            initialize_setting_hand_fatigue_damage_base,
            initialize_setting_hand_reach_mult,
            initialize_setting_armor_damage_cuirass_chance,
            initialize_setting_armor_damage_greaves_chance,
            initialize_setting_armor_damage_helm_chance,
            initialize_setting_armor_damage_gauntlets_chance,
            initialize_setting_armor_damage_boots_chance,
            initialize_setting_armor_damage_shield_chance,
            initialize_setting_block_skill_base,
            initialize_setting_block_skill_mult,
            initialize_setting_block_max,
            initialize_setting_block_amount_weapon_mult,
            initialize_setting_block_amount_hand_to_hand_mult,
            initialize_setting_block_score_no_shield_mult,
            initialize_setting_combat_min_engage_distance,
            initialize_setting_combat_distance,
            initialize_setting_combat_hit_cone_angle,
            initialize_setting_combat_dead_actor_hit_cone_mult,
            initialize_setting_combat_step_advance_distance,
            initialize_setting_combat_speak_attack_chance,
            initialize_setting_combat_speak_power_attack_chance,
            initialize_setting_combat_speak_taunt_chance,
            initialize_setting_combat_speak_hit_chance,
            initialize_setting_combat_speak_hit_threshold,
            initialize_setting_combat_forward_attack_chance,
            initialize_setting_combat_advance_normal_attack_chance,
            initialize_setting_combat_between_advance_timer,
            initialize_setting_combat_staff_timer,
            initialize_setting_knockdown_agil_base,
            initialize_setting_knockdown_agil_mult,
            initialize_setting_knockdown_damage_base,
            initialize_setting_knockdown_damage_mult,
            initialize_setting_knockdown_chance,
            initialize_setting_knockback_agil_base,
            initialize_setting_knockback_agil_mult,
            initialize_setting_knockback_damage_base,
            initialize_setting_knockback_damage_mult,
            initialize_setting_knockback_force_max,
            initialize_setting_knockback_time,
            initialize_setting_fatigue_attack_weapon_base,
            initialize_setting_fatigue_attack_weapon_mult,
            initialize_setting_power_attack_fatigue_penalty,
            initialize_setting_fatigue_block_base,
            initialize_setting_fatigue_block_mult,
            initialize_setting_fatigue_block_skill_base,
            initialize_setting_fatigue_block_skill_mult,
            initialize_setting_marksman_fatigue_burn_per_second,
            initialize_setting_marksman_fatigue_burn_per_second_skill,
            initialize_setting_marksman_fatigue_burn_per_shot,
            initialize_setting_flee_distance_exterior,
            initialize_setting_flee_distance_interior,
            initialize_setting_flee_done_distance_exterior,
            initialize_setting_flee_done_distance_interior,
            initialize_setting_ai_combat_flee_score_threshold,
            initialize_setting_gun_spread_cond_base,
            initialize_setting_gun_spread_cond_mult,
            initialize_setting_gun_spread_skill_base,
            initialize_setting_gun_spread_skill_mult,
            initialize_setting_gun_spread_arm_base,
            initialize_setting_gun_spread_arm_mult,
            initialize_setting_gun_spread_npc_arm_base,
            initialize_setting_gun_spread_npc_arm_mult,
            initialize_setting_gun_spread_head_base,
            initialize_setting_gun_spread_head_mult,
            initialize_setting_gun_spread_drift_base,
            initialize_setting_gun_spread_drift_mult,
            initialize_setting_gun_spread_iron_sights_base,
            initialize_setting_gun_spread_iron_sights_mult,
            initialize_setting_gun_spread_crouch_base,
            initialize_setting_gun_spread_crouch_mult,
            initialize_setting_gun_spread_walk_base,
            initialize_setting_gun_spread_walk_mult,
            initialize_setting_gun_spread_run_base,
            initialize_setting_gun_spread_run_mult,
            initialize_setting_gun_shell_rotate_speed,
            initialize_setting_gun_shell_eject_speed,
            initialize_setting_gun_shell_lifetime,
            initialize_setting_gun_shell_direction_randomize,
            initialize_setting_gun_shell_rotate_randomize,
            initialize_setting_gun_shell_camera_distance,
            initialize_setting_gun_decal_camera_distance,
            initialize_setting_gun_particle_camera_distance,
            initialize_setting_gun_reference_skill,
            initialize_setting_debris_fade_time,
            initialize_setting_debris_max_count,
            initialize_setting_non_attack_gun_wobble_mult,
            initialize_setting_gun_wobble_mult_scope,
            initialize_setting_gun_wobble_chase_drift_time,
            initialize_setting_grenade_age_max,
            initialize_setting_mine_age_max,
            initialize_setting_arrow_speed_mult,
            initialize_setting_arrow_age_max,
            initialize_setting_arrow_bounce_rotate_speed,
            initialize_setting_arrow_bounce_linear_speed,
            initialize_setting_arrow_bounce_block_percentage,
            initialize_setting_arrow_gravity_base,
            initialize_setting_arrow_gravity_mult,
            initialize_setting_arrow_gravity_min,
            initialize_setting_arrow_bow_timer_base,
            initialize_setting_arrow_bow_timer_mult,
            initialize_setting_arrow_weak_speed,
            initialize_setting_arrow_weak_gravity,
            initialize_setting_iron_sights_fov_time_change,
            initialize_setting_vats_target_fov_mult_near,
            initialize_setting_vats_target_fov_mult_far,
            initialize_setting_vats_target_fov_mult_far_dist,
            initialize_setting_vats_target_fov_min_dist,
            initialize_setting_vats_target_fov_min_fov,
            initialize_setting_vats_target_rotate_mult,
            initialize_setting_vats_target_scan_rotate_mult,
            initialize_setting_vats_target_actor_z_mult_near,
            initialize_setting_vats_target_actor_z_mult_far,
            initialize_setting_vats_target_actor_z_mult_far_dist,
            initialize_setting_vats_target_actor_height_pan_mult,
            initialize_setting_vats_move_camera_x_percent,
            initialize_setting_vats_move_camera_y_percent,
            initialize_setting_vats_move_camera_max_speed,
            initialize_setting_vats_move_camera_limb_percent,
            initialize_setting_vats_move_camera_limb_mult,
            initialize_setting_projectile_max_distance,
            initialize_setting_aiming_num_iterations,
            initialize_setting_arrow_inventory_chance,
            initialize_setting_arrow_max_ref_count,
            initialize_setting_arrow_fake_mass,
            initialize_setting_projectile_collision_impulse_scale,
            initialize_setting_projectile_knock_mult_clutter,
            initialize_setting_projectile_knock_mult_prop,
            initialize_setting_projectile_knock_mult_biped,
            initialize_setting_projectile_knock_mult_trap,
            initialize_setting_projectile_knock_min_mass,
            initialize_setting_mine_exterior_radius_mult,
            initialize_setting_mine_disarm_experience,
            initialize_setting_arrow_optimal_distance,
            initialize_setting_arrow_max_distance,
            initialize_setting_grenade_restitution,
            initialize_setting_grenade_friction,
            initialize_setting_projectile_inventory_grenade_timer,
            initialize_setting_projectile_inventory_grenade_freakout_time,
            initialize_setting_projectile_mine_shooter_can_trigger,
            initialize_setting_rockit_damage_bonus_weight_mult,
            initialize_setting_rockit_damage_bonus_weight_min,
            initialize_setting_mines_delay_min,
            initialize_setting_mines_blink_max,
            initialize_setting_mines_blink_slow,
            initialize_setting_mines_blink_fast,
            initialize_setting_enemy_health_bar_timer,
            initialize_setting_combat_max_hold_score,
            initialize_setting_weapon_clutter_knock_mult,
            initialize_setting_weapon_clutter_knock_max_weapon_mass,
            initialize_setting_weapon_clutter_knock_min_clutter_mass,
            initialize_setting_weapon_clutter_knock_biped_scale,
            initialize_setting_blood_particle_default,
            initialize_setting_dismember_particle_default,
            initialize_setting_dismember_robot_particle_default,
            initialize_setting_blood_texture_default,
            initialize_setting_blood_particle_melee_default,
            initialize_setting_impact_particle_metal_default,
            initialize_setting_impact_particle_concrete_default,
            initialize_setting_impact_particle_wood_default,
            initialize_setting_death_force_force_min,
            initialize_setting_death_force_force_max,
            initialize_setting_death_force_damage_min,
            initialize_setting_death_force_damage_max,
            initialize_setting_death_force_ranged_force_min,
            initialize_setting_death_force_ranged_force_max,
            initialize_setting_death_force_ranged_damage_min,
            initialize_setting_death_force_ranged_damage_max,
            initialize_setting_ainpc_race_power_chance,
            initialize_setting_normal_weapons_resisted,
            initialize_setting_combat_high_priority_modifier,
            initialize_setting_ai_combat_unreachable_target_priority_mult,
            initialize_setting_ai_combat_no_target_los_priority_mult,
            initialize_setting_perk_attack_disarm_chance,
            initialize_setting_perk_block_disarm_chance,
            initialize_setting_perk_block_stagger_chance,
            initialize_setting_perk_marksman_knockdown_chance,
            initialize_setting_perk_marksman_paralyze_chance,
            initialize_setting_perk_hand_to_hand_block_recoil_chance,
            initialize_setting_perk_light_armor_master_rating_mult,
            initialize_setting_perk_light_armor_master_min_sum,
            initialize_setting_combat_giant_creature_reach_mult,
            initialize_setting_creature_default_turning_speed,
            initialize_setting_combat_cast_drain_minimum_value,
            initialize_setting_combat_line_of_sight_timer,
            initialize_setting_combat_collect_allies_timer,
            initialize_setting_combat_monitor_buffs_timer,
            initialize_setting_combat_in_the_way_timer,
            initialize_setting_combat_buff_standoff_timer,
            initialize_setting_combat_buff_max_timer,
            initialize_setting_combat_ranged_standoff_timer,
            initialize_setting_ai_combat_max_ally_summon_count,
            initialize_setting_ai_combat_no_area_effect_ally_distance,
            initialize_setting_ai_combat_target_unreachable_priority_mult,
            initialize_setting_ai_update_movement_restrictions_distance,
            initialize_setting_ai_combat_restore_health_percentage,
            initialize_setting_ai_combat_restore_magicka_percentage,
            initialize_setting_ai_combat_restore_fatigue_percentage,
            initialize_setting_ai_magic_timer,
            initialize_setting_ai_combat_min_detection,
            initialize_setting_activate_npc_calmed,
            initialize_setting_activate_creature_calmed,
            initialize_setting_combat_vulnerability_mod,
            initialize_setting_combat_relative_damage_mod,
            initialize_setting_combat_damage_scale,
            initialize_setting_combat_distance_min,
            initialize_setting_check_position_fall_distance,
            initialize_setting_ai_combat_slope_difference,
            initialize_setting_physics_damage1_mass,
            initialize_setting_physics_damage2_mass,
            initialize_setting_physics_damage3_mass,
            initialize_setting_physics_damage1_damage,
            initialize_setting_physics_damage2_damage,
            initialize_setting_physics_damage3_damage,
            initialize_setting_physics_damage_speed_base,
            initialize_setting_physics_damage_speed_mult,
            initialize_setting_physics_damage_speed_min,
            initialize_setting_get_hit_pain_mult,
            initialize_setting_beam_width_default,
            initialize_setting_mess_intact_limb_dismember_chance,
            initialize_setting_mess_intact_limb_explode_bonus,
            initialize_setting_mess_crippled_limb_explode_bonus,
            initialize_setting_mess_targeted_limb_explode_bonus,
            initialize_setting_mess_torso_explode_chance,
            initialize_setting_combat_crippled_torso_hit_stagger_chance,
            initialize_setting_dismember_blood_decal_count,
            initialize_setting_explode_limb_removal_delay,
            initialize_setting_explode_limb_removal_delay_vats,
            initialize_setting_blood_splatter_duration,
            initialize_setting_blood_splatter_fade_start,
            initialize_setting_blood_splatter_min_size,
            initialize_setting_blood_splatter_max_size,
            initialize_setting_blood_splatter_min_opacity,
            initialize_setting_blood_splatter_max_opacity,
            initialize_setting_blood_splatter_min_opacity2,
            initialize_setting_blood_splatter_max_opacity2,
            initialize_setting_blood_splatter_opacity_chance,
            initialize_setting_blood_splatter_flare_offset_scale,
            initialize_setting_blood_splatter_flare_size,
            initialize_setting_blood_splatter_flare_mult,
            initialize_setting_blood_splatter_max_count,
            initialize_setting_blood_splatter_alpha01_opt_filename,
            initialize_setting_blood_splatter_color01_opt_filename,
            initialize_setting_blood_splatter_flare01_filename,
            initialize_setting_blood_splatter_count_base,
            initialize_setting_blood_splatter_count_damage_base,
            initialize_setting_blood_splatter_count_damage_mult,
            initialize_setting_blood_splatter_count_random_margin,
            initialize_setting_combat_environment_blood_chance,
            initialize_setting_combat_sneak_attack_bonus_mult,
            initialize_setting_combat_damage_bonus_sneaking_mult,
            initialize_setting_combat_damage_bonus_melee_sneaking_mult,
            initialize_setting_minimum_fatigue,
            initialize_setting_weapon_critical_hit_drop_chance,
            initialize_setting_combat_player_limb_damage_mult,
            initialize_setting_combat_dismembered_limb_velocity,
            initialize_setting_combat_unarmed_crit_damage_mult,
            initialize_setting_ai_explosive_weapon_damage_mult,
            initialize_setting_ai_explosive_weapon_range_mult,
            initialize_setting_damage_arm_condition_mult,
            initialize_setting_damage_arm_condition_base,
            initialize_setting_min_clip_size_to_add_reload_delay,
            initialize_setting_unarmed_npcdps_mult,
            initialize_setting_unarmed_creature_dps_mult,
            initialize_setting_unarmed_damage_mult,
            initialize_setting_vats_damage_to_weapon_mult,
            initialize_setting_damage_to_weapon_gun_mult,
            initialize_setting_damage_to_weapon_energy_mult,
            initialize_setting_damage_to_weapon_launcher_mult,
            initialize_setting_damage_to_weapon_melee_mult,
            initialize_setting_armor_rating_max,
            initialize_setting_armor_rating_base,
            initialize_setting_armor_rating_mult,
            initialize_setting_armor_rating_condition_base,
            initialize_setting_armor_rating_condition_mult,
            initialize_setting_knockdown_base_health_threshold,
            initialize_setting_knockdown_current_health_threshold,
            initialize_setting_perk_sneak_attack_melee_novice_mult,
            initialize_setting_perk_sneak_attack_marksman_novice_mult,
            initialize_setting_perk_sneak_attack_melee_apprentice_mult,
            initialize_setting_perk_sneak_attack_marksman_apprentice_mult,
            initialize_setting_perk_sneak_attack_melee_journeyman_mult,
            initialize_setting_perk_sneak_attack_marksman_journeyman_mult,
            initialize_setting_perk_sneak_attack_melee_expert_mult,
            initialize_setting_perk_sneak_attack_marksman_expert_mult,
            initialize_setting_perk_sneak_attack_melee_master_mult,
            initialize_setting_perk_sneak_attack_marksman_master_mult,
            initialize_setting_combat_dismember_part_chance,
            initialize_setting_combat_explode_part_chance,
            initialize_setting_vats_thrown_weapon_range_mult,
            initialize_setting_vats_max_chance,
            initialize_setting_vats_range_spread_max,
            initialize_setting_vats_hit_chance_mult,
            initialize_setting_vats_distance_factor,
            initialize_setting_vats_spread_mult,
            initialize_setting_vats_screen_percent_factor,
            initialize_setting_vats_melee_chance_mult,
            initialize_setting_vats_skill_factor,
            initialize_setting_vats_melee_arm_condition_mult,
            initialize_setting_vats_melee_arm_condition_base,
            initialize_setting_vats_stealth_mult,
            initialize_setting_vats_grenade_target_area,
            initialize_setting_vats_grenade_target_melee,
            initialize_setting_vats_destructible_mult,
            initialize_setting_vats_grenade_chance_mult,
            initialize_setting_vats_grenade_range_mult,
            initialize_setting_vats_grenade_range_min,
            initialize_setting_vats_grenade_skill_factor,
            initialize_setting_vats_range_spread_uncertainty,
            initialize_setting_combat_grenade_bounce_time_min,
            initialize_setting_combat_grenade_bounce_time_max,
            initialize_setting_bs_units_per_foot,
            initialize_setting_actor_luck_skill_base,
            initialize_setting_actor_luck_skill_mult,
            initialize_setting_armor_weight_light_max_mod,
            initialize_setting_armor_base_skill,
            initialize_setting_actor_weapon_desirability_damage_mult,
            initialize_setting_actor_weapon_desirability_skill_mult,
            initialize_setting_actor_armor_desirability_damage_mult,
            initialize_setting_actor_armor_desirability_skill_mult,
            initialize_setting_valueof_item_for_no_ownership,
            initialize_setting_move_encum_effect,
            initialize_setting_move_encum_effect_no_wea,
            initialize_setting_move_run_mult,
            initialize_setting_move_weight_min,
            initialize_setting_move_weight_max,
            initialize_setting_move_no_weapon_mult,
            initialize_setting_move_sneak_mult,
            initialize_setting_move_base_speed,
            initialize_setting_move_leg_condition_mult,
            initialize_setting_move_swim_walk_base,
            initialize_setting_move_swim_walk_athletics_mult,
            initialize_setting_move_swim_run_base,
            initialize_setting_move_swim_run_athletics_mult,
            initialize_setting_move_min_fly_speed,
            initialize_setting_move_max_fly_speed,
            initialize_setting_jump_fall_height_min,
            initialize_setting_jump_fall_height_exponent,
            initialize_setting_jump_fall_height_mult,
            initialize_setting_jump_fall_velocity_min,
            initialize_setting_jump_fall_skill_base,
            initialize_setting_jump_fall_skill_mult,
            initialize_setting_jump_fall_rider_mult,
            initialize_setting_jump_height_min,
            initialize_setting_jump_swimming_mult,
            initialize_setting_jump_double_mult,
            initialize_setting_jump_move_base,
            initialize_setting_jump_move_mult,
            initialize_setting_perk_heavy_armor_jump_sum,
            initialize_setting_perk_heavy_armor_sink_sum,
            initialize_setting_perk_heavy_armor_sink_gravity_mult,
            initialize_setting_perk_heavy_armor_expert_speed_mult,
            initialize_setting_perk_heavy_armor_master_speed_mult,
            initialize_setting_perk_light_armor_expert_speed_mult,
            initialize_setting_perk_light_armor_novice_damage_mult,
            initialize_setting_perk_heavy_armor_novice_damage_mult,
            initialize_setting_perk_heavy_armor_journeyman_damage_mult,
            initialize_setting_perk_light_armor_journeyman_damage_mult,
            initialize_setting_perk_jump_fatigue_expert_mult,
            initialize_setting_horse_turn_degrees_per_second,
            initialize_setting_horse_turn_degrees_ramp_up_per_second,
            initialize_setting_min_distance_use_horse,
            initialize_setting_fall_leg_damage_mult,
            initialize_setting_fall_leg_damage_chance,
            initialize_setting_fatigue_return_base,
            initialize_setting_fatigue_return_mult,
            initialize_setting_actor_strength_encumbrance_mult,
            initialize_setting_actor_swim_breath_base,
            initialize_setting_actor_swim_breath_mult,
            initialize_setting_actor_swim_breath_damage,
            initialize_setting_barter_buy_base,
            initialize_setting_barter_sell_base,
            initialize_setting_barter_buy_mult,
            initialize_setting_barter_sell_mult,
            initialize_setting_item_condition_value_mult,
            initialize_setting_item_condition_value_exp,
            initialize_setting_item_condition_value_base,
            initialize_setting_barter_disp_base,
            initialize_setting_barter_haggle_disp_mult,
            initialize_setting_barter_haggle_base,
            initialize_setting_barter_haggle_max,
            initialize_setting_barter_haggle_curve,
            initialize_setting_barter_disposition_mod,
            initialize_setting_barter_disposition_penalty,
            initialize_setting_perk_extra_barter_gold_master,
            initialize_setting_perk_athletics_novice_fatigue_mult,
            initialize_setting_perk_athletics_apprentice_fatigue_mult,
            initialize_setting_perk_athletics_journeyman_fatigue_mult,
            initialize_setting_perk_athletics_expert_fatigue_mult,
            initialize_setting_perk_athletics_master_fatigue_mult,
            initialize_setting_level_up_skill_count,
            initialize_setting_level_up01_mult,
            initialize_setting_level_up02_mult,
            initialize_setting_level_up03_mult,
            initialize_setting_level_up04_mult,
            initialize_setting_level_up05_mult,
            initialize_setting_level_up06_mult,
            initialize_setting_level_up07_mult,
            initialize_setting_level_up08_mult,
            initialize_setting_level_up09_mult,
            initialize_setting_level_up10_mult,
            initialize_setting_skill_use_spec_mult,
            initialize_setting_skill_use_major_mult,
            initialize_setting_skill_use_minor_mult,
            initialize_setting_crime_gold_attack,
            initialize_setting_crime_gold_murder,
            initialize_setting_crime_gold_steal,
            initialize_setting_crime_gold_pickpocket,
            initialize_setting_crime_gold_tresspass,
            initialize_setting_crime_gold_steal_horse,
            initialize_setting_crime_gold_min_value,
            initialize_setting_crime_disp_attack,
            initialize_setting_crime_disp_murder,
            initialize_setting_crime_disp_steal,
            initialize_setting_crime_disp_pickpocket,
            initialize_setting_crime_disp_tresspass,
            initialize_setting_crime_disp_personal,
            initialize_setting_crime_days_in_prison_mod,
            initialize_setting_maximum_wind,
            initialize_setting_stats_health_start_mult,
            initialize_setting_stats_health_level_mult,
            initialize_setting_pc_base_magicka_mult,
            initialize_setting_npc_base_magicka_mult,
            initialize_setting_pc_base_health_mult,
            initialize_setting_training_skills,
            initialize_setting_torch_light_level_morning,
            initialize_setting_torch_light_level_night,
            initialize_setting_torch_light_level_interior,
            initialize_setting_training_cost_mult,
            initialize_setting_pers_admire_aggr,
            initialize_setting_pers_admire_conf,
            initialize_setting_pers_admire_ener,
            initialize_setting_pers_admire_resp,
            initialize_setting_pers_admire_stre,
            initialize_setting_pers_admire_intel,
            initialize_setting_pers_admire_willp,
            initialize_setting_pers_admire_pers,
            initialize_setting_pers_joke_aggr,
            initialize_setting_pers_joke_conf,
            initialize_setting_pers_joke_ener,
            initialize_setting_pers_joke_resp,
            initialize_setting_pers_joke_stre,
            initialize_setting_pers_joke_intel,
            initialize_setting_pers_joke_willp,
            initialize_setting_pers_joke_pers,
            initialize_setting_pers_bully_aggr,
            initialize_setting_pers_bully_conf,
            initialize_setting_pers_bully_ener,
            initialize_setting_pers_bully_resp,
            initialize_setting_pers_bully_stre,
            initialize_setting_pers_bully_intel,
            initialize_setting_pers_bully_willp,
            initialize_setting_pers_bully_pers,
            initialize_setting_pers_boast_aggr,
            initialize_setting_pers_boast_conf,
            initialize_setting_pers_boast_ener,
            initialize_setting_pers_boast_resp,
            initialize_setting_pers_boast_stre,
            initialize_setting_pers_boast_intel,
            initialize_setting_pers_boast_willp,
            initialize_setting_pers_boast_pers,
            initialize_setting_persuasion_power1,
            initialize_setting_persuasion_power2,
            initialize_setting_persuasion_power3,
            initialize_setting_persuasion_angle_min,
            initialize_setting_persuasion_angle_max,
            initialize_setting_persuasion_bribe_gold,
            initialize_setting_persuasion_demand_gold,
            initialize_setting_persuasion_outer,
            initialize_setting_persuasion_middle,
            initialize_setting_persuasion_inner,
            initialize_setting_persuasion_demand_disposition,
            initialize_setting_detection_timer_setting,
            initialize_setting_death_drop_weapon_chance,
            initialize_setting_speech_craft_base,
            initialize_setting_speech_craft_mult,
            initialize_setting_bribe_base,
            initialize_setting_bribe_mult,
            initialize_setting_demand_base,
            initialize_setting_demand_mult,
            initialize_setting_persuasion_shape,
            initialize_setting_persuasion_min_dispostion,
            initialize_setting_persuasion_max_disposition,
            initialize_setting_persuasion_base_value_shape,
            initialize_setting_persuasion_base_value_min_dispostion,
            initialize_setting_persuasion_base_value_max_disposition,
            initialize_setting_persuasion_accuracy_min_dispostion,
            initialize_setting_persuasion_accuracy_max_disposition,
            initialize_setting_persuasion_accuracy_min_select,
            initialize_setting_persuasion_accuracy_max_select,
            initialize_setting_persuasion_base_value_min_select,
            initialize_setting_persuasion_base_value_max_select,
            initialize_setting_persuasion_min_select,
            initialize_setting_persuasion_max_select,
            initialize_setting_persuasion_bribe_scale,
            initialize_setting_persuasion_bribe_refuse,
            initialize_setting_persuasion_bribe_crime,
            initialize_setting_persuasion_demand_scale,
            initialize_setting_persuasion_demand_refuse,
            initialize_setting_persuasion_max_input,
            initialize_setting_persuasion_min_input,
            initialize_setting_persuasion_min_percent_circle,
            initialize_setting_repair_min,
            initialize_setting_repair_max,
            initialize_setting_repair_scavenge_mult,
            initialize_setting_repair_skill_base,
            initialize_setting_repair_skill_max,
            initialize_setting_item_repair_cost_mult,
            initialize_setting_recharge_gold_mult,
            initialize_setting_potion_mort_pestle_mult,
            initialize_setting_potion_t1_mag_mult,
            initialize_setting_potion_t1_ret_mag_mult,
            initialize_setting_potion_t1_ret_dur_mult,
            initialize_setting_potion_t1_cal_mag_mult,
            initialize_setting_potion_t1_cal_dur_mult,
            initialize_setting_potion_t1_ale_mag_mult,
            initialize_setting_potion_t1_ale_dur_mult,
            initialize_setting_potion_t2_ret_dur_mult,
            initialize_setting_potion_t2_cal_dur_mult,
            initialize_setting_potion_t2_ale_dur_mult,
            initialize_setting_potion_t3_ret_mag_mult,
            initialize_setting_potion_t3_cal_mag_mult,
            initialize_setting_potion_t3_ale_mag_mult,
            initialize_setting_potion_gold_value_mult,
            initialize_setting_detection_night_eye_bonus,
            initialize_setting_torch_evaluation_timer,
            initialize_setting_enchantment_points_mult,
            initialize_setting_enchantment_effect_points_mult,
            initialize_setting_pc_start_spell_skill_level,
            initialize_setting_buoyancy_stone,
            initialize_setting_buoyancy_soda_can,
            initialize_setting_buoyancy_bottle,
            initialize_setting_buoyancy_cloth,
            initialize_setting_buoyancy_dirt,
            initialize_setting_buoyancy_glass,
            initialize_setting_buoyancy_grass,
            initialize_setting_buoyancy_metal,
            initialize_setting_buoyancy_organic,
            initialize_setting_buoyancy_skin,
            initialize_setting_buoyancy_water,
            initialize_setting_buoyancy_wood,
            initialize_setting_buoyancy_mult_body,
            initialize_setting_buoyancy_mult_extremity,
            initialize_setting_submerged_max_speed,
            initialize_setting_submerged_lod_distance,
            initialize_setting_submerged_max_water_distance,
            initialize_setting_submerged_linear_damping_h,
            initialize_setting_submerged_linear_damping_v,
            initialize_setting_submerged_angular_damping,
            initialize_setting_splash_sound_heavy,
            initialize_setting_splash_sound_medium,
            initialize_setting_splash_sound_light,
            initialize_setting_splash_sound_timer,
            initialize_setting_splash_sound_velocity_mult,
            initialize_setting_splash_sound_out_mult,
            initialize_setting_splash_particles,
            initialize_setting_splash_scale1,
            initialize_setting_splash_scale2,
            initialize_setting_splash_scale3,
            initialize_setting_grab_max_weight_walking,
            initialize_setting_grab_max_weight_running,
            initialize_setting_hostile_actor_interior_distance,
            initialize_setting_hostile_actor_exterior_distance,
            initialize_setting_difficulty_min_value,
            initialize_setting_difficulty_max_value,
            initialize_setting_difficulty_default_value,
            initialize_setting_difficulty_damage_multiplier,
            initialize_setting_clothing_jewelry_base,
            initialize_setting_clothing_jewelry_scale,
            initialize_setting_clothing_base,
            initialize_setting_clothing_class_scale,
            initialize_setting_clothing_armor_scale,
            initialize_setting_clothing_armor_base,
            initialize_setting_map_marker_reveal_distance,
            initialize_setting_map_marker_visible_distance,
            initialize_setting_low_level_npc_base_health_mult,
            initialize_setting_low_level_npc_max_level,
            initialize_setting_npc_base_per_level_health_mult,
            initialize_setting_npc_attribute_health_mult,
            initialize_setting_player_health_heartbeat_slow,
            initialize_setting_player_health_heartbeat_fast,
            initialize_setting_pain_delay,
            initialize_setting_rumble_pain_time,
            initialize_setting_rumble_pain_strength,
            initialize_setting_rumble_struck_time,
            initialize_setting_rumble_struck_strength,
            initialize_setting_rumble_block_time,
            initialize_setting_rumble_block_strength,
            initialize_setting_rumble_hit_blocked_time,
            initialize_setting_rumble_hit_blocked_strength,
            initialize_setting_rumble_hit_time,
            initialize_setting_rumble_hit_strength,
            initialize_setting_rumble_shake_radius_mult,
            initialize_setting_rumble_shake_time_mult,
            initialize_setting_class_acrobat,
            initialize_setting_class_agent,
            initialize_setting_class_assassin,
            initialize_setting_class_pilgrim,
            initialize_setting_class_knight,
            initialize_setting_class_healer,
            initialize_setting_class_mage,
            initialize_setting_class_bard,
            initialize_setting_player_custom_class,
            initialize_setting_class_priest,
            initialize_setting_class_warrior,
            initialize_setting_class_barbarian,
            initialize_setting_class_crusader,
            initialize_setting_class_scout,
            initialize_setting_class_archer,
            initialize_setting_class_rogue,
            initialize_setting_class_thief,
            initialize_setting_class_monk,
            initialize_setting_class_sorcerer,
            initialize_setting_class_battlemage,
            initialize_setting_class_witchhunter,
            initialize_setting_class_spellsword,
            initialize_setting_class_nightblade,
            initialize_setting_class_charactergen_class,
            initialize_setting_essential_death_time,
            initialize_setting_essential_health_percent_re_gain,
            initialize_setting_number_actors_go_through_load_door_in_combat,
            initialize_setting_max_armor_rating,
            initialize_setting_player_max_resistance,
            initialize_setting_player_drop_distance,
            initialize_setting_activate_pick_length,
            initialize_setting_object_hit_weapon_reach,
            initialize_setting_object_hit_h2_h_reach,
            initialize_setting_object_hit_one_hand_reach,
            initialize_setting_object_hit_two_hand_reach,
            initialize_setting_remove_excess_dead_time,
            initialize_setting_remove_excess_dead_count,
            initialize_setting_remove_excess_dead_total_actor_count,
            initialize_setting_remove_excess_complex_dead_time,
            initialize_setting_remove_excess_dead_complex_count,
            initialize_setting_remove_excess_dead_complex_total_actor_count,
            initialize_setting_actor_anim_z_adjust,
            initialize_setting_death_sound_max_distance,
            initialize_setting_merchant_respawn_day1,
            initialize_setting_merchant_respawn_day2,
            initialize_setting_explosion_force_knockdown_minimum,
            initialize_setting_explosion_force_clutter_up_bias,
            initialize_setting_explosion_force_mult_linear,
            initialize_setting_explosion_force_mult_angular,
            initialize_setting_explosion_los_buffer,
            initialize_setting_explosion_image_space_swap_power,
            initialize_setting_explosion_splash_particles,
            initialize_setting_explosion_splash_radius,
            initialize_setting_explosion_max_impulse,
            initialize_setting_explosion_los_buffer_distance,
            initialize_setting_explosion_water_radius_ratio,
            initialize_setting_explosion_source_ref_mult,
            initialize_setting_num_explosion_decal_cd_point,
            initialize_setting_gameplay_impulse_scale,
            initialize_setting_gameplay_impulse_mult_trap,
            initialize_setting_gameplay_impulse_mult_biped,
            initialize_setting_gameplay_impulse_mult_prop,
            initialize_setting_gameplay_impulse_mult_clutter,
            initialize_setting_gameplay_impulse_min_mass,
            initialize_setting_gameplay_impulse_mult_debris_large,
            initialize_setting_explosion_shudder_power_min,
            initialize_setting_explosion_shudder_duration_x,
            initialize_setting_explosion_shudder_duration_y,
            initialize_setting_explosion_shudder_intensity_x,
            initialize_setting_explosion_shudder_intensity_y,
            initialize_setting_explosion_shudder_frequency_x,
            initialize_setting_explosion_shudder_frequency_y,
            initialize_setting_radiation_reevaluation_rate,
            initialize_setting_radiation_accumulation_rate,
            initialize_setting_radiation_decay_rate,
            initialize_setting_swim_radiation_damage_mult,
            initialize_setting_wade_radiation_damage_mult,
            initialize_setting_xp_reward_kill_opponent,
            initialize_setting_xp_reward_pick_lock,
            initialize_setting_xp_reward_hack_computer,
            initialize_setting_xp_reward_discover_map_marker,
            initialize_setting_xp_reward_discover_secret_area,
            initialize_setting_dialogue_disposition_friend_value,
            initialize_setting_z_key_spring_damping,
            initialize_setting_z_key_spring_elasticity,
            initialize_setting_z_key_object_damping,
            initialize_setting_z_key_max_force,
            initialize_setting_z_key_max_force_scale_high,
            initialize_setting_z_key_max_force_scale_low,
            initialize_setting_z_key_max_force_weight_high,
            initialize_setting_z_key_max_force_weight_low,
            initialize_setting_z_key_max_contact_mass_ratio,
            initialize_setting_z_key_max_contact_distance,
            initialize_setting_z_key_complex_helper_min_distance,
            initialize_setting_z_key_complex_helper_scale,
            initialize_setting_z_key_complex_helper_weight_max,
            initialize_setting_z_key_complex_helper_weight_min,
            initialize_setting_comment_on_player_actions_timer,
            initialize_setting_say_once_per_day_info_timer,
            initialize_setting_comment_on_player_knocking_things,
            initialize_setting_ragdoll_data_default,
            initialize_setting_camera_shake_time,
            initialize_setting_camera_shake_fade_time,
            initialize_setting_camera_shake_mult_min,
            initialize_setting_camera_shake_dist_min,
            initialize_setting_camera_shake_dist_fade_start,
            initialize_setting_camera_shake_dist_fade_delta,
            initialize_setting_camera_shake_explosion_dist_mult,
            initialize_setting_lock_skill_base,
            initialize_setting_vats_smart_camera_check_step_distance,
            initialize_setting_vats_smart_camera_check_step_count,
            initialize_setting_vats_smart_camera_check_height,
            initialize_setting_player_detect_actor_value,
            initialize_setting_move_one_crippled_leg_speed_mult,
            initialize_setting_move_two_crippled_legs_speed_mult,
            initialize_setting_skill_use_exp,
            initialize_setting_skill_use_factor,
            initialize_setting_impact_shader_max_distance,
            initialize_setting_impact_shader_min_magnitude,
            initialize_setting_impact_shader_max_magnitude,
            initialize_setting_healing_rate_sleeping_base,
            initialize_setting_healing_rate_sleeping_mult,
            initialize_setting_max_character_level,
            initialize_setting_xp_base,
            initialize_setting_xp_bump_base,
            initialize_setting_level_up_skill_points_base,
            initialize_setting_level_up_skill_points_interval,
            initialize_setting_diff_mult_hp_to_pcve,
            initialize_setting_diff_mult_hp_to_pce,
            initialize_setting_diff_mult_hp_to_pcn,
            initialize_setting_diff_mult_hp_to_pch,
            initialize_setting_diff_mult_hp_to_pcvh,
            initialize_setting_diff_mult_hp_by_pcve,
            initialize_setting_diff_mult_hp_by_pce,
            initialize_setting_diff_mult_hp_by_pcn,
            initialize_setting_diff_mult_hp_by_pch,
            initialize_setting_diff_mult_hp_by_pcvh,
            initialize_setting_diff_mult_xpve,
            initialize_setting_diff_mult_xpe,
            initialize_setting_diff_mult_xpn,
            initialize_setting_diff_mult_xph,
            initialize_setting_diff_mult_xpvh,
            initialize_setting_speech_auto_success_threshold,
            initialize_setting_speech_challenge_multiplier,
            initialize_setting_speech_challenge_disposition_multiplier,
            initialize_setting_speech_challenge_speech_base,
            initialize_setting_speech_challenge_disposition_base,
        ];
        for initialize in initializers {
            initialize();
        }
        let found = lookup_registered_setting(FIRST_BLOCK_SETTINGS[0].name().unwrap());
        assert_eq!(found, Some(FIRST_BLOCK_SETTINGS[0]));
        let found = lookup_registered_setting(SECOND_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(SECOND_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRD_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRD_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FOURTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FOURTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(SIXTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(SIXTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(SEVENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(SEVENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(EIGHTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(EIGHTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(NINTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(NINTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(ELEVENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(ELEVENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWELFTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWELFTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FOURTEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FOURTEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(SIXTEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(SIXTEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(SEVENTEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(SEVENTEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(EIGHTEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(EIGHTEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(NINETEENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(NINETEENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTIETH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTIETH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_FIRST_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_FIRST_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_SECOND_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_SECOND_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_THIRD_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_THIRD_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_FOURTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_FOURTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_FIFTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_FIFTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_SIXTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_SIXTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_SEVENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_SEVENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_EIGHTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_EIGHTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(TWENTY_NINTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(TWENTY_NINTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTIETH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTIETH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_FIRST_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_FIRST_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_SECOND_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_SECOND_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_THIRD_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_THIRD_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_FOURTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_FOURTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_FIFTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_FIFTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_SIXTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_SIXTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_SEVENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_SEVENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_EIGHTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_EIGHTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(THIRTY_NINTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(THIRTY_NINTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTIETH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTIETH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_FIRST_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_FIRST_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_SECOND_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_SECOND_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_THIRD_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_THIRD_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_FOURTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_FOURTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_FIFTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_FIFTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_SIXTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_SIXTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_SEVENTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_SEVENTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_EIGHTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_EIGHTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FORTY_NINTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FORTY_NINTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTIETH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTIETH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTY_FIRST_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTY_FIRST_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTY_SECOND_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTY_SECOND_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTY_THIRD_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTY_THIRD_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTY_FOURTH_BLOCK_SETTINGS[24].name().unwrap());
        assert_eq!(found, Some(FIFTY_FOURTH_BLOCK_SETTINGS[24]));
        let found = lookup_registered_setting(FIFTY_FIFTH_BLOCK_SETTINGS[9].name().unwrap());
        assert_eq!(found, Some(FIFTY_FIFTH_BLOCK_SETTINGS[9]));
        with_setting_collection(|collection| {
            assert_eq!(collection.registered_count(), 1360);
        });
        run_setting_exit_cleanups();
        with_setting_collection(|collection| {
            assert_eq!(collection.registered_count(), 0);
        });
    }

    #[test]
    fn register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&MAGIC_EFFECT_ITEM_FOR));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(MAGIC_EFFECT_ITEM_FOR.name().unwrap());
        assert_eq!(found.map(|s| s.default_string()), Some(Some("for")));
    }

    #[test]
    fn duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&MAGIC_EFFECT_ITEM_ON));
        collection.register(Some(&MAGIC_EFFECT_ITEM_ON));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn nameless_setting_is_not_registered() {
        static NAMELESS: GameSetting = GameSetting::without_name(0);
        let mut collection = SettingCollection::new();
        collection.register(Some(&NAMELESS));
        assert_eq!(collection.registered_count(), 0);
    }

    #[test]
    fn numeric_value_readings() {
        assert_eq!(MAGIC_MAX_SUMMONED_CREATURE_TYPES.value_as_i32(), 10);
        assert_eq!(MAGIC_BALL_OPTIMAL_DISTANCE.value_as_f32(), 1000.0);
        assert_eq!(LOCK_LEVEL_MAX_VERY_HARD.value_as_i32(), 100);
    }

    #[test]
    fn shared_default_string_settings() {
        // 2 件の設定が同じ既定文字列を共有する (原典でも同一ポインタ)。
        assert_eq!(MAGIC_CAST_ONCE.default_string(), Some("(unused)"));
        assert_eq!(MAGIC_CAST_WHEN_USED.default_string(), Some("(unused)"));
    }

    #[test]
    fn slice2_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&KARMIC_TITLE_GOOD01));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(KARMIC_TITLE_GOOD01.name().unwrap());
        assert_eq!(found.map(|s| s.default_string()), Some(Some("Vault Guardian")));
    }

    #[test]
    fn slice2_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&KARMIC_TITLE_GOOD02));
        collection.register(Some(&KARMIC_TITLE_GOOD02));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice2_numeric_value_readings() {
        assert_eq!(ALIGN_GOOD_MIN_KARMA.value_as_f32(), 250.0);
        assert_eq!(ALIGN_VERY_EVIL_MAX_KARMA.value_as_f32(), -750.0);
        assert_eq!(CONFIDENCE_AVERAGE.value_as_f32(), 1.0);
    }

    #[test]
    fn slice2_shared_default_string_settings() {
        // 2 件の設定が同じ既定文字列を共有する (原典でも同一ポインタ)。
        assert_eq!(KARMIC_TITLE_GOOD20.default_string(), Some("Last, Best Hope of Humanity"));
        assert_eq!(KARMIC_TITLE_GOOD21.default_string(), Some("Last, Best Hope of Humanity"));
    }

    #[test]
    fn slice2_string_default_is_byte_exact() {
        assert_eq!(KARMIC_TITLE_GOOD07.default_string(), Some("Ranger of the Wastes"));
        assert_eq!(KARMIC_TITLE_GOOD07.name(), Some("sKarmicTitleGood07"));
    }

    #[test]
    fn slice3_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&MONTH_JANUARY));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(MONTH_JANUARY.name().unwrap());
        assert_eq!(found.map(|s| s.default_string()), Some(Some("January")));
    }

    #[test]
    fn slice3_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&MONTH_FEBRUARY));
        collection.register(Some(&MONTH_FEBRUARY));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice3_numeric_value_readings() {
        assert_eq!(SPRAY_DECALS_DISTANCE.value_as_f32(), 64.0);
        assert_eq!(SPRAY_DECALS_GRAVITY.value_as_f32(), 128.0);
        assert_eq!(HACK_LEVEL_MULT.value_as_f32(), 0.25);
    }

    #[test]
    fn slice3_backslash_path_default_is_byte_exact() {
        assert_eq!(HAND_TO_HAND_ICON.default_string(), Some("Icons\\Weapons\\HandToHand.dds"));
        assert_eq!(HAND_TO_HAND_ICON.name(), Some("sHandToHandIcon"));
    }

    #[test]
    fn slice3_string_default_is_byte_exact() {
        assert_eq!(HOLIDAY_SOUTH_WINDS_PRAYER.default_string(), Some("South Wind's Prayer"));
        assert_eq!(TERMINAL_SERVER_TEXT10.default_string(), Some("-Server 10-."));
    }

    #[test]
    fn slice4_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&FURNITURE_MARKER15_DELTA_X));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(FURNITURE_MARKER15_DELTA_X.name().unwrap());
        assert_eq!(found.map(|s| s.value_as_f32()), Some(0.0));
    }

    #[test]
    fn slice4_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&FURNITURE_MARKER15_DELTA_Y));
        collection.register(Some(&FURNITURE_MARKER15_DELTA_Y));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice4_numeric_value_readings() {
        assert_eq!(FURNITURE_MARKER20_DELTA_Z.value_as_f32(), 0.0);
        assert_eq!(FURNITURE_MARKER30_DELTA_X.value_as_i32(), 0);
        assert_eq!(FURNITURE_MARKER40_DELTA_Z.value_as_f32(), 0.0);
    }

    #[test]
    fn slice4_name_is_byte_exact() {
        assert_eq!(FURNITURE_MARKER40_DELTA_Z.name(), Some("fFurnitureMarker40DeltaZ"));
        assert_eq!(FURNITURE_MARKER01_HEADING_DELTA.name(), Some("fFurnitureMarker01HeadingDelta"));
    }

    #[test]
    fn slice4_heading_delta_value_readings() {
        assert_eq!(FURNITURE_MARKER01_HEADING_DELTA.value_as_f32(), 0.0);
        assert_eq!(FURNITURE_MARKER22_HEADING_DELTA.value_as_f32(), 0.0);
        assert_eq!(FURNITURE_MARKER22_HEADING_DELTA.name(), Some("fFurnitureMarker22HeadingDelta"));
    }

    #[test]
    fn slice5_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&FURNITURE_MARKER23_HEADING_DELTA));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(FURNITURE_MARKER23_HEADING_DELTA.name().unwrap());
        assert_eq!(found.map(|s| s.value_as_f32()), Some(0.0));
    }

    #[test]
    fn slice5_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&FURNITURE_MARKER24_HEADING_DELTA));
        collection.register(Some(&FURNITURE_MARKER24_HEADING_DELTA));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice5_numeric_value_readings() {
        assert_eq!(ARMOR_WEIGHT_CUIRASS.value_as_i32(), 30);
        assert_eq!(HOURS_TO_RESPAWN_CELL.value_as_i32(), 72);
        assert_eq!(VATS_CAMERA_DOLLY_TIME.value_as_f32(), 1.0);
        assert_eq!(SNEAK_MAX_DISTANCE.value_as_f32(), 1500.0);
        assert_eq!(SNEAK_BASE_VALUE.value_as_f32(), -25.0);
    }

    #[test]
    fn slice5_name_is_byte_exact() {
        assert_eq!(SNEAK_MAX_DISTANCE.name(), Some("fSneakMaxDistance"));
        assert_eq!(DEFAULT_CELL_NAME.name(), Some("sDefaultCellName"));
    }

    #[test]
    fn slice5_string_default_readings() {
        assert_eq!(ARMOR_WEIGHT_LIGHT.default_string(), Some("Light"));
        assert_eq!(DEFAULT_CELL_NAME.default_string(), Some("Wilderness"));
        assert_eq!(
            NOVICE_SKILL_LEVEL_TEXT.default_string(),
            Some("You have a basic understanding of this skill.")
        );
    }

    #[test]
    fn slice6_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&SNEAK_BOOT_WEIGHT_BASE));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(SNEAK_BOOT_WEIGHT_BASE.name().unwrap());
        assert_eq!(found.map(|s| s.value_as_f32()), Some(14.0));
    }

    #[test]
    fn slice6_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&SNEAK_BOOT_WEIGHT_MULT));
        collection.register(Some(&SNEAK_BOOT_WEIGHT_MULT));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice6_numeric_value_readings() {
        assert_eq!(SNEAK_BOOT_WEIGHT_BASE.value_as_f32(), 14.0);
        assert_eq!(SNEAK_SKILL_MULT.value_as_f32(), 0.5);
        assert_eq!(SNEAK_SIZE_BASE.value_as_f32(), 20.0);
        assert_eq!(DETECTION_VIEW_CONE.value_as_f32(), 190.0);
        assert_eq!(ACTOR_ALERT_SOUND_TIMER.value_as_f32(), 5.0);
        assert_eq!(SOUND_LEVEL_SILENT.value_as_i32(), 0);
    }

    #[test]
    fn slice6_name_is_byte_exact() {
        assert_eq!(DETECTION_VIEW_CONE.name(), Some("fDetectionViewCone"));
        assert_eq!(SOUND_LEVEL_SILENT.name(), Some("iSoundLevelSilent"));
    }

    #[test]
    fn slice7_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&INTERIOR_CELL_BUFFER_GENERAL));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(INTERIOR_CELL_BUFFER_GENERAL.name().unwrap());
        assert_eq!(found.map(|s| s.value_as_i32()), Some(3));
    }

    #[test]
    fn slice7_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&ENV_REDUCE_COLOR_WEATHER));
        collection.register(Some(&ENV_REDUCE_COLOR_WEATHER));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice7_numeric_value_readings() {
        assert_eq!(INTERIOR_CELL_BUFFER_GENERAL.value_as_i32(), 3);
        assert_eq!(ENTITY_BATCH_REMOVE_RATE_HAVOK.value_as_i32(), 100);
        assert_eq!(SIZE_W_DISPLAY.value_as_i32(), 640);
        assert_eq!(SIZE_H_DISPLAY.value_as_i32(), 480);
        assert_eq!(LAST_HDR_SETTING.value_as_i32(), -1);
        assert_eq!(MAX_DECALS_PER_FRAME_DISPLAY.value_as_i32(), 10);
    }

    #[test]
    fn slice7_string_default_is_byte_exact() {
        // 共有既定文字列は "string." の後に空白が 2 つ入る (実測)。
        assert_eq!(
            FAILURE_MESSAGE_LANGUAGE.default_string(),
            Some("No Default string.  Must be loaded from INIFile")
        );
        assert_eq!(
            SYS_UTIL_RETRY_LANGUAGE.default_string(),
            Some("No Default string.  Must be loaded from INIFile")
        );
        assert_eq!(LOCAL_MASTER_PATH_GENERAL.default_string(), Some("Data\\"));
        assert_eq!(D3_D_DEVICE_DISPLAY.default_string(), Some(""));
        assert_eq!(LANGUAGE_GENERAL.default_string(), Some("ENGLISH"));
        assert_eq!(LANGUAGE_GENERAL.name(), Some("sLanguage:General"));
    }

    #[test]
    fn slice7_family_census_and_registration_counts() {
        assert_eq!(VALUE_SETTINGS_SLICE7.len(), 100);
        let mut counts = [0usize; 3];
        for (family, _) in VALUE_SETTINGS_SLICE7 {
            counts[family.index()] += 1;
        }
        assert_eq!(counts, [82, 11, 7]);
        // 系統ごとに登録すると、系統別の登録数と一致する (名前は全体で一意)。
        let mut collections = [
            SettingCollection::new(),
            SettingCollection::new(),
            SettingCollection::new(),
        ];
        for (family, setting) in VALUE_SETTINGS_SLICE7 {
            collections[family.index()].register(Some(setting));
        }
        assert_eq!(collections[0].registered_count(), 82);
        assert_eq!(collections[1].registered_count(), 11);
        assert_eq!(collections[2].registered_count(), 7);
        let found = collections[2].lookup(HIT_SPOT_HIT.name().unwrap());
        assert_eq!(found.map(|s| s.default_string()), Some(Some("Bip01 Spine2")));
    }

    #[test]
    fn slice8_register_and_lookup_round_trip() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&L_UPPER_ARM_HIT));
        assert_eq!(collection.registered_count(), 1);
        let found = collection.lookup(L_UPPER_ARM_HIT.name().unwrap());
        assert_eq!(found.map(|s| s.default_string()), Some(Some("0.2, 0.5")));
    }

    #[test]
    fn slice8_duplicate_registration_records_diagnostic() {
        let mut collection = SettingCollection::new();
        collection.register(Some(&HEAD_QUADHIT));
        collection.register(Some(&HEAD_QUADHIT));
        assert_eq!(collection.registered_count(), 1);
        assert_eq!(collection.diagnostics().len(), 1);
    }

    #[test]
    fn slice8_string_defaults_are_byte_exact() {
        assert_eq!(L_UPPER_ARM_HIT.default_string(), Some("0.2, 0.5"));
        assert_eq!(SPINE2_HIT.default_string(), Some("0.5, 0.7"));
        assert_eq!(HEAD_HIT.default_string(), Some("0.4, 0.6"));
        assert_eq!(HIT_SPOT_QUADHIT.default_string(), Some("Bip01 Head"));
        assert_eq!(HEAD_QUADHIT.default_string(), Some("0.3, 0.9"));
        // 実測どおり "1.0f" と f 付きで入っている既定値がある。
        assert_eq!(R_HAND_DEFAULT.default_string(), Some("1.0f, 1.0"));
        assert_eq!(PONY_TAIL_DEFAULT.default_string(), Some("1.0, 1.0"));
        assert_eq!(PONY_TAIL_DEFAULT.name(), Some("sPonyTail:DEFAULT"));
    }

    #[test]
    fn slice8_family_census_completes_value_settings() {
        assert_eq!(VALUE_SETTINGS_SLICE8.len(), 39);
        assert!(VALUE_SETTINGS_SLICE8
            .iter()
            .all(|(family, _)| *family == ValueSettingFamily::C));
        let mut collection = SettingCollection::new();
        for (_, setting) in VALUE_SETTINGS_SLICE8 {
            collection.register(Some(setting));
        }
        assert_eq!(collection.registered_count(), 39);
        // スライス 7 と合わせて値コンストラクタ設定は 139 件全件、
        // 系統別は A 82 / B 11 / C 46。
        let mut counts = [0usize; 3];
        for (family, _) in VALUE_SETTINGS_SLICE7.iter().chain(VALUE_SETTINGS_SLICE8) {
            counts[family.index()] += 1;
        }
        assert_eq!(counts, [82, 11, 46]);
    }

    #[test]
    fn gbprime_message_handler_lifecycle() {
        assert_eq!(MESSAGE_HANDLER_OBJECT.flag(), 1);
        initialize_message_handler_object();
        let current = current_message_handler().expect("handler must be current");
        assert!(std::ptr::eq(current, &MESSAGE_HANDLER_OBJECT));
        assert_eq!(current.flag(), 1);
        run_message_handler_exit_cleanups();
        assert!(current_message_handler().is_none());
    }

    #[test]
    fn slice10_step0_family_duplicate_diagnostic_uses_list_wording() {
        // 系統コレクションの重複診断は "list" の文面 (実測)。
        let mut family = SettingCollection::new_family();
        family.register(Some(&ENV_REDUCE_COLOR_WEATHER));
        family.register(Some(&ENV_REDUCE_COLOR_WEATHER));
        assert_eq!(family.registered_count(), 1);
        assert_eq!(family.diagnostics().len(), 1);
        assert_eq!(
            family.diagnostics()[0],
            "DEFAULT: Setting key 'sEnvReduceColor:Weather' already used in list.\nSetting keys must be unique.\n"
        );
        // 単一コレクションの文面は "map" のまま (実測)。
        let mut collection = SettingCollection::new();
        collection.register(Some(&ENV_REDUCE_COLOR_WEATHER));
        collection.register(Some(&ENV_REDUCE_COLOR_WEATHER));
        assert_eq!(collection.diagnostics().len(), 1);
        assert_eq!(
            collection.diagnostics()[0],
            "DEFAULT: Setting key 'sEnvReduceColor:Weather' already used in map.\nSetting keys must be unique.\n"
        );
    }

    #[test]
    fn slice10_array_register_construction_and_cleanup() {
        initialize_tes_model_array();
        initialize_script_array();
        assert_eq!(tes_model_array_constructed_count(), 20);
        assert_eq!(script_array_constructed_count(), 2);
        {
            let models = TES_MODEL_ARRAY.lock().unwrap();
            assert!(models.iter().all(|element| element.text().is_empty()));
        }
        {
            let scripts = SCRIPT_ARRAY.lock().unwrap();
            assert!(scripts.iter().all(|element| element.flag() == 0x11));
            assert!(scripts.iter().all(|element| element.floats() == [0.0; 3]));
        }
        run_startup_array_exit_cleanups();
        assert_eq!(tes_model_array_constructed_count(), 0);
        assert_eq!(script_array_constructed_count(), 0);
    }
    #[test]
    fn bespoke1_computed_default_formula() {
        assert_eq!(exterior_cell_buffer_default(0), 1);
        assert_eq!(exterior_cell_buffer_default(5), 36);
        assert_eq!(exterior_cell_buffer_default(1), 4);
        assert_eq!(exterior_cell_buffer_default(3), 16);
        assert_eq!(exterior_cell_buffer_default(-1), 0);
        // 32 ビット符号付きのラップアラウンド (原典の加算・乗算)。
        assert_eq!(
            exterior_cell_buffer_default(i32::MAX),
            i32::MAX.wrapping_add(2).wrapping_mul(i32::MAX).wrapping_add(1)
        );
    }

    #[test]
    fn bespoke1_registration_reads_live_cell() {
        // 原典の初期化順序ではセルはまだ 0: 登録される既定値は 1。
        write_grids_to_load_value(0);
        initialize_value_setting_exterior_cell_buffer_general();
        let setting = exterior_cell_buffer_general_setting().expect("setting must be built");
        assert_eq!(setting.name(), Some("uExterior Cell Buffer:General"));
        assert_eq!(setting.value_as_i32(), 1);
        let found = lookup_value_setting(ValueSettingFamily::A, setting.name().unwrap());
        assert_eq!(found.map(|s| s.value_as_i32()), Some(1));
        run_value_setting_exit_cleanups();
        assert!(lookup_value_setting(ValueSettingFamily::A, setting.name().unwrap()).is_none());
        // セルが 5 に変わっていれば同じ計算で 36 が登録される。
        write_grids_to_load_value(5);
        initialize_value_setting_exterior_cell_buffer_general();
        let setting = exterior_cell_buffer_general_setting().expect("setting must be built");
        assert_eq!(setting.value_as_i32(), 36);
        run_value_setting_exit_cleanups();
        write_grids_to_load_value(0);
    }

    #[test]
    fn bespoke2_flag_store_from_query() {
        assert!(run_startup_capability_query());
        initialize_startup_capability_flag();
        assert_eq!(startup_capability_flag(), 1);
    }

    #[test]
    fn bespoke3_descriptor_static_data() {
        let table = perk_entry_point_descriptors();
        assert_eq!(table.len(), 37);
        let names: Vec<&str> = table.iter().map(|d| d.name()).collect();
        assert_eq!(
            names,
            [
                "Calculate Weapon Damage",
                "Calculate My Critical Hit Chance",
                "Calculate My Critical Hit Damage",
                "Calculate Weapon Attack AP Cost",
                "Calculate Mine Explode Chance",
                "Adjust Range Penalty",
                "Adjust Limb Damage",
                "Calculate Weapon Range",
                "Calculate To Hit Chance",
                "Adjust Experience Points",
                "Adjust Gained Skill Points",
                "Adjust Book Skill Points",
                "Modify Recovered Health",
                "Calculate Inventory AP Cost",
                "Get Disposition",
                "Get Should Attack",
                "Get Should Assist",
                "Calculate Buy Price",
                "Get Bad Karma",
                "Get Good Karma",
                "Ignore Locked Terminal",
                "Add Leveled List On Death",
                "Get Max Carry Weight",
                "Modify Addiction Chance",
                "Modify Addiction Duration",
                "Modify Positive Chem Duration",
                "Adjust Drinking Radiation",
                "Activate",
                "Mysterious Stranger",
                "Has Paralyzing Palm",
                "Hacking Science Bonus",
                "Ignore Running During Detection",
                "Ignore Broken Lock",
                "Has Concentrated Fire",
                "Calculate Gun Spread",
                "Player Kill AP Reward",
                "Modify Enemy Critical Hit Chance",
            ]
        );
        assert_eq!(table[21].unknown_word(), 1);
        assert_eq!(table[27].unknown_word(), 2);
        assert!(table
            .iter()
            .enumerate()
            .all(|(i, d)| i == 21 || i == 27 || d.unknown_word() == 0));
    }

    #[test]
    fn bespoke3_parameter_wiring_after_init() {
        initialize_perk_entry_point_descriptors();
        let table = perk_entry_point_descriptors();
        for (descriptor, expected) in table
            .iter()
            .zip(PERK_ENTRY_POINT_PARAMETER_WIRING.iter())
        {
            let actual = descriptor.parameters().expect("parameters must be wired");
            assert!(std::ptr::eq(actual, *expected));
        }
        // 代表件の内容確認 (件数と名前配列)。
        assert_eq!(table[0].parameters().unwrap().count(), 3);
        assert_eq!(
            table[0].parameters().unwrap().names(),
            ["Perk Owner", "Weapon", "Target"]
        );
        assert_eq!(table[9].parameters().unwrap().names(), ["Perk Owner"]);
        assert_eq!(
            table[6].parameters().unwrap().names(),
            ["Perk Owner", "Attacker", "Attacker Weapon"]
        );
        assert_eq!(
            table[16].parameters().unwrap().names(),
            ["Perk Owner", "Attacker", "Attackee"]
        );
        // アイテム系の 2 リストは別実体で内容が等しい。
        let first = table[17].parameters().unwrap();
        let second = table[4].parameters().unwrap();
        assert!(!std::ptr::eq(first, second));
        assert_eq!(first.names(), second.names());
        assert_eq!(first.names(), ["Perk Owner", "Item"]);
    }

}
