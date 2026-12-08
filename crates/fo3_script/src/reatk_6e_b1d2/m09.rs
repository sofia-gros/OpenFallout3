//! m09: アクタのティック処理（0x006fe810）。

/// コンテキスト（対話情報）。
#[derive(Clone, Copy, Debug)]
pub struct TickContext {
    /// 送信元。None = なし。値は送信元のフィールド値。
    pub source: Option<usize>,
    pub flag: bool,
    pub count: i32,
    pub topic: i32,
    pub index: i32,
    pub kind: i32,
    pub speaker: i32,
}

/// アクタの可変状態（写し）。
#[derive(Clone, Debug, Default)]
pub struct TickState {
    pub active: bool,
    pub busy: bool,
    pub waiting: bool,
    pub updating: bool,
    pub locked: bool,
    pub last_flag: bool,
    pub rot_z: f32,
    pub mode: i32,
    /// 自身の識別子フィールド。
    pub self_field: usize,
}

/// 0x006fe810 の seam 群。
/// ハンドラ識別子3種は未同定の関数ポインタ定数であり、
/// 呼び出し側が seam 値として渡す。
pub trait TickFx {
    fn get_primary(&mut self) -> Option<usize>;
    /// 特殊オブジェクト: (種別, 所有者)。None = なし。
    fn get_special(&mut self) -> Option<(i32, usize)>;
    fn set_special_owner(&mut self, owner: usize);
    fn clear_special_owner(&mut self);
    fn process_present(&mut self) -> bool;
    fn set_global_current(&mut self, actor: usize);
    /// (送信元値, 0, 種別, 1) でレコードを生成し識別子を返す。
    fn create_record(&mut self, source: usize, a: i32, kind: i32, b: i32) -> i32;
    fn dispatcher_register(&mut self, id: i32, handler: usize, field: usize);
    fn context_name_value(&mut self) -> u32;
    #[allow(clippy::too_many_arguments)]
    fn compute_value(
        &mut self,
        speaker: i32,
        kind: i32,
        topic: i32,
        name: u32,
        index: i32,
        count: i32,
        player: usize,
    ) -> (f32, i32);
    fn process_set_value(&mut self, value: f32);
    fn component_present(&mut self) -> bool;
    fn component_update(&mut self);
    fn controller_present(&mut self) -> bool;
    fn is_blocked(&mut self) -> bool;
    fn controller_check(&mut self) -> bool;
    fn player_pos(&mut self) -> [f32; 3];
    fn self_pos(&mut self) -> [f32; 3];
    /// 方向ベクトルの方位角（atan 系ヘルパの seam: x/y の atan に象限補正を
    /// 加えた角度を返す。長さではない — VV-143 で契約を訂正）。
    fn heading_angle(&mut self, dir: [f32; 3]) -> f32;
    /// 角度の正規化（未同定の大域定数2個を内包する seam）。
    fn normalize_angle(&mut self, value: f32) -> f32;
    fn controller_turn(&mut self, pos: [f32; 3], mode: i32);
    fn controller_set_flag(&mut self, value: bool);
    fn apply_local(&mut self, delta: f32, mode: i32);
    fn update_140(&mut self);
    fn process_field28(&mut self) -> bool;
    fn process_resource(&mut self) -> Option<usize>;
    fn resource_field34(&mut self, resource: usize) -> bool;
    fn resource_update(&mut self, resource: usize, mode: i32);
    fn process_result_valid(&mut self, mode: i32) -> bool;
    fn process_target(&mut self, actor: usize) -> Option<usize>;
    fn process_is_busy(&mut self) -> bool;
    fn root_check(&mut self) -> bool;
    fn link_value(&mut self, index: i32) -> i32;
    fn target_set_mode(&mut self, target: usize, mode: i32, flag: i32);
    fn target_start(&mut self, target: usize, a: f32, b: i32, c: i32, d: i32, e: i32, f: i32);
    fn make_replacement(&mut self) -> Option<usize>;
    fn primary_check(&mut self, primary: usize) -> bool;
    fn process_is_done(&mut self) -> bool;
    fn process_notify(&mut self, actor: usize, a: i32, b: i32, c: i32, d: i32, e: i32);
}

/// 0x006fe810: 主オブジェクトが無ければ即帰る（特殊オブジェクトの
/// 種別 0x1c 判定が先）。コンテキストがありプロセスと能動条件が
/// 合えば現在アクタを大域へ設定し、レコードを初期化して開始状態に
/// する。送信元があればレコードを生成してディスパッチャへ登録し
/// 待機・準備・能動を落とす。準備が整い待機中なら値を計算し、
/// notify が真ならレコードへ2件登録し、更新フラグを落として
/// プロセスへ値を設定する。コンポーネントを更新し、コントローラが
/// あり遮断もロックもなければプレイヤ方向への回転判定（角度差の
/// 絶対値 > 0.017453292 で回転）を行い、フラグを立てて適用し戻す。
/// 140更新、リソース条件でのリソース更新、結果の有効性に応じた
/// 対象のモード設定／開始（状態 8 は大域フラグで分岐、状態 1 は
/// モード 6、状態 5 はモード 5、結果が有効で状態 8 なら代替対象へ
/// 同じ処理）を行い、開始していれば特殊オブジェクトの所有者を
/// 自身へ戻し、特殊があり主チェックが真でプロセス未完了なら通知する。
#[allow(clippy::too_many_arguments)]
pub fn tick_actor(
    state: &mut TickState,
    self_id: usize,
    player: usize,
    delta: f32,
    ctx: Option<TickContext>,
    notify: bool,
    handler_a: usize,
    handler_b: usize,
    handler_c: usize,
    link_flag: bool,
    fx: &mut dyn TickFx,
) {
    let primary = fx.get_primary();
    let special = match fx.get_special() {
        Some((0x1c, owner)) => Some(owner),
        _ => None,
    };
    let primary = match primary {
        Some(p) => p,
        None => return,
    };
    let mut started = false;
    if let Some(ctx) = ctx {
        if fx.process_present() && state.active {
            fx.set_global_current(self_id);
            state.busy = true;
            // レコード初期値: id=-1, flag=false, value=0
            let mut rec_id: i32 = -1;
            started = true;
            let mut ready = true;
            if let Some(source) = ctx.source {
                let created = fx.create_record(source, 0, 0x102, 1);
                fx.dispatcher_register(created, handler_a, state.self_field);
                state.waiting = false;
                ready = false;
                state.active = false;
            }
            state.last_flag = ctx.flag;
            if ready && state.waiting {
                let name = fx.context_name_value();
                let (value, new_rec_id) = fx.compute_value(
                    ctx.speaker, ctx.kind, ctx.topic, name, ctx.index, ctx.count, player,
                );
                rec_id = new_rec_id;
                if notify {
                    fx.dispatcher_register(rec_id, handler_b, state.self_field);
                    fx.dispatcher_register(rec_id, handler_c, state.self_field);
                }
                state.updating = false;
                fx.process_set_value(value);
            }
        }
    }
    if fx.component_present() {
        fx.component_update();
    }
    if fx.controller_present() && !fx.is_blocked() && !state.locked {
        if !fx.controller_check() {
            let pp = fx.player_pos();
            let sp = fx.self_pos();
            let dir = [pp[0] - sp[0], pp[1] - sp[1], pp[2] - sp[2]];
            let mut diff = fx.heading_angle(dir);
            diff -= state.rot_z;
            diff = fx.normalize_angle(diff);
            let delta2 = diff.abs();
            if delta2 > 0.017453292 {
                let pp2 = fx.player_pos();
                fx.controller_turn(pp2, 0);
            }
        }
        fx.controller_set_flag(true);
        fx.apply_local(delta, 0);
        fx.controller_set_flag(false);
    }
    fx.update_140();
    if fx.process_present() && !fx.process_field28() {
        if let Some(resource) = fx.process_resource() {
            if fx.resource_field34(resource) {
                fx.resource_update(resource, 0);
            }
        }
    }
    if fx.process_present() {
        let valid = fx.process_result_valid(0);
        let target = fx.process_target(self_id);
        if !valid {
            if let Some(owner) = special {
                if owner != 0 {
                    fx.clear_special_owner();
                }
            }
            if let Some(t) = target {
                if state.mode == 8 {
                    if link_flag {
                        if !fx.process_is_busy() && fx.root_check() {
                            let mode = fx.link_value(4);
                            fx.target_set_mode(t, mode, 0);
                        }
                    } else {
                        fx.target_start(t, 0.0, 1, 0, 0, 0, 0);
                    }
                } else {
                    match state.mode {
                        1 => fx.target_set_mode(t, 6, 0),
                        5 => fx.target_set_mode(t, 5, 0),
                        _ => {}
                    }
                }
            }
        } else if let Some(t) = target {
            if state.mode == 8 {
                if let Some(replacement) = fx.make_replacement() {
                    let _ = t;
                    if link_flag {
                        if !fx.process_is_busy() && fx.root_check() {
                            let mode = fx.link_value(4);
                            fx.target_set_mode(replacement, mode, 0);
                        }
                    } else {
                        fx.target_start(replacement, 0.0, 1, 0, 0, 0, 0);
                    }
                }
            }
        }
    }
    if started && special.is_some() {
        fx.set_special_owner(self_id);
    }
    if special.is_some() && fx.primary_check(primary) && !fx.process_is_done() {
        fx.process_notify(self_id, 0, 2, 1, 0, 1);
    }
}