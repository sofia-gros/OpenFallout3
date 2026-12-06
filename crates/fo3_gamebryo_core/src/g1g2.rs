use crate::g1g::{spawn_step_830, SpawnHost};
// Group g1g2: system init sequence, runtime ctor.
// Evidence: 0x00bbfa10, 0x00ba8300.
use crate::g1g::{Mat3, V3};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SysRecord {
    pub f3c: f32,
    pub f40: f32,
    pub f48: f32,
    pub f4c: f32,
}

pub trait InitHost {
    fn set_mode_flag(&mut self, v: bool); // seam: global mode flag write
    fn alloc_engine(&mut self) -> u32; // seam: engine allocation
    fn alloc_elems(&mut self, count: u32) -> u32; // seam: element array allocation
    fn set_global_value(&mut self, v: i32); // seam: global value write
    fn register_system(&mut self); // seam: system registration call
    fn set_shared_ptr(&mut self, id: u32); // seam: shared-pointer global write (points at owner's shared field)
    fn push_pointer(&mut self, v: u32); // seam: global pointer list append
    fn seed_rng(&mut self, seed: u32); // seam: generator seeding
    fn rng_range(&mut self, lo: f32, hi: f32) -> f32; // seam: generator range
    fn srand(&mut self, seed: u32); // seam: C library reseed
    fn time_now(&self) -> u32; // seam: current time
    fn system_init_count(&mut self, count: u16); // seam: system count init
    fn system_init_zero(&mut self); // seam: system zero init
    fn set_seed_global(&mut self, seed: u32); // seam: seed global write
    fn engine_emit(&mut self, seed: u32, random: f32, shared_field: u32, rotation: &Mat3, direction: V3, scale_const: f32); // seam: engine emit call
    fn post_init(&mut self); // seam: post-init call
    fn step_pyramid(&mut self, dt: f32); // seam: pyramid step (0x00bbed60)
    fn scale_const(&self) -> f32; // seam constant at 0x00db38b8
}

#[derive(Clone, Debug, Default)]
pub struct InitOwner {
    pub mode: bool,
    pub seed: u32,
    pub scale: f32,
    pub spread: f32,
    pub cseed: u32,
    pub count70: u16,
    pub pos: V3,
    pub shared: u32,
    pub global_val: i32,
    pub count: u32,
    pub pointers: Vec<u32>,
    pub records: Vec<SysRecord>,
}

// 0x00bbfa10: particle system initialization sequence.
pub fn system_init_fa10<H: InitHost>(host: &mut H, o: &mut InitOwner, dt: f32) {
    host.set_mode_flag(!o.mode);
    let _engine = host.alloc_engine();
    let mut _elems = 0u32;
    if !o.mode {
        _elems = host.alloc_elems(o.count);
    }
    host.set_global_value(o.global_val);
    host.register_system();
    host.set_shared_ptr(o.shared);
    for i in 0..o.pointers.len() {
        let v = o.pointers[i];
        host.push_pointer(v);
    }
    host.seed_rng(o.seed);
    let random = host.rng_range(o.scale - o.spread, o.scale + o.spread);
    host.srand(o.cseed);
    if o.scale > 0.0 {
        for r in o.records.iter_mut() {
            r.f48 = r.f3c * o.scale;
            r.f4c = r.f40 * o.scale;
        }
    }
    host.seed_rng(o.seed);
    host.system_init_count(o.count70);
    host.system_init_zero();
    let direction = V3::new(0.0, 0.0, 1.0);
    let rotation = Mat3::identity();
    host.set_seed_global(o.seed);
    let sc = host.scale_const();
    host.engine_emit(o.seed, random, 0, &rotation, direction, sc);
    host.post_init();
    if !o.mode {
        host.step_pyramid(dt);
    }
    let now = host.time_now();
    host.srand(now);
}

pub trait CtorHost {
    fn default_floats(&self) -> (f32, f32, f32); // seam constants (three global floats)
    fn alloc(&mut self, kind: u8, arg: i32) -> Result<u32, String>; // seam: pooled allocation + construction; kind: 0..6 sub-objects, 7 = float block, 8 = int block, 9 = group, 10 = extra
    fn enter_lock(&mut self); // seam: critical section enter
    fn leave_lock(&mut self); // seam: critical section leave
    fn registry_add(&mut self, id: u32); // seam: registry insertion
    fn set_global_slot(&mut self, id: u32); // seam: global slot write
    fn report_error(&mut self, msg: String); // seam: error report with formatted message
    fn format_msg(&self, template: u8, detail: &str) -> String; // seam: formatted message builder (templates: 1 = failed, 2 = unknown)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuntimeObj {
    pub m00: u32,
    pub m04: u32,
    pub m08: u32,
    pub m0c: u32,
    pub m10: u32,
    pub m14: u32,
    pub m18: i32,
    pub m1c: f32,
    pub m20: f32,
    pub m24: f32,
    pub m28: f32,
    pub m2c: i32,
    pub m30: Vec<i32>,
    pub m34: i32,
    pub m38: u32,
    pub m3c: i32,
    pub m40: Vec<f32>,
    pub m44: u8,
    pub m45: u8,
    pub m48: i32,
    pub m4c: i32,
    pub m50: i32,
    pub m54: i16,
    pub m58: i32,
    pub m5c: u32,
    pub m60: u32,
    pub m64: i16,
    pub m68: i32,
    pub m6c: u8,
    pub m6d: u8,
    pub m70: [f32; 12],
    pub registry_count: i32,
}

// 0x00ba8300: tree runtime constructor.
pub fn runtime_ctor_8300<H: CtorHost>(host: &mut H) -> RuntimeObj {
    let (f1, f2, f3) = host.default_floats();
    let mut o = RuntimeObj {
        m1c: f1,
        m20: f2,
        m24: f3,
        m18: 1,
        m3c: -1,
        m44: 0x54,
        m48: -1,
        ..Default::default()
    };
    let build = |host: &mut H, o: &mut RuntimeObj| -> Result<(), String> {
        o.m10 = host.alloc(0, 0)?;
        o.m04 = host.alloc(1, 0)?;
        o.m00 = host.alloc(2, 0)?;
        o.m0c = host.alloc(3, 0)?;
        o.m08 = host.alloc(4, 0)?;
        o.m14 = host.alloc(5, 0)?;
        // float block of 0x1c bytes = 7 floats; int block of 4 bytes = 1 int
        let fb = host.alloc(7, 0)?;
        o.m40 = vec![0.0; 7];
        let _ = fb;
        let ib = host.alloc(8, 0)?;
        let _ = ib;
        o.m30 = vec![1];
        o.m38 = host.alloc(9, 0)?;
        o.m5c = host.alloc(6, 0)?;
        o.m60 = host.alloc(1, 1)?;
        host.enter_lock();
        host.registry_add(1);
        o.registry_count += 1;
        host.leave_lock();
        host.set_global_slot(o.m0c);
        o.m40[0] = 0.0;
        o.m40[1] = 0.0;
        o.m40[2] = 0.0;
        o.m40[3] = 1.0;
        o.m40[4] = 1.0;
        o.m40[5] = 1.0;
        o.m40[6] = 1.0;
        for i in 0..12 {
            o.m70[i] = 0.0;
        }
        Ok(())
    };
    match build(host, &mut o) {
        Ok(()) => {}
        Err(e) => {
            let msg = host.format_msg(1, &e);
            host.report_error(msg);
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct SpawnH {
        spawned: Option<(V3, V3, V3)>,
    }
    impl SpawnHost for SpawnH {
        fn curve_value(&self, _c: usize, _t: f32) -> f32 { 2.0 }
        fn config_count(&self, _c: usize) -> i32 { 4 }
        fn rng_range(&mut self, _lo: f32, _hi: f32) -> f32 { 10.0 }
        fn angle_min(&self) -> f32 { 0.0 }
        fn angle_max(&self) -> f32 { 360.0 }
        fn fixed_angle(&self) -> f32 { 0.0 }
        fn axis_angle(&self, _m: &mut Mat3, _a: f32, _axis: V3) {}
        fn yaw(&self, _m: &mut Mat3, _a: f32) {}
        fn forward_vector(&self) -> V3 { V3::new(0.0, 0.0, 1.0) }
        fn parent_depth(&self) -> i32 { 0 }
        fn spawn_segment(&mut self, pos: V3, _time: f32, forward: V3, toward: V3, _speed: f32, _mode: i32, _flags: i32) {
            self.spawned = Some((pos, forward, toward));
        }
    }

    #[test]
    fn spawn_step_trace() {
        let mut h = SpawnH::default();
        // distance = 2*3 = 6; step = max(6/4, 0.01) = 1.5; forward = (0,0,1)
        spawn_step_830(&mut h, &[], None, 3.0, 0, V3::new(1.0, 2.0, 3.0), 0.5, Mat3::identity(), V3::new(1.0, 0.0, 0.0), 0, 1.0, 0);
        let (pos, fwd, toward) = h.spawned.unwrap();
        assert_eq!(pos, V3::new(1.0, 2.0, 4.5));
        assert_eq!(fwd, V3::new(0.0, 0.0, 1.0));
        assert_eq!(toward, fwd); // no node -> toward = forward
    }

    #[derive(Default)]
    struct InitH {
        log: RefCell<Vec<String>>,
    }
    impl InitHost for InitH {
        fn set_mode_flag(&mut self, v: bool) { self.log.borrow_mut().push(format!("flag {v}")); }
        fn alloc_engine(&mut self) -> u32 { self.log.borrow_mut().push("engine".into()); 1 }
        fn alloc_elems(&mut self, count: u32) -> u32 { self.log.borrow_mut().push(format!("elems {count}")); 2 }
        fn set_global_value(&mut self, v: i32) { self.log.borrow_mut().push(format!("global {v}")); }
        fn register_system(&mut self) { self.log.borrow_mut().push("register".into()); }
        fn set_shared_ptr(&mut self, id: u32) { self.log.borrow_mut().push(format!("shared {id}")); }
        fn push_pointer(&mut self, v: u32) { self.log.borrow_mut().push(format!("push {v}")); }
        fn seed_rng(&mut self, seed: u32) { self.log.borrow_mut().push(format!("seed {seed}")); }
        fn rng_range(&mut self, lo: f32, hi: f32) -> f32 { self.log.borrow_mut().push(format!("rng {lo} {hi}")); 5.0 }
        fn srand(&mut self, seed: u32) { self.log.borrow_mut().push(format!("srand {seed}")); }
        fn time_now(&self) -> u32 { 999 }
        fn system_init_count(&mut self, count: u16) { self.log.borrow_mut().push(format!("syscount {count}")); }
        fn system_init_zero(&mut self) { self.log.borrow_mut().push("syszero".into()); }
        fn set_seed_global(&mut self, seed: u32) { self.log.borrow_mut().push(format!("seedglobal {seed}")); }
        fn engine_emit(&mut self, seed: u32, random: f32, _sf: u32, _r: &Mat3, _d: V3, _sc: f32) {
            self.log.borrow_mut().push(format!("emit {seed} {random}"));
        }
        fn post_init(&mut self) { self.log.borrow_mut().push("post".into()); }
        fn step_pyramid(&mut self, _dt: f32) { self.log.borrow_mut().push("step".into()); }
        fn scale_const(&self) -> f32 { 1.0 }
    }

    #[test]
    fn init_sequence() {
        let h = InitH::default();
        let mut o = InitOwner {
            mode: false,
            seed: 7,
            scale: 10.0,
            spread: 2.0,
            cseed: 3,
            count70: 4,
            shared: 55,
            global_val: 6,
            count: 2,
            pointers: vec![11, 12],
            records: vec![SysRecord { f3c: 2.0, f40: 3.0, ..Default::default() }],
            ..Default::default()
        };
        // need &mut through RefCell log: use a wrapper
        let mut hh = InitH { log: h.log };
        system_init_fa10(&mut hh, &mut o, 0.5);
        let log = hh.log.borrow();
        let expect = vec![
            "flag true", "engine", "elems 2", "global 6", "register", "shared 55",
            "push 11", "push 12", "seed 7", "rng 8 12", "srand 3", "seed 7",
            "syscount 4", "syszero", "seedglobal 7", "emit 7 5", "post", "step", "srand 999",
        ];
        assert_eq!(*log, expect);
        assert_eq!(o.records[0].f48, 20.0);
        assert_eq!(o.records[0].f4c, 30.0);
    }

    #[derive(Default)]
    struct CtorH {
        log: RefCell<Vec<String>>,
    }
    impl CtorHost for CtorH {
        fn default_floats(&self) -> (f32, f32, f32) { (1.5, 2.5, 3.5) }
        fn alloc(&mut self, kind: u8, arg: i32) -> Result<u32, String> {
            self.log.borrow_mut().push(format!("alloc {kind} {arg}"));
            Ok(100 + kind as u32)
        }
        fn enter_lock(&mut self) { self.log.borrow_mut().push("enter".into()); }
        fn leave_lock(&mut self) { self.log.borrow_mut().push("leave".into()); }
        fn registry_add(&mut self, _id: u32) { self.log.borrow_mut().push("registry".into()); }
        fn set_global_slot(&mut self, id: u32) { self.log.borrow_mut().push(format!("slot {id}")); }
        fn report_error(&mut self, msg: String) { self.log.borrow_mut().push(format!("error {msg}")); }
        fn format_msg(&self, template: u8, detail: &str) -> String { format!("t{template}:{detail}") }
    }

    #[test]
    fn ctor_fields() {
        let mut h = CtorH::default();
        let o = runtime_ctor_8300(&mut h);
        assert_eq!(o.m1c, 1.5);
        assert_eq!(o.m44, 0x54);
        assert_eq!(o.m3c, -1);
        assert_eq!(o.m48, -1);
        assert_eq!(o.m18, 1);
        assert_eq!(o.m40, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
        assert_eq!(o.m30, vec![1]);
        assert!(o.m70.iter().all(|&x| x == 0.0));
        assert_eq!(o.registry_count, 1);
    }
}
