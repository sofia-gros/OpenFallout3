//! m03: 移動パッケージ開始（0x006fce90）。

/// 0x006fce90 の seam 群。
pub struct TravelFx<'a> {
    pub is_busy: &'a mut dyn FnMut(i32) -> bool,
    pub combat_state: &'a mut dyn FnMut() -> bool,
    /// 現在パッケージ: (識別子, 種別)。None = なし。
    pub current_package: &'a mut dyn FnMut() -> Option<(usize, i32)>,
    pub make_package: &'a mut dyn FnMut(usize, i32, i32) -> usize,
    pub package_set_target: &'a mut dyn FnMut(usize, usize),
    pub package_location: &'a mut dyn FnMut(usize) -> Option<usize>,
    pub make_location: &'a mut dyn FnMut() -> usize,
    pub package_attach_location: &'a mut dyn FnMut(usize, usize),
    pub location_set_target: &'a mut dyn FnMut(usize, usize),
    pub location_set_distance: &'a mut dyn FnMut(usize, i32),
    pub process_reset: &'a mut dyn FnMut(),
    pub make_descriptor: &'a mut dyn FnMut() -> usize,
    pub descriptor_set_radius: &'a mut dyn FnMut(usize, u32),
    pub descriptor_set_ref: &'a mut dyn FnMut(usize, usize),
    pub descriptor_set_form: &'a mut dyn FnMut(usize, usize),
    pub package_set_flag80: &'a mut dyn FnMut(usize, bool),
    pub package_attach_descriptor: &'a mut dyn FnMut(usize, usize),
    pub package_set_ref_field: &'a mut dyn FnMut(usize, usize),
    pub package_ref_field: &'a mut dyn FnMut(usize) -> usize,
    pub process_value: &'a mut dyn FnMut() -> f32,
    pub process_set_value: &'a mut dyn FnMut(f32),
    /// (パッケージ, 自身, 対象) の既定セットアップ。
    pub package_setup_default: &'a mut dyn FnMut(usize, usize, usize),
    pub descriptor_finalize: &'a mut dyn FnMut(usize),
    pub release_to_pool: &'a mut dyn FnMut(usize),
    pub process_on_start: &'a mut dyn FnMut(usize),
    pub package_set_flag_a8: &'a mut dyn FnMut(usize, bool),
    pub package_set_type: &'a mut dyn FnMut(usize, i32),
    pub package_timer: &'a mut dyn FnMut(usize) -> i32,
    pub package_timer_base: &'a mut dyn FnMut(usize) -> i32,
    pub package_set_timer_base: &'a mut dyn FnMut(usize, i32),
    pub package_set_flag94: &'a mut dyn FnMut(usize, bool),
    pub package_set_flag81: &'a mut dyn FnMut(usize, bool),
    /// フラグへ AND マスクを適用する。
    pub package_mask_flags: &'a mut dyn FnMut(usize, u32),
    pub start_package: &'a mut dyn FnMut(usize, bool, i32),
}

/// 0x006fce90: 状態 5/3・処理中・内部フラグのいずれかで即帰る。
/// 戦闘状態なら resume を偽へ落とす。現在パッケージの種別が 0x16 なら
/// 再利用し、そうでなければ生成する。位置情報が無ければ作って取り付け、
/// 対象を設定し、a7 >= 0 なら距離を設定する。プロセスをリセットし、
/// 記述子を作って a8 >= 0 なら半径を設定する。a6 があれば参照経由、
/// なければ a5 があればフォーム経由、どちらも無く参照欄が空なら
/// プロセス値が 0 以下で 20.0 を入れて既定セットアップを行う。
/// 記述子を確定してプールへ返し、resume が偽なら開始通知をする。
/// 最後に各種フィールド（a3／種別 0x13／タイマ基準からタイマを減算／
/// フラグ群／a4 とフラグマスク）を設定してパッケージを開始する。
#[allow(clippy::too_many_arguments)]
pub fn start_travel_package(
    state: i32,
    flag_10c: bool,
    self_id: usize,
    target: usize,
    resume_in: bool,
    a3: bool,
    a4: bool,
    a5: Option<usize>,
    a6: Option<usize>,
    a7: f32,
    a8: f32,
    fx: &mut TravelFx,
) {
    if state == 5 || state == 3 {
        return;
    }
    if (fx.is_busy)(0) {
        return;
    }
    if flag_10c {
        return;
    }
    let mut resume = resume_in;
    if (fx.combat_state)() {
        resume = false;
    }
    let package = match (fx.current_package)() {
        Some((id, 0x16)) => id,
        _ => (fx.make_package)(target, 0, 0),
    };
    (fx.package_set_target)(package, target);
    let location = match (fx.package_location)(package) {
        Some(loc) => loc,
        None => {
            let loc = (fx.make_location)();
            (fx.package_attach_location)(package, loc);
            loc
        }
    };
    (fx.location_set_target)(location, target);
    if a7 >= 0.0 {
        (fx.location_set_distance)(location, a7 as i32);
    }
    (fx.process_reset)();
    let descriptor = (fx.make_descriptor)();
    if a8 >= 0.0 {
        (fx.descriptor_set_radius)(descriptor, a8 as u32);
    }
    if let Some(r) = a6 {
        (fx.descriptor_set_ref)(descriptor, r);
        (fx.package_set_flag80)(package, false);
        (fx.package_attach_descriptor)(package, descriptor);
        (fx.package_set_ref_field)(package, r);
    } else if let Some(f) = a5 {
        (fx.descriptor_set_form)(descriptor, f);
        (fx.package_set_flag80)(package, false);
        (fx.package_attach_descriptor)(package, descriptor);
    } else if (fx.package_ref_field)(package) == 0 {
        if (fx.process_value)() <= 0.0 {
            (fx.process_set_value)(20.0);
        }
        (fx.package_setup_default)(package, self_id, target);
    }
    if descriptor != 0 {
        (fx.descriptor_finalize)(descriptor);
        (fx.release_to_pool)(descriptor);
    }
    if !resume {
        (fx.process_on_start)(self_id);
    }
    (fx.package_set_flag_a8)(package, a3);
    (fx.package_set_type)(package, 0x13);
    let timer = (fx.package_timer)(package);
    let base = (fx.package_timer_base)(package);
    (fx.package_set_timer_base)(package, base - timer);
    (fx.package_set_flag94)(package, false);
    (fx.package_set_flag81)(package, a4);
    if a4 {
        (fx.package_mask_flags)(package, 0xf9ffffff);
    }
    (fx.start_package)(package, resume, 1);
}
