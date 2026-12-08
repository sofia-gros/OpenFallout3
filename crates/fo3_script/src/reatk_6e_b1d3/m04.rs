//! 0x006eb1a0 (world / player initialisation sequence).

#[derive(Clone, Default)]
pub struct Setting {
    pub is_string: bool,
    pub value: String,
}

#[derive(Clone, Default)]
pub struct InitState {
    pub object_present: bool,
    pub object_child0: Option<u32>,
    pub settings: [Setting; 10],
    pub check_4ac0: bool,
    pub rate: u32,
    pub extra_has16: bool,
    pub has_fdcc: bool,
    pub table_global: u32,
    pub other_global: u32,
    pub arg_e8: u32,
    pub arg_e4: u32,
}

pub trait InitSeam {
    fn scope_init(&mut self, v: i32);
    fn scope_set(&mut self, v: i32);
    fn scope_restore(&mut self);
    fn time_43c230(&mut self) -> u32;
    fn call_6eaef0(&mut self);
    fn manager_78c030(&mut self, object: u32);
    fn make_438510(&mut self, table: u32, other: u32, object: Option<u32>, arg_e8: u32, arg_e4: u32) -> u32;
    fn call_434630(&mut self, id: u32);
    fn call_59b8e0(&mut self, v: i32);
    fn call_bce3b0(&mut self);
    fn call_4c0c20(&mut self);
    fn call_7a9360(&mut self);
    fn root_8268a0(&mut self, root: u32);
    fn root_8264c0(&mut self, root: u32);
    fn lookup_file(&mut self, name: &str) -> Option<u32>;
    fn file_mark(&mut self, file: u32, on: bool);
    fn fallback_lookup(&mut self) -> Option<u32>;
    fn fallback_mark(&mut self, file: u32, on: bool);
    fn make_player(&mut self) -> u32;
    fn player_init(&mut self, player: u32, a: i32, b: i32);
    fn call_446220(&mut self, v: i32);
    fn call_437990(&mut self);
    fn call_436770(&mut self);
    fn call_436980(&mut self);
    fn call_437b60(&mut self);
    fn call_5b5ea0(&mut self);
    fn lookup_npc(&mut self) -> u32;
    fn player_4e8670(&mut self, npc: u32);
    fn set_position(&mut self, x: f32, y: f32, z: f32);
    fn call_4e86c0(&mut self);
    fn player_refresh(&mut self);
    fn call_722110(&mut self, v: i32);
    fn call_c24b70(&mut self, npc: u32);
    fn call_43cd30(&mut self);
    fn set_rate_ms(&mut self, v: f32);
}

/// 0x006eb1a0
pub fn init_world(root: u32, st: &InitState, fx: &mut dyn InitSeam) {
    fx.scope_init(10);
    let time = fx.time_43c230();
    fx.call_6eaef0();
    let mut object: Option<u32> = if st.object_present { Some(1) } else { None };
    if object.is_some() {
        fx.manager_78c030(object.unwrap());
        object = st.object_child0;
    }
    let view = fx.make_438510(st.table_global, st.other_global, object, st.arg_e8, st.arg_e4);
    let _ = time;
    fx.scope_restore();
    fx.call_434630(view);
    fx.call_59b8e0(0);
    fx.call_bce3b0();
    fx.call_4c0c20();
    fx.call_7a9360();
    fx.scope_set(25);
    fx.root_8268a0(root);
    fx.root_8264c0(root);
    fx.scope_restore();
    let mut found = false;
    for setting in st.settings.iter() {
        if setting.is_string && !setting.value.is_empty() {
            if let Some(file) = fx.lookup_file(&setting.value) {
                fx.file_mark(file, true);
                found = true;
            }
        }
    }
    if !st.check_4ac0 && !found {
        if let Some(file) = fx.fallback_lookup() {
            fx.fallback_mark(file, true);
        }
    }
    fx.scope_set(52);
    let player = fx.make_player();
    fx.player_init(player, 20, 1);
    fx.scope_restore();
    fx.call_446220(0);
    fx.call_437990();
    fx.call_436770();
    if st.has_fdcc {
        fx.call_436980();
    }
    fx.call_437b60();
    fx.call_5b5ea0();
    fx.scope_set(52);
    let npc = fx.lookup_npc();
    fx.player_4e8670(npc);
    // Position assignment order in the trace: y = x = 2048.0, then z = 0.0.
    fx.set_position(2048.0, 2048.0, 0.0);
    fx.call_4e86c0();
    fx.player_refresh();
    fx.call_722110(0);
    if !st.extra_has16 {
        fx.call_c24b70(npc);
    }
    fx.call_43cd30();
    let rate = st.rate;
    if (1..=199).contains(&rate) {
        fx.set_rate_ms(if rate != 0 { (1000.0f64 / rate as f64) as f32 } else { 0.0 });
    }
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct InitFx {
    pub files: Vec<Option<u32>>,
    pub fallback_file: Option<u32>,
    pub rate_ms: f32,
    pub log: Vec<String>,
    pub lookup_idx: usize,
}

impl InitSeam for InitFx {
    fn scope_init(&mut self, v: i32) { self.log.push(format!("scopeinit:{v}")); }
    fn scope_set(&mut self, v: i32) { self.log.push(format!("scopeset:{v}")); }
    fn scope_restore(&mut self) { self.log.push("scoperestore".into()); }
    fn time_43c230(&mut self) -> u32 { 1 }
    fn call_6eaef0(&mut self) { self.log.push("call6eaef0".into()); }
    fn manager_78c030(&mut self, object: u32) { self.log.push(format!("manager78c030:{object}")); }
    fn make_438510(&mut self, table: u32, other: u32, object: Option<u32>, e8: u32, e4: u32) -> u32 { self.log.push(format!("make438510:{table}:{other}:{object:?}:{e8}:{e4}")); 2 }
    fn call_434630(&mut self, id: u32) { self.log.push(format!("call434630:{id}")); }
    fn call_59b8e0(&mut self, v: i32) { self.log.push(format!("call59b8e0:{v}")); }
    fn call_bce3b0(&mut self) { self.log.push("callbce3b0".into()); }
    fn call_4c0c20(&mut self) { self.log.push("call4c0c20".into()); }
    fn call_7a9360(&mut self) { self.log.push("call7a9360".into()); }
    fn root_8268a0(&mut self, root: u32) { self.log.push(format!("root8268a0:{root}")); }
    fn root_8264c0(&mut self, root: u32) { self.log.push(format!("root8264c0:{root}")); }
    fn lookup_file(&mut self, _name: &str) -> Option<u32> {
        let r = self.files.get(self.lookup_idx).copied().flatten();
        self.lookup_idx += 1;
        r
    }
    fn file_mark(&mut self, file: u32, on: bool) { self.log.push(format!("filemark:{file}:{on}")); }
    fn fallback_lookup(&mut self) -> Option<u32> { self.fallback_file }
    fn fallback_mark(&mut self, file: u32, on: bool) { self.log.push(format!("fallbackmark:{file}:{on}")); }
    fn make_player(&mut self) -> u32 { 3 }
    fn player_init(&mut self, player: u32, a: i32, b: i32) { self.log.push(format!("playerinit:{player}:{a}:{b}")); }
    fn call_446220(&mut self, v: i32) { self.log.push(format!("call446220:{v}")); }
    fn call_437990(&mut self) { self.log.push("call437990".into()); }
    fn call_436770(&mut self) { self.log.push("call436770".into()); }
    fn call_436980(&mut self) { self.log.push("call436980".into()); }
    fn call_437b60(&mut self) { self.log.push("call437b60".into()); }
    fn call_5b5ea0(&mut self) { self.log.push("call5b5ea0".into()); }
    fn lookup_npc(&mut self) -> u32 { 4 }
    fn player_4e8670(&mut self, npc: u32) { self.log.push(format!("player4e8670:{npc}")); }
    fn set_position(&mut self, x: f32, y: f32, z: f32) { self.log.push(format!("setpos:{x}:{y}:{z}")); }
    fn call_4e86c0(&mut self) { self.log.push("call4e86c0".into()); }
    fn player_refresh(&mut self) { self.log.push("playerrefresh".into()); }
    fn call_722110(&mut self, v: i32) { self.log.push(format!("call722110:{v}")); }
    fn call_c24b70(&mut self, npc: u32) { self.log.push(format!("callc24b70:{npc}")); }
    fn call_43cd30(&mut self) { self.log.push("call43cd30".into()); }
    fn set_rate_ms(&mut self, v: f32) { self.rate_ms = v; }
}