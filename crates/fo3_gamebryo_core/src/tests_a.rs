//! Tests for band_a. Expected values derived in MAPPING.md (band A).
use crate::band_a::*;

#[derive(Default)]
struct Stream {
    bytes: Vec<u8>,
    cursor: usize,
    mode: bool,
    record: Option<RecordInfo>,
    version: u8,
    reports: Vec<BlockReport>,
    calls: Vec<String>,
    file_byte: u8,
    // particle save
    cast: bool,
    count: u16,
    debug: bool,
    debug_reports: Vec<(u32, RecordInfo)>,
    applied_scale: Vec<f32>,
    // particle load
    base_load_result: bool,
    scene_root: bool,
    node: bool,
    child_ok: bool,
    skips: Vec<u16>,
    tick: u32,
    update_time: Option<f32>,
}

impl BlockStream for Stream {
    fn block_mode(&mut self) -> bool {
        self.mode
    }
    fn read_bytes(&mut self, out: &mut [u8]) {
        let n = out.len();
        out.copy_from_slice(&self.bytes[self.cursor..self.cursor + n]);
        self.cursor += n;
    }
    fn write_bytes(&mut self, data: &[u8]) {
        self.bytes.extend_from_slice(data);
        self.cursor += data.len();
    }
    fn position(&mut self) -> u32 {
        self.cursor as u32
    }
    fn record(&mut self) -> Option<RecordInfo> {
        self.record
    }
    fn version(&mut self) -> u8 {
        self.version
    }
    fn report(&mut self, r: BlockReport) {
        self.reports.push(r);
    }
    fn patch_u16_at(&mut self, offset: u32, value: u16) {
        self.bytes[offset as usize..offset as usize + 2]
            .copy_from_slice(&value.to_le_bytes());
    }
}

fn rec() -> RecordInfo {
    RecordInfo {
        form_id: 0x1234,
        version: 3,
        flags: 0xdead,
    }
}

fn load_stream(block_size: u16, flags_byte: u8, marker_ok: bool) -> Stream {
    let mut s = Stream {
        mode: true,
        record: Some(rec()),
        file_byte: flags_byte,
        ..Default::default()
    };
    let marker = if marker_ok { BLOCK_TAG } else { 0x11111111 };
    s.bytes.extend_from_slice(&marker.to_le_bytes());
    s.bytes.extend_from_slice(&block_size.to_le_bytes());
    s.bytes.extend_from_slice(&[1, 0, 0, 0, 2, 3, 4, 0, 5, 0, 0, 0]); // 12 field bytes
    s.bytes.extend_from_slice(&[9, 0, 0, 0]); // flags18
    s
}

impl PackageLoadSeams for Stream {
    fn read_file_byte(&mut self) -> u8 {
        self.calls.push("file_byte".into());
        self.file_byte
    }
    fn create_location(&mut self) {
        self.calls.push("create_loc".into());
    }
    fn load_location(&mut self) {
        self.calls.push("load_loc".into());
    }
    fn create_target(&mut self) {
        self.calls.push("create_tgt".into());
    }
    fn load_target(&mut self) {
        self.calls.push("load_tgt".into());
    }
}

#[test]
fn pkg_load_balanced_both_subobjects() {
    let mut s = load_stream(18, 3, true);
    let out = package_load(&mut s);
    assert!(s.reports.is_empty());
    assert_eq!(
        s.calls,
        ["file_byte", "create_loc", "load_loc", "create_tgt", "load_tgt"]
    );
    assert_eq!(out.package_flags, 1);
    assert_eq!(out.package_type, 2);
    assert_eq!(out.type_flags, 3);
    assert_eq!(out.behavior, 4);
    assert_eq!(out.schedule, 5);
    assert_eq!(out.flags18, 9);
    assert!(out.has_location && out.has_target);
}

#[test]
fn pkg_load_underrun() {
    let mut s = load_stream(25, 0, true);
    package_load(&mut s);
    assert_eq!(
        s.reports,
        [BlockReport::UnderrunWithRecord(7, rec())]
    );
}

#[test]
fn pkg_load_overrun() {
    let mut s = load_stream(10, 0, true);
    package_load(&mut s);
    assert_eq!(s.reports, [BlockReport::OverrunWithRecord(8, rec())]);
}

#[test]
fn pkg_load_bad_marker_with_record() {
    let mut s = load_stream(18, 0, false);
    package_load(&mut s);
    assert_eq!(s.reports, [BlockReport::BadHeaderWithRecord(rec())]);
}

#[test]
fn pkg_load_bad_marker_no_record() {
    let mut s = load_stream(18, 0, false);
    s.record = None;
    s.version = 8;
    package_load(&mut s);
    assert_eq!(s.reports[0], BlockReport::BadHeaderNoRecord(8));
    // tail check with no record: balanced size -> no more reports
    assert_eq!(s.reports.len(), 1);
}

#[test]
fn pkg_load_no_block_mode() {
    let mut s = Stream {
        mode: false,
        ..Default::default()
    };
    s.bytes.extend_from_slice(&[0u8; 16]);
    let out = package_load(&mut s);
    assert!(s.reports.is_empty());
    assert_eq!(out.flags18, 0);
}

// ---- particle save ----
impl ParticleSaveSeams for Stream {
    fn base_save(&mut self) {
        self.calls.push("base_save".into());
    }
    fn quaternion_from_rotation(&mut self, _r: &[f32; 9]) -> [f32; 4] {
        [1.0, 0.0, 0.0, 0.0]
    }
    fn cast_node(&mut self) -> bool {
        self.cast
    }
    fn child_count(&mut self) -> u16 {
        self.count
    }
    fn apply_child_scale(&mut self, c: f32) {
        self.applied_scale.push(c);
    }
    fn child_scale_constant(&mut self) -> f32 {
        -1.0
    }
    fn debug_enabled(&mut self) -> bool {
        self.debug
    }
    fn debug_report(&mut self, size: u32, r: RecordInfo) {
        self.debug_reports.push((size, r));
    }
}

fn save_data() -> ParticleSaveData {
    ParticleSaveData {
        rotation: [0.0; 9],
        position: [1.0, 2.0, 3.0],
        scale: 2.0,
        path: b"ab".to_vec(),
    }
}

#[test]
fn particle_save_layout_and_patch() {
    let mut s = Stream {
        mode: true,
        cast: true,
        count: 0,
        ..Default::default()
    };
    particle_save(&save_data(), &mut s);
    assert_eq!(s.bytes.len(), 43);
    assert_eq!(
        u16::from_le_bytes([s.bytes[4], s.bytes[5]]),
        39,
        "patched block size"
    );
    assert!(s.applied_scale.is_empty());
}

#[test]
fn particle_save_count_nonzero_applies_scale() {
    let mut s = Stream {
        mode: true,
        cast: true,
        count: 3,
        ..Default::default()
    };
    particle_save(&save_data(), &mut s);
    assert_eq!(s.applied_scale, [-1.0]);
}

#[test]
fn particle_save_no_cast_writes_zero_count() {
    let mut s = Stream {
        mode: true,
        cast: false,
        count: 7,
        ..Default::default()
    };
    particle_save(&save_data(), &mut s);
    let n = s.bytes.len();
    assert_eq!(u16::from_le_bytes([s.bytes[n - 2], s.bytes[n - 1]]), 0);
}

#[test]
fn particle_save_no_block_mode() {
    let mut s = Stream {
        mode: false,
        cast: false,
        ..Default::default()
    };
    particle_save(&save_data(), &mut s);
    assert_eq!(s.bytes.len(), 43 - 6);
    assert_eq!(s.bytes[0], 2); // path length first
}

#[test]
fn particle_save_debug_report() {
    let mut s = Stream {
        mode: true,
        cast: false,
        debug: true,
        record: Some(rec()),
        ..Default::default()
    };
    particle_save(&save_data(), &mut s);
    assert_eq!(s.debug_reports, [(43, rec())]);
}

// ---- particle load ----
impl ParticleLoadSeams for Stream {
    fn base_load(&mut self) -> bool {
        self.calls.push("base_load".into());
        self.base_load_result
    }
    fn load_scene_root(&mut self, _n: &[u8]) -> bool {
        self.calls.push("scene_root".into());
        self.scene_root
    }
    fn set_node_handle(&mut self) {
        self.calls.push("set_handle".into());
    }
    fn node_present(&mut self) -> bool {
        self.node
    }
    fn fetch_scene_link(&mut self, _n: &[u8]) {
        self.calls.push("link".into());
    }
    fn link_name(&mut self) -> Vec<u8> {
        b"file.nif".to_vec()
    }
    fn transform_to_matrix(&mut self, _t: &[u8; 16]) -> [f32; 9] {
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
    }
    fn node_set_position(&mut self, _p: [f32; 3]) {
        self.calls.push("set_pos".into());
    }
    fn node_set_rotation(&mut self, _r: [f32; 9]) {
        self.calls.push("set_rot".into());
    }
    fn node_set_scale(&mut self, _v: f32) {
        self.calls.push("set_scale".into());
    }
    fn attach_to_cell(&mut self) {
        self.calls.push("attach".into());
    }
    fn node_refresh(&mut self) {
        self.calls.push("refresh".into());
    }
    fn node_update(&mut self, time: f32) {
        self.calls.push("update".into());
        self.update_time = Some(time);
    }
    fn post_update(&mut self) {
        self.calls.push("post".into());
    }
    fn resolve_child(&mut self) -> bool {
        self.calls.push("resolve_child".into());
        self.child_ok
    }
    fn apply_child_scale(&mut self, c: f32) {
        self.applied_scale.push(c);
    }
    fn skip_units(&mut self, count: u16) {
        self.skips.push(count);
    }
    fn tick_count(&mut self) -> u32 {
        self.tick
    }
}

fn load_bytes(flag: u16, block_size: u16) -> Stream {
    let mut s = Stream {
        mode: true,
        record: None,
        base_load_result: true,
        scene_root: true,
        node: true,
        child_ok: true,
        tick: 2500,
        ..Default::default()
    };
    s.bytes.extend_from_slice(&BLOCK_TAG.to_le_bytes());
    s.bytes.extend_from_slice(&block_size.to_le_bytes());
    s.bytes.push(2); // name len
    s.bytes.extend_from_slice(b"ab");
    s.bytes.extend_from_slice(&[0u8; 16]); // transform
    s.bytes.extend_from_slice(&[0u8; 12]); // position
    s.bytes.extend_from_slice(&1.0f32.to_le_bytes()); // scale
    s.bytes.extend_from_slice(&flag.to_le_bytes());
    s
}

#[test]
fn particle_load_happy_flag0() {
    // total after start(4): 2+1+2+16+12+4+2 = 39 -> block_size 39 balanced
    let mut s = load_bytes(0, 39);
    let out = particle_load(&mut s);
    assert!(out.success);
    assert_eq!(out.filename, b"file.nif");
    assert!(s.skips.is_empty());
    assert_eq!(s.update_time, Some(2.5));
    assert!(s.reports.is_empty());
}

#[test]
fn particle_load_child_fail_skips() {
    let mut s = load_bytes(2, 39);
    s.child_ok = false;
    let out = particle_load(&mut s);
    assert!(!out.success);
    assert_eq!(s.skips, [2]);
    assert!(s.applied_scale.is_empty());
}

#[test]
fn particle_load_child_ok_applies() {
    let mut s = load_bytes(2, 39);
    let out = particle_load(&mut s);
    assert!(out.success);
    assert_eq!(s.applied_scale, [-1.0]);
}

#[test]
fn particle_load_base_fail_skips() {
    let mut s = load_bytes(2, 39);
    s.base_load_result = false;
    let out = particle_load(&mut s);
    assert!(!out.success);
    assert_eq!(s.skips, [2]);
    assert!(!s.calls.iter().any(|c| c == "scene_root"));
}

#[test]
fn particle_load_no_root_no_skip_flag0() {
    let mut s = load_bytes(0, 39);
    s.scene_root = false;
    let out = particle_load(&mut s);
    assert!(!out.success);
    assert!(s.skips.is_empty());
}
