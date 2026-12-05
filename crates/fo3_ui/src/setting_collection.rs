//! INI / ゲーム設定オブジェクトの登録簿 (設定コレクション)。
//!
//! 原典では、名前と既定値を持つ設定オブジェクトが静的オブジェクトとして
//! 並び、起動時の初期化関数がそれぞれを単一の設定コレクションへ登録する。
//! 本モジュールはその登録機構と、アドレス順で最初の 522 件の初期化関数
//! (25 件ずつ 20 ブロック + 最終 22 件) を再現する。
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

    /// 設定の登録。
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
