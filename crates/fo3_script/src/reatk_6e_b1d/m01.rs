//! m01: 状態切替・選択・フレーム描画・音響システム生成。

/// 0x006fef60: 有効化切替。enabled かつ flags&0x800 なら即帰る。
/// process があり現在状態と異なれば notify(13) して設定し、
/// 大域所有者でなく・process の status が偽で・enabled のとき結果オブジェクトへ反映する。
#[allow(clippy::too_many_arguments)]
pub fn apply_enabled_toggle(
    enabled: bool,
    flags: Option<u32>,
    has_process: bool,
    is_global_owner: bool,
    current_state: &mut dyn FnMut() -> bool,
    notify: &mut dyn FnMut(i32),
    set_enabled: &mut dyn FnMut(bool),
    process_status: &mut dyn FnMut() -> bool,
    fetch_result: &mut dyn FnMut() -> Option<u32>,
    result_check: &mut dyn FnMut(u16) -> bool,
    result_apply: &mut dyn FnMut(u32),
    make_key: &mut dyn FnMut(i32, i32, i32, i32) -> u16,
    make_handle: &mut dyn FnMut(i32, i32, i32) -> u32,
    manager_convert: &mut dyn FnMut(u32) -> u32,
) {
    if enabled && (flags.unwrap_or(0) & 0x800) != 0 {
        return;
    }
    if has_process && enabled != current_state() {
        notify(13);
        set_enabled(enabled);
        if !is_global_owner && !process_status() && enabled {
            if let Some(_result) = fetch_result() {
                if !result_check(make_key(0, 1, 24, 0)) {
                    result_apply(manager_convert(make_handle(1, 0, 1)));
                }
            }
        }
    }
}

/// 選択結果: result 識別子と、任意の object（識別子・flags）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub result: u32,
    pub object: Option<(u32, u32)>,
}

/// 0x006f8ed0: キーで選択する。先に (key,1) を記録し、結果と object があれば
/// object の flags に 1 を立て、(object,1,1) を適用し、結果を提出して true。
pub fn select_by_key(
    key: i32,
    record: &mut dyn FnMut(i32, i32),
    select: &mut dyn FnMut(i32) -> Option<Selection>,
    set_object_flags: &mut dyn FnMut(u32, u32),
    use_object: &mut dyn FnMut(u32, i32, i32),
    submit_result: &mut dyn FnMut(u32),
) -> bool {
    record(key, 1);
    if let Some(sel) = select(key) {
        if let Some((object, flags)) = sel.object {
            set_object_flags(object, flags | 1);
            use_object(object, 1, 1);
            submit_result(sel.result);
            return true;
        }
    }
    false
}

/// フレーム描画の可変状態（大域の写し）。
#[derive(Clone, Debug)]
pub struct FrameState {
    pub tls_value: u32,
    pub scene_active: bool,
    pub suppressed: bool,
    pub has_target: bool,
    pub scale_flag: bool,
    pub time_scale: f32,
    pub clock_flag: bool,
    pub data_id: u32,
    pub color: [f32; 4],
}

/// 0x006e73f0: フレーム描画本体。ガード値 0x27 を立て、条件群が全て偽なら予熱し、
/// target があれば描画し、時刻スケール条件が立てば時計値へ差し替えて提示後に復元し、
/// 最後に色 (0,1,1,0) へ戻してガード値を復元する。
#[allow(clippy::too_many_arguments)]
pub fn render_frame(
    state: &mut FrameState,
    context: u32,
    source_data: u32,
    a: i32,
    b: i32,
    on_active: &mut dyn FnMut(),
    check_a: &mut dyn FnMut() -> bool,
    check_b: &mut dyn FnMut() -> bool,
    check_c: &mut dyn FnMut() -> bool,
    bit1: &mut dyn FnMut() -> bool,
    bit2: &mut dyn FnMut() -> bool,
    warmup: &mut dyn FnMut(),
    draw_target: &mut dyn FnMut(u32),
    clock_check: &mut dyn FnMut() -> bool,
    clock_value: &mut dyn FnMut() -> f32,
    present: &mut dyn FnMut(i32, u32, i32),
    finish_target: &mut dyn FnMut(),
    release_target: &mut dyn FnMut(),
    decref_target: &mut dyn FnMut(),
) {
    let old = state.tls_value;
    state.tls_value = 0x27;
    if state.scene_active {
        on_active();
    }
    // 短絡順序を原典どおりに保つ（各述語は前の結果が続行条件のときだけ評価）。
    let mut go = !check_a();
    if go {
        go = !check_b();
    }
    if go {
        go = !check_c();
    }
    if go {
        go = !bit1();
    }
    if go {
        go = !bit2();
    }
    if go && !state.suppressed {
        warmup();
    }
    if state.has_target {
        draw_target(context);
    }
    let mut scaled = clock_check();
    if scaled {
        scaled = !state.suppressed;
    }
    if scaled {
        scaled = state.scale_flag;
    }
    if scaled {
        state.clock_flag = true;
        state.time_scale = clock_value();
    }
    state.data_id = source_data;
    present(a, context, b);
    if state.has_target {
        finish_target();
        release_target();
        if state.has_target {
            decref_target();
            state.has_target = false;
        }
    }
    if scaled {
        state.time_scale = 1.0;
        state.clock_flag = false;
    }
    state.color = [0.0, 1.0, 1.0, 0.0];
    state.tls_value = old;
}

/// 音響システム生成の seam 群。
pub trait AudioSeams {
    fn link_workers(&mut self);
    fn wake_first(&mut self);
    fn wake_second(&mut self);
    fn current_thread(&mut self) -> u32;
    fn register_thread(&mut self, id: u32);
    fn init_in_context(&mut self, context: i32, arg: u32);
    fn startup_service(&mut self);
    fn open_menu(&mut self);
}

/// 生成されるリソースの記述。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResourceDesc {
    pub kind: u32,
    pub unit: u32,
    pub size: u32,
    pub mode: Option<u32>,
    pub enabled: u32,
}

/// 音響システムの生成結果状態。
#[derive(Clone, Debug, PartialEq)]
pub struct AudioSystem {
    pub resources: [ResourceDesc; 5],
    pub secondary_present: bool,
    pub flags: [u32; 8],
    pub thread_id: u32,
    pub argument1: u32,
    pub argument2: u32,
    pub unk14: u32,
    pub context_after: i32,
    /// The two workers built by the member-initialiser list (each bound to
    /// its lock and the shared task handler).
    pub workers_built: [bool; 2],
}

/// 0x006e9720: 音響システムのコンストラクタトレース。
/// フラグ群を 0 にし、リソース5個（2・3番目は mode=12/enabled=1、4番目は kind=0x64/size=4/mode=13）
/// と副リソースを作り、大域カウンタが 1 より大きければ worker を結線して起こし、
/// スレッド id を記録して登録し、文脈13で初期化し、サービス開始後に文脈を 11 にしてメニューを開く。
pub fn audio_system_new(a: u32, b: u32, counter: u32, global_a304: &mut u32, seams: &mut dyn AudioSeams) -> AudioSystem {
    *global_a304 = 0;
    let plain = ResourceDesc { kind: 0x63, unit: 1, size: 0x2f7, mode: None, enabled: 0 };
    let mut r2 = plain;
    r2.mode = Some(12);
    r2.enabled = 1;
    let mut r3 = plain;
    r3.mode = Some(12);
    r3.enabled = 1;
    let r4 = ResourceDesc { kind: 0x64, unit: 1, size: 4, mode: Some(13), enabled: 0 };
    let resources = [plain, r2, r3, r4, plain];
    if counter > 1 {
        seams.link_workers();
        seams.wake_first();
        seams.wake_second();
    }
    let thread_id = seams.current_thread();
    seams.register_thread(thread_id);
    seams.init_in_context(13, b);
    seams.startup_service();
    let context_after = 11;
    seams.open_menu();
    AudioSystem {
        resources,
        secondary_present: true,
        flags: [0; 8],
        thread_id,
        argument1: a,
        argument2: b,
        unk14: 0,
        context_after,
        workers_built: [true, true],
    }
}