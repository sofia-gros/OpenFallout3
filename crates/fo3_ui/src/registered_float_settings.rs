//! 登録型 INI 浮動小数点設定オブジェクト群 (原典 f004_0 の静的初期化子群)。
//!
//! 原典では、名前文字列と既定の float 値を持つ設定オブジェクトが `.data` に
//! 静的オブジェクトとして並び、起動時の初期化関数がそれぞれを対応する
//! レジストリへ自己登録する。本モジュールはその 422 件を再現する下書きである
//! (S2-GEN-F004-PREP 生成、未コンパイル)。
//!
//! 構造 (実測、Fallout3.exe MD5 cca1519163124089e768cfe336c416a5):
//! - 設定オブジェクトは 12 バイト: +0x00 vtable / +0x04 float 値 / +0x08 名前ポインタ。
//! - 初期化子は `fld [値]; push 名前; mov ecx, オブジェクト; call コンストラクタ`
//!   の後 `atexit(デストラクタ thunk)` を登録する (422 件全件バイト検証済み)。
//! - コンストラクタは 4 種あり、本体は vtable と登録先レジストリだけが違う:
//!   RegisteredBase (393 件) / ListenerBase (13 件) / BlendSetting (9 件) /
//!   NativeSetting (7 件)。各レジストリは 0x114 バイトのコレクションオブジェクトで、
//!   遅延生成され、vtable の +4 スロット (Register/Add) で自己登録する。
//! - これは F3BLK-CA の SettingCollection とは別の機構である (コンストラクタ・
//!   コレクション・vtable が全て異なる)。混同しないこと。

use std::sync::Mutex;

/// 設定オブジェクトの登録先レジストリ種別 (原典コンストラクタの vtable で区別)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatSettingRegistryKind {
    /// 393 件。単一の FormRegistry 系レジストリへ Register する。
    RegisteredBase,
    /// 13 件。Listener 系レジストリへ Add する。
    ListenerBase,
    /// 9 件。ブレンド設定コレクションへ Add する。
    BlendSetting,
    /// 7 件。ネイティブ設定マネージャへ Register する。
    NativeSetting,
}

/// 名前と既定 float 値を持つ登録型設定オブジェクト (原典レイアウト +0x04 値 / +0x08 名前)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegisteredFloatSetting {
    value_bits: u32,
    name: &'static str,
    registry: FloatSettingRegistryKind,
}

impl RegisteredFloatSetting {
    /// 静的オブジェクトとしての構築 (値の生ビットと完全な名前文字列 "キー:節")。
    pub const fn new(value_bits: u32, name: &'static str, registry: FloatSettingRegistryKind) -> Self {
        Self { value_bits, name, registry }
    }

    /// 値スロットの生ビット。
    pub fn value_bits(&self) -> u32 { self.value_bits }

    /// 既定値を float として読む。
    pub fn default_value(&self) -> f32 { f32::from_bits(self.value_bits) }

    /// 完全な名前文字列 ("キー:節"。節を持たない 4 件はキーのみ)。
    pub fn name(&self) -> &'static str { self.name }

    /// 登録先レジストリ種別。
    pub fn registry(&self) -> FloatSettingRegistryKind { self.registry }
}

/// 1 つのレジストリ (原典では 0x114 バイトのコレクションオブジェクト)。
#[derive(Default)]
pub struct FloatSettingRegistry {
    settings: Vec<&'static RegisteredFloatSetting>,
}

impl FloatSettingRegistry {
    /// コレクションへの自己登録 (原典 vtable +4 スロット)。
    pub fn register(&mut self, setting: &'static RegisteredFloatSetting) {
        self.settings.push(setting);
    }

    /// 終了時クリーンアップ (原典 atexit デストラクタ thunk に対応)。
    pub fn remove(&mut self, setting: &'static RegisteredFloatSetting) {
        self.settings.retain(|s| !std::ptr::eq(*s, setting));
    }

    /// 名前で引く。
    pub fn lookup(&self, name: &str) -> Option<&'static RegisteredFloatSetting> {
        self.settings.iter().copied().find(|s| s.name == name)
    }

    /// 登録済み件数。
    pub fn registered_count(&self) -> usize { self.settings.len() }

    /// 登録順の一覧。
    pub fn settings(&self) -> &[&'static RegisteredFloatSetting] { &self.settings }
}

macro_rules! float_setting_registry {
    ($static_name:ident, $ensure_name:ident, $with_name:ident) => {
        static $static_name: Mutex<Option<FloatSettingRegistry>> = Mutex::new(None);

        /// レジストリを遅延生成して返す (原典のシングルトン遅延生成に対応)。
        pub fn $ensure_name() {
            let mut guard = $static_name.lock().expect("float setting registry lock");
            if guard.is_none() { *guard = Some(FloatSettingRegistry::default()); }
        }

        fn $with_name<R>(body: impl FnOnce(&mut FloatSettingRegistry) -> R) -> R {
            $ensure_name();
            let mut guard = $static_name.lock().expect("float setting registry lock");
            body(guard.as_mut().expect("float setting registry initialized"))
        }
    };
}

float_setting_registry!(REGISTERED_BASE_REGISTRY, ensure_registered_base_registry, with_registered_base_registry);
float_setting_registry!(LISTENER_BASE_REGISTRY, ensure_listener_base_registry, with_listener_base_registry);
float_setting_registry!(BLEND_SETTING_REGISTRY, ensure_blend_setting_registry, with_blend_setting_registry);
float_setting_registry!(NATIVE_SETTING_REGISTRY, ensure_native_setting_registry, with_native_setting_registry);

/// 設定をその種別のレジストリへ登録する (各初期化子が呼ぶ共通経路)。
fn register_float_setting(setting: &'static RegisteredFloatSetting) {
    match setting.registry {
        FloatSettingRegistryKind::RegisteredBase => with_registered_base_registry(|r| r.register(setting)),
        FloatSettingRegistryKind::ListenerBase => with_listener_base_registry(|r| r.register(setting)),
        FloatSettingRegistryKind::BlendSetting => with_blend_setting_registry(|r| r.register(setting)),
        FloatSettingRegistryKind::NativeSetting => with_native_setting_registry(|r| r.register(setting)),
    }
}

/// 全レジストリの終了時クリーンアップ (原典では各オブジェクトの atexit thunk)。
pub fn run_float_setting_exit_cleanups() {
    for setting in ALL_FLOAT_SETTINGS {
        match setting.registry {
            FloatSettingRegistryKind::RegisteredBase => with_registered_base_registry(|r| r.remove(setting)),
            FloatSettingRegistryKind::ListenerBase => with_listener_base_registry(|r| r.remove(setting)),
            FloatSettingRegistryKind::BlendSetting => with_blend_setting_registry(|r| r.remove(setting)),
            FloatSettingRegistryKind::NativeSetting => with_native_setting_registry(|r| r.remove(setting)),
        }
    }
}

/// `fLODBoundRadiusMult:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cad4)。
pub static FLODBOUNDRADIUSMULT_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fLODBoundRadiusMult:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fLODFadeOutPercent:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106caac)。
pub static FLODFADEOUTPERCENT_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f666666, "fLODFadeOutPercent:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fMoveLimitMass:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106cc18)。
pub static FMOVELIMITMASS_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42be0000, "fMoveLimitMass:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxPickTime:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106cce8)。
pub static FMAXPICKTIME_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3b449ba6, "fMaxPickTime:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxPickTimeVATS:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106cd1c)。
pub static FMAXPICKTIMEVATS_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3cf5c28f, "fMaxPickTimeVATS:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxPickTimeDebug:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106cc70)。
pub static FMAXPICKTIMEDEBUG_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d75c28f, "fMaxPickTimeDebug:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxPickTimeDebugVATS:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106cc64)。
pub static FMAXPICKTIMEDEBUGVATS_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f19999a, "fMaxPickTimeDebugVATS:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fChaseDeltaMult:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106cbf4)。
pub static FCHASEDELTAMULT_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fChaseDeltaMult:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fDistanceMultiplier:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cc28)。
pub static FDISTANCEMULTIPLIER_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fDistanceMultiplier:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fFadeOutThreshold:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106ccac)。
pub static FFADEOUTTHRESHOLD_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fFadeOutThreshold:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fFadeInThreshold:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cbd0)。
pub static FFADEINTHRESHOLD_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f333333, "fFadeInThreshold:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fFadeInTime:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cc8c)。
pub static FFADEINTIME_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fFadeInTime:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fFadeOutTime:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cb48)。
pub static FFADEOUTTIME_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fFadeOutTime:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fLODFadeOutMultActors:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cd48)。
pub static FLODFADEOUTMULTACTORS_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40200000, "fLODFadeOutMultActors:LOD", FloatSettingRegistryKind::ListenerBase);

/// `fLODFadeOutMultItems:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cbdc)。
pub static FLODFADEOUTMULTITEMS_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fLODFadeOutMultItems:LOD", FloatSettingRegistryKind::ListenerBase);

/// `fLODFadeOutMultObjects:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0106cc34)。
pub static FLODFADEOUTMULTOBJECTS_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fLODFadeOutMultObjects:LOD", FloatSettingRegistryKind::ListenerBase);

/// `fAnimationDefaultBlend:General` の静的設定オブジェクト (原典オブジェクト VA 0x0106de3c)。
pub static FANIMATIONDEFAULTBLEND_GENERAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fAnimationDefaultBlend:General", FloatSettingRegistryKind::RegisteredBase);

/// `fDecalLifetime:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106df58)。
pub static FDECALLIFETIME_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fDecalLifetime:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fMsRefCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e240)。
pub static FMSREFCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3cac0831, "fMsRefCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsActorRefCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e0f4)。
pub static FMSACTORREFCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e7ae148, "fMsActorRefCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsActiveRefCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e1a8)。
pub static FMSACTIVEREFCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fMsActiveRefCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsAnimatedObjectsCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e034)。
pub static FMSANIMATEDOBJECTSCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fMsAnimatedObjectsCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsParticlesCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e0cc)。
pub static FMSPARTICLESCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3a83126f, "fMsParticlesCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsEmittersCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e078)。
pub static FMSEMITTERSCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c23d70a, "fMsEmittersCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsGeometryCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e2b0)。
pub static FMSGEOMETRYCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c23d70a, "fMsGeometryCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsTriangleCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e160)。
pub static FMSTRIANGLECOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x38d1b717, "fMsTriangleCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsWaterCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e2dc)。
pub static FMSWATERCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3dcccccd, "fMsWaterCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsLightExcessGeometry:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e0c0)。
pub static FMSLIGHTEXCESSGEOMETRY_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c23d70a, "fMsLightExcessGeometry:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsLightCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e098)。
pub static FMSLIGHTCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c23d70a, "fMsLightCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsDecalCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e28c)。
pub static FMSDECALCOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3a83126f, "fMsDecalCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMsHavokTriCount:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e1f8)。
pub static FMSHAVOKTRICOUNT_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3a83126f, "fMsHavokTriCount:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxMsUsagePerFrame:BudgetCaps` の静的設定オブジェクト (原典オブジェクト VA 0x0106e204)。
pub static FMAXMSUSAGEPERFRAME_BUDGETCAPS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41e00000, "fMaxMsUsagePerFrame:BudgetCaps", FloatSettingRegistryKind::RegisteredBase);

/// `fSD:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106e8b4)。
pub static FSD_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f7ae148, "fSD:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fSE:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106e8d8)。
pub static FSE_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fSE:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fOD:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106e8c0)。
pub static FOD_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f666666, "fOD:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fRF:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0106e908)。
pub static FRF_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x447a0000, "fRF:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fDialogueHeadPitchExaggeration:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0106ead0)。
pub static FDIALOGUEHEADPITCHEXAGGERATION_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fDialogueHeadPitchExaggeration:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fDialogueHeadRollExaggeration:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0106eadc)。
pub static FDIALOGUEHEADROLLEXAGGERATION_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fDialogueHeadRollExaggeration:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fDialogueHeadYawExaggeration:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0106eac4)。
pub static FDIALOGUEHEADYAWEXAGGERATION_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fDialogueHeadYawExaggeration:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadius:BlurShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106fb38)。
pub static FBLURRADIUS_BLURSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3cf5c28f, "fBlurRadius:BlurShader", FloatSettingRegistryKind::RegisteredBase);

/// `fAlphaAddInterior:BlurShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106fa18)。
pub static FALPHAADDINTERIOR_BLURSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fAlphaAddInterior:BlurShader", FloatSettingRegistryKind::RegisteredBase);

/// `fAlphaAddExterior:BlurShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106f718)。
pub static FALPHAADDEXTERIOR_BLURSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fAlphaAddExterior:BlurShader", FloatSettingRegistryKind::RegisteredBase);

/// `fSkyBrightness:BlurShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106fc58)。
pub static FSKYBRIGHTNESS_BLURSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fSkyBrightness:BlurShader", FloatSettingRegistryKind::RegisteredBase);

/// `fHitTexOffset:GethitShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106fc28)。
pub static FHITTEXOFFSET_GETHITSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ba3d70a, "fHitTexOffset:GethitShader", FloatSettingRegistryKind::RegisteredBase);

/// `fBlockedTexOffset:GethitShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106f874)。
pub static FBLOCKEDTEXOFFSET_GETHITSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3a83126f, "fBlockedTexOffset:GethitShader", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurAmmount:GethitShader` の静的設定オブジェクト (原典オブジェクト VA 0x0106f85c)。
pub static FBLURAMMOUNT_GETHITSHADER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fBlurAmmount:GethitShader", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadius:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106f9e4)。
pub static FBLURRADIUS_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40800000, "fBlurRadius:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fBrightClamp:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106f724)。
pub static FBRIGHTCLAMP_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3eb33333, "fBrightClamp:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fBrightScale:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106f754)。
pub static FBRIGHTSCALE_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fBrightScale:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fSkyBrightness:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106fad8)。
pub static FSKYBRIGHTNESS_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fSkyBrightness:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fSunlightDimmer:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106f9a8)。
pub static FSUNLIGHTDIMMER_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fa66666, "fSunlightDimmer:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fEyeAdaptSpeed:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106f784)。
pub static FEYEADAPTSPEED_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f333333, "fEyeAdaptSpeed:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeDimmer:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106fa90)。
pub static FTREEDIMMER_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fTreeDimmer:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassDimmer:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106fa30)。
pub static FGRASSDIMMER_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fa66666, "fGrassDimmer:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fTargetLUM:BlurShaderHDR` の静的設定オブジェクト (原典オブジェクト VA 0x0106f70c)。
pub static FTARGETLUM_BLURSHADERHDR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fTargetLUM:BlurShaderHDR", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadius:BlurShaderHDRInterior` の静的設定オブジェクト (原典オブジェクト VA 0x0106fc00)。
pub static FBLURRADIUS_BLURSHADERHDRINTERIOR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40e00000, "fBlurRadius:BlurShaderHDRInterior", FloatSettingRegistryKind::RegisteredBase);

/// `fBrightClamp:BlurShaderHDRInterior` の静的設定オブジェクト (原典オブジェクト VA 0x0106fbbc)。
pub static FBRIGHTCLAMP_BLURSHADERHDRINTERIOR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e666666, "fBrightClamp:BlurShaderHDRInterior", FloatSettingRegistryKind::RegisteredBase);

/// `fBrightScale:BlurShaderHDRInterior` の静的設定オブジェクト (原典オブジェクト VA 0x0106f9cc)。
pub static FBRIGHTSCALE_BLURSHADERHDRINTERIOR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40100000, "fBrightScale:BlurShaderHDRInterior", FloatSettingRegistryKind::RegisteredBase);

/// `fEyeAdaptSpeed:BlurShaderHDRInterior` の静的設定オブジェクト (原典オブジェクト VA 0x0106f730)。
pub static FEYEADAPTSPEED_BLURSHADERHDRINTERIOR: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fEyeAdaptSpeed:BlurShaderHDRInterior", FloatSettingRegistryKind::RegisteredBase);

/// `fLightLODDefaultStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f96c)。
pub static FLIGHTLODDEFAULTSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x447a0000, "fLightLODDefaultStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fLightLODStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fc4c)。
pub static FLIGHTLODSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x00000000, "fLightLODStartFade:Display", FloatSettingRegistryKind::ListenerBase);

/// `fLightLODRange:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fbcc)。
pub static FLIGHTLODRANGE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fLightLODRange:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fLightLODMinStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f7d0)。
pub static FLIGHTLODMINSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fLightLODMinStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fLightLODMaxStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fa0c)。
pub static FLIGHTLODMAXSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44960000, "fLightLODMaxStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fShadowLODDefaultStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f79c)。
pub static FSHADOWLODDEFAULTSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fShadowLODDefaultStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fShadowLODStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fa84)。
pub static FSHADOWLODSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x00000000, "fShadowLODStartFade:Display", FloatSettingRegistryKind::ListenerBase);

/// `fShadowLODRange:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f924)。
pub static FSHADOWLODRANGE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fShadowLODRange:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fShadowLODMinStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f7b8)。
pub static FSHADOWLODMINSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fShadowLODMinStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fShadowLODMaxStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f6dc)。
pub static FSHADOWLODMAXSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43960000, "fShadowLODMaxStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fSpecularLODDefaultStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f9b4)。
pub static FSPECULARLODDEFAULTSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fSpecularLODDefaultStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fSpecularLODStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fab4)。
pub static FSPECULARLODSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x00000000, "fSpecularLODStartFade:Display", FloatSettingRegistryKind::ListenerBase);

/// `fSpecularLODRange:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fb50)。
pub static FSPECULARLODRANGE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43960000, "fSpecularLODRange:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fSpecularLODMinStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f960)。
pub static FSPECULARLODMINSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fSpecularLODMinStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fSpecularLODMaxStartFade:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f6f4)。
pub static FSPECULARLODMAXSTARTFADE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44160000, "fSpecularLODMaxStartFade:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fEnvMapLOD1:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f898)。
pub static FENVMAPLOD1_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44bb8000, "fEnvMapLOD1:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fEnvMapLOD2:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f90c)。
pub static FENVMAPLOD2_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44e10000, "fEnvMapLOD2:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fEyeEnvMapLOD1:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f688)。
pub static FEYEENVMAPLOD1_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42340000, "fEyeEnvMapLOD1:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fEyeEnvMapLOD2:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f814)。
pub static FEYEENVMAPLOD2_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42820000, "fEyeEnvMapLOD2:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fDecalLOD0:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fcb4)。
pub static FDECALLOD0_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44480000, "fDecalLOD0:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fDecalLOD1:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f7f0)。
pub static FDECALLOD1_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x447a0000, "fDecalLOD1:Display", FloatSettingRegistryKind::ListenerBase);

/// `fDecalLOD2:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f948)。
pub static FDECALLOD2_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44bb8000, "fDecalLOD2:Display", FloatSettingRegistryKind::ListenerBase);

/// `fSkinnedDecalLOD0:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106faa4)。
pub static FSKINNEDDECALLOD0_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43960000, "fSkinnedDecalLOD0:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fSkinnedDecalLOD1:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f820)。
pub static FSKINNEDDECALLOD1_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fSkinnedDecalLOD1:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fSkinnedDecalLOD2:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106f868)。
pub static FSKINNEDDECALLOD2_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44480000, "fSkinnedDecalLOD2:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fLandLOFadeSeconds:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0106fafc)。
pub static FLANDLOFADESECONDS_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fLandLOFadeSeconds:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fInterfaceTintR:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0106fb14)。
pub static FINTERFACETINTR_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f21a36e, "fInterfaceTintR:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fInterfaceTintG:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0106fcd8)。
pub static FINTERFACETINTG_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f7bfb16, "fInterfaceTintG:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fInterfaceTintB:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0106f8f4)。
pub static FINTERFACETINTB_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f61e4f7, "fInterfaceTintB:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fSurfaceTileSize:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106fdfc)。
pub static FSURFACETILESIZE_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x45000000, "fSurfaceTileSize:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fTileTextureDivisor:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106ffa8)。
pub static FTILETEXTUREDIVISOR_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40980000, "fTileTextureDivisor:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fWadingWaterQuadSize:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106fe3c)。
pub static FWADINGWATERQUADSIZE_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x45000000, "fWadingWaterQuadSize:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fWadingWaterTextureRes:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106ff80)。
pub static FWADINGWATERTEXTURERES_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44000000, "fWadingWaterTextureRes:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fWaterGroupHeightRange:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106fd68)。
pub static FWATERGROUPHEIGHTRANGE_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fWaterGroupHeightRange:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fExteriorWaterReflectionThreshold:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106fda4)。
pub static FEXTERIORWATERREFLECTIONTHRESHOLD_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43960000, "fExteriorWaterReflectionThreshold:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fInteriorWaterReflectionThreshold:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106ff1c)。
pub static FINTERIORWATERREFLECTIONTHRESHOLD_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fInteriorWaterReflectionThreshold:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fNearWaterUnderwaterFreq:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106ff4c)。
pub static FNEARWATERUNDERWATERFREQ_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fNearWaterUnderwaterFreq:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fNearWaterUnderwaterVolume:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106ffb4)。
pub static FNEARWATERUNDERWATERVOLUME_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f666666, "fNearWaterUnderwaterVolume:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fNearWaterIndoorTolerance:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106febc)。
pub static FNEARWATERINDOORTOLERANCE_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44000000, "fNearWaterIndoorTolerance:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fNearWaterOutdoorTolerance:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106fe88)。
pub static FNEARWATEROUTDOORTOLERANCE_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44800000, "fNearWaterOutdoorTolerance:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fRefractionWaterPlaneBias:Water` の静的設定オブジェクト (原典オブジェクト VA 0x0106fef0)。
pub static FREFRACTIONWATERPLANEBIAS_WATER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fRefractionWaterPlaneBias:Water", FloatSettingRegistryKind::RegisteredBase);

/// `fWaveOffsetRange:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x01070594)。
pub static FWAVEOFFSETRANGE_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fe00000, "fWaveOffsetRange:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fFlickerMovement:bLightAttenuation` の静的設定オブジェクト (原典オブジェクト VA 0x01070714)。
pub static FFLICKERMOVEMENT_BLIGHTATTENUATION: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41000000, "fFlickerMovement:bLightAttenuation", FloatSettingRegistryKind::RegisteredBase);

/// `fLinearValue:bLightAttenuation` の静的設定オブジェクト (原典オブジェクト VA 0x010707c4)。
pub static FLINEARVALUE_BLIGHTATTENUATION: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fLinearValue:bLightAttenuation", FloatSettingRegistryKind::RegisteredBase);

/// `fQuadraticValue:bLightAttenuation` の静的設定オブジェクト (原典オブジェクト VA 0x0107077c)。
pub static FQUADRATICVALUE_BLIGHTATTENUATION: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41800000, "fQuadraticValue:bLightAttenuation", FloatSettingRegistryKind::RegisteredBase);

/// `fLandTextureTilingMult:Landscape` の静的設定オブジェクト (原典オブジェクト VA 0x0107140c)。
pub static FLANDTEXTURETILINGMULT_LANDSCAPE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fLandTextureTilingMult:Landscape", FloatSettingRegistryKind::RegisteredBase);

/// `fTexturePctThreshold:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x01071418)。
pub static FTEXTUREPCTTHRESHOLD_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fTexturePctThreshold:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassMinStartFadeDistance:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x010717d0)。
pub static FGRASSMINSTARTFADEDISTANCE_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43c80000, "fGrassMinStartFadeDistance:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassMaxStartFadeDistance:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x010717f8)。
pub static FGRASSMAXSTARTFADEDISTANCE_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x45dac000, "fGrassMaxStartFadeDistance:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassDefaultStartFadeDistance:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x010717ec)。
pub static FGRASSDEFAULTSTARTFADEDISTANCE_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x455ac000, "fGrassDefaultStartFadeDistance:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassFadeRange:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x010717c0)。
pub static FGRASSFADERANGE_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x447a0000, "fGrassFadeRange:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassStartFadeDistance:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x0107177c)。
pub static FGRASSSTARTFADEDISTANCE_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x00000000, "fGrassStartFadeDistance:Grass", FloatSettingRegistryKind::ListenerBase);

/// `fGrassWindMagnitudeMin:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x010717b4)。
pub static FGRASSWINDMAGNITUDEMIN_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fGrassWindMagnitudeMin:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fGrassWindMagnitudeMax:Grass` の静的設定オブジェクト (原典オブジェクト VA 0x0107182c)。
pub static FGRASSWINDMAGNITUDEMAX_GRASS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42fa0000, "fGrassWindMagnitudeMax:Grass", FloatSettingRegistryKind::RegisteredBase);

/// `fQuestScriptDelayTime:MAIN` の静的設定オブジェクト (原典オブジェクト VA 0x01071b84)。
pub static FQUESTSCRIPTDELAYTIME_MAIN: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fQuestScriptDelayTime:MAIN", FloatSettingRegistryKind::RegisteredBase);

/// `fCameraCasterFadeSittingRadius:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x01072748)。
pub static FCAMERACASTERFADESITTINGRADIUS_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42340000, "fCameraCasterFadeSittingRadius:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fLandFriction:Landscape` の静的設定オブジェクト (原典オブジェクト VA 0x0107278c)。
pub static FLANDFRICTION_LANDSCAPE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40200000, "fLandFriction:Landscape", FloatSettingRegistryKind::RegisteredBase);

/// `fMinSoundVel:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010727f4)。
pub static FMINSOUNDVEL_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fMinSoundVel:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fKnockDownTime:HIT` の静的設定オブジェクト (原典オブジェクト VA 0x01072c04)。
pub static FKNOCKDOWNTIME_HIT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fKnockDownTime:HIT", FloatSettingRegistryKind::BlendSetting);

/// `fMinVelGain:HIT` の静的設定オブジェクト (原典オブジェクト VA 0x01072b4c)。
pub static FMINVELGAIN_HIT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f733333, "fMinVelGain:HIT", FloatSettingRegistryKind::BlendSetting);

/// `fMinHeirGain:HIT` の静的設定オブジェクト (原典オブジェクト VA 0x01072db8)。
pub static FMINHEIRGAIN_HIT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fMinHeirGain:HIT", FloatSettingRegistryKind::BlendSetting);

/// `fHighTrans:DEFAULT` の静的設定オブジェクト (原典オブジェクト VA 0x01072d70)。
pub static FHIGHTRANS_DEFAULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d8f5c29, "fHighTrans:DEFAULT", FloatSettingRegistryKind::BlendSetting);

/// `fHighRot:DEFAULT` の静的設定オブジェクト (原典オブジェクト VA 0x01072d04)。
pub static FHIGHROT_DEFAULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ba3d70a, "fHighRot:DEFAULT", FloatSettingRegistryKind::BlendSetting);

/// `fLowTrans:DEFAULT` の静的設定オブジェクト (原典オブジェクト VA 0x01072dc4)。
pub static FLOWTRANS_DEFAULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f333333, "fLowTrans:DEFAULT", FloatSettingRegistryKind::BlendSetting);

/// `fLowRot:DEFAULT` の静的設定オブジェクト (原典オブジェクト VA 0x01072b98)。
pub static FLOWROT_DEFAULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fLowRot:DEFAULT", FloatSettingRegistryKind::BlendSetting);

/// `fPassOutTime:DEFAULT` の静的設定オブジェクト (原典オブジェクト VA 0x01072d64)。
pub static FPASSOUTTIME_DEFAULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fPassOutTime:DEFAULT", FloatSettingRegistryKind::BlendSetting);

/// `fPassOutForce:DEFAULT` の静的設定オブジェクト (原典オブジェクト VA 0x01072de8)。
pub static FPASSOUTFORCE_DEFAULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc1200000, "fPassOutForce:DEFAULT", FloatSettingRegistryKind::BlendSetting);

/// `fSunBaseSize:Weather` の静的設定オブジェクト (原典オブジェクト VA 0x0107312c)。
pub static FSUNBASESIZE_WEATHER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x437a0000, "fSunBaseSize:Weather", FloatSettingRegistryKind::RegisteredBase);

/// `fSunGlareSize:Weather` の静的設定オブジェクト (原典オブジェクト VA 0x01073108)。
pub static FSUNGLARESIZE_WEATHER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43af0000, "fSunGlareSize:Weather", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuBackgroundOpacity:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01073290)。
pub static FMENUBACKGROUNDOPACITY_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f4ccccd, "fMenuBackgroundOpacity:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fLodDistance:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x01073b34)。
pub static FLODDISTANCE_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fLodDistance:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fTalkingDistance:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x01073b40)。
pub static FTALKINGDISTANCE_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44fa0000, "fTalkingDistance:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeForceLLA:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x01073cec)。
pub static FTREEFORCELLA_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf800000, "fTreeForceLLA:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeForceCS:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x01073ca8)。
pub static FTREEFORCECS_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf800000, "fTreeForceCS:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeForceBranchDimming:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x01073d0c)。
pub static FTREEFORCEBRANCHDIMMING_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf800000, "fTreeForceBranchDimming:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeForceLeafDimming:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x01073cb8)。
pub static FTREEFORCELEAFDIMMING_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf800000, "fTreeForceLeafDimming:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeForceMinBudAngle:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x01073c44)。
pub static FTREEFORCEMINBUDANGLE_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf800000, "fTreeForceMinBudAngle:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeForceMaxBudAngle:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x01073c2c)。
pub static FTREEFORCEMAXBUDANGLE_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf800000, "fTreeForceMaxBudAngle:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fPOVSmootherAvoidNodeCost:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0107465c)。
pub static FPOVSMOOTHERAVOIDNODECOST_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40e00000, "fPOVSmootherAvoidNodeCost:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fObstacleUpdateDeltaWhenUnknown:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x010746b4)。
pub static FOBSTACLEUPDATEDELTAWHENUNKNOWN_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fObstacleUpdateDeltaWhenUnknown:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fFindClosestEdgesRadius:Pathing` の静的設定オブジェクト (原典オブジェクト VA 0x0107491c)。
pub static FFINDCLOSESTEDGESRADIUS_PATHING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44000000, "fFindClosestEdgesRadius:Pathing", FloatSettingRegistryKind::RegisteredBase);

/// `fSplitDistanceMult:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758a0)。
pub static FSPLITDISTANCEMULT_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f400000, "fSplitDistanceMult:TerrainManager", FloatSettingRegistryKind::ListenerBase);

/// `fMorphStartDistanceMult:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x01075908)。
pub static FMORPHSTARTDISTANCEMULT_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f333333, "fMorphStartDistanceMult:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fMorphEndDistanceMult:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x01075894)。
pub static FMORPHENDDISTANCEMULT_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f266666, "fMorphEndDistanceMult:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fBlockLoadDistance:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x0107592c)。
pub static FBLOCKLOADDISTANCE_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x47f42400, "fBlockLoadDistance:TerrainManager", FloatSettingRegistryKind::ListenerBase);

/// `fDefaultBlockLoadDistanceLow:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758c8)。
pub static FDEFAULTBLOCKLOADDISTANCELOW_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x47435000, "fDefaultBlockLoadDistanceLow:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fLowBlockLoadDistanceLow:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x01075888)。
pub static FLOWBLOCKLOADDISTANCELOW_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x46c35000, "fLowBlockLoadDistanceLow:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fHighBlockLoadDistanceLow:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758ac)。
pub static FHIGHBLOCKLOADDISTANCELOW_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x47927c00, "fHighBlockLoadDistanceLow:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fBlockLoadDistanceLow:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758e0)。
pub static FBLOCKLOADDISTANCELOW_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x00000000, "fBlockLoadDistanceLow:TerrainManager", FloatSettingRegistryKind::ListenerBase);

/// `fDefaultTreeLoadDistance:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x01075920)。
pub static FDEFAULTTREELOADDISTANCE_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x46c35000, "fDefaultTreeLoadDistance:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fLowTreeLoadDistance:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758ec)。
pub static FLOWTREELOADDISTANCE_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x461c4000, "fLowTreeLoadDistance:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fHighTreeLoadDistance:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758d4)。
pub static FHIGHTREELOADDISTANCE_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x471c4000, "fHighTreeLoadDistance:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fTreeLoadDistance:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x01075938)。
pub static FTREELOADDISTANCE_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x00000000, "fTreeLoadDistance:TerrainManager", FloatSettingRegistryKind::ListenerBase);

/// `fDetailTextureScale:TerrainManager` の静的設定オブジェクト (原典オブジェクト VA 0x010758b8)。
pub static FDETAILTEXTURESCALE_TERRAINMANAGER: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fDetailTextureScale:TerrainManager", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPackerBufferSize:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01075964)。
pub static FMENUPACKERBUFFERSIZE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41a00000, "fMenuPackerBufferSize:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPackerBufferOverflowZone:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01075954)。
pub static FMENUPACKERBUFFEROVERFLOWZONE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fMenuPackerBufferOverflowZone:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonMenuMouseXYMult:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01075cb8)。
pub static FXENONMENUMOUSEXYMULT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x399d4952, "fXenonMenuMouseXYMult:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonMenuStickSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01075bb0)。
pub static FXENONMENUSTICKSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43960000, "fXenonMenuStickSpeed:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonMenuDpadRepeatSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01075b44)。
pub static FXENONMENUDPADREPEATSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41c80000, "fXenonMenuDpadRepeatSpeed:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fActivatePickSphereRadius:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075bf8)。
pub static FACTIVATEPICKSPHERERADIUS_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41800000, "fActivatePickSphereRadius:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fKeyRepeatTime:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075bc8)。
pub static FKEYREPEATTIME_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fKeyRepeatTime:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fKeyRepeatInterval:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075c04)。
pub static FKEYREPEATINTERVAL_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42480000, "fKeyRepeatInterval:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPlayerLightAmbientRed:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075c5c)。
pub static FMENUPLAYERLIGHTAMBIENTRED_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fMenuPlayerLightAmbientRed:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPlayerLightAmbientGreen:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075bec)。
pub static FMENUPLAYERLIGHTAMBIENTGREEN_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fMenuPlayerLightAmbientGreen:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPlayerLightAmbientBlue:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075ba4)。
pub static FMENUPLAYERLIGHTAMBIENTBLUE_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fMenuPlayerLightAmbientBlue:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPlayerLightDiffuseRed:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075c9c)。
pub static FMENUPLAYERLIGHTDIFFUSERED_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f4ccccd, "fMenuPlayerLightDiffuseRed:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPlayerLightDiffuseGreen:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075c2c)。
pub static FMENUPLAYERLIGHTDIFFUSEGREEN_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f4ccccd, "fMenuPlayerLightDiffuseGreen:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuPlayerLightDiffuseBlue:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01075b5c)。
pub static FMENUPLAYERLIGHTDIFFUSEBLUE_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f4ccccd, "fMenuPlayerLightDiffuseBlue:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonMenuStickSpeedMaxMod:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01075b68)。
pub static FXENONMENUSTICKSPEEDMAXMOD_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fXenonMenuStickSpeedMaxMod:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fCreditsScrollSpeed:Menu` の静的設定オブジェクト (原典オブジェクト VA 0x0107611c)。
pub static FCREDITSSCROLLSPEED_MENU: RegisteredFloatSetting = RegisteredFloatSetting::new(0x425c0000, "fCreditsScrollSpeed:Menu", FloatSettingRegistryKind::RegisteredBase);

/// `fHackingMinSkillEasy:Hacking` の静的設定オブジェクト (原典オブジェクト VA 0x0107626c)。
pub static FHACKINGMINSKILLEASY_HACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41c80000, "fHackingMinSkillEasy:Hacking", FloatSettingRegistryKind::RegisteredBase);

/// `fHackingMinSkillAverage:Hacking` の静的設定オブジェクト (原典オブジェクト VA 0x01076280)。
pub static FHACKINGMINSKILLAVERAGE_HACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42480000, "fHackingMinSkillAverage:Hacking", FloatSettingRegistryKind::RegisteredBase);

/// `fHackingMinSkillHard:Hacking` の静的設定オブジェクト (原典オブジェクト VA 0x010761f0)。
pub static FHACKINGMINSKILLHARD_HACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42960000, "fHackingMinSkillHard:Hacking", FloatSettingRegistryKind::RegisteredBase);

/// `fHackingMinSkillVeryHard:Hacking` の静的設定オブジェクト (原典オブジェクト VA 0x01076250)。
pub static FHACKINGMINSKILLVERYHARD_HACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fHackingMinSkillVeryHard:Hacking", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonMenuStickSpeedPlayerRotMod:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01076384)。
pub static FXENONMENUSTICKSPEEDPLAYERROTMOD_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x453b8000, "fXenonMenuStickSpeedPlayerRotMod:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fHUDShakeMult:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01076330)。
pub static FHUDSHAKEMULT_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fHUDShakeMult:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fLoadingTextUpdateInterval:Loading` の静的設定オブジェクト (原典オブジェクト VA 0x01076a04)。
pub static FLOADINGTEXTUPDATEINTERVAL_LOADING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fLoadingTextUpdateInterval:Loading", FloatSettingRegistryKind::RegisteredBase);

/// `fLoadingBkgdUpdateInterval:Loading` の静的設定オブジェクト (原典オブジェクト VA 0x01076a7c)。
pub static FLOADINGBKGDUPDATEINTERVAL_LOADING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fLoadingBkgdUpdateInterval:Loading", FloatSettingRegistryKind::RegisteredBase);

/// `fMainMenuBkgdUpdateInterval:Loading` の静的設定オブジェクト (原典オブジェクト VA 0x01076a6c)。
pub static FMAINMENUBKGDUPDATEINTERVAL_LOADING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fMainMenuBkgdUpdateInterval:Loading", FloatSettingRegistryKind::RegisteredBase);

/// `fLoadingInitUpdateInterval:Loading` の静的設定オブジェクト (原典オブジェクト VA 0x01076a40)。
pub static FLOADINGINITUPDATEINTERVAL_LOADING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fLoadingInitUpdateInterval:Loading", FloatSettingRegistryKind::RegisteredBase);

/// `fRSMStartingZoom:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01076e60)。
pub static FRSMSTARTINGZOOM_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f333333, "fRSMStartingZoom:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fRSMFaceSliderDefaultMin:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01076e40)。
pub static FRSMFACESLIDERDEFAULTMIN_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc0a00000, "fRSMFaceSliderDefaultMin:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fRSMFaceSliderDefaultMax:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x01076e70)。
pub static FRSMFACESLIDERDEFAULTMAX_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fRSMFaceSliderDefaultMax:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fGammaMin:Display` の静的設定オブジェクト (原典オブジェクト VA 0x01077130)。
pub static FGAMMAMIN_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fb33333, "fGammaMin:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fGammaMax:Display` の静的設定オブジェクト (原典オブジェクト VA 0x01077108)。
pub static FGAMMAMAX_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f19999a, "fGammaMax:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fObjectLODMax:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x01077120)。
pub static FOBJECTLODMAX_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fObjectLODMax:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fObjectLODDefault:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x01077114)。
pub static FOBJECTLODDEFAULT_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fObjectLODDefault:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fItemLODMax:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x010771a0)。
pub static FITEMLODMAX_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fItemLODMax:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fItemLODDefault:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0107714c)。
pub static FITEMLODDEFAULT_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fItemLODDefault:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fActorLODMin:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x010770e4)。
pub static FACTORLODMIN_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fActorLODMin:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fActorLODMax:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x010770c8)。
pub static FACTORLODMAX_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fActorLODMax:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fActorLODDefault:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x010771b4)。
pub static FACTORLODDEFAULT_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40d00000, "fActorLODDefault:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgerySkinScale:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x010773c0)。
pub static FSURGERYSKINSCALE_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fSurgerySkinScale:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgerySkinZoom:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x010773ac)。
pub static FSURGERYSKINZOOM_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc2960000, "fSurgerySkinZoom:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgerySkinHPos:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x01077350)。
pub static FSURGERYSKINHPOS_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc0800000, "fSurgerySkinHPos:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgeryPlayerZoom:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x0107730c)。
pub static FSURGERYPLAYERZOOM_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41f00000, "fSurgeryPlayerZoom:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgeryPlayerDefaultHPos:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x0107736c)。
pub static FSURGERYPLAYERDEFAULTHPOS_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40300000, "fSurgeryPlayerDefaultHPos:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgeryPlayerDefaultVPos:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x01077338)。
pub static FSURGERYPLAYERDEFAULTVPOS_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc11e6666, "fSurgeryPlayerDefaultVPos:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fSurgeryPlayerDefaultScale:Surgery3D` の静的設定オブジェクト (原典オブジェクト VA 0x01077344)。
pub static FSURGERYPLAYERDEFAULTSCALE_SURGERY3D: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3db851ec, "fSurgeryPlayerDefaultScale:Surgery3D", FloatSettingRegistryKind::RegisteredBase);

/// `fHUDShudderDefaultFrequencyX:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077570)。
pub static FHUDSHUDDERDEFAULTFREQUENCYX_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fHUDShudderDefaultFrequencyX:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fHUDShudderDefaultFrequencyY:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077524)。
pub static FHUDSHUDDERDEFAULTFREQUENCYY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3cf5c28f, "fHUDShudderDefaultFrequencyY:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fHUDShudderDefaultDuration:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x0107758c)。
pub static FHUDSHUDDERDEFAULTDURATION_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fHUDShudderDefaultDuration:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fHUDShudderDefaultIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077598)。
pub static FHUDSHUDDERDEFAULTINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3dcccccd, "fHUDShudderDefaultIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadiusHUD:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x0107754c)。
pub static FBLURRADIUSHUD_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fBlurRadiusHUD:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurIntensityHUD:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077580)。
pub static FBLURINTENSITYHUD_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fBlurIntensityHUD:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadiusMenus:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x0107753c)。
pub static FBLURRADIUSMENUS_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fBlurRadiusMenus:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurIntensityMenus:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077564)。
pub static FBLURINTENSITYMENUS_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fBlurIntensityMenus:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fScanlineFrequencyPipboy:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x010775b8)。
pub static FSCANLINEFREQUENCYPIPBOY_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fScanlineFrequencyPipboy:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadiusPipboy:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x0107765c)。
pub static FBLURRADIUSPIPBOY_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fBlurRadiusPipboy:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fTabKnobMoveRate:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x010775cc)。
pub static FTABKNOBMOVERATE_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3bf5c28f, "fTabKnobMoveRate:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fTabKnobMinPosition:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x01077670)。
pub static FTABKNOBMINPOSITION_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf000000, "fTabKnobMinPosition:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fTabKnobMaxPosition:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x01077680)。
pub static FTABKNOBMAXPOSITION_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fTabKnobMaxPosition:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fScrollKnobIncrement:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x01077628)。
pub static FSCROLLKNOBINCREMENT_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbdcccccd, "fScrollKnobIncrement:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fScrollKnobRate:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x0107768c)。
pub static FSCROLLKNOBRATE_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ac49ba6, "fScrollKnobRate:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fLightEffectFadeDuration:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x010775fc)。
pub static FLIGHTEFFECTFADEDURATION_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44480000, "fLightEffectFadeDuration:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fLightEffectLightFadeDuration:Pipboy` の静的設定オブジェクト (原典オブジェクト VA 0x01077640)。
pub static FLIGHTEFFECTLIGHTFADEDURATION_PIPBOY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fLightEffectLightFadeDuration:Pipboy", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultBurstDuration:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010777a8)。
pub static FDEFAULTBURSTDURATION_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fDefaultBurstDuration:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultBurstIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077768)。
pub static FDEFAULTBURSTINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fDefaultBurstIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fMiniBurstDuration:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077780)。
pub static FMINIBURSTDURATION_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43160000, "fMiniBurstDuration:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fMiniBurstIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010776b0)。
pub static FMINIBURSTINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fMiniBurstIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultVertHoldDuration:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x0107780c)。
pub static FDEFAULTVERTHOLDDURATION_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fDefaultVertHoldDuration:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultVertHoldSpeed:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077728)。
pub static FDEFAULTVERTHOLDSPEED_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40b00000, "fDefaultVertHoldSpeed:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultShudderDuration:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077740)。
pub static FDEFAULTSHUDDERDURATION_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x437a0000, "fDefaultShudderDuration:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultShudderIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010776ec)。
pub static FDEFAULTSHUDDERINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fDefaultShudderIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultShudderFrequency:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010776e0)。
pub static FDEFAULTSHUDDERFREQUENCY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fDefaultShudderFrequency:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fPulseBrightenIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010776d4)。
pub static FPULSEBRIGHTENINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3dcccccd, "fPulseBrightenIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fPulseRadiusIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077750)。
pub static FPULSERADIUSINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ca3d70a, "fPulseRadiusIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fPulseRate:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077734)。
pub static FPULSERATE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3983126f, "fPulseRate:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fVertHoldChance:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010777d8)。
pub static FVERTHOLDCHANCE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fVertHoldChance:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fShudderChance:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077800)。
pub static FSHUDDERCHANCE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fShudderChance:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fScreenLightBurstModifier:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x0107775c)。
pub static FSCREENLIGHTBURSTMODIFIER_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fScreenLightBurstModifier:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fScreenLightVertHoldRate:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077714)。
pub static FSCREENLIGHTVERTHOLDRATE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fScreenLightVertHoldRate:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fScreenLightBaseIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010776c4)。
pub static FSCREENLIGHTBASEINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fScreenLightBaseIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fScreenLightRadius:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077834)。
pub static FSCREENLIGHTRADIUS_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42000000, "fScreenLightRadius:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultBlurRadius:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077774)。
pub static FDEFAULTBLURRADIUS_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fDefaultBlurRadius:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultBlurIntensity:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077798)。
pub static FDEFAULTBLURINTENSITY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fDefaultBlurIntensity:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultScanlineFrequency:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010777b4)。
pub static FDEFAULTSCANLINEFREQUENCY_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fDefaultScanlineFrequency:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDistortVerticalScale:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x01077840)。
pub static FDISTORTVERTICALSCALE_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fDistortVerticalScale:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fDistortDuration:InterfaceFX` の静的設定オブジェクト (原典オブジェクト VA 0x010777f0)。
pub static FDISTORTDURATION_INTERFACEFX: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fDistortDuration:InterfaceFX", FloatSettingRegistryKind::RegisteredBase);

/// `fRaceSexMenuDistortDuration:RenderedMenus` の静的設定オブジェクト (原典オブジェクト VA 0x010778c0)。
pub static FRACESEXMENUDISTORTDURATION_RENDEREDMENUS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42480000, "fRaceSexMenuDistortDuration:RenderedMenus", FloatSettingRegistryKind::RegisteredBase);

/// `fRaceSexMenuVPos:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x010778a4)。
pub static FRACESEXMENUVPOS_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ec28f5c, "fRaceSexMenuVPos:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fRaceSexMenuZoom:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x01077888)。
pub static FRACESEXMENUZOOM_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42b80000, "fRaceSexMenuZoom:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fRaceSexMenuScale:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x01077860)。
pub static FRACESEXMENUSCALE_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fRaceSexMenuScale:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fRenderedTerminalScanlineScale:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x01077978)。
pub static FRENDEREDTERMINALSCANLINESCALE_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43020000, "fRenderedTerminalScanlineScale:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fRenderedTerminalZoom:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x01077960)。
pub static FRENDEREDTERMINALZOOM_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41a00000, "fRenderedTerminalZoom:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fRenderedTerminalVPos:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x0107791c)。
pub static FRENDEREDTERMINALVPOS_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ec28f5c, "fRenderedTerminalVPos:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fRenderedTerminalFOV:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x010778f4)。
pub static FRENDEREDTERMINALFOV_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e19999a, "fRenderedTerminalFOV:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fScreenLightBaseIntensity:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x01077954)。
pub static FSCREENLIGHTBASEINTENSITY_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fScreenLightBaseIntensity:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fScreenLightRadius:RenderedTerminal` の静的設定オブジェクト (原典オブジェクト VA 0x01077948)。
pub static FSCREENLIGHTRADIUS_RENDEREDTERMINAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42000000, "fScreenLightRadius:RenderedTerminal", FloatSettingRegistryKind::RegisteredBase);

/// `fScanlineFrequency:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a6c)。
pub static FSCANLINEFREQUENCY_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42fa0000, "fScanlineFrequency:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurRadius:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a14)。
pub static FBLURRADIUS_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40800000, "fBlurRadius:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fBlurIntensity:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a08)。
pub static FBLURINTENSITY_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fBlurIntensity:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fDistortVerticalScale:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x010779e0)。
pub static FDISTORTVERTICALSCALE_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fDistortVerticalScale:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fDistortDuration:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x010779b8)。
pub static FDISTORTDURATION_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fDistortDuration:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fScanModeDuration:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a24)。
pub static FSCANMODEDURATION_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x437a0000, "fScanModeDuration:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fScanModeVerticalScale:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077aa4)。
pub static FSCANMODEVERTICALSCALE_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fScanModeVerticalScale:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fScanModeScanlineFrequency:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077994)。
pub static FSCANMODESCANLINEFREQUENCY_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43160000, "fScanModeScanlineFrequency:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fBurstDuration:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x010779d4)。
pub static FBURSTDURATION_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fBurstDuration:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fBurstIntensity:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a44)。
pub static FBURSTINTENSITY_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fBurstIntensity:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fPulseIntensity:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077ab4)。
pub static FPULSEINTENSITY_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fPulseIntensity:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fPulseRadius:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x010779c4)。
pub static FPULSERADIUS_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fPulseRadius:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fPulseRate:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077ac8)。
pub static FPULSERATE_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3a03126f, "fPulseRate:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fVATSTargetPulseRate:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a80)。
pub static FVATSTARGETPULSERATE_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ba3d70a, "fVATSTargetPulseRate:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fVATSColorR:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x010779ec)。
pub static FVATSCOLORR_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e83126f, "fVATSColorR:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fVATSColorG:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x01077a5c)。
pub static FVATSCOLORG_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f52b021, "fVATSColorG:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fVATSColorB:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x010779f8)。
pub static FVATSCOLORB_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f208312, "fVATSColorB:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fMainMenuMusicVolume:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010790d4)。
pub static FMAINMENUMUSICVOLUME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f19999a, "fMainMenuMusicVolume:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fASFadeInTime:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010790b8)。
pub static FASFADEINTIME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fASFadeInTime:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fASFadeOutTime:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079090)。
pub static FASFADEOUTTIME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fASFadeOutTime:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fRegionLoopFadeInTime:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010790a0)。
pub static FREGIONLOOPFADEINTIME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f19999a, "fRegionLoopFadeInTime:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fRadioStaticAtOuterRadiusPct:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079310)。
pub static FRADIOSTATICATOUTERRADIUSPCT_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3dcccccd, "fRadioStaticAtOuterRadiusPct:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fRadioDialogMute:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079330)。
pub static FRADIODIALOGMUTE_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fRadioDialogMute:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fCreatureRadioMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0107933c)。
pub static FCREATURERADIOMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43480000, "fCreatureRadioMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fCreatureRadioMax:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010793a4)。
pub static FCREATURERADIOMAX_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44fa0000, "fCreatureRadioMax:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fWoodMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010795e0)。
pub static FWOODMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40e00000, "fWoodMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fWoodLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079670)。
pub static FWOODLARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fWoodLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fStoneMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079660)。
pub static FSTONEMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fStoneMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fStoneLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079648)。
pub static FSTONELARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41f00000, "fStoneLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fEarthMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010795c8)。
pub static FEARTHMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fEarthMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fEarthLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079654)。
pub static FEARTHLARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41f00000, "fEarthLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fSkinMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079638)。
pub static FSKINMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fSkinMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fSkinLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010795d4)。
pub static FSKINLARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41f00000, "fSkinLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fChainMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010796b4)。
pub static FCHAINMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fChainMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fChainLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010796d0)。
pub static FCHAINLARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41f00000, "fChainLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fMetalMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010795a4)。
pub static FMETALMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41000000, "fMetalMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fMetalLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079580)。
pub static FMETALLARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41c80000, "fMetalLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fGlassMediumMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0107968c)。
pub static FGLASSMEDIUMMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41000000, "fGlassMediumMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fGlassLargeMassMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010795ec)。
pub static FGLASSLARGEMASSMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41c80000, "fGlassLargeMassMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fMediumWeaponWeightMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079680)。
pub static FMEDIUMWEAPONWEIGHTMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41000000, "fMediumWeaponWeightMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fLargeWeaponWeightMin:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0107969c)。
pub static FLARGEWEAPONWEIGHTMIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41c80000, "fLargeWeaponWeightMin:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fMediumWeaponSpeedMax:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079570)。
pub static FMEDIUMWEAPONSPEEDMAX_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f8ccccd, "fMediumWeaponSpeedMax:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fLargeWeaponSpeedMax:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079618)。
pub static FLARGEWEAPONSPEEDMAX_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f733333, "fLargeWeaponSpeedMax:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fCollisionSoundHeavyThreshold:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079598)。
pub static FCOLLISIONSOUNDHEAVYTHRESHOLD_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fCollisionSoundHeavyThreshold:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fPlayerFootVolume:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01079624)。
pub static FPLAYERFOOTVOLUME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f666666, "fPlayerFootVolume:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxFootstepDistance:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x010795b0)。
pub static FMAXFOOTSTEPDISTANCE_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44898000, "fMaxFootstepDistance:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fLocalTreeMipMapLODBias:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x0107a2ac)。
pub static FLOCALTREEMIPMAPLODBIAS_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbe800000, "fLocalTreeMipMapLODBias:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fLODTreeMipMapLODBias:SpeedTree` の静的設定オブジェクト (原典オブジェクト VA 0x0107a218)。
pub static FLODTREEMIPMAPLODBIAS_SPEEDTREE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbf400000, "fLODTreeMipMapLODBias:SpeedTree", FloatSettingRegistryKind::RegisteredBase);

/// `fLODLandDropAmount:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0107a440)。
pub static FLODLANDDROPAMOUNT_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43660000, "fLODLandDropAmount:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fMenuBGBlurRadius:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107a45c)。
pub static FMENUBGBLURRADIUS_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c23d70a, "fMenuBGBlurRadius:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fScopeScissorAmount:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0107a150)。
pub static FSCOPESCISSORAMOUNT_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fScopeScissorAmount:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fUpgradeTexturesDistance:General` の静的設定オブジェクト (原典オブジェクト VA 0x0107a2f8)。
pub static FUPGRADETEXTURESDISTANCE_GENERAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44bb8000, "fUpgradeTexturesDistance:General", FloatSettingRegistryKind::RegisteredBase);

/// `fDegradeTexturesDistance:General` の静的設定オブジェクト (原典オブジェクト VA 0x0107a248)。
pub static FDEGRADETEXTURESDISTANCE_GENERAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x451c4000, "fDegradeTexturesDistance:General", FloatSettingRegistryKind::RegisteredBase);

/// `fHitVectorDelay:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0107ad44)。
pub static FHITVECTORDELAY_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ecccccd, "fHitVectorDelay:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fJumpAnimDelay:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0107ad2c)。
pub static FJUMPANIMDELAY_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f400000, "fJumpAnimDelay:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fUpdateDelaySecondsMax:HeadTracking` の静的設定オブジェクト (原典オブジェクト VA 0x0107adf0)。
pub static FUPDATEDELAYSECONDSMAX_HEADTRACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fUpdateDelaySecondsMax:HeadTracking", FloatSettingRegistryKind::RegisteredBase);

/// `fUpdateDelayNewTargetSecondsMin:HeadTracking` の静的設定オブジェクト (原典オブジェクト VA 0x0107ad0c)。
pub static FUPDATEDELAYNEWTARGETSECONDSMIN_HEADTRACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40c00000, "fUpdateDelayNewTargetSecondsMin:HeadTracking", FloatSettingRegistryKind::RegisteredBase);

/// `fUpdateDelayNewTargetSecondsMax:HeadTracking` の静的設定オブジェクト (原典オブジェクト VA 0x0107ad6c)。
pub static FUPDATEDELAYNEWTARGETSECONDSMAX_HEADTRACKING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fUpdateDelayNewTargetSecondsMax:HeadTracking", FloatSettingRegistryKind::RegisteredBase);

/// `fHardLandingDamageThreshold:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x0107acf8)。
pub static FHARDLANDINGDAMAGETHRESHOLD_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fHardLandingDamageThreshold:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fHealthBarWidth:GamePlay` の静的設定オブジェクト (原典オブジェクト VA 0x0107b598)。
pub static FHEALTHBARWIDTH_GAMEPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42200000, "fHealthBarWidth:GamePlay", FloatSettingRegistryKind::RegisteredBase);

/// `fHealthBarHeight:GamePlay` の静的設定オブジェクト (原典オブジェクト VA 0x0107b584)。
pub static FHEALTHBARHEIGHT_GAMEPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40800000, "fHealthBarHeight:GamePlay", FloatSettingRegistryKind::RegisteredBase);

/// `fHealthBarEmittanceTime:GamePlay` の静的設定オブジェクト (原典オブジェクト VA 0x0107b62c)。
pub static FHEALTHBAREMITTANCETIME_GAMEPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fHealthBarEmittanceTime:GamePlay", FloatSettingRegistryKind::RegisteredBase);

/// `fHealthBarEmittanceFadeTime:GamePlay` の静的設定オブジェクト (原典オブジェクト VA 0x0107b578)。
pub static FHEALTHBAREMITTANCEFADETIME_GAMEPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fHealthBarEmittanceFadeTime:GamePlay", FloatSettingRegistryKind::RegisteredBase);

/// `fINIDetectDoorsForPathingTime:Pathing` の静的設定オブジェクト (原典オブジェクト VA 0x0107b608)。
pub static FINIDETECTDOORSFORPATHINGTIME_PATHING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fINIDetectDoorsForPathingTime:Pathing", FloatSettingRegistryKind::RegisteredBase);

/// `fAimUpDegrees:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0107b788)。
pub static FAIMUPDEGREES_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42b40000, "fAimUpDegrees:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fAimDownDegrees:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0107b794)。
pub static FAIMDOWNDEGREES_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42b40000, "fAimDownDegrees:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fAimChaseLookingMult:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0107b770)。
pub static FAIMCHASELOOKINGMULT_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fAimChaseLookingMult:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fCameraCasterSize:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x0107bbb8)。
pub static FCAMERACASTERSIZE_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41200000, "fCameraCasterSize:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fAnalogMaxRunZonePercent:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bafc)。
pub static FANALOGMAXRUNZONEPERCENT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f733333, "fAnalogMaxRunZonePercent:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fAnalogRunZonePercent:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bce8)。
pub static FANALOGRUNZONEPERCENT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f4ccccd, "fAnalogRunZonePercent:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fMinAnalogWalkSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bb30)。
pub static FMINANALOGWALKSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3dcccccd, "fMinAnalogWalkSpeed:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxAnalogWalkSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bdd8)。
pub static FMAXANALOGWALKSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fe66666, "fMaxAnalogWalkSpeed:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fMinAnalogRunSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bc3c)。
pub static FMINANALOGRUNSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f333333, "fMinAnalogRunSpeed:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fMouseSensitivity:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bcdc)。
pub static FMOUSESENSITIVITY_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3b03126f, "fMouseSensitivity:Controls", FloatSettingRegistryKind::NativeSetting);

/// `fJoystickLookUDMult:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bd60)。
pub static FJOYSTICKLOOKUDMULT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ca3d70a, "fJoystickLookUDMult:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fJoystickLookLRMult:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bae0)。
pub static FJOYSTICKLOOKLRMULT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ca3d70a, "fJoystickLookLRMult:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fPC360ControllerMouseXMult` の静的設定オブジェクト (原典オブジェクト VA 0x0107bc18)。
pub static FPC360CONTROLLERMOUSEXMULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44c80000, "fPC360ControllerMouseXMult", FloatSettingRegistryKind::RegisteredBase);

/// `fPC360ControllerMouseYMult` の静的設定オブジェクト (原典オブジェクト VA 0x0107bac4)。
pub static FPC360CONTROLLERMOUSEYMULT: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc4c80000, "fPC360ControllerMouseYMult", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgFocus:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bde4)。
pub static FDLGFOCUS_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x404ccccd, "fDlgFocus:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgLookDegStart:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bbd0)。
pub static FDLGLOOKDEGSTART_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41500000, "fDlgLookDegStart:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgLookDegStop:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bb84)。
pub static FDLGLOOKDEGSTOP_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fDlgLookDegStop:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgHeadingDegStart:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bd88)。
pub static FDLGHEADINGDEGSTART_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41500000, "fDlgHeadingDegStart:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgHeadingDegStop:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bb48)。
pub static FDLGHEADINGDEGSTOP_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fDlgHeadingDegStop:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgLookAdj:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bb54)。
pub static FDLGLOOKADJ_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc0a00000, "fDlgLookAdj:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fDlgLookMult:Interface` の静的設定オブジェクト (原典オブジェクト VA 0x0107bbdc)。
pub static FDLGLOOKMULT_INTERFACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fDlgLookMult:Interface", FloatSettingRegistryKind::RegisteredBase);

/// `fIronSightsZoomDefault:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0107bbf4)。
pub static FIRONSIGHTSZOOMDEFAULT_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42480000, "fIronSightsZoomDefault:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fZoom3rdPersonSnapDist:General` の静的設定オブジェクト (原典オブジェクト VA 0x0107bcf4)。
pub static FZOOM3RDPERSONSNAPDIST_GENERAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42480000, "fZoom3rdPersonSnapDist:General", FloatSettingRegistryKind::RegisteredBase);

/// `fForwardBias:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bdf4)。
pub static FFORWARDBIAS_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fd9999a, "fForwardBias:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonMinLookSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bab8)。
pub static FXENONMINLOOKSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fXenonMinLookSpeed:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fXenonHorizLookSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bbac)。
pub static FXENONHORIZLOOKSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44bb8000, "fXenonHorizLookSpeed:Controls", FloatSettingRegistryKind::NativeSetting);

/// `fXenonVertLookSpeed:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bb3c)。
pub static FXENONVERTLOOKSPEED_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44960000, "fXenonVertLookSpeed:Controls", FloatSettingRegistryKind::NativeSetting);

/// `fPlayerCharacterTurnMult:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x0107bbe8)。
pub static FPLAYERCHARACTERTURNMULT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ca3d70a, "fPlayerCharacterTurnMult:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fHiPerfPCTargetLOSTimer:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0108ca40)。
pub static FHIPERFPCTARGETLOSTIMER_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fHiPerfPCTargetLOSTimer:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fLowPerfPCTargetLOSTimer:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0108ca8c)。
pub static FLOWPERFPCTARGETLOSTIMER_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fLowPerfPCTargetLOSTimer:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fHiPerfNPCTargetLOSTimer:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0108ca2c)。
pub static FHIPERFNPCTARGETLOSTIMER_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fHiPerfNPCTargetLOSTimer:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fLowPerfCombatantVoiceDistance` の静的設定オブジェクト (原典オブジェクト VA 0x0108cc28)。
pub static FLOWPERFCOMBATANTVOICEDISTANCE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x447a0000, "fLowPerfCombatantVoiceDistance", FloatSettingRegistryKind::RegisteredBase);

/// `fDebugCombatTextSize:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0108cc08)。
pub static FDEBUGCOMBATTEXTSIZE_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fDebugCombatTextSize:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fDebugCombatProjectileLOSTime:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0108cbc4)。
pub static FDEBUGCOMBATPROJECTILELOSTIME_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fDebugCombatProjectileLOSTime:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fProjectileDebugDuration:Combat` の静的設定オブジェクト (原典オブジェクト VA 0x0108cf6c)。
pub static FPROJECTILEDEBUGDURATION_COMBAT: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fProjectileDebugDuration:Combat", FloatSettingRegistryKind::RegisteredBase);

/// `fVATSLightDistance:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x0108d06c)。
pub static FVATSLIGHTDISTANCE_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fVATSLightDistance:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fVATSLightElevation:VATS` の静的設定オブジェクト (原典オブジェクト VA 0x0108d050)。
pub static FVATSLIGHTELEVATION_VATS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fVATSLightElevation:VATS", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceDefaultWaitTime:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d7e4)。
pub static FAVOIDANCEDEFAULTWAITTIME_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fAvoidanceDefaultWaitTime:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceMinWaitTime:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d7b0)。
pub static FAVOIDANCEMINWAITTIME_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fAvoidanceMinWaitTime:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceIgnoreTime:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d7bc)。
pub static FAVOIDANCEIGNORETIME_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fAvoidanceIgnoreTime:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceIgnoreMinTime:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d834)。
pub static FAVOIDANCEIGNOREMINTIME_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40200000, "fAvoidanceIgnoreMinTime:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceTimeCheck:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d808)。
pub static FAVOIDANCETIMECHECK_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f400000, "fAvoidanceTimeCheck:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceDetectionTime:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d7a0)。
pub static FAVOIDANCEDETECTIONTIME_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fAvoidanceDetectionTime:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceConeAngle:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d818)。
pub static FAVOIDANCECONEANGLE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42340000, "fAvoidanceConeAngle:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceWiderConeAngle:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d77c)。
pub static FAVOIDANCEWIDERCONEANGLE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42700000, "fAvoidanceWiderConeAngle:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceAvoidNodeCost` の静的設定オブジェクト (原典オブジェクト VA 0x0108d7cc)。
pub static FAVOIDANCEAVOIDNODECOST: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fAvoidanceAvoidNodeCost", FloatSettingRegistryKind::RegisteredBase);

/// `fAvoidanceAvoidAllRadius:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d7fc)。
pub static FAVOIDANCEAVOIDALLRADIUS_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42c80000, "fAvoidanceAvoidAllRadius:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAITurnSpeedScale:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d760)。
pub static FAITURNSPEEDSCALE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fc00000, "fAITurnSpeedScale:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fAICombatTurnSpeedScale:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d74c)。
pub static FAICOMBATTURNSPEEDSCALE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40200000, "fAICombatTurnSpeedScale:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fCreatureTurnSpeedScale:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d86c)。
pub static FCREATURETURNSPEEDSCALE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fa00000, "fCreatureTurnSpeedScale:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fCreatureCombatTurnSpeedScale:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d794)。
pub static FCREATURECOMBATTURNSPEEDSCALE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3fa00000, "fCreatureCombatTurnSpeedScale:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fLODActorAvoidanceDistance:General` の静的設定オブジェクト (原典オブジェクト VA 0x0108d840)。
pub static FLODACTORAVOIDANCEDISTANCE_GENERAL: RegisteredFloatSetting = RegisteredFloatSetting::new(0x43fa0000, "fLODActorAvoidanceDistance:General", FloatSettingRegistryKind::RegisteredBase);

/// `fRotationSpeedIncrease:Pathfinding` の静的設定オブジェクト (原典オブジェクト VA 0x0108d73c)。
pub static FROTATIONSPEEDINCREASE_PATHFINDING: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3edf66f3, "fRotationSpeedIncrease:Pathfinding", FloatSettingRegistryKind::RegisteredBase);

/// `fTimePerSubStep:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2bc0)。
pub static FTIMEPERSUBSTEP_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c03126f, "fTimePerSubStep:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxTime:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2be4)。
pub static FMAXTIME_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c888889, "fMaxTime:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fCameraDist:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2cc0)。
pub static FCAMERADIST_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x447a0000, "fCameraDist:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fHierarchyGain:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2ccc)。
pub static FHIERARCHYGAIN_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e2e147b, "fHierarchyGain:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fVelocityGain:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2cf0)。
pub static FVELOCITYGAIN_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f19999a, "fVelocityGain:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fPositionGain:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2cfc)。
pub static FPOSITIONGAIN_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3d4ccccd, "fPositionGain:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fPositionMaxLinearVelocity:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d08)。
pub static FPOSITIONMAXLINEARVELOCITY_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41600000, "fPositionMaxLinearVelocity:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fPositionMaxAngularVelocity:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d14)。
pub static FPOSITIONMAXANGULARVELOCITY_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41900000, "fPositionMaxAngularVelocity:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fSnapGain:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d20)。
pub static FSNAPGAIN_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3dcccccd, "fSnapGain:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fSnapMaxLinearVelocity:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d2c)。
pub static FSNAPMAXLINEARVELOCITY_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40400000, "fSnapMaxLinearVelocity:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fSnapMaxAngularVelocity:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d38)。
pub static FSNAPMAXANGULARVELOCITY_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fSnapMaxAngularVelocity:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fSnapMaxLinearDistance:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d44)。
pub static FSNAPMAXLINEARDISTANCE_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fSnapMaxLinearDistance:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxTrackingDist:LookIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d5c)。
pub static FMAXTRACKINGDIST_LOOKIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44bb8000, "fMaxTrackingDist:LookIK", FloatSettingRegistryKind::RegisteredBase);

/// `fMinTrackingDist:LookIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d68)。
pub static FMINTRACKINGDIST_LOOKIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41400000, "fMinTrackingDist:LookIK", FloatSettingRegistryKind::RegisteredBase);

/// `fAngleMax:LookIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d74)。
pub static FANGLEMAX_LOOKIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40600000, "fAngleMax:LookIK", FloatSettingRegistryKind::RegisteredBase);

/// `fEaseAngleShutOff:LookIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d8c)。
pub static FEASEANGLESHUTOFF_LOOKIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fEaseAngleShutOff:LookIK", FloatSettingRegistryKind::RegisteredBase);

/// `fOnOffGain:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2d98)。
pub static FONOFFGAIN_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3c23d70a, "fOnOffGain:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fGroundAscendingGain:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2da4)。
pub static FGROUNDASCENDINGGAIN_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3eb33333, "fGroundAscendingGain:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fGroundDescendingGain:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2db0)。
pub static FGROUNDDESCENDINGGAIN_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e99999a, "fGroundDescendingGain:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fFootRaisedGain:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2dbc)。
pub static FFOOTRAISEDGAIN_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fFootRaisedGain:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fOriginalGroundHeightMS:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2de0)。
pub static FORIGINALGROUNDHEIGHTMS_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0xbde147ae, "fOriginalGroundHeightMS:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fAnkleOffset:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2dec)。
pub static FANKLEOFFSET_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fAnkleOffset:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fPelvisUpDownBias:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2df8)。
pub static FPELVISUPDOWNBIAS_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f400000, "fPelvisUpDownBias:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fPelvisOffsetDamping:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e04)。
pub static FPELVISOFFSETDAMPING_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fPelvisOffsetDamping:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fVertErrorGain:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e10)。
pub static FVERTERRORGAIN_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fVertErrorGain:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fControllerTetherLen:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e28)。
pub static FCONTROLLERTETHERLEN_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40c00000, "fControllerTetherLen:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxStepVertError:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e34)。
pub static FMAXSTEPVERTERROR_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40600000, "fMaxStepVertError:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fMaxFootCastMilliSec:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e40)。
pub static FMAXFOOTCASTMILLISEC_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f19999a, "fMaxFootCastMilliSec:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fDriveGain:GrabIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e4c)。
pub static FDRIVEGAIN_GRABIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e800000, "fDriveGain:GrabIK", FloatSettingRegistryKind::RegisteredBase);

/// `fRagdollFeedback:FootIK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e64)。
pub static FRAGDOLLFEEDBACK_FOOTIK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f666666, "fRagdollFeedback:FootIK", FloatSettingRegistryKind::RegisteredBase);

/// `fCharControllerWarpDistSqr:HAVOK` の静的設定オブジェクト (原典オブジェクト VA 0x010f2e94)。
pub static FCHARCONTROLLERWARPDISTSQR_HAVOK: RegisteredFloatSetting = RegisteredFloatSetting::new(0x4ab71b00, "fCharControllerWarpDistSqr:HAVOK", FloatSettingRegistryKind::RegisteredBase);

/// `fDesiredVel:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f3300)。
pub static FDESIREDVEL_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x41700000, "fDesiredVel:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fImpulseLimit:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f330c)。
pub static FIMPULSELIMIT_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44bb8000, "fImpulseLimit:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fDetectionUpdateTimeSec:RagdollAnim` の静的設定オブジェクト (原典オブジェクト VA 0x010f3318)。
pub static FDETECTIONUPDATETIMESEC_RAGDOLLANIM: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fDetectionUpdateTimeSec:RagdollAnim", FloatSettingRegistryKind::RegisteredBase);

/// `fNoLODFarDistanceMin:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116d9c0)。
pub static FNOLODFARDISTANCEMIN_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x44d48000, "fNoLODFarDistanceMin:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fNoLODFarDistanceMax:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116d9cc)。
pub static FNOLODFARDISTANCEMAX_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x46200000, "fNoLODFarDistanceMax:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fNearDistance:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116d9e4)。
pub static FNEARDISTANCE_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40a00000, "fNearDistance:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultFOV:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116d9f0)。
pub static FDEFAULTFOV_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42960000, "fDefaultFOV:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultWorldFOV:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116d9fc)。
pub static FDEFAULTWORLDFOV_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42960000, "fDefaultWorldFOV:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fDefault1stPersonFOV:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116da08)。
pub static FDEFAULT1STPERSONFOV_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42960000, "fDefault1stPersonFOV:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fPipboy1stPersonFOV:Display` の静的設定オブジェクト (原典オブジェクト VA 0x0116da14)。
pub static FPIPBOY1STPERSONFOV_DISPLAY: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42880000, "fPipboy1stPersonFOV:Display", FloatSettingRegistryKind::RegisteredBase);

/// `fLODMultTrees:LOD` の静的設定オブジェクト (原典オブジェクト VA 0x0116ef04)。
pub static FLODMULTTREES_LOD: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f99999a, "fLODMultTrees:LOD", FloatSettingRegistryKind::RegisteredBase);

/// `fRenderDepthMaxDepth:Imagespace` の静的設定オブジェクト (原典オブジェクト VA 0x01178184)。
pub static FRENDERDEPTHMAXDEPTH_IMAGESPACE: RegisteredFloatSetting = RegisteredFloatSetting::new(0x461c4000, "fRenderDepthMaxDepth:Imagespace", FloatSettingRegistryKind::RegisteredBase);

/// `fDialogMinDistance:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x011790d8)。
pub static FDIALOGMINDISTANCE_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x428c0000, "fDialogMinDistance:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fDialogMaxDistance:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x011790e4)。
pub static FDIALOGMAXDISTANCE_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x47435000, "fDialogMaxDistance:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fDefaultFootVolume:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179114)。
pub static FDEFAULTFOOTVOLUME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fDefaultFootVolume:Audio", FloatSettingRegistryKind::NativeSetting);

/// `fDefaultVoiceVolume:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179120)。
pub static FDEFAULTVOICEVOLUME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f400000, "fDefaultVoiceVolume:Audio", FloatSettingRegistryKind::NativeSetting);

/// `fDefaultMusicVolume:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179138)。
pub static FDEFAULTMUSICVOLUME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3ecccccd, "fDefaultMusicVolume:Audio", FloatSettingRegistryKind::NativeSetting);

/// `fDefaultRadioVolume:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179144)。
pub static FDEFAULTRADIOVOLUME_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3f000000, "fDefaultRadioVolume:Audio", FloatSettingRegistryKind::NativeSetting);

/// `fDialogueFadeDecibels:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179168)。
pub static FDIALOGUEFADEDECIBELS_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40c00000, "fDialogueFadeDecibels:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fDialogueFadeSecondsIn:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179174)。
pub static FDIALOGUEFADESECONDSIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40000000, "fDialogueFadeSecondsIn:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fFilterDistortionGain:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x011793fc)。
pub static FFILTERDISTORTIONGAIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc191999a, "fFilterDistortionGain:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fFilterPEQGain:Audio` の静的設定オブジェクト (原典オブジェクト VA 0x01179408)。
pub static FFILTERPEQGAIN_AUDIO: RegisteredFloatSetting = RegisteredFloatSetting::new(0xc1700000, "fFilterPEQGain:Audio", FloatSettingRegistryKind::RegisteredBase);

/// `fForegroundMouseMult:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x011795ec)。
pub static FFOREGROUNDMOUSEMULT_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x40800000, "fForegroundMouseMult:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fForegroundMouseBase:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x011795f8)。
pub static FFOREGROUNDMOUSEBASE_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fForegroundMouseBase:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fForegroundMouseAccelTop:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01179604)。
pub static FFOREGROUNDMOUSEACCELTOP_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x42480000, "fForegroundMouseAccelTop:Controls", FloatSettingRegistryKind::RegisteredBase);

/// `fForegroundMouseAccelBase:Controls` の静的設定オブジェクト (原典オブジェクト VA 0x01179610)。
pub static FFOREGROUNDMOUSEACCELBASE_CONTROLS: RegisteredFloatSetting = RegisteredFloatSetting::new(0x3e4ccccd, "fForegroundMouseAccelBase:Controls", FloatSettingRegistryKind::RegisteredBase);

/// RegisteredBase レジストリへ登録される設定 (初期化子順、393 件)。
pub static REGISTERED_BASE_SETTINGS: &[&'static RegisteredFloatSetting] = &[
    &FLODBOUNDRADIUSMULT_LOD,
    &FLODFADEOUTPERCENT_LOD,
    &FMOVELIMITMASS_HAVOK,
    &FMAXPICKTIME_HAVOK,
    &FMAXPICKTIMEVATS_HAVOK,
    &FMAXPICKTIMEDEBUG_HAVOK,
    &FMAXPICKTIMEDEBUGVATS_HAVOK,
    &FCHASEDELTAMULT_HAVOK,
    &FDISTANCEMULTIPLIER_LOD,
    &FFADEOUTTHRESHOLD_LOD,
    &FFADEINTHRESHOLD_LOD,
    &FFADEINTIME_LOD,
    &FFADEOUTTIME_LOD,
    &FANIMATIONDEFAULTBLEND_GENERAL,
    &FDECALLIFETIME_DISPLAY,
    &FMSREFCOUNT_BUDGETCAPS,
    &FMSACTORREFCOUNT_BUDGETCAPS,
    &FMSACTIVEREFCOUNT_BUDGETCAPS,
    &FMSANIMATEDOBJECTSCOUNT_BUDGETCAPS,
    &FMSPARTICLESCOUNT_BUDGETCAPS,
    &FMSEMITTERSCOUNT_BUDGETCAPS,
    &FMSGEOMETRYCOUNT_BUDGETCAPS,
    &FMSTRIANGLECOUNT_BUDGETCAPS,
    &FMSWATERCOUNT_BUDGETCAPS,
    &FMSLIGHTEXCESSGEOMETRY_BUDGETCAPS,
    &FMSLIGHTCOUNT_BUDGETCAPS,
    &FMSDECALCOUNT_BUDGETCAPS,
    &FMSHAVOKTRICOUNT_BUDGETCAPS,
    &FMAXMSUSAGEPERFRAME_BUDGETCAPS,
    &FSD_HAVOK,
    &FSE_HAVOK,
    &FOD_HAVOK,
    &FRF_HAVOK,
    &FDIALOGUEHEADPITCHEXAGGERATION_AUDIO,
    &FDIALOGUEHEADROLLEXAGGERATION_AUDIO,
    &FDIALOGUEHEADYAWEXAGGERATION_AUDIO,
    &FBLURRADIUS_BLURSHADER,
    &FALPHAADDINTERIOR_BLURSHADER,
    &FALPHAADDEXTERIOR_BLURSHADER,
    &FSKYBRIGHTNESS_BLURSHADER,
    &FHITTEXOFFSET_GETHITSHADER,
    &FBLOCKEDTEXOFFSET_GETHITSHADER,
    &FBLURAMMOUNT_GETHITSHADER,
    &FBLURRADIUS_BLURSHADERHDR,
    &FBRIGHTCLAMP_BLURSHADERHDR,
    &FBRIGHTSCALE_BLURSHADERHDR,
    &FSKYBRIGHTNESS_BLURSHADERHDR,
    &FSUNLIGHTDIMMER_BLURSHADERHDR,
    &FEYEADAPTSPEED_BLURSHADERHDR,
    &FTREEDIMMER_BLURSHADERHDR,
    &FGRASSDIMMER_BLURSHADERHDR,
    &FTARGETLUM_BLURSHADERHDR,
    &FBLURRADIUS_BLURSHADERHDRINTERIOR,
    &FBRIGHTCLAMP_BLURSHADERHDRINTERIOR,
    &FBRIGHTSCALE_BLURSHADERHDRINTERIOR,
    &FEYEADAPTSPEED_BLURSHADERHDRINTERIOR,
    &FLIGHTLODDEFAULTSTARTFADE_DISPLAY,
    &FLIGHTLODRANGE_DISPLAY,
    &FLIGHTLODMINSTARTFADE_DISPLAY,
    &FLIGHTLODMAXSTARTFADE_DISPLAY,
    &FSHADOWLODDEFAULTSTARTFADE_DISPLAY,
    &FSHADOWLODRANGE_DISPLAY,
    &FSHADOWLODMINSTARTFADE_DISPLAY,
    &FSHADOWLODMAXSTARTFADE_DISPLAY,
    &FSPECULARLODDEFAULTSTARTFADE_DISPLAY,
    &FSPECULARLODRANGE_DISPLAY,
    &FSPECULARLODMINSTARTFADE_DISPLAY,
    &FSPECULARLODMAXSTARTFADE_DISPLAY,
    &FENVMAPLOD1_DISPLAY,
    &FENVMAPLOD2_DISPLAY,
    &FEYEENVMAPLOD1_DISPLAY,
    &FEYEENVMAPLOD2_DISPLAY,
    &FDECALLOD0_DISPLAY,
    &FSKINNEDDECALLOD0_DISPLAY,
    &FSKINNEDDECALLOD1_DISPLAY,
    &FSKINNEDDECALLOD2_DISPLAY,
    &FLANDLOFADESECONDS_DISPLAY,
    &FINTERFACETINTR_INTERFACE,
    &FINTERFACETINTG_INTERFACE,
    &FINTERFACETINTB_INTERFACE,
    &FSURFACETILESIZE_WATER,
    &FTILETEXTUREDIVISOR_WATER,
    &FWADINGWATERQUADSIZE_WATER,
    &FWADINGWATERTEXTURERES_WATER,
    &FWATERGROUPHEIGHTRANGE_WATER,
    &FEXTERIORWATERREFLECTIONTHRESHOLD_WATER,
    &FINTERIORWATERREFLECTIONTHRESHOLD_WATER,
    &FNEARWATERUNDERWATERFREQ_WATER,
    &FNEARWATERUNDERWATERVOLUME_WATER,
    &FNEARWATERINDOORTOLERANCE_WATER,
    &FNEARWATEROUTDOORTOLERANCE_WATER,
    &FREFRACTIONWATERPLANEBIAS_WATER,
    &FWAVEOFFSETRANGE_GRASS,
    &FFLICKERMOVEMENT_BLIGHTATTENUATION,
    &FLINEARVALUE_BLIGHTATTENUATION,
    &FQUADRATICVALUE_BLIGHTATTENUATION,
    &FLANDTEXTURETILINGMULT_LANDSCAPE,
    &FTEXTUREPCTTHRESHOLD_GRASS,
    &FGRASSMINSTARTFADEDISTANCE_GRASS,
    &FGRASSMAXSTARTFADEDISTANCE_GRASS,
    &FGRASSDEFAULTSTARTFADEDISTANCE_GRASS,
    &FGRASSFADERANGE_GRASS,
    &FGRASSWINDMAGNITUDEMIN_GRASS,
    &FGRASSWINDMAGNITUDEMAX_GRASS,
    &FQUESTSCRIPTDELAYTIME_MAIN,
    &FCAMERACASTERFADESITTINGRADIUS_HAVOK,
    &FLANDFRICTION_LANDSCAPE,
    &FMINSOUNDVEL_AUDIO,
    &FSUNBASESIZE_WEATHER,
    &FSUNGLARESIZE_WEATHER,
    &FMENUBACKGROUNDOPACITY_INTERFACE,
    &FLODDISTANCE_LOD,
    &FTALKINGDISTANCE_LOD,
    &FTREEFORCELLA_SPEEDTREE,
    &FTREEFORCECS_SPEEDTREE,
    &FTREEFORCEBRANCHDIMMING_SPEEDTREE,
    &FTREEFORCELEAFDIMMING_SPEEDTREE,
    &FTREEFORCEMINBUDANGLE_SPEEDTREE,
    &FTREEFORCEMAXBUDANGLE_SPEEDTREE,
    &FPOVSMOOTHERAVOIDNODECOST_PATHFINDING,
    &FOBSTACLEUPDATEDELTAWHENUNKNOWN_PATHFINDING,
    &FFINDCLOSESTEDGESRADIUS_PATHING,
    &FMORPHSTARTDISTANCEMULT_TERRAINMANAGER,
    &FMORPHENDDISTANCEMULT_TERRAINMANAGER,
    &FDEFAULTBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FLOWBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FHIGHBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FDEFAULTTREELOADDISTANCE_TERRAINMANAGER,
    &FLOWTREELOADDISTANCE_TERRAINMANAGER,
    &FHIGHTREELOADDISTANCE_TERRAINMANAGER,
    &FDETAILTEXTURESCALE_TERRAINMANAGER,
    &FMENUPACKERBUFFERSIZE_INTERFACEFX,
    &FMENUPACKERBUFFEROVERFLOWZONE_INTERFACEFX,
    &FXENONMENUMOUSEXYMULT_CONTROLS,
    &FXENONMENUSTICKSPEED_CONTROLS,
    &FXENONMENUDPADREPEATSPEED_CONTROLS,
    &FACTIVATEPICKSPHERERADIUS_INTERFACE,
    &FKEYREPEATTIME_INTERFACE,
    &FKEYREPEATINTERVAL_INTERFACE,
    &FMENUPLAYERLIGHTAMBIENTRED_INTERFACE,
    &FMENUPLAYERLIGHTAMBIENTGREEN_INTERFACE,
    &FMENUPLAYERLIGHTAMBIENTBLUE_INTERFACE,
    &FMENUPLAYERLIGHTDIFFUSERED_INTERFACE,
    &FMENUPLAYERLIGHTDIFFUSEGREEN_INTERFACE,
    &FMENUPLAYERLIGHTDIFFUSEBLUE_INTERFACE,
    &FXENONMENUSTICKSPEEDMAXMOD_CONTROLS,
    &FCREDITSSCROLLSPEED_MENU,
    &FHACKINGMINSKILLEASY_HACKING,
    &FHACKINGMINSKILLAVERAGE_HACKING,
    &FHACKINGMINSKILLHARD_HACKING,
    &FHACKINGMINSKILLVERYHARD_HACKING,
    &FXENONMENUSTICKSPEEDPLAYERROTMOD_CONTROLS,
    &FHUDSHAKEMULT_INTERFACE,
    &FLOADINGTEXTUPDATEINTERVAL_LOADING,
    &FLOADINGBKGDUPDATEINTERVAL_LOADING,
    &FMAINMENUBKGDUPDATEINTERVAL_LOADING,
    &FLOADINGINITUPDATEINTERVAL_LOADING,
    &FRSMSTARTINGZOOM_INTERFACE,
    &FRSMFACESLIDERDEFAULTMIN_INTERFACE,
    &FRSMFACESLIDERDEFAULTMAX_INTERFACE,
    &FGAMMAMIN_DISPLAY,
    &FGAMMAMAX_DISPLAY,
    &FOBJECTLODMAX_LOD,
    &FOBJECTLODDEFAULT_LOD,
    &FITEMLODMAX_LOD,
    &FITEMLODDEFAULT_LOD,
    &FACTORLODMIN_LOD,
    &FACTORLODMAX_LOD,
    &FACTORLODDEFAULT_LOD,
    &FSURGERYSKINSCALE_SURGERY3D,
    &FSURGERYSKINZOOM_SURGERY3D,
    &FSURGERYSKINHPOS_SURGERY3D,
    &FSURGERYPLAYERZOOM_SURGERY3D,
    &FSURGERYPLAYERDEFAULTHPOS_SURGERY3D,
    &FSURGERYPLAYERDEFAULTVPOS_SURGERY3D,
    &FSURGERYPLAYERDEFAULTSCALE_SURGERY3D,
    &FHUDSHUDDERDEFAULTFREQUENCYX_INTERFACEFX,
    &FHUDSHUDDERDEFAULTFREQUENCYY_INTERFACEFX,
    &FHUDSHUDDERDEFAULTDURATION_INTERFACEFX,
    &FHUDSHUDDERDEFAULTINTENSITY_INTERFACEFX,
    &FBLURRADIUSHUD_INTERFACEFX,
    &FBLURINTENSITYHUD_INTERFACEFX,
    &FBLURRADIUSMENUS_INTERFACEFX,
    &FBLURINTENSITYMENUS_INTERFACEFX,
    &FSCANLINEFREQUENCYPIPBOY_PIPBOY,
    &FBLURRADIUSPIPBOY_PIPBOY,
    &FTABKNOBMOVERATE_PIPBOY,
    &FTABKNOBMINPOSITION_PIPBOY,
    &FTABKNOBMAXPOSITION_PIPBOY,
    &FSCROLLKNOBINCREMENT_PIPBOY,
    &FSCROLLKNOBRATE_PIPBOY,
    &FLIGHTEFFECTFADEDURATION_PIPBOY,
    &FLIGHTEFFECTLIGHTFADEDURATION_PIPBOY,
    &FDEFAULTBURSTDURATION_INTERFACEFX,
    &FDEFAULTBURSTINTENSITY_INTERFACEFX,
    &FMINIBURSTDURATION_INTERFACEFX,
    &FMINIBURSTINTENSITY_INTERFACEFX,
    &FDEFAULTVERTHOLDDURATION_INTERFACEFX,
    &FDEFAULTVERTHOLDSPEED_INTERFACEFX,
    &FDEFAULTSHUDDERDURATION_INTERFACEFX,
    &FDEFAULTSHUDDERINTENSITY_INTERFACEFX,
    &FDEFAULTSHUDDERFREQUENCY_INTERFACEFX,
    &FPULSEBRIGHTENINTENSITY_INTERFACEFX,
    &FPULSERADIUSINTENSITY_INTERFACEFX,
    &FPULSERATE_INTERFACEFX,
    &FVERTHOLDCHANCE_INTERFACEFX,
    &FSHUDDERCHANCE_INTERFACEFX,
    &FSCREENLIGHTBURSTMODIFIER_INTERFACEFX,
    &FSCREENLIGHTVERTHOLDRATE_INTERFACEFX,
    &FSCREENLIGHTBASEINTENSITY_INTERFACEFX,
    &FSCREENLIGHTRADIUS_INTERFACEFX,
    &FDEFAULTBLURRADIUS_INTERFACEFX,
    &FDEFAULTBLURINTENSITY_INTERFACEFX,
    &FDEFAULTSCANLINEFREQUENCY_INTERFACEFX,
    &FDISTORTVERTICALSCALE_INTERFACEFX,
    &FDISTORTDURATION_INTERFACEFX,
    &FRACESEXMENUDISTORTDURATION_RENDEREDMENUS,
    &FRACESEXMENUVPOS_RENDEREDTERMINAL,
    &FRACESEXMENUZOOM_RENDEREDTERMINAL,
    &FRACESEXMENUSCALE_RENDEREDTERMINAL,
    &FRENDEREDTERMINALSCANLINESCALE_RENDEREDTERMINAL,
    &FRENDEREDTERMINALZOOM_RENDEREDTERMINAL,
    &FRENDEREDTERMINALVPOS_RENDEREDTERMINAL,
    &FRENDEREDTERMINALFOV_RENDEREDTERMINAL,
    &FSCREENLIGHTBASEINTENSITY_RENDEREDTERMINAL,
    &FSCREENLIGHTRADIUS_RENDEREDTERMINAL,
    &FSCANLINEFREQUENCY_VATS,
    &FBLURRADIUS_VATS,
    &FBLURINTENSITY_VATS,
    &FDISTORTVERTICALSCALE_VATS,
    &FDISTORTDURATION_VATS,
    &FSCANMODEDURATION_VATS,
    &FSCANMODEVERTICALSCALE_VATS,
    &FSCANMODESCANLINEFREQUENCY_VATS,
    &FBURSTDURATION_VATS,
    &FBURSTINTENSITY_VATS,
    &FPULSEINTENSITY_VATS,
    &FPULSERADIUS_VATS,
    &FPULSERATE_VATS,
    &FVATSTARGETPULSERATE_VATS,
    &FVATSCOLORR_VATS,
    &FVATSCOLORG_VATS,
    &FVATSCOLORB_VATS,
    &FMAINMENUMUSICVOLUME_AUDIO,
    &FASFADEINTIME_AUDIO,
    &FASFADEOUTTIME_AUDIO,
    &FREGIONLOOPFADEINTIME_AUDIO,
    &FRADIOSTATICATOUTERRADIUSPCT_AUDIO,
    &FRADIODIALOGMUTE_AUDIO,
    &FCREATURERADIOMIN_AUDIO,
    &FCREATURERADIOMAX_AUDIO,
    &FWOODMEDIUMMASSMIN_AUDIO,
    &FWOODLARGEMASSMIN_AUDIO,
    &FSTONEMEDIUMMASSMIN_AUDIO,
    &FSTONELARGEMASSMIN_AUDIO,
    &FEARTHMEDIUMMASSMIN_AUDIO,
    &FEARTHLARGEMASSMIN_AUDIO,
    &FSKINMEDIUMMASSMIN_AUDIO,
    &FSKINLARGEMASSMIN_AUDIO,
    &FCHAINMEDIUMMASSMIN_AUDIO,
    &FCHAINLARGEMASSMIN_AUDIO,
    &FMETALMEDIUMMASSMIN_AUDIO,
    &FMETALLARGEMASSMIN_AUDIO,
    &FGLASSMEDIUMMASSMIN_AUDIO,
    &FGLASSLARGEMASSMIN_AUDIO,
    &FMEDIUMWEAPONWEIGHTMIN_AUDIO,
    &FLARGEWEAPONWEIGHTMIN_AUDIO,
    &FMEDIUMWEAPONSPEEDMAX_AUDIO,
    &FLARGEWEAPONSPEEDMAX_AUDIO,
    &FCOLLISIONSOUNDHEAVYTHRESHOLD_AUDIO,
    &FPLAYERFOOTVOLUME_AUDIO,
    &FMAXFOOTSTEPDISTANCE_AUDIO,
    &FLOCALTREEMIPMAPLODBIAS_SPEEDTREE,
    &FLODTREEMIPMAPLODBIAS_SPEEDTREE,
    &FLODLANDDROPAMOUNT_LOD,
    &FMENUBGBLURRADIUS_INTERFACE,
    &FSCOPESCISSORAMOUNT_DISPLAY,
    &FUPGRADETEXTURESDISTANCE_GENERAL,
    &FDEGRADETEXTURESDISTANCE_GENERAL,
    &FHITVECTORDELAY_COMBAT,
    &FJUMPANIMDELAY_HAVOK,
    &FUPDATEDELAYSECONDSMAX_HEADTRACKING,
    &FUPDATEDELAYNEWTARGETSECONDSMIN_HEADTRACKING,
    &FUPDATEDELAYNEWTARGETSECONDSMAX_HEADTRACKING,
    &FHARDLANDINGDAMAGETHRESHOLD_AUDIO,
    &FHEALTHBARWIDTH_GAMEPLAY,
    &FHEALTHBARHEIGHT_GAMEPLAY,
    &FHEALTHBAREMITTANCETIME_GAMEPLAY,
    &FHEALTHBAREMITTANCEFADETIME_GAMEPLAY,
    &FINIDETECTDOORSFORPATHINGTIME_PATHING,
    &FAIMUPDEGREES_COMBAT,
    &FAIMDOWNDEGREES_COMBAT,
    &FAIMCHASELOOKINGMULT_COMBAT,
    &FCAMERACASTERSIZE_HAVOK,
    &FANALOGMAXRUNZONEPERCENT_CONTROLS,
    &FANALOGRUNZONEPERCENT_CONTROLS,
    &FMINANALOGWALKSPEED_CONTROLS,
    &FMAXANALOGWALKSPEED_CONTROLS,
    &FMINANALOGRUNSPEED_CONTROLS,
    &FJOYSTICKLOOKUDMULT_CONTROLS,
    &FJOYSTICKLOOKLRMULT_CONTROLS,
    &FPC360CONTROLLERMOUSEXMULT,
    &FPC360CONTROLLERMOUSEYMULT,
    &FDLGFOCUS_INTERFACE,
    &FDLGLOOKDEGSTART_INTERFACE,
    &FDLGLOOKDEGSTOP_INTERFACE,
    &FDLGHEADINGDEGSTART_INTERFACE,
    &FDLGHEADINGDEGSTOP_INTERFACE,
    &FDLGLOOKADJ_INTERFACE,
    &FDLGLOOKMULT_INTERFACE,
    &FIRONSIGHTSZOOMDEFAULT_COMBAT,
    &FZOOM3RDPERSONSNAPDIST_GENERAL,
    &FFORWARDBIAS_CONTROLS,
    &FXENONMINLOOKSPEED_CONTROLS,
    &FPLAYERCHARACTERTURNMULT_CONTROLS,
    &FHIPERFPCTARGETLOSTIMER_COMBAT,
    &FLOWPERFPCTARGETLOSTIMER_COMBAT,
    &FHIPERFNPCTARGETLOSTIMER_COMBAT,
    &FLOWPERFCOMBATANTVOICEDISTANCE,
    &FDEBUGCOMBATTEXTSIZE_COMBAT,
    &FDEBUGCOMBATPROJECTILELOSTIME_COMBAT,
    &FPROJECTILEDEBUGDURATION_COMBAT,
    &FVATSLIGHTDISTANCE_VATS,
    &FVATSLIGHTELEVATION_VATS,
    &FAVOIDANCEDEFAULTWAITTIME_PATHFINDING,
    &FAVOIDANCEMINWAITTIME_PATHFINDING,
    &FAVOIDANCEIGNORETIME_PATHFINDING,
    &FAVOIDANCEIGNOREMINTIME_PATHFINDING,
    &FAVOIDANCETIMECHECK_PATHFINDING,
    &FAVOIDANCEDETECTIONTIME_PATHFINDING,
    &FAVOIDANCECONEANGLE_PATHFINDING,
    &FAVOIDANCEWIDERCONEANGLE_PATHFINDING,
    &FAVOIDANCEAVOIDNODECOST,
    &FAVOIDANCEAVOIDALLRADIUS_PATHFINDING,
    &FAITURNSPEEDSCALE_PATHFINDING,
    &FAICOMBATTURNSPEEDSCALE_PATHFINDING,
    &FCREATURETURNSPEEDSCALE_PATHFINDING,
    &FCREATURECOMBATTURNSPEEDSCALE_PATHFINDING,
    &FLODACTORAVOIDANCEDISTANCE_GENERAL,
    &FROTATIONSPEEDINCREASE_PATHFINDING,
    &FTIMEPERSUBSTEP_HAVOK,
    &FMAXTIME_HAVOK,
    &FCAMERADIST_RAGDOLLANIM,
    &FHIERARCHYGAIN_RAGDOLLANIM,
    &FVELOCITYGAIN_RAGDOLLANIM,
    &FPOSITIONGAIN_RAGDOLLANIM,
    &FPOSITIONMAXLINEARVELOCITY_RAGDOLLANIM,
    &FPOSITIONMAXANGULARVELOCITY_RAGDOLLANIM,
    &FSNAPGAIN_RAGDOLLANIM,
    &FSNAPMAXLINEARVELOCITY_RAGDOLLANIM,
    &FSNAPMAXANGULARVELOCITY_RAGDOLLANIM,
    &FSNAPMAXLINEARDISTANCE_RAGDOLLANIM,
    &FMAXTRACKINGDIST_LOOKIK,
    &FMINTRACKINGDIST_LOOKIK,
    &FANGLEMAX_LOOKIK,
    &FEASEANGLESHUTOFF_LOOKIK,
    &FONOFFGAIN_FOOTIK,
    &FGROUNDASCENDINGGAIN_FOOTIK,
    &FGROUNDDESCENDINGGAIN_FOOTIK,
    &FFOOTRAISEDGAIN_FOOTIK,
    &FORIGINALGROUNDHEIGHTMS_FOOTIK,
    &FANKLEOFFSET_FOOTIK,
    &FPELVISUPDOWNBIAS_FOOTIK,
    &FPELVISOFFSETDAMPING_FOOTIK,
    &FVERTERRORGAIN_FOOTIK,
    &FCONTROLLERTETHERLEN_FOOTIK,
    &FMAXSTEPVERTERROR_FOOTIK,
    &FMAXFOOTCASTMILLISEC_FOOTIK,
    &FDRIVEGAIN_GRABIK,
    &FRAGDOLLFEEDBACK_FOOTIK,
    &FCHARCONTROLLERWARPDISTSQR_HAVOK,
    &FDESIREDVEL_RAGDOLLANIM,
    &FIMPULSELIMIT_RAGDOLLANIM,
    &FDETECTIONUPDATETIMESEC_RAGDOLLANIM,
    &FNOLODFARDISTANCEMIN_DISPLAY,
    &FNOLODFARDISTANCEMAX_DISPLAY,
    &FNEARDISTANCE_DISPLAY,
    &FDEFAULTFOV_DISPLAY,
    &FDEFAULTWORLDFOV_DISPLAY,
    &FDEFAULT1STPERSONFOV_DISPLAY,
    &FPIPBOY1STPERSONFOV_DISPLAY,
    &FLODMULTTREES_LOD,
    &FRENDERDEPTHMAXDEPTH_IMAGESPACE,
    &FDIALOGMINDISTANCE_AUDIO,
    &FDIALOGMAXDISTANCE_AUDIO,
    &FDIALOGUEFADEDECIBELS_AUDIO,
    &FDIALOGUEFADESECONDSIN_AUDIO,
    &FFILTERDISTORTIONGAIN_AUDIO,
    &FFILTERPEQGAIN_AUDIO,
    &FFOREGROUNDMOUSEMULT_CONTROLS,
    &FFOREGROUNDMOUSEBASE_CONTROLS,
    &FFOREGROUNDMOUSEACCELTOP_CONTROLS,
    &FFOREGROUNDMOUSEACCELBASE_CONTROLS,
];

/// ListenerBase レジストリへ登録される設定 (初期化子順、13 件)。
pub static LISTENER_BASE_SETTINGS: &[&'static RegisteredFloatSetting] = &[
    &FLODFADEOUTMULTACTORS_LOD,
    &FLODFADEOUTMULTITEMS_LOD,
    &FLODFADEOUTMULTOBJECTS_LOD,
    &FLIGHTLODSTARTFADE_DISPLAY,
    &FSHADOWLODSTARTFADE_DISPLAY,
    &FSPECULARLODSTARTFADE_DISPLAY,
    &FDECALLOD1_DISPLAY,
    &FDECALLOD2_DISPLAY,
    &FGRASSSTARTFADEDISTANCE_GRASS,
    &FSPLITDISTANCEMULT_TERRAINMANAGER,
    &FBLOCKLOADDISTANCE_TERRAINMANAGER,
    &FBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FTREELOADDISTANCE_TERRAINMANAGER,
];

/// BlendSetting レジストリへ登録される設定 (初期化子順、9 件)。
pub static BLEND_SETTINGS: &[&'static RegisteredFloatSetting] = &[
    &FKNOCKDOWNTIME_HIT,
    &FMINVELGAIN_HIT,
    &FMINHEIRGAIN_HIT,
    &FHIGHTRANS_DEFAULT,
    &FHIGHROT_DEFAULT,
    &FLOWTRANS_DEFAULT,
    &FLOWROT_DEFAULT,
    &FPASSOUTTIME_DEFAULT,
    &FPASSOUTFORCE_DEFAULT,
];

/// NativeSetting レジストリへ登録される設定 (初期化子順、7 件)。
pub static NATIVE_SETTINGS: &[&'static RegisteredFloatSetting] = &[
    &FMOUSESENSITIVITY_CONTROLS,
    &FXENONHORIZLOOKSPEED_CONTROLS,
    &FXENONVERTLOOKSPEED_CONTROLS,
    &FDEFAULTFOOTVOLUME_AUDIO,
    &FDEFAULTVOICEVOLUME_AUDIO,
    &FDEFAULTMUSICVOLUME_AUDIO,
    &FDEFAULTRADIOVOLUME_AUDIO,
];

/// 全 422 件 (初期化子 = 原典アドレス順)。
pub static ALL_FLOAT_SETTINGS: &[&'static RegisteredFloatSetting] = &[
    &FLODBOUNDRADIUSMULT_LOD,
    &FLODFADEOUTPERCENT_LOD,
    &FMOVELIMITMASS_HAVOK,
    &FMAXPICKTIME_HAVOK,
    &FMAXPICKTIMEVATS_HAVOK,
    &FMAXPICKTIMEDEBUG_HAVOK,
    &FMAXPICKTIMEDEBUGVATS_HAVOK,
    &FCHASEDELTAMULT_HAVOK,
    &FDISTANCEMULTIPLIER_LOD,
    &FFADEOUTTHRESHOLD_LOD,
    &FFADEINTHRESHOLD_LOD,
    &FFADEINTIME_LOD,
    &FFADEOUTTIME_LOD,
    &FLODFADEOUTMULTACTORS_LOD,
    &FLODFADEOUTMULTITEMS_LOD,
    &FLODFADEOUTMULTOBJECTS_LOD,
    &FANIMATIONDEFAULTBLEND_GENERAL,
    &FDECALLIFETIME_DISPLAY,
    &FMSREFCOUNT_BUDGETCAPS,
    &FMSACTORREFCOUNT_BUDGETCAPS,
    &FMSACTIVEREFCOUNT_BUDGETCAPS,
    &FMSANIMATEDOBJECTSCOUNT_BUDGETCAPS,
    &FMSPARTICLESCOUNT_BUDGETCAPS,
    &FMSEMITTERSCOUNT_BUDGETCAPS,
    &FMSGEOMETRYCOUNT_BUDGETCAPS,
    &FMSTRIANGLECOUNT_BUDGETCAPS,
    &FMSWATERCOUNT_BUDGETCAPS,
    &FMSLIGHTEXCESSGEOMETRY_BUDGETCAPS,
    &FMSLIGHTCOUNT_BUDGETCAPS,
    &FMSDECALCOUNT_BUDGETCAPS,
    &FMSHAVOKTRICOUNT_BUDGETCAPS,
    &FMAXMSUSAGEPERFRAME_BUDGETCAPS,
    &FSD_HAVOK,
    &FSE_HAVOK,
    &FOD_HAVOK,
    &FRF_HAVOK,
    &FDIALOGUEHEADPITCHEXAGGERATION_AUDIO,
    &FDIALOGUEHEADROLLEXAGGERATION_AUDIO,
    &FDIALOGUEHEADYAWEXAGGERATION_AUDIO,
    &FBLURRADIUS_BLURSHADER,
    &FALPHAADDINTERIOR_BLURSHADER,
    &FALPHAADDEXTERIOR_BLURSHADER,
    &FSKYBRIGHTNESS_BLURSHADER,
    &FHITTEXOFFSET_GETHITSHADER,
    &FBLOCKEDTEXOFFSET_GETHITSHADER,
    &FBLURAMMOUNT_GETHITSHADER,
    &FBLURRADIUS_BLURSHADERHDR,
    &FBRIGHTCLAMP_BLURSHADERHDR,
    &FBRIGHTSCALE_BLURSHADERHDR,
    &FSKYBRIGHTNESS_BLURSHADERHDR,
    &FSUNLIGHTDIMMER_BLURSHADERHDR,
    &FEYEADAPTSPEED_BLURSHADERHDR,
    &FTREEDIMMER_BLURSHADERHDR,
    &FGRASSDIMMER_BLURSHADERHDR,
    &FTARGETLUM_BLURSHADERHDR,
    &FBLURRADIUS_BLURSHADERHDRINTERIOR,
    &FBRIGHTCLAMP_BLURSHADERHDRINTERIOR,
    &FBRIGHTSCALE_BLURSHADERHDRINTERIOR,
    &FEYEADAPTSPEED_BLURSHADERHDRINTERIOR,
    &FLIGHTLODDEFAULTSTARTFADE_DISPLAY,
    &FLIGHTLODSTARTFADE_DISPLAY,
    &FLIGHTLODRANGE_DISPLAY,
    &FLIGHTLODMINSTARTFADE_DISPLAY,
    &FLIGHTLODMAXSTARTFADE_DISPLAY,
    &FSHADOWLODDEFAULTSTARTFADE_DISPLAY,
    &FSHADOWLODSTARTFADE_DISPLAY,
    &FSHADOWLODRANGE_DISPLAY,
    &FSHADOWLODMINSTARTFADE_DISPLAY,
    &FSHADOWLODMAXSTARTFADE_DISPLAY,
    &FSPECULARLODDEFAULTSTARTFADE_DISPLAY,
    &FSPECULARLODSTARTFADE_DISPLAY,
    &FSPECULARLODRANGE_DISPLAY,
    &FSPECULARLODMINSTARTFADE_DISPLAY,
    &FSPECULARLODMAXSTARTFADE_DISPLAY,
    &FENVMAPLOD1_DISPLAY,
    &FENVMAPLOD2_DISPLAY,
    &FEYEENVMAPLOD1_DISPLAY,
    &FEYEENVMAPLOD2_DISPLAY,
    &FDECALLOD0_DISPLAY,
    &FDECALLOD1_DISPLAY,
    &FDECALLOD2_DISPLAY,
    &FSKINNEDDECALLOD0_DISPLAY,
    &FSKINNEDDECALLOD1_DISPLAY,
    &FSKINNEDDECALLOD2_DISPLAY,
    &FLANDLOFADESECONDS_DISPLAY,
    &FINTERFACETINTR_INTERFACE,
    &FINTERFACETINTG_INTERFACE,
    &FINTERFACETINTB_INTERFACE,
    &FSURFACETILESIZE_WATER,
    &FTILETEXTUREDIVISOR_WATER,
    &FWADINGWATERQUADSIZE_WATER,
    &FWADINGWATERTEXTURERES_WATER,
    &FWATERGROUPHEIGHTRANGE_WATER,
    &FEXTERIORWATERREFLECTIONTHRESHOLD_WATER,
    &FINTERIORWATERREFLECTIONTHRESHOLD_WATER,
    &FNEARWATERUNDERWATERFREQ_WATER,
    &FNEARWATERUNDERWATERVOLUME_WATER,
    &FNEARWATERINDOORTOLERANCE_WATER,
    &FNEARWATEROUTDOORTOLERANCE_WATER,
    &FREFRACTIONWATERPLANEBIAS_WATER,
    &FWAVEOFFSETRANGE_GRASS,
    &FFLICKERMOVEMENT_BLIGHTATTENUATION,
    &FLINEARVALUE_BLIGHTATTENUATION,
    &FQUADRATICVALUE_BLIGHTATTENUATION,
    &FLANDTEXTURETILINGMULT_LANDSCAPE,
    &FTEXTUREPCTTHRESHOLD_GRASS,
    &FGRASSMINSTARTFADEDISTANCE_GRASS,
    &FGRASSMAXSTARTFADEDISTANCE_GRASS,
    &FGRASSDEFAULTSTARTFADEDISTANCE_GRASS,
    &FGRASSFADERANGE_GRASS,
    &FGRASSSTARTFADEDISTANCE_GRASS,
    &FGRASSWINDMAGNITUDEMIN_GRASS,
    &FGRASSWINDMAGNITUDEMAX_GRASS,
    &FQUESTSCRIPTDELAYTIME_MAIN,
    &FCAMERACASTERFADESITTINGRADIUS_HAVOK,
    &FLANDFRICTION_LANDSCAPE,
    &FMINSOUNDVEL_AUDIO,
    &FKNOCKDOWNTIME_HIT,
    &FMINVELGAIN_HIT,
    &FMINHEIRGAIN_HIT,
    &FHIGHTRANS_DEFAULT,
    &FHIGHROT_DEFAULT,
    &FLOWTRANS_DEFAULT,
    &FLOWROT_DEFAULT,
    &FPASSOUTTIME_DEFAULT,
    &FPASSOUTFORCE_DEFAULT,
    &FSUNBASESIZE_WEATHER,
    &FSUNGLARESIZE_WEATHER,
    &FMENUBACKGROUNDOPACITY_INTERFACE,
    &FLODDISTANCE_LOD,
    &FTALKINGDISTANCE_LOD,
    &FTREEFORCELLA_SPEEDTREE,
    &FTREEFORCECS_SPEEDTREE,
    &FTREEFORCEBRANCHDIMMING_SPEEDTREE,
    &FTREEFORCELEAFDIMMING_SPEEDTREE,
    &FTREEFORCEMINBUDANGLE_SPEEDTREE,
    &FTREEFORCEMAXBUDANGLE_SPEEDTREE,
    &FPOVSMOOTHERAVOIDNODECOST_PATHFINDING,
    &FOBSTACLEUPDATEDELTAWHENUNKNOWN_PATHFINDING,
    &FFINDCLOSESTEDGESRADIUS_PATHING,
    &FSPLITDISTANCEMULT_TERRAINMANAGER,
    &FMORPHSTARTDISTANCEMULT_TERRAINMANAGER,
    &FMORPHENDDISTANCEMULT_TERRAINMANAGER,
    &FBLOCKLOADDISTANCE_TERRAINMANAGER,
    &FDEFAULTBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FLOWBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FHIGHBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FBLOCKLOADDISTANCELOW_TERRAINMANAGER,
    &FDEFAULTTREELOADDISTANCE_TERRAINMANAGER,
    &FLOWTREELOADDISTANCE_TERRAINMANAGER,
    &FHIGHTREELOADDISTANCE_TERRAINMANAGER,
    &FTREELOADDISTANCE_TERRAINMANAGER,
    &FDETAILTEXTURESCALE_TERRAINMANAGER,
    &FMENUPACKERBUFFERSIZE_INTERFACEFX,
    &FMENUPACKERBUFFEROVERFLOWZONE_INTERFACEFX,
    &FXENONMENUMOUSEXYMULT_CONTROLS,
    &FXENONMENUSTICKSPEED_CONTROLS,
    &FXENONMENUDPADREPEATSPEED_CONTROLS,
    &FACTIVATEPICKSPHERERADIUS_INTERFACE,
    &FKEYREPEATTIME_INTERFACE,
    &FKEYREPEATINTERVAL_INTERFACE,
    &FMENUPLAYERLIGHTAMBIENTRED_INTERFACE,
    &FMENUPLAYERLIGHTAMBIENTGREEN_INTERFACE,
    &FMENUPLAYERLIGHTAMBIENTBLUE_INTERFACE,
    &FMENUPLAYERLIGHTDIFFUSERED_INTERFACE,
    &FMENUPLAYERLIGHTDIFFUSEGREEN_INTERFACE,
    &FMENUPLAYERLIGHTDIFFUSEBLUE_INTERFACE,
    &FXENONMENUSTICKSPEEDMAXMOD_CONTROLS,
    &FCREDITSSCROLLSPEED_MENU,
    &FHACKINGMINSKILLEASY_HACKING,
    &FHACKINGMINSKILLAVERAGE_HACKING,
    &FHACKINGMINSKILLHARD_HACKING,
    &FHACKINGMINSKILLVERYHARD_HACKING,
    &FXENONMENUSTICKSPEEDPLAYERROTMOD_CONTROLS,
    &FHUDSHAKEMULT_INTERFACE,
    &FLOADINGTEXTUPDATEINTERVAL_LOADING,
    &FLOADINGBKGDUPDATEINTERVAL_LOADING,
    &FMAINMENUBKGDUPDATEINTERVAL_LOADING,
    &FLOADINGINITUPDATEINTERVAL_LOADING,
    &FRSMSTARTINGZOOM_INTERFACE,
    &FRSMFACESLIDERDEFAULTMIN_INTERFACE,
    &FRSMFACESLIDERDEFAULTMAX_INTERFACE,
    &FGAMMAMIN_DISPLAY,
    &FGAMMAMAX_DISPLAY,
    &FOBJECTLODMAX_LOD,
    &FOBJECTLODDEFAULT_LOD,
    &FITEMLODMAX_LOD,
    &FITEMLODDEFAULT_LOD,
    &FACTORLODMIN_LOD,
    &FACTORLODMAX_LOD,
    &FACTORLODDEFAULT_LOD,
    &FSURGERYSKINSCALE_SURGERY3D,
    &FSURGERYSKINZOOM_SURGERY3D,
    &FSURGERYSKINHPOS_SURGERY3D,
    &FSURGERYPLAYERZOOM_SURGERY3D,
    &FSURGERYPLAYERDEFAULTHPOS_SURGERY3D,
    &FSURGERYPLAYERDEFAULTVPOS_SURGERY3D,
    &FSURGERYPLAYERDEFAULTSCALE_SURGERY3D,
    &FHUDSHUDDERDEFAULTFREQUENCYX_INTERFACEFX,
    &FHUDSHUDDERDEFAULTFREQUENCYY_INTERFACEFX,
    &FHUDSHUDDERDEFAULTDURATION_INTERFACEFX,
    &FHUDSHUDDERDEFAULTINTENSITY_INTERFACEFX,
    &FBLURRADIUSHUD_INTERFACEFX,
    &FBLURINTENSITYHUD_INTERFACEFX,
    &FBLURRADIUSMENUS_INTERFACEFX,
    &FBLURINTENSITYMENUS_INTERFACEFX,
    &FSCANLINEFREQUENCYPIPBOY_PIPBOY,
    &FBLURRADIUSPIPBOY_PIPBOY,
    &FTABKNOBMOVERATE_PIPBOY,
    &FTABKNOBMINPOSITION_PIPBOY,
    &FTABKNOBMAXPOSITION_PIPBOY,
    &FSCROLLKNOBINCREMENT_PIPBOY,
    &FSCROLLKNOBRATE_PIPBOY,
    &FLIGHTEFFECTFADEDURATION_PIPBOY,
    &FLIGHTEFFECTLIGHTFADEDURATION_PIPBOY,
    &FDEFAULTBURSTDURATION_INTERFACEFX,
    &FDEFAULTBURSTINTENSITY_INTERFACEFX,
    &FMINIBURSTDURATION_INTERFACEFX,
    &FMINIBURSTINTENSITY_INTERFACEFX,
    &FDEFAULTVERTHOLDDURATION_INTERFACEFX,
    &FDEFAULTVERTHOLDSPEED_INTERFACEFX,
    &FDEFAULTSHUDDERDURATION_INTERFACEFX,
    &FDEFAULTSHUDDERINTENSITY_INTERFACEFX,
    &FDEFAULTSHUDDERFREQUENCY_INTERFACEFX,
    &FPULSEBRIGHTENINTENSITY_INTERFACEFX,
    &FPULSERADIUSINTENSITY_INTERFACEFX,
    &FPULSERATE_INTERFACEFX,
    &FVERTHOLDCHANCE_INTERFACEFX,
    &FSHUDDERCHANCE_INTERFACEFX,
    &FSCREENLIGHTBURSTMODIFIER_INTERFACEFX,
    &FSCREENLIGHTVERTHOLDRATE_INTERFACEFX,
    &FSCREENLIGHTBASEINTENSITY_INTERFACEFX,
    &FSCREENLIGHTRADIUS_INTERFACEFX,
    &FDEFAULTBLURRADIUS_INTERFACEFX,
    &FDEFAULTBLURINTENSITY_INTERFACEFX,
    &FDEFAULTSCANLINEFREQUENCY_INTERFACEFX,
    &FDISTORTVERTICALSCALE_INTERFACEFX,
    &FDISTORTDURATION_INTERFACEFX,
    &FRACESEXMENUDISTORTDURATION_RENDEREDMENUS,
    &FRACESEXMENUVPOS_RENDEREDTERMINAL,
    &FRACESEXMENUZOOM_RENDEREDTERMINAL,
    &FRACESEXMENUSCALE_RENDEREDTERMINAL,
    &FRENDEREDTERMINALSCANLINESCALE_RENDEREDTERMINAL,
    &FRENDEREDTERMINALZOOM_RENDEREDTERMINAL,
    &FRENDEREDTERMINALVPOS_RENDEREDTERMINAL,
    &FRENDEREDTERMINALFOV_RENDEREDTERMINAL,
    &FSCREENLIGHTBASEINTENSITY_RENDEREDTERMINAL,
    &FSCREENLIGHTRADIUS_RENDEREDTERMINAL,
    &FSCANLINEFREQUENCY_VATS,
    &FBLURRADIUS_VATS,
    &FBLURINTENSITY_VATS,
    &FDISTORTVERTICALSCALE_VATS,
    &FDISTORTDURATION_VATS,
    &FSCANMODEDURATION_VATS,
    &FSCANMODEVERTICALSCALE_VATS,
    &FSCANMODESCANLINEFREQUENCY_VATS,
    &FBURSTDURATION_VATS,
    &FBURSTINTENSITY_VATS,
    &FPULSEINTENSITY_VATS,
    &FPULSERADIUS_VATS,
    &FPULSERATE_VATS,
    &FVATSTARGETPULSERATE_VATS,
    &FVATSCOLORR_VATS,
    &FVATSCOLORG_VATS,
    &FVATSCOLORB_VATS,
    &FMAINMENUMUSICVOLUME_AUDIO,
    &FASFADEINTIME_AUDIO,
    &FASFADEOUTTIME_AUDIO,
    &FREGIONLOOPFADEINTIME_AUDIO,
    &FRADIOSTATICATOUTERRADIUSPCT_AUDIO,
    &FRADIODIALOGMUTE_AUDIO,
    &FCREATURERADIOMIN_AUDIO,
    &FCREATURERADIOMAX_AUDIO,
    &FWOODMEDIUMMASSMIN_AUDIO,
    &FWOODLARGEMASSMIN_AUDIO,
    &FSTONEMEDIUMMASSMIN_AUDIO,
    &FSTONELARGEMASSMIN_AUDIO,
    &FEARTHMEDIUMMASSMIN_AUDIO,
    &FEARTHLARGEMASSMIN_AUDIO,
    &FSKINMEDIUMMASSMIN_AUDIO,
    &FSKINLARGEMASSMIN_AUDIO,
    &FCHAINMEDIUMMASSMIN_AUDIO,
    &FCHAINLARGEMASSMIN_AUDIO,
    &FMETALMEDIUMMASSMIN_AUDIO,
    &FMETALLARGEMASSMIN_AUDIO,
    &FGLASSMEDIUMMASSMIN_AUDIO,
    &FGLASSLARGEMASSMIN_AUDIO,
    &FMEDIUMWEAPONWEIGHTMIN_AUDIO,
    &FLARGEWEAPONWEIGHTMIN_AUDIO,
    &FMEDIUMWEAPONSPEEDMAX_AUDIO,
    &FLARGEWEAPONSPEEDMAX_AUDIO,
    &FCOLLISIONSOUNDHEAVYTHRESHOLD_AUDIO,
    &FPLAYERFOOTVOLUME_AUDIO,
    &FMAXFOOTSTEPDISTANCE_AUDIO,
    &FLOCALTREEMIPMAPLODBIAS_SPEEDTREE,
    &FLODTREEMIPMAPLODBIAS_SPEEDTREE,
    &FLODLANDDROPAMOUNT_LOD,
    &FMENUBGBLURRADIUS_INTERFACE,
    &FSCOPESCISSORAMOUNT_DISPLAY,
    &FUPGRADETEXTURESDISTANCE_GENERAL,
    &FDEGRADETEXTURESDISTANCE_GENERAL,
    &FHITVECTORDELAY_COMBAT,
    &FJUMPANIMDELAY_HAVOK,
    &FUPDATEDELAYSECONDSMAX_HEADTRACKING,
    &FUPDATEDELAYNEWTARGETSECONDSMIN_HEADTRACKING,
    &FUPDATEDELAYNEWTARGETSECONDSMAX_HEADTRACKING,
    &FHARDLANDINGDAMAGETHRESHOLD_AUDIO,
    &FHEALTHBARWIDTH_GAMEPLAY,
    &FHEALTHBARHEIGHT_GAMEPLAY,
    &FHEALTHBAREMITTANCETIME_GAMEPLAY,
    &FHEALTHBAREMITTANCEFADETIME_GAMEPLAY,
    &FINIDETECTDOORSFORPATHINGTIME_PATHING,
    &FAIMUPDEGREES_COMBAT,
    &FAIMDOWNDEGREES_COMBAT,
    &FAIMCHASELOOKINGMULT_COMBAT,
    &FCAMERACASTERSIZE_HAVOK,
    &FANALOGMAXRUNZONEPERCENT_CONTROLS,
    &FANALOGRUNZONEPERCENT_CONTROLS,
    &FMINANALOGWALKSPEED_CONTROLS,
    &FMAXANALOGWALKSPEED_CONTROLS,
    &FMINANALOGRUNSPEED_CONTROLS,
    &FMOUSESENSITIVITY_CONTROLS,
    &FJOYSTICKLOOKUDMULT_CONTROLS,
    &FJOYSTICKLOOKLRMULT_CONTROLS,
    &FPC360CONTROLLERMOUSEXMULT,
    &FPC360CONTROLLERMOUSEYMULT,
    &FDLGFOCUS_INTERFACE,
    &FDLGLOOKDEGSTART_INTERFACE,
    &FDLGLOOKDEGSTOP_INTERFACE,
    &FDLGHEADINGDEGSTART_INTERFACE,
    &FDLGHEADINGDEGSTOP_INTERFACE,
    &FDLGLOOKADJ_INTERFACE,
    &FDLGLOOKMULT_INTERFACE,
    &FIRONSIGHTSZOOMDEFAULT_COMBAT,
    &FZOOM3RDPERSONSNAPDIST_GENERAL,
    &FFORWARDBIAS_CONTROLS,
    &FXENONMINLOOKSPEED_CONTROLS,
    &FXENONHORIZLOOKSPEED_CONTROLS,
    &FXENONVERTLOOKSPEED_CONTROLS,
    &FPLAYERCHARACTERTURNMULT_CONTROLS,
    &FHIPERFPCTARGETLOSTIMER_COMBAT,
    &FLOWPERFPCTARGETLOSTIMER_COMBAT,
    &FHIPERFNPCTARGETLOSTIMER_COMBAT,
    &FLOWPERFCOMBATANTVOICEDISTANCE,
    &FDEBUGCOMBATTEXTSIZE_COMBAT,
    &FDEBUGCOMBATPROJECTILELOSTIME_COMBAT,
    &FPROJECTILEDEBUGDURATION_COMBAT,
    &FVATSLIGHTDISTANCE_VATS,
    &FVATSLIGHTELEVATION_VATS,
    &FAVOIDANCEDEFAULTWAITTIME_PATHFINDING,
    &FAVOIDANCEMINWAITTIME_PATHFINDING,
    &FAVOIDANCEIGNORETIME_PATHFINDING,
    &FAVOIDANCEIGNOREMINTIME_PATHFINDING,
    &FAVOIDANCETIMECHECK_PATHFINDING,
    &FAVOIDANCEDETECTIONTIME_PATHFINDING,
    &FAVOIDANCECONEANGLE_PATHFINDING,
    &FAVOIDANCEWIDERCONEANGLE_PATHFINDING,
    &FAVOIDANCEAVOIDNODECOST,
    &FAVOIDANCEAVOIDALLRADIUS_PATHFINDING,
    &FAITURNSPEEDSCALE_PATHFINDING,
    &FAICOMBATTURNSPEEDSCALE_PATHFINDING,
    &FCREATURETURNSPEEDSCALE_PATHFINDING,
    &FCREATURECOMBATTURNSPEEDSCALE_PATHFINDING,
    &FLODACTORAVOIDANCEDISTANCE_GENERAL,
    &FROTATIONSPEEDINCREASE_PATHFINDING,
    &FTIMEPERSUBSTEP_HAVOK,
    &FMAXTIME_HAVOK,
    &FCAMERADIST_RAGDOLLANIM,
    &FHIERARCHYGAIN_RAGDOLLANIM,
    &FVELOCITYGAIN_RAGDOLLANIM,
    &FPOSITIONGAIN_RAGDOLLANIM,
    &FPOSITIONMAXLINEARVELOCITY_RAGDOLLANIM,
    &FPOSITIONMAXANGULARVELOCITY_RAGDOLLANIM,
    &FSNAPGAIN_RAGDOLLANIM,
    &FSNAPMAXLINEARVELOCITY_RAGDOLLANIM,
    &FSNAPMAXANGULARVELOCITY_RAGDOLLANIM,
    &FSNAPMAXLINEARDISTANCE_RAGDOLLANIM,
    &FMAXTRACKINGDIST_LOOKIK,
    &FMINTRACKINGDIST_LOOKIK,
    &FANGLEMAX_LOOKIK,
    &FEASEANGLESHUTOFF_LOOKIK,
    &FONOFFGAIN_FOOTIK,
    &FGROUNDASCENDINGGAIN_FOOTIK,
    &FGROUNDDESCENDINGGAIN_FOOTIK,
    &FFOOTRAISEDGAIN_FOOTIK,
    &FORIGINALGROUNDHEIGHTMS_FOOTIK,
    &FANKLEOFFSET_FOOTIK,
    &FPELVISUPDOWNBIAS_FOOTIK,
    &FPELVISOFFSETDAMPING_FOOTIK,
    &FVERTERRORGAIN_FOOTIK,
    &FCONTROLLERTETHERLEN_FOOTIK,
    &FMAXSTEPVERTERROR_FOOTIK,
    &FMAXFOOTCASTMILLISEC_FOOTIK,
    &FDRIVEGAIN_GRABIK,
    &FRAGDOLLFEEDBACK_FOOTIK,
    &FCHARCONTROLLERWARPDISTSQR_HAVOK,
    &FDESIREDVEL_RAGDOLLANIM,
    &FIMPULSELIMIT_RAGDOLLANIM,
    &FDETECTIONUPDATETIMESEC_RAGDOLLANIM,
    &FNOLODFARDISTANCEMIN_DISPLAY,
    &FNOLODFARDISTANCEMAX_DISPLAY,
    &FNEARDISTANCE_DISPLAY,
    &FDEFAULTFOV_DISPLAY,
    &FDEFAULTWORLDFOV_DISPLAY,
    &FDEFAULT1STPERSONFOV_DISPLAY,
    &FPIPBOY1STPERSONFOV_DISPLAY,
    &FLODMULTTREES_LOD,
    &FRENDERDEPTHMAXDEPTH_IMAGESPACE,
    &FDIALOGMINDISTANCE_AUDIO,
    &FDIALOGMAXDISTANCE_AUDIO,
    &FDEFAULTFOOTVOLUME_AUDIO,
    &FDEFAULTVOICEVOLUME_AUDIO,
    &FDEFAULTMUSICVOLUME_AUDIO,
    &FDEFAULTRADIOVOLUME_AUDIO,
    &FDIALOGUEFADEDECIBELS_AUDIO,
    &FDIALOGUEFADESECONDSIN_AUDIO,
    &FFILTERDISTORTIONGAIN_AUDIO,
    &FFILTERPEQGAIN_AUDIO,
    &FFOREGROUNDMOUSEMULT_CONTROLS,
    &FFOREGROUNDMOUSEBASE_CONTROLS,
    &FFOREGROUNDMOUSEACCELTOP_CONTROLS,
    &FFOREGROUNDMOUSEACCELBASE_CONTROLS,
];

/// 静的初期化子 (原典 VA 0x00c85a20): `fLODBoundRadiusMult:LOD` を構築し登録する。
pub fn initialize_lod_bound_radius_mult_lod() {
    register_float_setting(&FLODBOUNDRADIUSMULT_LOD);
}

/// 静的初期化子 (原典 VA 0x00c85a50): `fLODFadeOutPercent:LOD` を構築し登録する。
pub fn initialize_lod_fade_out_percent_lod() {
    register_float_setting(&FLODFADEOUTPERCENT_LOD);
}

/// 静的初期化子 (原典 VA 0x00c85da0): `fMoveLimitMass:HAVOK` を構築し登録する。
pub fn initialize_move_limit_mass_havok() {
    register_float_setting(&FMOVELIMITMASS_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c85df0): `fMaxPickTime:HAVOK` を構築し登録する。
pub fn initialize_max_pick_time_havok() {
    register_float_setting(&FMAXPICKTIME_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c85e20): `fMaxPickTimeVATS:HAVOK` を構築し登録する。
pub fn initialize_max_pick_time_vats_havok() {
    register_float_setting(&FMAXPICKTIMEVATS_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c85e50): `fMaxPickTimeDebug:HAVOK` を構築し登録する。
pub fn initialize_max_pick_time_debug_havok() {
    register_float_setting(&FMAXPICKTIMEDEBUG_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c85e80): `fMaxPickTimeDebugVATS:HAVOK` を構築し登録する。
pub fn initialize_max_pick_time_debug_vats_havok() {
    register_float_setting(&FMAXPICKTIMEDEBUGVATS_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c85ed0): `fChaseDeltaMult:HAVOK` を構築し登録する。
pub fn initialize_chase_delta_mult_havok() {
    register_float_setting(&FCHASEDELTAMULT_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c85fc0): `fDistanceMultiplier:LOD` を構築し登録する。
pub fn initialize_distance_multiplier_lod() {
    register_float_setting(&FDISTANCEMULTIPLIER_LOD);
}

/// 静的初期化子 (原典 VA 0x00c85ff0): `fFadeOutThreshold:LOD` を構築し登録する。
pub fn initialize_fade_out_threshold_lod() {
    register_float_setting(&FFADEOUTTHRESHOLD_LOD);
}

/// 静的初期化子 (原典 VA 0x00c86020): `fFadeInThreshold:LOD` を構築し登録する。
pub fn initialize_fade_in_threshold_lod() {
    register_float_setting(&FFADEINTHRESHOLD_LOD);
}

/// 静的初期化子 (原典 VA 0x00c86050): `fFadeInTime:LOD` を構築し登録する。
pub fn initialize_fade_in_time_lod() {
    register_float_setting(&FFADEINTIME_LOD);
}

/// 静的初期化子 (原典 VA 0x00c86080): `fFadeOutTime:LOD` を構築し登録する。
pub fn initialize_fade_out_time_lod() {
    register_float_setting(&FFADEOUTTIME_LOD);
}

/// 静的初期化子 (原典 VA 0x00c86370): `fLODFadeOutMultActors:LOD` を構築し登録する。
pub fn initialize_lod_fade_out_mult_actors_lod() {
    register_float_setting(&FLODFADEOUTMULTACTORS_LOD);
}

/// 静的初期化子 (原典 VA 0x00c863a0): `fLODFadeOutMultItems:LOD` を構築し登録する。
pub fn initialize_lod_fade_out_mult_items_lod() {
    register_float_setting(&FLODFADEOUTMULTITEMS_LOD);
}

/// 静的初期化子 (原典 VA 0x00c863d0): `fLODFadeOutMultObjects:LOD` を構築し登録する。
pub fn initialize_lod_fade_out_mult_objects_lod() {
    register_float_setting(&FLODFADEOUTMULTOBJECTS_LOD);
}

/// 静的初期化子 (原典 VA 0x00c8a640): `fAnimationDefaultBlend:General` を構築し登録する。
pub fn initialize_animation_default_blend_general() {
    register_float_setting(&FANIMATIONDEFAULTBLEND_GENERAL);
}

/// 静的初期化子 (原典 VA 0x00c8a900): `fDecalLifetime:Display` を構築し登録する。
pub fn initialize_decal_lifetime_display() {
    register_float_setting(&FDECALLIFETIME_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8b300): `fMsRefCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_ref_count_budget_caps() {
    register_float_setting(&FMSREFCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b330): `fMsActorRefCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_actor_ref_count_budget_caps() {
    register_float_setting(&FMSACTORREFCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b360): `fMsActiveRefCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_active_ref_count_budget_caps() {
    register_float_setting(&FMSACTIVEREFCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b390): `fMsAnimatedObjectsCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_animated_objects_count_budget_caps() {
    register_float_setting(&FMSANIMATEDOBJECTSCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b3c0): `fMsParticlesCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_particles_count_budget_caps() {
    register_float_setting(&FMSPARTICLESCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b3f0): `fMsEmittersCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_emitters_count_budget_caps() {
    register_float_setting(&FMSEMITTERSCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b420): `fMsGeometryCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_geometry_count_budget_caps() {
    register_float_setting(&FMSGEOMETRYCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b450): `fMsTriangleCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_triangle_count_budget_caps() {
    register_float_setting(&FMSTRIANGLECOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b480): `fMsWaterCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_water_count_budget_caps() {
    register_float_setting(&FMSWATERCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b4b0): `fMsLightExcessGeometry:BudgetCaps` を構築し登録する。
pub fn initialize_ms_light_excess_geometry_budget_caps() {
    register_float_setting(&FMSLIGHTEXCESSGEOMETRY_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b4e0): `fMsLightCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_light_count_budget_caps() {
    register_float_setting(&FMSLIGHTCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b510): `fMsDecalCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_decal_count_budget_caps() {
    register_float_setting(&FMSDECALCOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b540): `fMsHavokTriCount:BudgetCaps` を構築し登録する。
pub fn initialize_ms_havok_tri_count_budget_caps() {
    register_float_setting(&FMSHAVOKTRICOUNT_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8b570): `fMaxMsUsagePerFrame:BudgetCaps` を構築し登録する。
pub fn initialize_max_ms_usage_per_frame_budget_caps() {
    register_float_setting(&FMAXMSUSAGEPERFRAME_BUDGETCAPS);
}

/// 静的初期化子 (原典 VA 0x00c8bb90): `fSD:HAVOK` を構築し登録する。
pub fn initialize_sd_havok() {
    register_float_setting(&FSD_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c8bbc0): `fSE:HAVOK` を構築し登録する。
pub fn initialize_se_havok() {
    register_float_setting(&FSE_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c8bbf0): `fOD:HAVOK` を構築し登録する。
pub fn initialize_od_havok() {
    register_float_setting(&FOD_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c8bc20): `fRF:HAVOK` を構築し登録する。
pub fn initialize_rf_havok() {
    register_float_setting(&FRF_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c8c080): `fDialogueHeadPitchExaggeration:Audio` を構築し登録する。
pub fn initialize_dialogue_head_pitch_exaggeration_audio() {
    register_float_setting(&FDIALOGUEHEADPITCHEXAGGERATION_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00c8c0b0): `fDialogueHeadRollExaggeration:Audio` を構築し登録する。
pub fn initialize_dialogue_head_roll_exaggeration_audio() {
    register_float_setting(&FDIALOGUEHEADROLLEXAGGERATION_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00c8c0e0): `fDialogueHeadYawExaggeration:Audio` を構築し登録する。
pub fn initialize_dialogue_head_yaw_exaggeration_audio() {
    register_float_setting(&FDIALOGUEHEADYAWEXAGGERATION_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00c8c970): `fBlurRadius:BlurShader` を構築し登録する。
pub fn initialize_blur_radius_blur_shader() {
    register_float_setting(&FBLURRADIUS_BLURSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8c9c0): `fAlphaAddInterior:BlurShader` を構築し登録する。
pub fn initialize_alpha_add_interior_blur_shader() {
    register_float_setting(&FALPHAADDINTERIOR_BLURSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8c9f0): `fAlphaAddExterior:BlurShader` を構築し登録する。
pub fn initialize_alpha_add_exterior_blur_shader() {
    register_float_setting(&FALPHAADDEXTERIOR_BLURSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8ca50): `fSkyBrightness:BlurShader` を構築し登録する。
pub fn initialize_sky_brightness_blur_shader() {
    register_float_setting(&FSKYBRIGHTNESS_BLURSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8cae0): `fHitTexOffset:GethitShader` を構築し登録する。
pub fn initialize_hit_tex_offset_gethit_shader() {
    register_float_setting(&FHITTEXOFFSET_GETHITSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8cb10): `fBlockedTexOffset:GethitShader` を構築し登録する。
pub fn initialize_blocked_tex_offset_gethit_shader() {
    register_float_setting(&FBLOCKEDTEXOFFSET_GETHITSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8cb40): `fBlurAmmount:GethitShader` を構築し登録する。
pub fn initialize_blur_ammount_gethit_shader() {
    register_float_setting(&FBLURAMMOUNT_GETHITSHADER);
}

/// 静的初期化子 (原典 VA 0x00c8cce0): `fBlurRadius:BlurShaderHDR` を構築し登録する。
pub fn initialize_blur_radius_blur_shader_hdr() {
    register_float_setting(&FBLURRADIUS_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cd10): `fBrightClamp:BlurShaderHDR` を構築し登録する。
pub fn initialize_bright_clamp_blur_shader_hdr() {
    register_float_setting(&FBRIGHTCLAMP_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cd40): `fBrightScale:BlurShaderHDR` を構築し登録する。
pub fn initialize_bright_scale_blur_shader_hdr() {
    register_float_setting(&FBRIGHTSCALE_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cda0): `fSkyBrightness:BlurShaderHDR` を構築し登録する。
pub fn initialize_sky_brightness_blur_shader_hdr() {
    register_float_setting(&FSKYBRIGHTNESS_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8ce30): `fSunlightDimmer:BlurShaderHDR` を構築し登録する。
pub fn initialize_sunlight_dimmer_blur_shader_hdr() {
    register_float_setting(&FSUNLIGHTDIMMER_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8ce60): `fEyeAdaptSpeed:BlurShaderHDR` を構築し登録する。
pub fn initialize_eye_adapt_speed_blur_shader_hdr() {
    register_float_setting(&FEYEADAPTSPEED_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cec0): `fTreeDimmer:BlurShaderHDR` を構築し登録する。
pub fn initialize_tree_dimmer_blur_shader_hdr() {
    register_float_setting(&FTREEDIMMER_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cef0): `fGrassDimmer:BlurShaderHDR` を構築し登録する。
pub fn initialize_grass_dimmer_blur_shader_hdr() {
    register_float_setting(&FGRASSDIMMER_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cf50): `fTargetLUM:BlurShaderHDR` を構築し登録する。
pub fn initialize_target_lum_blur_shader_hdr() {
    register_float_setting(&FTARGETLUM_BLURSHADERHDR);
}

/// 静的初期化子 (原典 VA 0x00c8cfa0): `fBlurRadius:BlurShaderHDRInterior` を構築し登録する。
pub fn initialize_blur_radius_blur_shader_hdr_interior() {
    register_float_setting(&FBLURRADIUS_BLURSHADERHDRINTERIOR);
}

/// 静的初期化子 (原典 VA 0x00c8cfd0): `fBrightClamp:BlurShaderHDRInterior` を構築し登録する。
pub fn initialize_bright_clamp_blur_shader_hdr_interior() {
    register_float_setting(&FBRIGHTCLAMP_BLURSHADERHDRINTERIOR);
}

/// 静的初期化子 (原典 VA 0x00c8d000): `fBrightScale:BlurShaderHDRInterior` を構築し登録する。
pub fn initialize_bright_scale_blur_shader_hdr_interior() {
    register_float_setting(&FBRIGHTSCALE_BLURSHADERHDRINTERIOR);
}

/// 静的初期化子 (原典 VA 0x00c8d030): `fEyeAdaptSpeed:BlurShaderHDRInterior` を構築し登録する。
pub fn initialize_eye_adapt_speed_blur_shader_hdr_interior() {
    register_float_setting(&FEYEADAPTSPEED_BLURSHADERHDRINTERIOR);
}

/// 静的初期化子 (原典 VA 0x00c8d0f0): `fLightLODDefaultStartFade:Display` を構築し登録する。
pub fn initialize_light_lod_default_start_fade_display() {
    register_float_setting(&FLIGHTLODDEFAULTSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d120): `fLightLODStartFade:Display` を構築し登録する。
pub fn initialize_light_lod_start_fade_display() {
    register_float_setting(&FLIGHTLODSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d150): `fLightLODRange:Display` を構築し登録する。
pub fn initialize_light_lod_range_display() {
    register_float_setting(&FLIGHTLODRANGE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d180): `fLightLODMinStartFade:Display` を構築し登録する。
pub fn initialize_light_lod_min_start_fade_display() {
    register_float_setting(&FLIGHTLODMINSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d1b0): `fLightLODMaxStartFade:Display` を構築し登録する。
pub fn initialize_light_lod_max_start_fade_display() {
    register_float_setting(&FLIGHTLODMAXSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d1e0): `fShadowLODDefaultStartFade:Display` を構築し登録する。
pub fn initialize_shadow_lod_default_start_fade_display() {
    register_float_setting(&FSHADOWLODDEFAULTSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d210): `fShadowLODStartFade:Display` を構築し登録する。
pub fn initialize_shadow_lod_start_fade_display() {
    register_float_setting(&FSHADOWLODSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d240): `fShadowLODRange:Display` を構築し登録する。
pub fn initialize_shadow_lod_range_display() {
    register_float_setting(&FSHADOWLODRANGE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d270): `fShadowLODMinStartFade:Display` を構築し登録する。
pub fn initialize_shadow_lod_min_start_fade_display() {
    register_float_setting(&FSHADOWLODMINSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d2a0): `fShadowLODMaxStartFade:Display` を構築し登録する。
pub fn initialize_shadow_lod_max_start_fade_display() {
    register_float_setting(&FSHADOWLODMAXSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d2d0): `fSpecularLODDefaultStartFade:Display` を構築し登録する。
pub fn initialize_specular_lod_default_start_fade_display() {
    register_float_setting(&FSPECULARLODDEFAULTSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d300): `fSpecularLODStartFade:Display` を構築し登録する。
pub fn initialize_specular_lod_start_fade_display() {
    register_float_setting(&FSPECULARLODSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d330): `fSpecularLODRange:Display` を構築し登録する。
pub fn initialize_specular_lod_range_display() {
    register_float_setting(&FSPECULARLODRANGE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d360): `fSpecularLODMinStartFade:Display` を構築し登録する。
pub fn initialize_specular_lod_min_start_fade_display() {
    register_float_setting(&FSPECULARLODMINSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d390): `fSpecularLODMaxStartFade:Display` を構築し登録する。
pub fn initialize_specular_lod_max_start_fade_display() {
    register_float_setting(&FSPECULARLODMAXSTARTFADE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d3c0): `fEnvMapLOD1:Display` を構築し登録する。
pub fn initialize_env_map_lod1_display() {
    register_float_setting(&FENVMAPLOD1_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d3f0): `fEnvMapLOD2:Display` を構築し登録する。
pub fn initialize_env_map_lod2_display() {
    register_float_setting(&FENVMAPLOD2_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d420): `fEyeEnvMapLOD1:Display` を構築し登録する。
pub fn initialize_eye_env_map_lod1_display() {
    register_float_setting(&FEYEENVMAPLOD1_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d450): `fEyeEnvMapLOD2:Display` を構築し登録する。
pub fn initialize_eye_env_map_lod2_display() {
    register_float_setting(&FEYEENVMAPLOD2_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d480): `fDecalLOD0:Display` を構築し登録する。
pub fn initialize_decal_lod0_display() {
    register_float_setting(&FDECALLOD0_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d4b0): `fDecalLOD1:Display` を構築し登録する。
pub fn initialize_decal_lod1_display() {
    register_float_setting(&FDECALLOD1_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d4e0): `fDecalLOD2:Display` を構築し登録する。
pub fn initialize_decal_lod2_display() {
    register_float_setting(&FDECALLOD2_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d510): `fSkinnedDecalLOD0:Display` を構築し登録する。
pub fn initialize_skinned_decal_lod0_display() {
    register_float_setting(&FSKINNEDDECALLOD0_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d540): `fSkinnedDecalLOD1:Display` を構築し登録する。
pub fn initialize_skinned_decal_lod1_display() {
    register_float_setting(&FSKINNEDDECALLOD1_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d570): `fSkinnedDecalLOD2:Display` を構築し登録する。
pub fn initialize_skinned_decal_lod2_display() {
    register_float_setting(&FSKINNEDDECALLOD2_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d610): `fLandLOFadeSeconds:Display` を構築し登録する。
pub fn initialize_land_lo_fade_seconds_display() {
    register_float_setting(&FLANDLOFADESECONDS_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00c8d920): `fInterfaceTintR:Interface` を構築し登録する。
pub fn initialize_interface_tint_r_interface() {
    register_float_setting(&FINTERFACETINTR_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00c8d950): `fInterfaceTintG:Interface` を構築し登録する。
pub fn initialize_interface_tint_g_interface() {
    register_float_setting(&FINTERFACETINTG_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00c8d980): `fInterfaceTintB:Interface` を構築し登録する。
pub fn initialize_interface_tint_b_interface() {
    register_float_setting(&FINTERFACETINTB_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00c8eb00): `fSurfaceTileSize:Water` を構築し登録する。
pub fn initialize_surface_tile_size_water() {
    register_float_setting(&FSURFACETILESIZE_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8eb30): `fTileTextureDivisor:Water` を構築し登録する。
pub fn initialize_tile_texture_divisor_water() {
    register_float_setting(&FTILETEXTUREDIVISOR_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8ed40): `fWadingWaterQuadSize:Water` を構築し登録する。
pub fn initialize_wading_water_quad_size_water() {
    register_float_setting(&FWADINGWATERQUADSIZE_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8ed70): `fWadingWaterTextureRes:Water` を構築し登録する。
pub fn initialize_wading_water_texture_res_water() {
    register_float_setting(&FWADINGWATERTEXTURERES_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8eda0): `fWaterGroupHeightRange:Water` を構築し登録する。
pub fn initialize_water_group_height_range_water() {
    register_float_setting(&FWATERGROUPHEIGHTRANGE_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8ee10): `fExteriorWaterReflectionThreshold:Water` を構築し登録する。
pub fn initialize_exterior_water_reflection_threshold_water() {
    register_float_setting(&FEXTERIORWATERREFLECTIONTHRESHOLD_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8ee40): `fInteriorWaterReflectionThreshold:Water` を構築し登録する。
pub fn initialize_interior_water_reflection_threshold_water() {
    register_float_setting(&FINTERIORWATERREFLECTIONTHRESHOLD_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8ef40): `fNearWaterUnderwaterFreq:Water` を構築し登録する。
pub fn initialize_near_water_underwater_freq_water() {
    register_float_setting(&FNEARWATERUNDERWATERFREQ_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8ef70): `fNearWaterUnderwaterVolume:Water` を構築し登録する。
pub fn initialize_near_water_underwater_volume_water() {
    register_float_setting(&FNEARWATERUNDERWATERVOLUME_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8efa0): `fNearWaterIndoorTolerance:Water` を構築し登録する。
pub fn initialize_near_water_indoor_tolerance_water() {
    register_float_setting(&FNEARWATERINDOORTOLERANCE_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8efd0): `fNearWaterOutdoorTolerance:Water` を構築し登録する。
pub fn initialize_near_water_outdoor_tolerance_water() {
    register_float_setting(&FNEARWATEROUTDOORTOLERANCE_WATER);
}

/// 静的初期化子 (原典 VA 0x00c8f0f0): `fRefractionWaterPlaneBias:Water` を構築し登録する。
pub fn initialize_refraction_water_plane_bias_water() {
    register_float_setting(&FREFRACTIONWATERPLANEBIAS_WATER);
}

/// 静的初期化子 (原典 VA 0x00c94b90): `fWaveOffsetRange:Grass` を構築し登録する。
pub fn initialize_wave_offset_range_grass() {
    register_float_setting(&FWAVEOFFSETRANGE_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c95450): `fFlickerMovement:bLightAttenuation` を構築し登録する。
pub fn initialize_flicker_movement_b_light_attenuation() {
    register_float_setting(&FFLICKERMOVEMENT_BLIGHTATTENUATION);
}

/// 静的初期化子 (原典 VA 0x00c954c0): `fLinearValue:bLightAttenuation` を構築し登録する。
pub fn initialize_linear_value_b_light_attenuation() {
    register_float_setting(&FLINEARVALUE_BLIGHTATTENUATION);
}

/// 静的初期化子 (原典 VA 0x00c954f0): `fQuadraticValue:bLightAttenuation` を構築し登録する。
pub fn initialize_quadratic_value_b_light_attenuation() {
    register_float_setting(&FQUADRATICVALUE_BLIGHTATTENUATION);
}

/// 静的初期化子 (原典 VA 0x00c96f00): `fLandTextureTilingMult:Landscape` を構築し登録する。
pub fn initialize_land_texture_tiling_mult_landscape() {
    register_float_setting(&FLANDTEXTURETILINGMULT_LANDSCAPE);
}

/// 静的初期化子 (原典 VA 0x00c96fb0): `fTexturePctThreshold:Grass` を構築し登録する。
pub fn initialize_texture_pct_threshold_grass() {
    register_float_setting(&FTEXTUREPCTTHRESHOLD_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97a90): `fGrassMinStartFadeDistance:Grass` を構築し登録する。
pub fn initialize_grass_min_start_fade_distance_grass() {
    register_float_setting(&FGRASSMINSTARTFADEDISTANCE_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97ac0): `fGrassMaxStartFadeDistance:Grass` を構築し登録する。
pub fn initialize_grass_max_start_fade_distance_grass() {
    register_float_setting(&FGRASSMAXSTARTFADEDISTANCE_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97af0): `fGrassDefaultStartFadeDistance:Grass` を構築し登録する。
pub fn initialize_grass_default_start_fade_distance_grass() {
    register_float_setting(&FGRASSDEFAULTSTARTFADEDISTANCE_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97b20): `fGrassFadeRange:Grass` を構築し登録する。
pub fn initialize_grass_fade_range_grass() {
    register_float_setting(&FGRASSFADERANGE_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97b50): `fGrassStartFadeDistance:Grass` を構築し登録する。
pub fn initialize_grass_start_fade_distance_grass() {
    register_float_setting(&FGRASSSTARTFADEDISTANCE_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97ba0): `fGrassWindMagnitudeMin:Grass` を構築し登録する。
pub fn initialize_grass_wind_magnitude_min_grass() {
    register_float_setting(&FGRASSWINDMAGNITUDEMIN_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c97bd0): `fGrassWindMagnitudeMax:Grass` を構築し登録する。
pub fn initialize_grass_wind_magnitude_max_grass() {
    register_float_setting(&FGRASSWINDMAGNITUDEMAX_GRASS);
}

/// 静的初期化子 (原典 VA 0x00c98b60): `fQuestScriptDelayTime:MAIN` を構築し登録する。
pub fn initialize_quest_script_delay_time_main() {
    register_float_setting(&FQUESTSCRIPTDELAYTIME_MAIN);
}

/// 静的初期化子 (原典 VA 0x00c9c250): `fCameraCasterFadeSittingRadius:HAVOK` を構築し登録する。
pub fn initialize_camera_caster_fade_sitting_radius_havok() {
    register_float_setting(&FCAMERACASTERFADESITTINGRADIUS_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00c9c2d0): `fLandFriction:Landscape` を構築し登録する。
pub fn initialize_land_friction_landscape() {
    register_float_setting(&FLANDFRICTION_LANDSCAPE);
}

/// 静的初期化子 (原典 VA 0x00c9c500): `fMinSoundVel:Audio` を構築し登録する。
pub fn initialize_min_sound_vel_audio() {
    register_float_setting(&FMINSOUNDVEL_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00c9d2e0): `fKnockDownTime:HIT` を構築し登録する。
pub fn initialize_knock_down_time_hit() {
    register_float_setting(&FKNOCKDOWNTIME_HIT);
}

/// 静的初期化子 (原典 VA 0x00c9d310): `fMinVelGain:HIT` を構築し登録する。
pub fn initialize_min_vel_gain_hit() {
    register_float_setting(&FMINVELGAIN_HIT);
}

/// 静的初期化子 (原典 VA 0x00c9d340): `fMinHeirGain:HIT` を構築し登録する。
pub fn initialize_min_heir_gain_hit() {
    register_float_setting(&FMINHEIRGAIN_HIT);
}

/// 静的初期化子 (原典 VA 0x00c9d9f0): `fHighTrans:DEFAULT` を構築し登録する。
pub fn initialize_high_trans_default() {
    register_float_setting(&FHIGHTRANS_DEFAULT);
}

/// 静的初期化子 (原典 VA 0x00c9da20): `fHighRot:DEFAULT` を構築し登録する。
pub fn initialize_high_rot_default() {
    register_float_setting(&FHIGHROT_DEFAULT);
}

/// 静的初期化子 (原典 VA 0x00c9da50): `fLowTrans:DEFAULT` を構築し登録する。
pub fn initialize_low_trans_default() {
    register_float_setting(&FLOWTRANS_DEFAULT);
}

/// 静的初期化子 (原典 VA 0x00c9da80): `fLowRot:DEFAULT` を構築し登録する。
pub fn initialize_low_rot_default() {
    register_float_setting(&FLOWROT_DEFAULT);
}

/// 静的初期化子 (原典 VA 0x00c9dab0): `fPassOutTime:DEFAULT` を構築し登録する。
pub fn initialize_pass_out_time_default() {
    register_float_setting(&FPASSOUTTIME_DEFAULT);
}

/// 静的初期化子 (原典 VA 0x00c9dae0): `fPassOutForce:DEFAULT` を構築し登録する。
pub fn initialize_pass_out_force_default() {
    register_float_setting(&FPASSOUTFORCE_DEFAULT);
}

/// 静的初期化子 (原典 VA 0x00c9f520): `fSunBaseSize:Weather` を構築し登録する。
pub fn initialize_sun_base_size_weather() {
    register_float_setting(&FSUNBASESIZE_WEATHER);
}

/// 静的初期化子 (原典 VA 0x00c9f550): `fSunGlareSize:Weather` を構築し登録する。
pub fn initialize_sun_glare_size_weather() {
    register_float_setting(&FSUNGLARESIZE_WEATHER);
}

/// 静的初期化子 (原典 VA 0x00ccab50): `fMenuBackgroundOpacity:Interface` を構築し登録する。
pub fn initialize_menu_background_opacity_interface() {
    register_float_setting(&FMENUBACKGROUNDOPACITY_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cdf3e0): `fLodDistance:LOD` を構築し登録する。
pub fn initialize_lod_distance_lod() {
    register_float_setting(&FLODDISTANCE_LOD);
}

/// 静的初期化子 (原典 VA 0x00cdf410): `fTalkingDistance:LOD` を構築し登録する。
pub fn initialize_talking_distance_lod() {
    register_float_setting(&FTALKINGDISTANCE_LOD);
}

/// 静的初期化子 (原典 VA 0x00cdff00): `fTreeForceLLA:SpeedTree` を構築し登録する。
pub fn initialize_tree_force_lla_speed_tree() {
    register_float_setting(&FTREEFORCELLA_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cdff30): `fTreeForceCS:SpeedTree` を構築し登録する。
pub fn initialize_tree_force_cs_speed_tree() {
    register_float_setting(&FTREEFORCECS_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cdff60): `fTreeForceBranchDimming:SpeedTree` を構築し登録する。
pub fn initialize_tree_force_branch_dimming_speed_tree() {
    register_float_setting(&FTREEFORCEBRANCHDIMMING_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cdff90): `fTreeForceLeafDimming:SpeedTree` を構築し登録する。
pub fn initialize_tree_force_leaf_dimming_speed_tree() {
    register_float_setting(&FTREEFORCELEAFDIMMING_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cdffc0): `fTreeForceMinBudAngle:SpeedTree` を構築し登録する。
pub fn initialize_tree_force_min_bud_angle_speed_tree() {
    register_float_setting(&FTREEFORCEMINBUDANGLE_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cdfff0): `fTreeForceMaxBudAngle:SpeedTree` を構築し登録する。
pub fn initialize_tree_force_max_bud_angle_speed_tree() {
    register_float_setting(&FTREEFORCEMAXBUDANGLE_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00ce49b0): `fPOVSmootherAvoidNodeCost:Pathfinding` を構築し登録する。
pub fn initialize_pov_smoother_avoid_node_cost_pathfinding() {
    register_float_setting(&FPOVSMOOTHERAVOIDNODECOST_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00ce4c20): `fObstacleUpdateDeltaWhenUnknown:Pathfinding` を構築し登録する。
pub fn initialize_obstacle_update_delta_when_unknown_pathfinding() {
    register_float_setting(&FOBSTACLEUPDATEDELTAWHENUNKNOWN_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00ce4fc0): `fFindClosestEdgesRadius:Pathing` を構築し登録する。
pub fn initialize_find_closest_edges_radius_pathing() {
    register_float_setting(&FFINDCLOSESTEDGESRADIUS_PATHING);
}

/// 静的初期化子 (原典 VA 0x00ce5f80): `fSplitDistanceMult:TerrainManager` を構築し登録する。
pub fn initialize_split_distance_mult_terrain_manager() {
    register_float_setting(&FSPLITDISTANCEMULT_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce5fb0): `fMorphStartDistanceMult:TerrainManager` を構築し登録する。
pub fn initialize_morph_start_distance_mult_terrain_manager() {
    register_float_setting(&FMORPHSTARTDISTANCEMULT_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce5fe0): `fMorphEndDistanceMult:TerrainManager` を構築し登録する。
pub fn initialize_morph_end_distance_mult_terrain_manager() {
    register_float_setting(&FMORPHENDDISTANCEMULT_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6010): `fBlockLoadDistance:TerrainManager` を構築し登録する。
pub fn initialize_block_load_distance_terrain_manager() {
    register_float_setting(&FBLOCKLOADDISTANCE_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6040): `fDefaultBlockLoadDistanceLow:TerrainManager` を構築し登録する。
pub fn initialize_default_block_load_distance_low_terrain_manager() {
    register_float_setting(&FDEFAULTBLOCKLOADDISTANCELOW_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6070): `fLowBlockLoadDistanceLow:TerrainManager` を構築し登録する。
pub fn initialize_low_block_load_distance_low_terrain_manager() {
    register_float_setting(&FLOWBLOCKLOADDISTANCELOW_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce60a0): `fHighBlockLoadDistanceLow:TerrainManager` を構築し登録する。
pub fn initialize_high_block_load_distance_low_terrain_manager() {
    register_float_setting(&FHIGHBLOCKLOADDISTANCELOW_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce60d0): `fBlockLoadDistanceLow:TerrainManager` を構築し登録する。
pub fn initialize_block_load_distance_low_terrain_manager() {
    register_float_setting(&FBLOCKLOADDISTANCELOW_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6100): `fDefaultTreeLoadDistance:TerrainManager` を構築し登録する。
pub fn initialize_default_tree_load_distance_terrain_manager() {
    register_float_setting(&FDEFAULTTREELOADDISTANCE_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6130): `fLowTreeLoadDistance:TerrainManager` を構築し登録する。
pub fn initialize_low_tree_load_distance_terrain_manager() {
    register_float_setting(&FLOWTREELOADDISTANCE_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6160): `fHighTreeLoadDistance:TerrainManager` を構築し登録する。
pub fn initialize_high_tree_load_distance_terrain_manager() {
    register_float_setting(&FHIGHTREELOADDISTANCE_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce6190): `fTreeLoadDistance:TerrainManager` を構築し登録する。
pub fn initialize_tree_load_distance_terrain_manager() {
    register_float_setting(&FTREELOADDISTANCE_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce61c0): `fDetailTextureScale:TerrainManager` を構築し登録する。
pub fn initialize_detail_texture_scale_terrain_manager() {
    register_float_setting(&FDETAILTEXTURESCALE_TERRAINMANAGER);
}

/// 静的初期化子 (原典 VA 0x00ce62d0): `fMenuPackerBufferSize:InterfaceFX` を構築し登録する。
pub fn initialize_menu_packer_buffer_size_interface_fx() {
    register_float_setting(&FMENUPACKERBUFFERSIZE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ce6300): `fMenuPackerBufferOverflowZone:InterfaceFX` を構築し登録する。
pub fn initialize_menu_packer_buffer_overflow_zone_interface_fx() {
    register_float_setting(&FMENUPACKERBUFFEROVERFLOWZONE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ce69b0): `fXenonMenuMouseXYMult:Controls` を構築し登録する。
pub fn initialize_xenon_menu_mouse_xy_mult_controls() {
    register_float_setting(&FXENONMENUMOUSEXYMULT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00ce6a00): `fXenonMenuStickSpeed:Controls` を構築し登録する。
pub fn initialize_xenon_menu_stick_speed_controls() {
    register_float_setting(&FXENONMENUSTICKSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00ce6a30): `fXenonMenuDpadRepeatSpeed:Controls` を構築し登録する。
pub fn initialize_xenon_menu_dpad_repeat_speed_controls() {
    register_float_setting(&FXENONMENUDPADREPEATSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00ce6a60): `fActivatePickSphereRadius:Interface` を構築し登録する。
pub fn initialize_activate_pick_sphere_radius_interface() {
    register_float_setting(&FACTIVATEPICKSPHERERADIUS_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6ab0): `fKeyRepeatTime:Interface` を構築し登録する。
pub fn initialize_key_repeat_time_interface() {
    register_float_setting(&FKEYREPEATTIME_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6ae0): `fKeyRepeatInterval:Interface` を構築し登録する。
pub fn initialize_key_repeat_interval_interface() {
    register_float_setting(&FKEYREPEATINTERVAL_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6b30): `fMenuPlayerLightAmbientRed:Interface` を構築し登録する。
pub fn initialize_menu_player_light_ambient_red_interface() {
    register_float_setting(&FMENUPLAYERLIGHTAMBIENTRED_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6b60): `fMenuPlayerLightAmbientGreen:Interface` を構築し登録する。
pub fn initialize_menu_player_light_ambient_green_interface() {
    register_float_setting(&FMENUPLAYERLIGHTAMBIENTGREEN_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6b90): `fMenuPlayerLightAmbientBlue:Interface` を構築し登録する。
pub fn initialize_menu_player_light_ambient_blue_interface() {
    register_float_setting(&FMENUPLAYERLIGHTAMBIENTBLUE_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6bc0): `fMenuPlayerLightDiffuseRed:Interface` を構築し登録する。
pub fn initialize_menu_player_light_diffuse_red_interface() {
    register_float_setting(&FMENUPLAYERLIGHTDIFFUSERED_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6bf0): `fMenuPlayerLightDiffuseGreen:Interface` を構築し登録する。
pub fn initialize_menu_player_light_diffuse_green_interface() {
    register_float_setting(&FMENUPLAYERLIGHTDIFFUSEGREEN_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6c20): `fMenuPlayerLightDiffuseBlue:Interface` を構築し登録する。
pub fn initialize_menu_player_light_diffuse_blue_interface() {
    register_float_setting(&FMENUPLAYERLIGHTDIFFUSEBLUE_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce6cd0): `fXenonMenuStickSpeedMaxMod:Controls` を構築し登録する。
pub fn initialize_xenon_menu_stick_speed_max_mod_controls() {
    register_float_setting(&FXENONMENUSTICKSPEEDMAXMOD_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00ce7a30): `fCreditsScrollSpeed:Menu` を構築し登録する。
pub fn initialize_credits_scroll_speed_menu() {
    register_float_setting(&FCREDITSSCROLLSPEED_MENU);
}

/// 静的初期化子 (原典 VA 0x00ce7df0): `fHackingMinSkillEasy:Hacking` を構築し登録する。
pub fn initialize_hacking_min_skill_easy_hacking() {
    register_float_setting(&FHACKINGMINSKILLEASY_HACKING);
}

/// 静的初期化子 (原典 VA 0x00ce7e20): `fHackingMinSkillAverage:Hacking` を構築し登録する。
pub fn initialize_hacking_min_skill_average_hacking() {
    register_float_setting(&FHACKINGMINSKILLAVERAGE_HACKING);
}

/// 静的初期化子 (原典 VA 0x00ce7e50): `fHackingMinSkillHard:Hacking` を構築し登録する。
pub fn initialize_hacking_min_skill_hard_hacking() {
    register_float_setting(&FHACKINGMINSKILLHARD_HACKING);
}

/// 静的初期化子 (原典 VA 0x00ce7e80): `fHackingMinSkillVeryHard:Hacking` を構築し登録する。
pub fn initialize_hacking_min_skill_very_hard_hacking() {
    register_float_setting(&FHACKINGMINSKILLVERYHARD_HACKING);
}

/// 静的初期化子 (原典 VA 0x00ce8070): `fXenonMenuStickSpeedPlayerRotMod:Controls` を構築し登録する。
pub fn initialize_xenon_menu_stick_speed_player_rot_mod_controls() {
    register_float_setting(&FXENONMENUSTICKSPEEDPLAYERROTMOD_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00ce80a0): `fHUDShakeMult:Interface` を構築し登録する。
pub fn initialize_hud_shake_mult_interface() {
    register_float_setting(&FHUDSHAKEMULT_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce8820): `fLoadingTextUpdateInterval:Loading` を構築し登録する。
pub fn initialize_loading_text_update_interval_loading() {
    register_float_setting(&FLOADINGTEXTUPDATEINTERVAL_LOADING);
}

/// 静的初期化子 (原典 VA 0x00ce8850): `fLoadingBkgdUpdateInterval:Loading` を構築し登録する。
pub fn initialize_loading_bkgd_update_interval_loading() {
    register_float_setting(&FLOADINGBKGDUPDATEINTERVAL_LOADING);
}

/// 静的初期化子 (原典 VA 0x00ce8880): `fMainMenuBkgdUpdateInterval:Loading` を構築し登録する。
pub fn initialize_main_menu_bkgd_update_interval_loading() {
    register_float_setting(&FMAINMENUBKGDUPDATEINTERVAL_LOADING);
}

/// 静的初期化子 (原典 VA 0x00ce88b0): `fLoadingInitUpdateInterval:Loading` を構築し登録する。
pub fn initialize_loading_init_update_interval_loading() {
    register_float_setting(&FLOADINGINITUPDATEINTERVAL_LOADING);
}

/// 静的初期化子 (原典 VA 0x00ce92a0): `fRSMStartingZoom:Interface` を構築し登録する。
pub fn initialize_rsm_starting_zoom_interface() {
    register_float_setting(&FRSMSTARTINGZOOM_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce92d0): `fRSMFaceSliderDefaultMin:Interface` を構築し登録する。
pub fn initialize_rsm_face_slider_default_min_interface() {
    register_float_setting(&FRSMFACESLIDERDEFAULTMIN_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce9300): `fRSMFaceSliderDefaultMax:Interface` を構築し登録する。
pub fn initialize_rsm_face_slider_default_max_interface() {
    register_float_setting(&FRSMFACESLIDERDEFAULTMAX_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00ce9bd0): `fGammaMin:Display` を構築し登録する。
pub fn initialize_gamma_min_display() {
    register_float_setting(&FGAMMAMIN_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00ce9c00): `fGammaMax:Display` を構築し登録する。
pub fn initialize_gamma_max_display() {
    register_float_setting(&FGAMMAMAX_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00ce9c60): `fObjectLODMax:LOD` を構築し登録する。
pub fn initialize_object_lod_max_lod() {
    register_float_setting(&FOBJECTLODMAX_LOD);
}

/// 静的初期化子 (原典 VA 0x00ce9c90): `fObjectLODDefault:LOD` を構築し登録する。
pub fn initialize_object_lod_default_lod() {
    register_float_setting(&FOBJECTLODDEFAULT_LOD);
}

/// 静的初期化子 (原典 VA 0x00ce9cf0): `fItemLODMax:LOD` を構築し登録する。
pub fn initialize_item_lod_max_lod() {
    register_float_setting(&FITEMLODMAX_LOD);
}

/// 静的初期化子 (原典 VA 0x00ce9d20): `fItemLODDefault:LOD` を構築し登録する。
pub fn initialize_item_lod_default_lod() {
    register_float_setting(&FITEMLODDEFAULT_LOD);
}

/// 静的初期化子 (原典 VA 0x00ce9d50): `fActorLODMin:LOD` を構築し登録する。
pub fn initialize_actor_lod_min_lod() {
    register_float_setting(&FACTORLODMIN_LOD);
}

/// 静的初期化子 (原典 VA 0x00ce9d80): `fActorLODMax:LOD` を構築し登録する。
pub fn initialize_actor_lod_max_lod() {
    register_float_setting(&FACTORLODMAX_LOD);
}

/// 静的初期化子 (原典 VA 0x00ce9db0): `fActorLODDefault:LOD` を構築し登録する。
pub fn initialize_actor_lod_default_lod() {
    register_float_setting(&FACTORLODDEFAULT_LOD);
}

/// 静的初期化子 (原典 VA 0x00cea1f0): `fSurgerySkinScale:Surgery3D` を構築し登録する。
pub fn initialize_surgery_skin_scale_surgery3_d() {
    register_float_setting(&FSURGERYSKINSCALE_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea220): `fSurgerySkinZoom:Surgery3D` を構築し登録する。
pub fn initialize_surgery_skin_zoom_surgery3_d() {
    register_float_setting(&FSURGERYSKINZOOM_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea250): `fSurgerySkinHPos:Surgery3D` を構築し登録する。
pub fn initialize_surgery_skin_h_pos_surgery3_d() {
    register_float_setting(&FSURGERYSKINHPOS_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea2b0): `fSurgeryPlayerZoom:Surgery3D` を構築し登録する。
pub fn initialize_surgery_player_zoom_surgery3_d() {
    register_float_setting(&FSURGERYPLAYERZOOM_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea2e0): `fSurgeryPlayerDefaultHPos:Surgery3D` を構築し登録する。
pub fn initialize_surgery_player_default_h_pos_surgery3_d() {
    register_float_setting(&FSURGERYPLAYERDEFAULTHPOS_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea310): `fSurgeryPlayerDefaultVPos:Surgery3D` を構築し登録する。
pub fn initialize_surgery_player_default_v_pos_surgery3_d() {
    register_float_setting(&FSURGERYPLAYERDEFAULTVPOS_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea340): `fSurgeryPlayerDefaultScale:Surgery3D` を構築し登録する。
pub fn initialize_surgery_player_default_scale_surgery3_d() {
    register_float_setting(&FSURGERYPLAYERDEFAULTSCALE_SURGERY3D);
}

/// 静的初期化子 (原典 VA 0x00cea710): `fHUDShudderDefaultFrequencyX:InterfaceFX` を構築し登録する。
pub fn initialize_hud_shudder_default_frequency_x_interface_fx() {
    register_float_setting(&FHUDSHUDDERDEFAULTFREQUENCYX_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea740): `fHUDShudderDefaultFrequencyY:InterfaceFX` を構築し登録する。
pub fn initialize_hud_shudder_default_frequency_y_interface_fx() {
    register_float_setting(&FHUDSHUDDERDEFAULTFREQUENCYY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea770): `fHUDShudderDefaultDuration:InterfaceFX` を構築し登録する。
pub fn initialize_hud_shudder_default_duration_interface_fx() {
    register_float_setting(&FHUDSHUDDERDEFAULTDURATION_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea7a0): `fHUDShudderDefaultIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_hud_shudder_default_intensity_interface_fx() {
    register_float_setting(&FHUDSHUDDERDEFAULTINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea800): `fBlurRadiusHUD:InterfaceFX` を構築し登録する。
pub fn initialize_blur_radius_hud_interface_fx() {
    register_float_setting(&FBLURRADIUSHUD_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea830): `fBlurIntensityHUD:InterfaceFX` を構築し登録する。
pub fn initialize_blur_intensity_hud_interface_fx() {
    register_float_setting(&FBLURINTENSITYHUD_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea890): `fBlurRadiusMenus:InterfaceFX` を構築し登録する。
pub fn initialize_blur_radius_menus_interface_fx() {
    register_float_setting(&FBLURRADIUSMENUS_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00cea8c0): `fBlurIntensityMenus:InterfaceFX` を構築し登録する。
pub fn initialize_blur_intensity_menus_interface_fx() {
    register_float_setting(&FBLURINTENSITYMENUS_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaae0): `fScanlineFrequencyPipboy:Pipboy` を構築し登録する。
pub fn initialize_scanline_frequency_pipboy_pipboy() {
    register_float_setting(&FSCANLINEFREQUENCYPIPBOY_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceab40): `fBlurRadiusPipboy:Pipboy` を構築し登録する。
pub fn initialize_blur_radius_pipboy_pipboy() {
    register_float_setting(&FBLURRADIUSPIPBOY_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceab70): `fTabKnobMoveRate:Pipboy` を構築し登録する。
pub fn initialize_tab_knob_move_rate_pipboy() {
    register_float_setting(&FTABKNOBMOVERATE_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceaba0): `fTabKnobMinPosition:Pipboy` を構築し登録する。
pub fn initialize_tab_knob_min_position_pipboy() {
    register_float_setting(&FTABKNOBMINPOSITION_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceabd0): `fTabKnobMaxPosition:Pipboy` を構築し登録する。
pub fn initialize_tab_knob_max_position_pipboy() {
    register_float_setting(&FTABKNOBMAXPOSITION_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceac00): `fScrollKnobIncrement:Pipboy` を構築し登録する。
pub fn initialize_scroll_knob_increment_pipboy() {
    register_float_setting(&FSCROLLKNOBINCREMENT_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceac30): `fScrollKnobRate:Pipboy` を構築し登録する。
pub fn initialize_scroll_knob_rate_pipboy() {
    register_float_setting(&FSCROLLKNOBRATE_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceac60): `fLightEffectFadeDuration:Pipboy` を構築し登録する。
pub fn initialize_light_effect_fade_duration_pipboy() {
    register_float_setting(&FLIGHTEFFECTFADEDURATION_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceac90): `fLightEffectLightFadeDuration:Pipboy` を構築し登録する。
pub fn initialize_light_effect_light_fade_duration_pipboy() {
    register_float_setting(&FLIGHTEFFECTLIGHTFADEDURATION_PIPBOY);
}

/// 静的初期化子 (原典 VA 0x00ceae70): `fDefaultBurstDuration:InterfaceFX` を構築し登録する。
pub fn initialize_default_burst_duration_interface_fx() {
    register_float_setting(&FDEFAULTBURSTDURATION_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaea0): `fDefaultBurstIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_default_burst_intensity_interface_fx() {
    register_float_setting(&FDEFAULTBURSTINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaed0): `fMiniBurstDuration:InterfaceFX` を構築し登録する。
pub fn initialize_mini_burst_duration_interface_fx() {
    register_float_setting(&FMINIBURSTDURATION_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaf00): `fMiniBurstIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_mini_burst_intensity_interface_fx() {
    register_float_setting(&FMINIBURSTINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaf30): `fDefaultVertHoldDuration:InterfaceFX` を構築し登録する。
pub fn initialize_default_vert_hold_duration_interface_fx() {
    register_float_setting(&FDEFAULTVERTHOLDDURATION_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaf60): `fDefaultVertHoldSpeed:InterfaceFX` を構築し登録する。
pub fn initialize_default_vert_hold_speed_interface_fx() {
    register_float_setting(&FDEFAULTVERTHOLDSPEED_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaf90): `fDefaultShudderDuration:InterfaceFX` を構築し登録する。
pub fn initialize_default_shudder_duration_interface_fx() {
    register_float_setting(&FDEFAULTSHUDDERDURATION_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceafc0): `fDefaultShudderIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_default_shudder_intensity_interface_fx() {
    register_float_setting(&FDEFAULTSHUDDERINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceaff0): `fDefaultShudderFrequency:InterfaceFX` を構築し登録する。
pub fn initialize_default_shudder_frequency_interface_fx() {
    register_float_setting(&FDEFAULTSHUDDERFREQUENCY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb020): `fPulseBrightenIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_pulse_brighten_intensity_interface_fx() {
    register_float_setting(&FPULSEBRIGHTENINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb050): `fPulseRadiusIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_pulse_radius_intensity_interface_fx() {
    register_float_setting(&FPULSERADIUSINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb080): `fPulseRate:InterfaceFX` を構築し登録する。
pub fn initialize_pulse_rate_interface_fx() {
    register_float_setting(&FPULSERATE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb0b0): `fVertHoldChance:InterfaceFX` を構築し登録する。
pub fn initialize_vert_hold_chance_interface_fx() {
    register_float_setting(&FVERTHOLDCHANCE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb0e0): `fShudderChance:InterfaceFX` を構築し登録する。
pub fn initialize_shudder_chance_interface_fx() {
    register_float_setting(&FSHUDDERCHANCE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb110): `fScreenLightBurstModifier:InterfaceFX` を構築し登録する。
pub fn initialize_screen_light_burst_modifier_interface_fx() {
    register_float_setting(&FSCREENLIGHTBURSTMODIFIER_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb170): `fScreenLightVertHoldRate:InterfaceFX` を構築し登録する。
pub fn initialize_screen_light_vert_hold_rate_interface_fx() {
    register_float_setting(&FSCREENLIGHTVERTHOLDRATE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb1a0): `fScreenLightBaseIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_screen_light_base_intensity_interface_fx() {
    register_float_setting(&FSCREENLIGHTBASEINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb1d0): `fScreenLightRadius:InterfaceFX` を構築し登録する。
pub fn initialize_screen_light_radius_interface_fx() {
    register_float_setting(&FSCREENLIGHTRADIUS_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb200): `fDefaultBlurRadius:InterfaceFX` を構築し登録する。
pub fn initialize_default_blur_radius_interface_fx() {
    register_float_setting(&FDEFAULTBLURRADIUS_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb230): `fDefaultBlurIntensity:InterfaceFX` を構築し登録する。
pub fn initialize_default_blur_intensity_interface_fx() {
    register_float_setting(&FDEFAULTBLURINTENSITY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb260): `fDefaultScanlineFrequency:InterfaceFX` を構築し登録する。
pub fn initialize_default_scanline_frequency_interface_fx() {
    register_float_setting(&FDEFAULTSCANLINEFREQUENCY_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb290): `fDistortVerticalScale:InterfaceFX` を構築し登録する。
pub fn initialize_distort_vertical_scale_interface_fx() {
    register_float_setting(&FDISTORTVERTICALSCALE_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb2f0): `fDistortDuration:InterfaceFX` を構築し登録する。
pub fn initialize_distort_duration_interface_fx() {
    register_float_setting(&FDISTORTDURATION_INTERFACEFX);
}

/// 静的初期化子 (原典 VA 0x00ceb510): `fRaceSexMenuDistortDuration:RenderedMenus` を構築し登録する。
pub fn initialize_race_sex_menu_distort_duration_rendered_menus() {
    register_float_setting(&FRACESEXMENUDISTORTDURATION_RENDEREDMENUS);
}

/// 静的初期化子 (原典 VA 0x00ceb570): `fRaceSexMenuVPos:RenderedTerminal` を構築し登録する。
pub fn initialize_race_sex_menu_v_pos_rendered_terminal() {
    register_float_setting(&FRACESEXMENUVPOS_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb5a0): `fRaceSexMenuZoom:RenderedTerminal` を構築し登録する。
pub fn initialize_race_sex_menu_zoom_rendered_terminal() {
    register_float_setting(&FRACESEXMENUZOOM_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb5d0): `fRaceSexMenuScale:RenderedTerminal` を構築し登録する。
pub fn initialize_race_sex_menu_scale_rendered_terminal() {
    register_float_setting(&FRACESEXMENUSCALE_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb650): `fRenderedTerminalScanlineScale:RenderedTerminal` を構築し登録する。
pub fn initialize_rendered_terminal_scanline_scale_rendered_terminal() {
    register_float_setting(&FRENDEREDTERMINALSCANLINESCALE_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb680): `fRenderedTerminalZoom:RenderedTerminal` を構築し登録する。
pub fn initialize_rendered_terminal_zoom_rendered_terminal() {
    register_float_setting(&FRENDEREDTERMINALZOOM_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb6e0): `fRenderedTerminalVPos:RenderedTerminal` を構築し登録する。
pub fn initialize_rendered_terminal_v_pos_rendered_terminal() {
    register_float_setting(&FRENDEREDTERMINALVPOS_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb710): `fRenderedTerminalFOV:RenderedTerminal` を構築し登録する。
pub fn initialize_rendered_terminal_fov_rendered_terminal() {
    register_float_setting(&FRENDEREDTERMINALFOV_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb760): `fScreenLightBaseIntensity:RenderedTerminal` を構築し登録する。
pub fn initialize_screen_light_base_intensity_rendered_terminal() {
    register_float_setting(&FSCREENLIGHTBASEINTENSITY_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceb790): `fScreenLightRadius:RenderedTerminal` を構築し登録する。
pub fn initialize_screen_light_radius_rendered_terminal() {
    register_float_setting(&FSCREENLIGHTRADIUS_RENDEREDTERMINAL);
}

/// 静的初期化子 (原典 VA 0x00ceba10): `fScanlineFrequency:VATS` を構築し登録する。
pub fn initialize_scanline_frequency_vats() {
    register_float_setting(&FSCANLINEFREQUENCY_VATS);
}

/// 静的初期化子 (原典 VA 0x00ceba40): `fBlurRadius:VATS` を構築し登録する。
pub fn initialize_blur_radius_vats() {
    register_float_setting(&FBLURRADIUS_VATS);
}

/// 静的初期化子 (原典 VA 0x00ceba70): `fBlurIntensity:VATS` を構築し登録する。
pub fn initialize_blur_intensity_vats() {
    register_float_setting(&FBLURINTENSITY_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebaa0): `fDistortVerticalScale:VATS` を構築し登録する。
pub fn initialize_distort_vertical_scale_vats() {
    register_float_setting(&FDISTORTVERTICALSCALE_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebb00): `fDistortDuration:VATS` を構築し登録する。
pub fn initialize_distort_duration_vats() {
    register_float_setting(&FDISTORTDURATION_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebb50): `fScanModeDuration:VATS` を構築し登録する。
pub fn initialize_scan_mode_duration_vats() {
    register_float_setting(&FSCANMODEDURATION_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebb80): `fScanModeVerticalScale:VATS` を構築し登録する。
pub fn initialize_scan_mode_vertical_scale_vats() {
    register_float_setting(&FSCANMODEVERTICALSCALE_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebbb0): `fScanModeScanlineFrequency:VATS` を構築し登録する。
pub fn initialize_scan_mode_scanline_frequency_vats() {
    register_float_setting(&FSCANMODESCANLINEFREQUENCY_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebbe0): `fBurstDuration:VATS` を構築し登録する。
pub fn initialize_burst_duration_vats() {
    register_float_setting(&FBURSTDURATION_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebc10): `fBurstIntensity:VATS` を構築し登録する。
pub fn initialize_burst_intensity_vats() {
    register_float_setting(&FBURSTINTENSITY_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebc40): `fPulseIntensity:VATS` を構築し登録する。
pub fn initialize_pulse_intensity_vats() {
    register_float_setting(&FPULSEINTENSITY_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebc70): `fPulseRadius:VATS` を構築し登録する。
pub fn initialize_pulse_radius_vats() {
    register_float_setting(&FPULSERADIUS_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebca0): `fPulseRate:VATS` を構築し登録する。
pub fn initialize_pulse_rate_vats() {
    register_float_setting(&FPULSERATE_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebcd0): `fVATSTargetPulseRate:VATS` を構築し登録する。
pub fn initialize_vats_target_pulse_rate_vats() {
    register_float_setting(&FVATSTARGETPULSERATE_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebd00): `fVATSColorR:VATS` を構築し登録する。
pub fn initialize_vats_color_r_vats() {
    register_float_setting(&FVATSCOLORR_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebd30): `fVATSColorG:VATS` を構築し登録する。
pub fn initialize_vats_color_g_vats() {
    register_float_setting(&FVATSCOLORG_VATS);
}

/// 静的初期化子 (原典 VA 0x00cebd60): `fVATSColorB:VATS` を構築し登録する。
pub fn initialize_vats_color_b_vats() {
    register_float_setting(&FVATSCOLORB_VATS);
}

/// 静的初期化子 (原典 VA 0x00cf1710): `fMainMenuMusicVolume:Audio` を構築し登録する。
pub fn initialize_main_menu_music_volume_audio() {
    register_float_setting(&FMAINMENUMUSICVOLUME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1740): `fASFadeInTime:Audio` を構築し登録する。
pub fn initialize_as_fade_in_time_audio() {
    register_float_setting(&FASFADEINTIME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1770): `fASFadeOutTime:Audio` を構築し登録する。
pub fn initialize_as_fade_out_time_audio() {
    register_float_setting(&FASFADEOUTTIME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf17a0): `fRegionLoopFadeInTime:Audio` を構築し登録する。
pub fn initialize_region_loop_fade_in_time_audio() {
    register_float_setting(&FREGIONLOOPFADEINTIME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1c60): `fRadioStaticAtOuterRadiusPct:Audio` を構築し登録する。
pub fn initialize_radio_static_at_outer_radius_pct_audio() {
    register_float_setting(&FRADIOSTATICATOUTERRADIUSPCT_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1c90): `fRadioDialogMute:Audio` を構築し登録する。
pub fn initialize_radio_dialog_mute_audio() {
    register_float_setting(&FRADIODIALOGMUTE_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1cc0): `fCreatureRadioMin:Audio` を構築し登録する。
pub fn initialize_creature_radio_min_audio() {
    register_float_setting(&FCREATURERADIOMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1cf0): `fCreatureRadioMax:Audio` を構築し登録する。
pub fn initialize_creature_radio_max_audio() {
    register_float_setting(&FCREATURERADIOMAX_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1f60): `fWoodMediumMassMin:Audio` を構築し登録する。
pub fn initialize_wood_medium_mass_min_audio() {
    register_float_setting(&FWOODMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1f90): `fWoodLargeMassMin:Audio` を構築し登録する。
pub fn initialize_wood_large_mass_min_audio() {
    register_float_setting(&FWOODLARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1fc0): `fStoneMediumMassMin:Audio` を構築し登録する。
pub fn initialize_stone_medium_mass_min_audio() {
    register_float_setting(&FSTONEMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf1ff0): `fStoneLargeMassMin:Audio` を構築し登録する。
pub fn initialize_stone_large_mass_min_audio() {
    register_float_setting(&FSTONELARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2020): `fEarthMediumMassMin:Audio` を構築し登録する。
pub fn initialize_earth_medium_mass_min_audio() {
    register_float_setting(&FEARTHMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2050): `fEarthLargeMassMin:Audio` を構築し登録する。
pub fn initialize_earth_large_mass_min_audio() {
    register_float_setting(&FEARTHLARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2080): `fSkinMediumMassMin:Audio` を構築し登録する。
pub fn initialize_skin_medium_mass_min_audio() {
    register_float_setting(&FSKINMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf20b0): `fSkinLargeMassMin:Audio` を構築し登録する。
pub fn initialize_skin_large_mass_min_audio() {
    register_float_setting(&FSKINLARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf20e0): `fChainMediumMassMin:Audio` を構築し登録する。
pub fn initialize_chain_medium_mass_min_audio() {
    register_float_setting(&FCHAINMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2110): `fChainLargeMassMin:Audio` を構築し登録する。
pub fn initialize_chain_large_mass_min_audio() {
    register_float_setting(&FCHAINLARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2140): `fMetalMediumMassMin:Audio` を構築し登録する。
pub fn initialize_metal_medium_mass_min_audio() {
    register_float_setting(&FMETALMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2170): `fMetalLargeMassMin:Audio` を構築し登録する。
pub fn initialize_metal_large_mass_min_audio() {
    register_float_setting(&FMETALLARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf21a0): `fGlassMediumMassMin:Audio` を構築し登録する。
pub fn initialize_glass_medium_mass_min_audio() {
    register_float_setting(&FGLASSMEDIUMMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf21d0): `fGlassLargeMassMin:Audio` を構築し登録する。
pub fn initialize_glass_large_mass_min_audio() {
    register_float_setting(&FGLASSLARGEMASSMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2200): `fMediumWeaponWeightMin:Audio` を構築し登録する。
pub fn initialize_medium_weapon_weight_min_audio() {
    register_float_setting(&FMEDIUMWEAPONWEIGHTMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2230): `fLargeWeaponWeightMin:Audio` を構築し登録する。
pub fn initialize_large_weapon_weight_min_audio() {
    register_float_setting(&FLARGEWEAPONWEIGHTMIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2260): `fMediumWeaponSpeedMax:Audio` を構築し登録する。
pub fn initialize_medium_weapon_speed_max_audio() {
    register_float_setting(&FMEDIUMWEAPONSPEEDMAX_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2290): `fLargeWeaponSpeedMax:Audio` を構築し登録する。
pub fn initialize_large_weapon_speed_max_audio() {
    register_float_setting(&FLARGEWEAPONSPEEDMAX_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf22c0): `fCollisionSoundHeavyThreshold:Audio` を構築し登録する。
pub fn initialize_collision_sound_heavy_threshold_audio() {
    register_float_setting(&FCOLLISIONSOUNDHEAVYTHRESHOLD_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf22f0): `fPlayerFootVolume:Audio` を構築し登録する。
pub fn initialize_player_foot_volume_audio() {
    register_float_setting(&FPLAYERFOOTVOLUME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf2320): `fMaxFootstepDistance:Audio` を構築し登録する。
pub fn initialize_max_footstep_distance_audio() {
    register_float_setting(&FMAXFOOTSTEPDISTANCE_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf4a50): `fLocalTreeMipMapLODBias:SpeedTree` を構築し登録する。
pub fn initialize_local_tree_mip_map_lod_bias_speed_tree() {
    register_float_setting(&FLOCALTREEMIPMAPLODBIAS_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cf4a80): `fLODTreeMipMapLODBias:SpeedTree` を構築し登録する。
pub fn initialize_lod_tree_mip_map_lod_bias_speed_tree() {
    register_float_setting(&FLODTREEMIPMAPLODBIAS_SPEEDTREE);
}

/// 静的初期化子 (原典 VA 0x00cf4ab0): `fLODLandDropAmount:LOD` を構築し登録する。
pub fn initialize_lod_land_drop_amount_lod() {
    register_float_setting(&FLODLANDDROPAMOUNT_LOD);
}

/// 静的初期化子 (原典 VA 0x00cf4ae0): `fMenuBGBlurRadius:Interface` を構築し登録する。
pub fn initialize_menu_bg_blur_radius_interface() {
    register_float_setting(&FMENUBGBLURRADIUS_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf4ef0): `fScopeScissorAmount:Display` を構築し登録する。
pub fn initialize_scope_scissor_amount_display() {
    register_float_setting(&FSCOPESCISSORAMOUNT_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00cf5310): `fUpgradeTexturesDistance:General` を構築し登録する。
pub fn initialize_upgrade_textures_distance_general() {
    register_float_setting(&FUPGRADETEXTURESDISTANCE_GENERAL);
}

/// 静的初期化子 (原典 VA 0x00cf5340): `fDegradeTexturesDistance:General` を構築し登録する。
pub fn initialize_degrade_textures_distance_general() {
    register_float_setting(&FDEGRADETEXTURESDISTANCE_GENERAL);
}

/// 静的初期化子 (原典 VA 0x00cf5fc0): `fHitVectorDelay:Combat` を構築し登録する。
pub fn initialize_hit_vector_delay_combat() {
    register_float_setting(&FHITVECTORDELAY_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cf6040): `fJumpAnimDelay:HAVOK` を構築し登録する。
pub fn initialize_jump_anim_delay_havok() {
    register_float_setting(&FJUMPANIMDELAY_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00cf61c0): `fUpdateDelaySecondsMax:HeadTracking` を構築し登録する。
pub fn initialize_update_delay_seconds_max_head_tracking() {
    register_float_setting(&FUPDATEDELAYSECONDSMAX_HEADTRACKING);
}

/// 静的初期化子 (原典 VA 0x00cf61f0): `fUpdateDelayNewTargetSecondsMin:HeadTracking` を構築し登録する。
pub fn initialize_update_delay_new_target_seconds_min_head_tracking() {
    register_float_setting(&FUPDATEDELAYNEWTARGETSECONDSMIN_HEADTRACKING);
}

/// 静的初期化子 (原典 VA 0x00cf6220): `fUpdateDelayNewTargetSecondsMax:HeadTracking` を構築し登録する。
pub fn initialize_update_delay_new_target_seconds_max_head_tracking() {
    register_float_setting(&FUPDATEDELAYNEWTARGETSECONDSMAX_HEADTRACKING);
}

/// 静的初期化子 (原典 VA 0x00cf6250): `fHardLandingDamageThreshold:Audio` を構築し登録する。
pub fn initialize_hard_landing_damage_threshold_audio() {
    register_float_setting(&FHARDLANDINGDAMAGETHRESHOLD_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00cf7dd0): `fHealthBarWidth:GamePlay` を構築し登録する。
pub fn initialize_health_bar_width_game_play() {
    register_float_setting(&FHEALTHBARWIDTH_GAMEPLAY);
}

/// 静的初期化子 (原典 VA 0x00cf7e00): `fHealthBarHeight:GamePlay` を構築し登録する。
pub fn initialize_health_bar_height_game_play() {
    register_float_setting(&FHEALTHBARHEIGHT_GAMEPLAY);
}

/// 静的初期化子 (原典 VA 0x00cf7e90): `fHealthBarEmittanceTime:GamePlay` を構築し登録する。
pub fn initialize_health_bar_emittance_time_game_play() {
    register_float_setting(&FHEALTHBAREMITTANCETIME_GAMEPLAY);
}

/// 静的初期化子 (原典 VA 0x00cf7ec0): `fHealthBarEmittanceFadeTime:GamePlay` を構築し登録する。
pub fn initialize_health_bar_emittance_fade_time_game_play() {
    register_float_setting(&FHEALTHBAREMITTANCEFADETIME_GAMEPLAY);
}

/// 静的初期化子 (原典 VA 0x00cf7ef0): `fINIDetectDoorsForPathingTime:Pathing` を構築し登録する。
pub fn initialize_ini_detect_doors_for_pathing_time_pathing() {
    register_float_setting(&FINIDETECTDOORSFORPATHINGTIME_PATHING);
}

/// 静的初期化子 (原典 VA 0x00cf84a0): `fAimUpDegrees:Combat` を構築し登録する。
pub fn initialize_aim_up_degrees_combat() {
    register_float_setting(&FAIMUPDEGREES_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cf84d0): `fAimDownDegrees:Combat` を構築し登録する。
pub fn initialize_aim_down_degrees_combat() {
    register_float_setting(&FAIMDOWNDEGREES_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cf8500): `fAimChaseLookingMult:Combat` を構築し登録する。
pub fn initialize_aim_chase_looking_mult_combat() {
    register_float_setting(&FAIMCHASELOOKINGMULT_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cf8c00): `fCameraCasterSize:HAVOK` を構築し登録する。
pub fn initialize_camera_caster_size_havok() {
    register_float_setting(&FCAMERACASTERSIZE_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00cf8cb0): `fAnalogMaxRunZonePercent:Controls` を構築し登録する。
pub fn initialize_analog_max_run_zone_percent_controls() {
    register_float_setting(&FANALOGMAXRUNZONEPERCENT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8ce0): `fAnalogRunZonePercent:Controls` を構築し登録する。
pub fn initialize_analog_run_zone_percent_controls() {
    register_float_setting(&FANALOGRUNZONEPERCENT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8d10): `fMinAnalogWalkSpeed:Controls` を構築し登録する。
pub fn initialize_min_analog_walk_speed_controls() {
    register_float_setting(&FMINANALOGWALKSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8d40): `fMaxAnalogWalkSpeed:Controls` を構築し登録する。
pub fn initialize_max_analog_walk_speed_controls() {
    register_float_setting(&FMAXANALOGWALKSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8d70): `fMinAnalogRunSpeed:Controls` を構築し登録する。
pub fn initialize_min_analog_run_speed_controls() {
    register_float_setting(&FMINANALOGRUNSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8e50): `fMouseSensitivity:Controls` を構築し登録する。
pub fn initialize_mouse_sensitivity_controls() {
    register_float_setting(&FMOUSESENSITIVITY_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8ee0): `fJoystickLookUDMult:Controls` を構築し登録する。
pub fn initialize_joystick_look_ud_mult_controls() {
    register_float_setting(&FJOYSTICKLOOKUDMULT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8f10): `fJoystickLookLRMult:Controls` を構築し登録する。
pub fn initialize_joystick_look_lr_mult_controls() {
    register_float_setting(&FJOYSTICKLOOKLRMULT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf8f40): `fPC360ControllerMouseXMult` を構築し登録する。
pub fn initialize_pc360_controller_mouse_x_mult() {
    register_float_setting(&FPC360CONTROLLERMOUSEXMULT);
}

/// 静的初期化子 (原典 VA 0x00cf8f70): `fPC360ControllerMouseYMult` を構築し登録する。
pub fn initialize_pc360_controller_mouse_y_mult() {
    register_float_setting(&FPC360CONTROLLERMOUSEYMULT);
}

/// 静的初期化子 (原典 VA 0x00cf8fc0): `fDlgFocus:Interface` を構築し登録する。
pub fn initialize_dlg_focus_interface() {
    register_float_setting(&FDLGFOCUS_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf8ff0): `fDlgLookDegStart:Interface` を構築し登録する。
pub fn initialize_dlg_look_deg_start_interface() {
    register_float_setting(&FDLGLOOKDEGSTART_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf9020): `fDlgLookDegStop:Interface` を構築し登録する。
pub fn initialize_dlg_look_deg_stop_interface() {
    register_float_setting(&FDLGLOOKDEGSTOP_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf9050): `fDlgHeadingDegStart:Interface` を構築し登録する。
pub fn initialize_dlg_heading_deg_start_interface() {
    register_float_setting(&FDLGHEADINGDEGSTART_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf9080): `fDlgHeadingDegStop:Interface` を構築し登録する。
pub fn initialize_dlg_heading_deg_stop_interface() {
    register_float_setting(&FDLGHEADINGDEGSTOP_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf90b0): `fDlgLookAdj:Interface` を構築し登録する。
pub fn initialize_dlg_look_adj_interface() {
    register_float_setting(&FDLGLOOKADJ_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf90e0): `fDlgLookMult:Interface` を構築し登録する。
pub fn initialize_dlg_look_mult_interface() {
    register_float_setting(&FDLGLOOKMULT_INTERFACE);
}

/// 静的初期化子 (原典 VA 0x00cf9150): `fIronSightsZoomDefault:Combat` を構築し登録する。
pub fn initialize_iron_sights_zoom_default_combat() {
    register_float_setting(&FIRONSIGHTSZOOMDEFAULT_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cf9180): `fZoom3rdPersonSnapDist:General` を構築し登録する。
pub fn initialize_zoom3rd_person_snap_dist_general() {
    register_float_setting(&FZOOM3RDPERSONSNAPDIST_GENERAL);
}

/// 静的初期化子 (原典 VA 0x00cf9210): `fForwardBias:Controls` を構築し登録する。
pub fn initialize_forward_bias_controls() {
    register_float_setting(&FFORWARDBIAS_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf9240): `fXenonMinLookSpeed:Controls` を構築し登録する。
pub fn initialize_xenon_min_look_speed_controls() {
    register_float_setting(&FXENONMINLOOKSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf9270): `fXenonHorizLookSpeed:Controls` を構築し登録する。
pub fn initialize_xenon_horiz_look_speed_controls() {
    register_float_setting(&FXENONHORIZLOOKSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf92a0): `fXenonVertLookSpeed:Controls` を構築し登録する。
pub fn initialize_xenon_vert_look_speed_controls() {
    register_float_setting(&FXENONVERTLOOKSPEED_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cf9330): `fPlayerCharacterTurnMult:Controls` を構築し登録する。
pub fn initialize_player_character_turn_mult_controls() {
    register_float_setting(&FPLAYERCHARACTERTURNMULT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00cfad60): `fHiPerfPCTargetLOSTimer:Combat` を構築し登録する。
pub fn initialize_hi_perf_pc_target_los_timer_combat() {
    register_float_setting(&FHIPERFPCTARGETLOSTIMER_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cfad90): `fLowPerfPCTargetLOSTimer:Combat` を構築し登録する。
pub fn initialize_low_perf_pc_target_los_timer_combat() {
    register_float_setting(&FLOWPERFPCTARGETLOSTIMER_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cfadc0): `fHiPerfNPCTargetLOSTimer:Combat` を構築し登録する。
pub fn initialize_hi_perf_npc_target_los_timer_combat() {
    register_float_setting(&FHIPERFNPCTARGETLOSTIMER_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cfb370): `fLowPerfCombatantVoiceDistance` を構築し登録する。
pub fn initialize_low_perf_combatant_voice_distance() {
    register_float_setting(&FLOWPERFCOMBATANTVOICEDISTANCE);
}

/// 静的初期化子 (原典 VA 0x00cfb3c0): `fDebugCombatTextSize:Combat` を構築し登録する。
pub fn initialize_debug_combat_text_size_combat() {
    register_float_setting(&FDEBUGCOMBATTEXTSIZE_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cfb410): `fDebugCombatProjectileLOSTime:Combat` を構築し登録する。
pub fn initialize_debug_combat_projectile_los_time_combat() {
    register_float_setting(&FDEBUGCOMBATPROJECTILELOSTIME_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cfc360): `fProjectileDebugDuration:Combat` を構築し登録する。
pub fn initialize_projectile_debug_duration_combat() {
    register_float_setting(&FPROJECTILEDEBUGDURATION_COMBAT);
}

/// 静的初期化子 (原典 VA 0x00cfc7c0): `fVATSLightDistance:VATS` を構築し登録する。
pub fn initialize_vats_light_distance_vats() {
    register_float_setting(&FVATSLIGHTDISTANCE_VATS);
}

/// 静的初期化子 (原典 VA 0x00cfc7f0): `fVATSLightElevation:VATS` を構築し登録する。
pub fn initialize_vats_light_elevation_vats() {
    register_float_setting(&FVATSLIGHTELEVATION_VATS);
}

/// 静的初期化子 (原典 VA 0x00cfe4b0): `fAvoidanceDefaultWaitTime:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_default_wait_time_pathfinding() {
    register_float_setting(&FAVOIDANCEDEFAULTWAITTIME_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe4e0): `fAvoidanceMinWaitTime:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_min_wait_time_pathfinding() {
    register_float_setting(&FAVOIDANCEMINWAITTIME_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe510): `fAvoidanceIgnoreTime:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_ignore_time_pathfinding() {
    register_float_setting(&FAVOIDANCEIGNORETIME_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe540): `fAvoidanceIgnoreMinTime:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_ignore_min_time_pathfinding() {
    register_float_setting(&FAVOIDANCEIGNOREMINTIME_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe570): `fAvoidanceTimeCheck:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_time_check_pathfinding() {
    register_float_setting(&FAVOIDANCETIMECHECK_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe5a0): `fAvoidanceDetectionTime:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_detection_time_pathfinding() {
    register_float_setting(&FAVOIDANCEDETECTIONTIME_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe5d0): `fAvoidanceConeAngle:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_cone_angle_pathfinding() {
    register_float_setting(&FAVOIDANCECONEANGLE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe600): `fAvoidanceWiderConeAngle:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_wider_cone_angle_pathfinding() {
    register_float_setting(&FAVOIDANCEWIDERCONEANGLE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe690): `fAvoidanceAvoidNodeCost` を構築し登録する。
pub fn initialize_avoidance_avoid_node_cost() {
    register_float_setting(&FAVOIDANCEAVOIDNODECOST);
}

/// 静的初期化子 (原典 VA 0x00cfe6c0): `fAvoidanceAvoidAllRadius:Pathfinding` を構築し登録する。
pub fn initialize_avoidance_avoid_all_radius_pathfinding() {
    register_float_setting(&FAVOIDANCEAVOIDALLRADIUS_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe6f0): `fAITurnSpeedScale:Pathfinding` を構築し登録する。
pub fn initialize_ai_turn_speed_scale_pathfinding() {
    register_float_setting(&FAITURNSPEEDSCALE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe720): `fAICombatTurnSpeedScale:Pathfinding` を構築し登録する。
pub fn initialize_ai_combat_turn_speed_scale_pathfinding() {
    register_float_setting(&FAICOMBATTURNSPEEDSCALE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe750): `fCreatureTurnSpeedScale:Pathfinding` を構築し登録する。
pub fn initialize_creature_turn_speed_scale_pathfinding() {
    register_float_setting(&FCREATURETURNSPEEDSCALE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe780): `fCreatureCombatTurnSpeedScale:Pathfinding` を構築し登録する。
pub fn initialize_creature_combat_turn_speed_scale_pathfinding() {
    register_float_setting(&FCREATURECOMBATTURNSPEEDSCALE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00cfe7b0): `fLODActorAvoidanceDistance:General` を構築し登録する。
pub fn initialize_lod_actor_avoidance_distance_general() {
    register_float_setting(&FLODACTORAVOIDANCEDISTANCE_GENERAL);
}

/// 静的初期化子 (原典 VA 0x00cfe7e0): `fRotationSpeedIncrease:Pathfinding` を構築し登録する。
pub fn initialize_rotation_speed_increase_pathfinding() {
    register_float_setting(&FROTATIONSPEEDINCREASE_PATHFINDING);
}

/// 静的初期化子 (原典 VA 0x00d02000): `fTimePerSubStep:HAVOK` を構築し登録する。
pub fn initialize_time_per_sub_step_havok() {
    register_float_setting(&FTIMEPERSUBSTEP_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00d02070): `fMaxTime:HAVOK` を構築し登録する。
pub fn initialize_max_time_havok() {
    register_float_setting(&FMAXTIME_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00d021d0): `fCameraDist:RagdollAnim` を構築し登録する。
pub fn initialize_camera_dist_ragdoll_anim() {
    register_float_setting(&FCAMERADIST_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02200): `fHierarchyGain:RagdollAnim` を構築し登録する。
pub fn initialize_hierarchy_gain_ragdoll_anim() {
    register_float_setting(&FHIERARCHYGAIN_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02290): `fVelocityGain:RagdollAnim` を構築し登録する。
pub fn initialize_velocity_gain_ragdoll_anim() {
    register_float_setting(&FVELOCITYGAIN_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d022c0): `fPositionGain:RagdollAnim` を構築し登録する。
pub fn initialize_position_gain_ragdoll_anim() {
    register_float_setting(&FPOSITIONGAIN_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d022f0): `fPositionMaxLinearVelocity:RagdollAnim` を構築し登録する。
pub fn initialize_position_max_linear_velocity_ragdoll_anim() {
    register_float_setting(&FPOSITIONMAXLINEARVELOCITY_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02320): `fPositionMaxAngularVelocity:RagdollAnim` を構築し登録する。
pub fn initialize_position_max_angular_velocity_ragdoll_anim() {
    register_float_setting(&FPOSITIONMAXANGULARVELOCITY_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02350): `fSnapGain:RagdollAnim` を構築し登録する。
pub fn initialize_snap_gain_ragdoll_anim() {
    register_float_setting(&FSNAPGAIN_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02380): `fSnapMaxLinearVelocity:RagdollAnim` を構築し登録する。
pub fn initialize_snap_max_linear_velocity_ragdoll_anim() {
    register_float_setting(&FSNAPMAXLINEARVELOCITY_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d023b0): `fSnapMaxAngularVelocity:RagdollAnim` を構築し登録する。
pub fn initialize_snap_max_angular_velocity_ragdoll_anim() {
    register_float_setting(&FSNAPMAXANGULARVELOCITY_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d023e0): `fSnapMaxLinearDistance:RagdollAnim` を構築し登録する。
pub fn initialize_snap_max_linear_distance_ragdoll_anim() {
    register_float_setting(&FSNAPMAXLINEARDISTANCE_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02440): `fMaxTrackingDist:LookIK` を構築し登録する。
pub fn initialize_max_tracking_dist_look_ik() {
    register_float_setting(&FMAXTRACKINGDIST_LOOKIK);
}

/// 静的初期化子 (原典 VA 0x00d02470): `fMinTrackingDist:LookIK` を構築し登録する。
pub fn initialize_min_tracking_dist_look_ik() {
    register_float_setting(&FMINTRACKINGDIST_LOOKIK);
}

/// 静的初期化子 (原典 VA 0x00d024a0): `fAngleMax:LookIK` を構築し登録する。
pub fn initialize_angle_max_look_ik() {
    register_float_setting(&FANGLEMAX_LOOKIK);
}

/// 静的初期化子 (原典 VA 0x00d02500): `fEaseAngleShutOff:LookIK` を構築し登録する。
pub fn initialize_ease_angle_shut_off_look_ik() {
    register_float_setting(&FEASEANGLESHUTOFF_LOOKIK);
}

/// 静的初期化子 (原典 VA 0x00d02530): `fOnOffGain:FootIK` を構築し登録する。
pub fn initialize_on_off_gain_foot_ik() {
    register_float_setting(&FONOFFGAIN_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02560): `fGroundAscendingGain:FootIK` を構築し登録する。
pub fn initialize_ground_ascending_gain_foot_ik() {
    register_float_setting(&FGROUNDASCENDINGGAIN_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02590): `fGroundDescendingGain:FootIK` を構築し登録する。
pub fn initialize_ground_descending_gain_foot_ik() {
    register_float_setting(&FGROUNDDESCENDINGGAIN_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d025c0): `fFootRaisedGain:FootIK` を構築し登録する。
pub fn initialize_foot_raised_gain_foot_ik() {
    register_float_setting(&FFOOTRAISEDGAIN_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02640): `fOriginalGroundHeightMS:FootIK` を構築し登録する。
pub fn initialize_original_ground_height_ms_foot_ik() {
    register_float_setting(&FORIGINALGROUNDHEIGHTMS_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02670): `fAnkleOffset:FootIK` を構築し登録する。
pub fn initialize_ankle_offset_foot_ik() {
    register_float_setting(&FANKLEOFFSET_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d026a0): `fPelvisUpDownBias:FootIK` を構築し登録する。
pub fn initialize_pelvis_up_down_bias_foot_ik() {
    register_float_setting(&FPELVISUPDOWNBIAS_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d026d0): `fPelvisOffsetDamping:FootIK` を構築し登録する。
pub fn initialize_pelvis_offset_damping_foot_ik() {
    register_float_setting(&FPELVISOFFSETDAMPING_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02700): `fVertErrorGain:FootIK` を構築し登録する。
pub fn initialize_vert_error_gain_foot_ik() {
    register_float_setting(&FVERTERRORGAIN_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02750): `fControllerTetherLen:FootIK` を構築し登録する。
pub fn initialize_controller_tether_len_foot_ik() {
    register_float_setting(&FCONTROLLERTETHERLEN_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02780): `fMaxStepVertError:FootIK` を構築し登録する。
pub fn initialize_max_step_vert_error_foot_ik() {
    register_float_setting(&FMAXSTEPVERTERROR_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d027b0): `fMaxFootCastMilliSec:FootIK` を構築し登録する。
pub fn initialize_max_foot_cast_milli_sec_foot_ik() {
    register_float_setting(&FMAXFOOTCASTMILLISEC_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d027e0): `fDriveGain:GrabIK` を構築し登録する。
pub fn initialize_drive_gain_grab_ik() {
    register_float_setting(&FDRIVEGAIN_GRABIK);
}

/// 静的初期化子 (原典 VA 0x00d02830): `fRagdollFeedback:FootIK` を構築し登録する。
pub fn initialize_ragdoll_feedback_foot_ik() {
    register_float_setting(&FRAGDOLLFEEDBACK_FOOTIK);
}

/// 静的初期化子 (原典 VA 0x00d02900): `fCharControllerWarpDistSqr:HAVOK` を構築し登録する。
pub fn initialize_char_controller_warp_dist_sqr_havok() {
    register_float_setting(&FCHARCONTROLLERWARPDISTSQR_HAVOK);
}

/// 静的初期化子 (原典 VA 0x00d02dc0): `fDesiredVel:RagdollAnim` を構築し登録する。
pub fn initialize_desired_vel_ragdoll_anim() {
    register_float_setting(&FDESIREDVEL_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02df0): `fImpulseLimit:RagdollAnim` を構築し登録する。
pub fn initialize_impulse_limit_ragdoll_anim() {
    register_float_setting(&FIMPULSELIMIT_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d02e20): `fDetectionUpdateTimeSec:RagdollAnim` を構築し登録する。
pub fn initialize_detection_update_time_sec_ragdoll_anim() {
    register_float_setting(&FDETECTIONUPDATETIMESEC_RAGDOLLANIM);
}

/// 静的初期化子 (原典 VA 0x00d82d60): `fNoLODFarDistanceMin:Display` を構築し登録する。
pub fn initialize_no_lod_far_distance_min_display() {
    register_float_setting(&FNOLODFARDISTANCEMIN_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d82d90): `fNoLODFarDistanceMax:Display` を構築し登録する。
pub fn initialize_no_lod_far_distance_max_display() {
    register_float_setting(&FNOLODFARDISTANCEMAX_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d82df0): `fNearDistance:Display` を構築し登録する。
pub fn initialize_near_distance_display() {
    register_float_setting(&FNEARDISTANCE_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d82e20): `fDefaultFOV:Display` を構築し登録する。
pub fn initialize_default_fov_display() {
    register_float_setting(&FDEFAULTFOV_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d82e50): `fDefaultWorldFOV:Display` を構築し登録する。
pub fn initialize_default_world_fov_display() {
    register_float_setting(&FDEFAULTWORLDFOV_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d82e80): `fDefault1stPersonFOV:Display` を構築し登録する。
pub fn initialize_default1st_person_fov_display() {
    register_float_setting(&FDEFAULT1STPERSONFOV_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d82eb0): `fPipboy1stPersonFOV:Display` を構築し登録する。
pub fn initialize_pipboy1st_person_fov_display() {
    register_float_setting(&FPIPBOY1STPERSONFOV_DISPLAY);
}

/// 静的初期化子 (原典 VA 0x00d83a40): `fLODMultTrees:LOD` を構築し登録する。
pub fn initialize_lod_mult_trees_lod() {
    register_float_setting(&FLODMULTTREES_LOD);
}

/// 静的初期化子 (原典 VA 0x00d85340): `fRenderDepthMaxDepth:Imagespace` を構築し登録する。
pub fn initialize_render_depth_max_depth_imagespace() {
    register_float_setting(&FRENDERDEPTHMAXDEPTH_IMAGESPACE);
}

/// 静的初期化子 (原典 VA 0x00d85640): `fDialogMinDistance:Audio` を構築し登録する。
pub fn initialize_dialog_min_distance_audio() {
    register_float_setting(&FDIALOGMINDISTANCE_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85670): `fDialogMaxDistance:Audio` を構築し登録する。
pub fn initialize_dialog_max_distance_audio() {
    register_float_setting(&FDIALOGMAXDISTANCE_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d856f0): `fDefaultFootVolume:Audio` を構築し登録する。
pub fn initialize_default_foot_volume_audio() {
    register_float_setting(&FDEFAULTFOOTVOLUME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85720): `fDefaultVoiceVolume:Audio` を構築し登録する。
pub fn initialize_default_voice_volume_audio() {
    register_float_setting(&FDEFAULTVOICEVOLUME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85780): `fDefaultMusicVolume:Audio` を構築し登録する。
pub fn initialize_default_music_volume_audio() {
    register_float_setting(&FDEFAULTMUSICVOLUME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d857b0): `fDefaultRadioVolume:Audio` を構築し登録する。
pub fn initialize_default_radio_volume_audio() {
    register_float_setting(&FDEFAULTRADIOVOLUME_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85830): `fDialogueFadeDecibels:Audio` を構築し登録する。
pub fn initialize_dialogue_fade_decibels_audio() {
    register_float_setting(&FDIALOGUEFADEDECIBELS_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85860): `fDialogueFadeSecondsIn:Audio` を構築し登録する。
pub fn initialize_dialogue_fade_seconds_in_audio() {
    register_float_setting(&FDIALOGUEFADESECONDSIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d859e0): `fFilterDistortionGain:Audio` を構築し登録する。
pub fn initialize_filter_distortion_gain_audio() {
    register_float_setting(&FFILTERDISTORTIONGAIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85a10): `fFilterPEQGain:Audio` を構築し登録する。
pub fn initialize_filter_peq_gain_audio() {
    register_float_setting(&FFILTERPEQGAIN_AUDIO);
}

/// 静的初期化子 (原典 VA 0x00d85d10): `fForegroundMouseMult:Controls` を構築し登録する。
pub fn initialize_foreground_mouse_mult_controls() {
    register_float_setting(&FFOREGROUNDMOUSEMULT_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00d85d40): `fForegroundMouseBase:Controls` を構築し登録する。
pub fn initialize_foreground_mouse_base_controls() {
    register_float_setting(&FFOREGROUNDMOUSEBASE_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00d85d70): `fForegroundMouseAccelTop:Controls` を構築し登録する。
pub fn initialize_foreground_mouse_accel_top_controls() {
    register_float_setting(&FFOREGROUNDMOUSEACCELTOP_CONTROLS);
}

/// 静的初期化子 (原典 VA 0x00d85da0): `fForegroundMouseAccelBase:Controls` を構築し登録する。
pub fn initialize_foreground_mouse_accel_base_controls() {
    register_float_setting(&FFOREGROUNDMOUSEACCELBASE_CONTROLS);
}

/// 422 件全ての初期化子を原典アドレス順に実行する。
pub fn initialize_all_float_settings() {
    for setting in ALL_FLOAT_SETTINGS {
        register_float_setting(setting);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn census_counts_match_canon() {
        assert_eq!(ALL_FLOAT_SETTINGS.len(), 422);
        assert_eq!(REGISTERED_BASE_SETTINGS.len(), 393);
        assert_eq!(LISTENER_BASE_SETTINGS.len(), 13);
        assert_eq!(BLEND_SETTINGS.len(), 9);
        assert_eq!(NATIVE_SETTINGS.len(), 7);
    }

    #[test]
    fn spot_values_match_canon_bits() {
        assert_eq!(FLODBOUNDRADIUSMULT_LOD.default_value(), 3.0);
        assert_eq!(FLODFADEOUTPERCENT_LOD.value_bits(), 0x3f66_6666);
    }

    #[test]
    fn registration_routes_to_each_registry() {
        initialize_all_float_settings();
        assert_eq!(with_registered_base_registry(|r| r.registered_count()), 393);
        assert_eq!(with_listener_base_registry(|r| r.registered_count()), 13);
        assert_eq!(with_blend_setting_registry(|r| r.registered_count()), 9);
        assert_eq!(with_native_setting_registry(|r| r.registered_count()), 7);
        run_float_setting_exit_cleanups();
        assert_eq!(with_registered_base_registry(|r| r.registered_count()), 0);
    }
}
