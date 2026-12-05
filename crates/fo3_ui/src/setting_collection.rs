//! INI / ゲーム設定オブジェクトの登録簿 (設定コレクション)。
//!
//! 原典では、名前と既定値を持つ設定オブジェクトが静的オブジェクトとして
//! 並び、起動時の初期化関数がそれぞれを単一の設定コレクションへ登録する。
//! 本モジュールはその登録機構と、アドレス順で最初の 200 件の初期化関数
//! (25 件ずつ 8 ブロック) を再現する。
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

/// ポインタ同一性でキーを引く名前マップ。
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
        }
    }

    /// 設定の登録。
    ///
    /// 設定が null、または名前が null なら何もしない。名前が登録済みなら
    /// 診断文を記録して登録は行わない。無ければ名前マップへ挿入する。
    pub fn register(&mut self, setting: Option<&'static GameSetting>) {
        if let Some(setting) = setting {
            if let Some(name) = setting.name() {
                if self.map.find(name).is_some() {
                    self.diagnostics
                        .push(DUPLICATE_KEY_MESSAGE_FORMAT.replace("%s", name));
                } else {
                    self.map.set(name, setting);
                }
            }
        }
    }

    /// 設定の登録解除。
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

/// コレクションの単一インスタンス。
static SETTING_COLLECTION: Mutex<Option<SettingCollection>> = Mutex::new(None);

/// 終了時クリーンアップの登録表 (原典の atexit 登録を表す)。
static SETTING_EXIT_CLEANUPS: Mutex<Vec<&'static GameSetting>> = Mutex::new(Vec::new());

/// 単一インスタンスの遅延生成。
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
/// を行う。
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

/// 1 件の静的設定に対する初期化関数の本体 (各初期化関数の共通要素):
/// ensure → 登録 → 終了時クリーンアップ登録、の順で行う。
fn initialize_setting(setting: &'static GameSetting) {
    ensure_setting_collection();
    with_setting_collection(|collection| collection.register(Some(setting)));
    register_setting_exit_cleanup(setting);
}

// ---------------------------------------------------------------------------
// 静的設定オブジェクト (アドレス順、1 番目の 25 件)。
// 値と名前は Fallout3.exe の静的データ実測値。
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
