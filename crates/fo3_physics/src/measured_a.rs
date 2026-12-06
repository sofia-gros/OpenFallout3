// Module A: smallest Havok-side bodies of f3blk_009c0000_o2.cpp, trace-faithful
// drafts with named seams for unidentified globals and callees.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

// --- 0x009ddac0: lazy cached object; register with owner when active.
pub struct LazyCache { pub active: bool, pub cached: Option<u32> }
pub fn lazy_get(cache: &mut LazyCache, create: &mut dyn FnMut() -> u32,
                register: &mut dyn FnMut(u32)) -> (u32, bool) {
    if cache.cached.is_none() {
        let obj = create();
        cache.cached = Some(obj);
        if cache.active { register(obj); }
        (obj, true)
    } else { (cache.cached.unwrap(), false) }
}

// --- 0x009d9ea0: spring link setup; rest = |x - y| over xyz only.
pub struct SpringLink { pub a_tf: [Vec4; 4], pub b_tf: [Vec4; 4],
    pub pivot_a: Vec4, pub pivot_b: Vec4, pub rest: f32 }
pub fn spring_setup(link: &mut SpringLink, x: &Vec4, y: &Vec4,
                    xform: &mut dyn FnMut(&[Vec4; 4], &Vec4) -> Vec4) {
    let wa = xform(&link.a_tf, x);
    let wb = xform(&link.b_tf, y);
    link.pivot_a = wa; link.pivot_b = wb;
    let dx = x.x - y.x; let dy = x.y - y.y; let dz = x.z - y.z;
    link.rest = (dx * dx + dy * dy + dz * dz).sqrt();
}

// --- 0x009dad20: breakable constraint data construction.
// Order: base refcount=1; bridge atom clears bridge with uninitialised owner
// (None); body then sets the bridge owner to self (Some(id)).
pub fn breakable_new(id: u32, set_bridge: &mut dyn FnMut(Option<u32>)) -> i16 {
    let refs: i16 = 1;
    set_bridge(None);
    set_bridge(Some(id));
    refs
}

// --- 0x009ddec0: generic constraint data construction.
// Order: base refcount=1; bridge atom clear (None); scheme init with the
// FinishLoaded flag; bridge owner set to self (Some(id)).
pub fn generic_new(id: u32, finishing: i32,
                   set_bridge: &mut dyn FnMut(Option<u32>),
                   scheme_init: &mut dyn FnMut(i32)) -> i16 {
    let refs: i16 = 1;
    set_bridge(None);
    scheme_init(finishing);
    set_bridge(Some(id));
    refs
}

// --- 0x009daca0: owner construction from a parent shape.
pub struct ParentShape { pub memory: u16, pub refs: i16 }
pub struct Owner330 { pub vtable: usize, pub refs: i16, pub unk08: u32,
    pub marker: u16, pub value: f32, pub parent_id: u32,
    pub first: u16, pub second: u16, pub flag24: u8, pub flag25: u8, pub unk28: u32 }
pub fn owner330_new(parent: &mut ParentShape, parent_id: u32, threshold: f32, vtable: usize,
                    get_bounds: &mut dyn FnMut(u8) -> (u16, u16),
                    register_handle: &mut dyn FnMut()) -> Owner330 {
    let mut o = Owner330 { vtable, refs: 1, unk08: 0, marker: 1, value: threshold,
        parent_id, first: 0, second: 0, flag24: 0, flag25: 0, unk28: 0 };
    if parent.memory != 0 { parent.refs += 1; }
    let (f, s) = get_bounds(1);
    o.first = f; o.second = s;
    register_handle();
    o
}

// --- 0x009dd0e0 / 0x009dac50: ref-counted slot assignment.
// Addref new (when its live word is set), release old (delete at zero), store.
#[derive(Clone, Copy, Default)]
pub struct RefCounted { pub live: i16, pub refs: i16 }
pub fn ref_assign(objs: &mut [RefCounted], slot: &mut Option<usize>, p: Option<usize>,
                  delete: &mut dyn FnMut(usize)) {
    if let Some(pi) = p {
        if objs[pi].live != 0 { objs[pi].refs += 1; }
    }
    if let Some(oi) = *slot {
        if objs[oi].live != 0 {
            objs[oi].refs -= 1;
            if objs[oi].refs == 0 { delete(oi); }
        }
    }
    *slot = p;
}

// --- 0x009dc0f0: wheel constraint data defaults.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WheelData { pub refs: u16, pub user_data: u32,
    pub limit_min: f32, pub limit_max: f32, pub limit_axis: u8,
    pub susp_axis: u8, pub susp_tau: f32, pub susp_damping: f32,
    pub perp_a_axis: u8, pub perp_b_axis: u8, pub free_axis: u8,
    pub transforms_identity: bool, pub steering_identity: bool }
pub fn wheel_new() -> WheelData {
    WheelData { refs: 1, user_data: 0, limit_min: -0.5, limit_max: 0.5, limit_axis: 0,
        susp_axis: 0, susp_tau: 0.0, susp_damping: 0.0, perp_a_axis: 1, perp_b_axis: 2,
        free_axis: 0, transforms_identity: true, steering_identity: true }
}

// --- 0x009dc390: stiff spring constraint data defaults.
// Atom type words come from the atom constructors: translations type=3, spring type=6.
pub fn stiff_spring_new() -> (u16, u32, u16, Vec4, Vec4, u16, f32) {
    (1, 0, 3, Vec4::default(), Vec4::default(), 6, 0.0)
}

// --- 0x009ded20: solver stream step for one angle record.
#[derive(Clone, Copy, Default)]
pub struct AngleRecord { pub x: f32, pub y: f32, pub angle: f32, pub unk0c: f32 }
#[derive(Clone, Copy, Default)]
pub struct SolverInfo { pub jacobian: Vec4, pub f0: f32, pub f1: f32, pub out: f32, pub scale: f32 }
pub fn solver_step(stream: &[i32], pos: &mut usize, records: &mut [AngleRecord], cursor: &mut usize,
                   pool: &[Vec4], count: &mut i32, two_pi: f64,
                   lookup: &mut dyn FnMut(i32) -> f32,
                   solve: &mut dyn FnMut(&SolverInfo)) -> SolverInfo {
    *pos += 1;
    let index = stream[*pos];
    let mut info = SolverInfo { scale: 0.5, ..Default::default() };
    info.jacobian = pool[(index + 5) as usize];
    info.out = lookup(index);
    let p = &mut records[*cursor];
    info.f0 = p.x;
    *cursor += 1;
    info.f1 = p.y;
    if info.out < 0.0 && p.angle > 0.0 {
        let adjusted = info.out as f64 + two_pi;
        if p.angle as f64 - info.out as f64 > 3.1415927410125732 { info.out = adjusted as f32; }
    }
    if info.out > 0.0 && p.angle < 0.0 {
        let adjusted = info.out as f64 - two_pi;
        if info.out as f64 - p.angle as f64 > 3.1415927410125732 { info.out = adjusted as f32; }
    }
    p.angle = info.out;
    solve(&info);
    *count += 1;
    info
}

// --- 0x009dc810: copy the 12 floats at offset 0x20..0x50 out.
pub struct FloatBlock { pub fields: [f32; 12] }
impl FloatBlock { pub fn copy_out(&self, out: &mut [f32; 12]) { *out = self.fields; } }

// --- 0x009dd270: prismatic constraint data defaults.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PrismaticData { pub refs: u16, pub user_data: u32,
    pub limit_axis: u8, pub limit_min: f32, pub limit_max: f32,
    pub friction_axis: u8, pub friction_force: f32,
    pub motor_enabled: u8, pub motor_present: bool, pub motor_force: f32, pub motor_axis: u8,
    pub motor_init_off: u16, pub motor_prev_off: u16,
    pub angular_first_axis: u8, pub angular_axis_count: u8,
    pub perp_a_axis: u8, pub perp_b_axis: u8, pub transforms_identity: bool }
pub fn prismatic_new() -> PrismaticData {
    let range: f32 = 3.40282e38;
    PrismaticData { refs: 1, user_data: 0, limit_axis: 0, limit_min: -range, limit_max: range,
        friction_axis: 0, friction_force: 0.0, motor_enabled: 0, motor_present: false,
        motor_force: 0.0, motor_axis: 0, motor_init_off: 0x40, motor_prev_off: 0x44,
        angular_first_axis: 0, angular_axis_count: 3, perp_a_axis: 1, perp_b_axis: 2,
        transforms_identity: true }
}

// --- 0x009dd8f0: locked generic-constraint factory create.
// Order: enter lock; base counter +=1; derived counter +=1; init(obj, arg); leave lock.
pub fn factory_create(counters: &mut (i32, i32), arg: i32,
                      lock: &mut dyn FnMut(bool), init: &mut dyn FnMut(i32)) {
    lock(true);
    counters.0 += 1;
    counters.1 += 1;
    init(arg);
    lock(false);
}

// --- 0x009dd9b0: ensure object exists, then initialise it.
pub fn ensure_init(obj: &mut Option<u32>, b: i32,
                   create: &mut dyn FnMut() -> u32, init: &mut dyn FnMut(u32, i32)) {
    if obj.is_none() { *obj = Some(create()); }
    init(obj.unwrap(), b);
}

// --- 0x009dabd0: hand result record to writer, then point it at cached block.
// The writer call happens BEFORE the record fields are written.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ResultRec { pub data: usize, pub count: i32 }
pub fn write_result(self_addr: usize, result: &mut ResultRec,
                    writer: &mut dyn FnMut(&ResultRec)) {
    writer(result);
    result.data = self_addr + 0xc;
    result.count = 0xc;
}

// --- 0x009dec70: build one constraint packet from the command stream.
#[derive(Clone, Copy, Default)]
pub struct Packet { pub first: Vec4, pub second: Vec4, pub selected: Vec4,
    pub minimum: f32, pub maximum: f32 }
pub struct PacketState { pub vectors: Vec<Vec4>, pub current: u32 }
pub fn build_packet(commands: &[i32], pos: &mut usize, values: &[f32], vpos: &mut usize,
                    state: &mut PacketState, index: i32,
                    emit: &mut dyn FnMut(&Packet, i32)) {
    *pos += 1;
    let vector_index = commands[*pos];
    let mut packet = Packet::default();
    packet.selected = state.vectors[(vector_index + 2) as usize];
    packet.first = state.vectors[0];
    packet.second = state.vectors[1];
    packet.minimum = values[*vpos];
    packet.maximum = values[*vpos + 1];
    *vpos += 4;
    emit(&packet, index);
    state.current += 1;
}

// --- 0x009d23c0: iterate input points, transform, dispatch per point.
// Callback index byte is read at table[offset + (mode + 13) * 32]; element size
// of the byte table is 1, of the callback table 20 bytes (index * 20 in canon).
pub struct PointSet { pub points: Vec<(f32, f32, f32, f32)> }
pub fn iterate_points(set: &PointSet, cols: &[Vec4; 3], translation: Vec4, mode: i32,
                      offset: usize, table: &[u8],
                      dispatch: &mut dyn FnMut(usize, i32, f32, Vec4)) {
    for (i, &(x, y, z, weight)) in set.points.iter().enumerate() {
        let temp = Vec4 {
            x: cols[0].x * x + cols[1].x * y + cols[2].x * z,
            y: cols[0].y * x + cols[1].y * y + cols[2].y * z,
            z: cols[0].z * x + cols[1].z * y + cols[2].z * z, w: 0.0 };
        let c3 = Vec4 { x: translation.x + temp.x, y: translation.y + temp.y,
            z: translation.z + temp.z, w: translation.w + 0.0 };
        let idx = table[offset + ((mode + 13) * 32) as usize] as usize;
        dispatch(idx, i as i32, weight, c3);
    }
}

// --- 0x009d9f40: link setup from two local points (same trace as 0x009d9ea0
// but locals are stored as copies of the inputs, not transformed points).
pub struct PointLink { pub a_tf: [Vec4; 4], pub b_tf: [Vec4; 4],
    pub local_a: Vec4, pub local_b: Vec4, pub distance: f32 }
pub fn point_link_setup(link: &mut PointLink, a: &Vec4, b: &Vec4,
                        xform: &mut dyn FnMut(&[Vec4; 4], &Vec4) -> Vec4) {
    link.local_a = *a; link.local_b = *b;
    let wa = xform(&link.a_tf, a);
    let wb = xform(&link.b_tf, b);
    let dx = wa.x - wb.x; let dy = wa.y - wb.y; let dz = wa.z - wb.z;
    link.distance = (dx * dx + dy * dy + dz * dz).sqrt();
}
