//! Expectations written from MAPPING.md canon traces before
//! the implementation was run. Boundary values from the
//! MAPPING boundary column are included per row.

use fo3_esm::adep_chunk_loaders_a::*;
use fo3_esm::adep_chunk_loaders_b::*;
use fo3_esm::adep_predicate_users::*;
use std::cell::RefCell;
use std::collections::VecDeque;

#[derive(Default)]
struct Fake {
    tags: VecDeque<u32>,
    sizes: RefCell<VecDeque<u32>>,
    last_size: RefCell<u32>,
    reads: RefCell<VecDeque<Vec<u8>>>,
    advances: VecDeque<bool>,
    endian: bool,
    ids: VecDeque<u32>,
    log: Vec<String>,
    create_ok: bool,
    has_var: bool,
    word264: u32,
    lookup: VecDeque<Option<u32>>,
    by_name: u32,
}

impl Fake {
    fn new(tags: &[u32]) -> Self {
        Fake { tags: tags.iter().copied().collect(), create_ok: true, ..Default::default() }
    }
    fn with_sizes(mut self, sizes: &[u32]) -> Self {
        self.sizes = RefCell::new(sizes.iter().copied().collect());
        self
    }
    fn with_reads(mut self, reads: &[&[u8]]) -> Self {
        self.reads = RefCell::new(reads.iter().map(|r| r.to_vec()).collect());
        self
    }
}

impl ChunkFileA for Fake {
    fn next_tag(&mut self) -> u32 {
        let t = self.tags.pop_front().unwrap_or(0);
        self.log.push(format!("tag:{t:08x}"));
        t
    }
    fn chunk_size(&self) -> u32 {
        if let Some(v) = self.sizes.borrow_mut().pop_front() {
            *self.last_size.borrow_mut() = v;
        }
        *self.last_size.borrow()
    }
    fn big_endian(&self) -> bool {
        self.endian
    }
    fn read_chunk(&mut self, size_arg: u32) -> Vec<u8> {
        self.log.push(format!("read:{size_arg}"));
        self.reads.borrow_mut().pop_front().unwrap_or_default()
    }
    fn advance(&mut self) -> bool {
        let v = self.advances.pop_front().unwrap_or(true);
        self.log.push(format!("adv:{v}"));
        v
    }
    fn read_id(&mut self) -> u32 {
        let v = self.ids.pop_front().unwrap_or(0);
        self.log.push(format!("id:{v}"));
        v
    }
}

impl PerkEntryHost for Fake {
    fn alloc_conditions(&mut self, count: u8) {
        self.log.push(format!("alloc:{count}"));
    }
    fn load_condition(&mut self, index: u8) {
        self.log.push(format!("cond:{index}"));
    }
    fn create_function(&mut self, type_byte: u8) -> bool {
        self.log.push(format!("create:{type_byte}"));
        self.create_ok
    }
    fn load_function(&mut self) {
        self.log.push("funload".into());
    }
    fn log_error(&mut self) {
        self.log.push("logerr".into());
    }
}

impl NameHost for Fake {
    fn set_inner(&mut self, buffer: &[u8]) {
        self.log.push(format!("setinner:{}", buffer.len()));
    }
    fn free_inner(&mut self) {
        self.log.push("freeinner".into());
    }
}

impl SoundHost for Fake {
    fn load_form(&mut self, id: u32) {
        self.log.push(format!("loadform:{id}"));
    }
    fn lookup_sound(&mut self, id: u32) -> Option<u32> {
        self.log.push(format!("lookup:{id}"));
        self.lookup.pop_front().unwrap_or(Some(id + 100))
    }
    fn sound_by_name(&mut self, name: &str) -> u32 {
        self.log.push(format!("byname:{name}"));
        self.by_name
    }
    fn log_missing(&mut self, id: u32, creature: &CreatureInfo) {
        self.log.push(format!("missing:{id}:{}:{}", creature.name, creature.form_id));
    }
    fn add_entry(&mut self, asset: Option<u32>, sort_order: u8, kind: i32) {
        self.log.push(format!("add:{asset:?}:{sort_order}:{kind}"));
    }
    fn delete_entry(&mut self, asset: Option<u32>) {
        self.log.push(format!("del:{asset:?}"));
    }
}

impl ScriptHost for Fake {
    fn word_264(&self) -> u32 {
        self.word264
    }
    fn add_ref(&mut self, field: u32, id: u32) {
        self.log.push(format!("ref:{field}:{id}"));
    }
    fn set_text(&mut self, size: u32, buffer: &[u8]) {
        self.log.push(format!("text:{size}:{}", buffer.len()));
    }
    fn swap_header(&mut self) {
        self.log.push("swapheader".into());
    }
    fn read_self(&mut self) {
        self.log.push("readself".into());
    }
    fn has_current_var(&self) -> bool {
        self.has_var
    }
    fn create_var(&mut self) {
        self.log.push("createvar".into());
        self.has_var = true;
    }
    fn set_var_name(&mut self, buffer: &[u8]) {
        self.log.push(format!("varname:{}", buffer.len()));
    }
}

// ---- 00546190 ----
#[test]
fn perk_form_data_and_swap() {
    let mut f = Fake::new(&[0x4154_4144, 0]).with_sizes(&[8]).with_reads(&[&[1, 2, 3, 4, 5, 6, 7, 8]]);
    let mut o = PerkForm::default();
    assert!(load_perk_form(&mut o, &mut f));
    assert_eq!(o, PerkForm { value: 0x0403_0201, extra: 0x0807_0605 });
    f.endian = true;
    let mut f2 = Fake::new(&[0x4154_4144, 0]).with_sizes(&[8]).with_reads(&[&[1, 2, 3, 4, 5, 6, 7, 8]]);
    f2.endian = true;
    let mut o2 = PerkForm::default();
    assert!(load_perk_form(&mut o2, &mut f2));
    assert_eq!(o2.value, 0x0102_0304);
    assert_eq!(o2.extra, 0x0807_0605);
}

#[test]
fn perk_form_size_boundaries_and_end_tag() {
    for size in [7u32, 9] {
        let mut f = Fake::new(&[0x4154_4144]).with_sizes(&[size]);
        let mut o = PerkForm::default();
        assert!(!load_perk_form(&mut o, &mut f), "size {size}");
    }
    let mut f = Fake::new(&[0x464B_5250]);
    let mut o = PerkForm::default();
    assert!(load_perk_form(&mut o, &mut f));
    assert!(f.log.iter().all(|l| !l.starts_with("read")));
    let mut f = Fake::new(&[0]);
    assert!(load_perk_form(&mut o, &mut f));
}

// ---- 005463d0 ----
#[test]
fn single_value_size_and_swap() {
    for size in [3u32, 5] {
        let mut f = Fake::new(&[0x4154_4144]).with_sizes(&[size]);
        let mut o = SingleValueForm::default();
        assert!(!load_single_value(&mut o, &mut f));
    }
    let mut f = Fake::new(&[0x4154_4144, 0]).with_sizes(&[4]).with_reads(&[&[1, 2, 3, 4]]);
    let mut o = SingleValueForm::default();
    assert!(load_single_value(&mut o, &mut f));
    assert_eq!(o.value, 0x0403_0201);
    assert!(f.log.contains(&"read:0".to_string()));
    let mut f = Fake::new(&[0x4154_4144, 0]).with_sizes(&[4]).with_reads(&[&[1, 2, 3, 4]]);
    f.endian = true;
    assert!(load_single_value(&mut o, &mut f));
    assert_eq!(o.value, 0x0102_0304);
}

// ---- 00546920 ----
#[test]
fn perk_entry_full_sequence() {
    let mut f = Fake::new(&[0x4154_4144, 0x434B_5250, 0x4144_5443, 0x5446_5045, 0x4446_5045, 0x464B_5250])
        .with_sizes(&[3, 1])
        .with_reads(&[&[9, 8, 2], &[1], &[7]]);
    let mut o = PerkEntry::default();
    assert!(load_perk_entry(&mut o, &mut f));
    assert_eq!((o.data0, o.data1, o.condition_count, o.condition_index), (9, 8, 2, 1));
    assert!(f.log.contains(&"alloc:2".to_string()));
    assert!(f.log.contains(&"cond:1".to_string()));
    assert!(f.log.contains(&"create:7".to_string()));
    assert!(f.log.contains(&"funload".to_string()));
}

#[test]
fn perk_entry_failures() {
    // DATA size 2 and 4 fail.
    for size in [2u32, 4] {
        let mut f = Fake::new(&[0x4154_4144]).with_sizes(&[size]);
        let mut o = PerkEntry::default();
        assert!(!load_perk_entry(&mut o, &mut f));
    }
    // Condition-data before DATA fails without a load call.
    let mut f = Fake::new(&[0x4144_5443]);
    let mut o = PerkEntry::default();
    assert!(!load_perk_entry(&mut o, &mut f));
    // Function-data before type tag logs and fails.
    let mut f = Fake::new(&[0x4446_5045]);
    assert!(!load_perk_entry(&mut o, &mut f));
    assert!(f.log.contains(&"logerr".to_string()));
    // Type tag with size 0 and 2 fails; create returning null fails.
    for size in [0u32, 2] {
        let mut f = Fake::new(&[0x5446_5045]).with_sizes(&[size]);
        assert!(!load_perk_entry(&mut o, &mut f));
    }
    let mut f = Fake::new(&[0x5446_5045]).with_sizes(&[1]).with_reads(&[&[3]]);
    f.create_ok = false;
    assert!(!load_perk_entry(&mut o, &mut f));
}

// ---- 00547920 ----
#[test]
fn name_chunks_paths() {
    // First tag 0: nothing else happens.
    let mut f = Fake::new(&[0]);
    let mut o = NameOwner::default();
    load_name_chunks(&mut o, &mut f);
    assert_eq!(f.log.len(), 1);
    // Object tag stores the id, then tag 0 ends.
    let mut f = Fake::new(&[0x4A42_4F51, 0]);
    f.ids = [42].into();
    load_name_chunks(&mut o, &mut f);
    assert_eq!(o.stored_id, 42);
    // Name tag with nonzero count sets inner and returns.
    let mut f = Fake::new(&[0x4D41_4E4E]).with_sizes(&[5]).with_reads(&[b"hello"]);
    load_name_chunks(&mut o, &mut f);
    assert!(o.inner_present);
    assert!(f.log.contains(&"setinner:5".to_string()));
    // Name tag with count 0 frees and clears.
    let mut f = Fake::new(&[0x4D41_4E4E]).with_sizes(&[0]);
    o.inner_w04 = 3;
    o.inner_w06 = 4;
    load_name_chunks(&mut o, &mut f);
    assert!(!o.inner_present && o.inner_w04 == 0 && o.inner_w06 == 0);
    assert!(f.log.contains(&"freeinner".to_string()));
}

// ---- 0054A620 ----
#[test]
fn creature_sound_id_branch() {
    let creature = CreatureInfo { name: "Mole".into(), form_id: 0x1234 };
    let mut f = Fake::new(&[0x4944_5343, 0x4344_5343]).with_reads(&[&[9]]);
    f.ids = [77].into();
    assert!(load_creature_sound(Some(&mut f), 3, &creature));
    assert!(f.log.contains(&"loadform:77".to_string()));
    assert!(f.log.contains(&"add:Some(177):9:3".to_string()));
    // Missing lookup logs with creature name and form id.
    let mut f = Fake::new(&[0x4944_5343, 0x4344_5343]).with_reads(&[&[0]]);
    f.ids = [77].into();
    f.lookup = [None].into();
    assert!(load_creature_sound(Some(&mut f), 0, &creature));
    assert!(f.log.contains(&"missing:77:Mole:4660".to_string()));
    // Id 0: no load, no lookup, asset stays none.
    let mut f = Fake::new(&[0x4944_5343, 0x4344_5343]).with_reads(&[&[0]]);
    f.ids = [0].into();
    assert!(load_creature_sound(Some(&mut f), 0, &creature));
    assert!(f.log.contains(&"add:None:0:0".to_string()));
}

#[test]
fn creature_sound_file_branch_and_delete() {
    let creature = CreatureInfo::default();
    let mut name = b"sound.wav".to_vec();
    name.resize(260, 0);
    let mut f = Fake::new(&[0x1111_1111, 0x4644_5343, 0x4344_5343]).with_reads(&[&name, &[2]]);
    f.by_name = 55;
    assert!(load_creature_sound(Some(&mut f), 1, &creature));
    assert!(f.log.contains(&"byname:sound.wav".to_string()));
    assert!(f.log.contains(&"add:Some(55):2:1".to_string()));
    // No sort tag: entry deleted, result false.
    let mut f = Fake::new(&[0x4944_5343, 0x9999_9999]);
    f.ids = [5].into();
    assert!(!load_creature_sound(Some(&mut f), 0, &creature));
    assert!(f.log.iter().any(|l| l.starts_with("del:")));
    // No file / no matching tags.
    assert!(!load_creature_sound(None::<&mut Fake>, 0, &creature));
    let mut f = Fake::new(&[0x1111_1111, 0x2222_2222]);
    assert!(!load_creature_sound(Some(&mut f), 0, &creature));
}

// ---- 0055E470 ----
#[test]
fn indx_paths() {
    let mut o = IndxTarget::default();
    load_indx(&mut o, None::<&mut Fake>);
    assert_eq!(o, IndxTarget::default());
    let mut f = Fake::new(&[0x5844_4E49]).with_sizes(&[8]).with_reads(&[&[10, 20, 0, 0, 0, 0, 0, 0]]);
    load_indx(&mut o, Some(&mut f));
    assert_eq!(o, IndxTarget { b0: 10, b1: 20 });
    for size in [7u32, 9] {
        let mut f = Fake::new(&[0x5844_4E49]).with_sizes(&[size]).with_reads(&[&[30, 40]]);
        load_indx(&mut o, Some(&mut f));
        assert_eq!(o, IndxTarget { b0: 30, b1: 40 });
    }
    let mut f = Fake::new(&[0x1234_5678]);
    load_indx(&mut o, Some(&mut f));
    assert_eq!(o, IndxTarget { b0: 30, b1: 40 });
}

// ---- 0055EAD0 ----
#[test]
fn script_branches() {
    // Null file fails.
    let mut o = ScriptOwner::default();
    assert!(!load_script(&mut o, None::<&mut Fake>));
    // Reference case writes field 8; then name tag stores word70.
    let mut f = Fake::new(&[0x4F52_4353, 0x304D_414E]);
    f.ids = [11, 22].into();
    assert!(load_script(&mut o, Some(&mut f)));
    assert_eq!(o.word70, 22);
    assert!(f.log.contains(&"ref:8:11".to_string()));
    // Second reference case writes field 0x0C.
    let mut f = Fake::new(&[0x5652_4353, 0]);
    f.ids = [33].into();
    assert!(load_script(&mut o, Some(&mut f)));
    assert!(f.log.contains(&"ref:12:33".to_string()));
    // Failed advance after the switch fails.
    let mut f = Fake::new(&[0x4F52_4353]);
    f.ids = [1].into();
    f.advances = [false].into();
    assert!(!load_script(&mut o, Some(&mut f)));
    // Header case swaps only when the flag is set.
    let mut f = Fake::new(&[0x5248_4353, 0]).with_reads(&[&[0; 4]]);
    f.endian = true;
    assert!(load_script(&mut o, Some(&mut f)));
    assert!(f.log.contains(&"swapheader".to_string()));
    // Quest case copies word 264 and reads self.
    let mut f = Fake::new(&[0x5444_5351, 0]);
    f.word264 = 99;
    assert!(load_script(&mut o, Some(&mut f)));
    assert_eq!(o.word60, 99);
    assert!(f.log.contains(&"readself".to_string()));
    // Text case passes the chunk size through.
    let mut f = Fake::new(&[0x4144_4353, 0]).with_sizes(&[6]).with_reads(&[b"abcdef"]);
    assert!(load_script(&mut o, Some(&mut f)));
    assert!(f.log.contains(&"text:6:6".to_string()));
}

#[test]
fn script_var_cases() {
    let mut o = ScriptOwner::default();
    // Variable tag + DSLS sub-tag creates a variable.
    let mut f = Fake::new(&[0x4453_4C53, 0x4453_4C53, 0]);
    assert!(load_script(&mut o, Some(&mut f)));
    assert!(f.log.contains(&"createvar".to_string()));
    // Other sub-tag with an existing variable sets its name.
    let mut f = Fake::new(&[0x5256_4353, 0x1111_1111, 0]).with_reads(&[b"varname"]);
    f.has_var = true;
    assert!(load_script(&mut o, Some(&mut f)));
    assert!(f.log.contains(&"varname:7".to_string()));
    // Other sub-tag without a variable does nothing.
    let mut f = Fake::new(&[0x5256_4353, 0x1111_1111, 0]);
    assert!(load_script(&mut o, Some(&mut f)));
    assert!(f.log.iter().all(|l| !l.starts_with("varname")));
}

// ---- 0055EFA0 ----
#[test]
fn stage_reader() {
    let mut o = StageOwner::default();
    load_stage(&mut o, None::<&mut Fake>);
    let mut f = Fake::new(&[0x4154_5351]).with_reads(&[&[1, 2, 3, 4, 9, 0, 0, 0]]);
    load_stage(&mut o, Some(&mut f));
    assert_eq!(o, StageOwner { value: 0x0403_0201, flag: 9 });
    let mut f = Fake::new(&[0x4154_5351]).with_reads(&[&[1, 2, 3, 4, 9, 0, 0, 0]]);
    f.endian = true;
    load_stage(&mut o, Some(&mut f));
    assert_eq!(o.value, 0x0102_0304);
    let mut f = Fake::new(&[0x9999_9999]).with_reads(&[&[1, 2, 3, 4, 9, 0, 0, 0]]);
    load_stage(&mut o, Some(&mut f));
    assert_eq!(o.value, 0x0102_0304);
}

// ---- 00551130 ----
#[test]
fn contained_flag_boundaries() {
    let list = [5u32, 7];
    assert!(contained_flag_check(true, Some(&list), 7, 0, 0));
    assert!(!contained_flag_check(true, Some(&list), 7, 2, 0));
    assert!(!contained_flag_check(true, Some(&list), 7, 3, 0));
    assert!(contained_flag_check(true, Some(&list), 7, 0, 1));
    assert!(contained_flag_check(true, Some(&list), 7, 2, 1));
    assert!(!contained_flag_check(true, Some(&list), 7, 4, 1));
    assert!(!contained_flag_check(true, Some(&list), 7, 6, 1));
    for p in [-1, 2] {
        assert!(!contained_flag_check(true, Some(&list), 7, 0, p));
    }
    assert!(!contained_flag_check(true, Some(&list), 6, 0, 0));
    assert!(!contained_flag_check(false, Some(&list), 7, 0, 0));
    assert!(!contained_flag_check(true, None, 7, 0, 0));
}

// ---- 00554CD0 ----
#[test]
fn pick_global_boundaries() {
    assert_eq!(pick_global(1, 111, 222), 111);
    for p in [-1, 0, 2] {
        assert_eq!(pick_global(p, 111, 222), 222);
    }
}

// ---- 00555180 ----
#[test]
fn typed_float_boundaries() {
    assert_eq!(typed_float_value(7, 0.0, 9.0, Some([3.0, 4.0]), 0), 3.0);
    assert_eq!(typed_float_value(7, 0.0, 9.0, Some([3.0, 4.0]), 1), 4.0);
    assert_eq!(typed_float_value(7, 0.0, 9.0, Some([3.0, 4.0]), 2), 0.0);
    assert_eq!(typed_float_value(7, 0.0, 9.0, Some([3.0, 4.0]), -1), 0.0);
    assert_eq!(typed_float_value(7, -0.0, 9.0, Some([3.0, 4.0]), 1), 4.0);
    assert_eq!(typed_float_value(7, 1.5, 9.0, Some([3.0, 4.0]), 0), 1.5);
    assert_eq!(typed_float_value(7, 0.0, 9.0, None, 0), 0.0);
    assert_eq!(typed_float_value(6, 0.0, 9.0, Some([3.0, 4.0]), 0), 9.0);
    assert_eq!(typed_float_value(8, 0.0, 9.0, Some([3.0, 4.0]), 0), 9.0);
}

// ---- 005552E0 ----
#[test]
fn sub_value_lookup_args() {
    let mut run = |pred: i32, flag: bool, lookup_ret: i32| {
        let mut s = SubValue { cached: 0, table: None };
        let mut a = Vec::new();
        let r = sub_value(&mut s, true, flag, &mut || pred, &mut |x| {
            a.push(x);
            lookup_ret
        });
        (r, a)
    };
    assert_eq!(run(0, false, 5), (5, vec![0x0E]));
    assert_eq!(run(0, true, 5), (5, vec![0x0F]));
    assert_eq!(run(1, false, 5), (5, vec![0x10]));
    assert_eq!(run(-1, true, 5), (5, vec![0x11]));
}

#[test]
fn sub_value_table_fallback() {
    // Lookup returning 0 falls through to the table, calling
    // the predicate a second time.
    let mut calls = 0;
    let mut seq = VecDeque::from(vec![0, 1]);
    let mut s = SubValue { cached: 0, table: Some(vec![10, 20, 30]) };
    let r = sub_value(&mut s, true, false, &mut || {
        calls += 1;
        seq.pop_front().unwrap()
    }, &mut |_| 0);
    assert_eq!(r, 20);
    assert_eq!(calls, 2);
    // Preset nonzero cache skips lookup and table.
    let mut s = SubValue { cached: 44, table: Some(vec![10]) };
    let r = sub_value(&mut s, false, false, &mut || 0, &mut |_| 99);
    assert_eq!(r, 44);
    // No table yields 0; negative table index yields 0.
    let mut s = SubValue { cached: 0, table: None };
    assert_eq!(sub_value(&mut s, false, false, &mut || 0, &mut |_| 0), 0);
    let mut s = SubValue { cached: 0, table: Some(vec![10, 20]) };
    assert_eq!(sub_value(&mut s, false, false, &mut || -1, &mut |_| 0), 0);
    assert_eq!(sub_value(&mut s, false, false, &mut || 1, &mut |_| 0), 20);
}

// ---- 00557CD0 ----
struct ModelFake {
    items: Vec<Option<u32>>,
    blocked_from: Option<i32>,
    models: Vec<Option<u32>>,
    weapon: Option<Option<u32>>,
    checked: Vec<i32>,
}
impl ModelListHost for ModelFake {
    fn base_handle(&mut self) -> u32 {
        1000
    }
    fn equip_at(&mut self, index: i32) -> Option<u32> {
        self.items[index as usize]
    }
    fn prev_check(&mut self, _bound: u32, index: i32) -> bool {
        self.checked.push(index);
        self.blocked_from.map(|b| index >= b).unwrap_or(false)
    }
    fn model_of(&mut self, bound: u32, _base: u32) -> Option<u32> {
        self.models.iter().flatten().find(|_| false).copied().or(Some(bound + 500))
    }
    fn weapon_model(&mut self) -> Option<Option<u32>> {
        self.weapon
    }
}

#[test]
fn model_list_equipment_and_weapon() {
    let mut items = vec![None; 20];
    items[0] = Some(1);
    items[2] = Some(3);
    items[3] = Some(4);
    items[19] = Some(20);
    let mut h = ModelFake { items, blocked_from: None, models: vec![], weapon: Some(Some(777)), checked: vec![] };
    let out = build_model_list(&mut h, true, true);
    assert_eq!(out, vec![501, 503, 504, 520, 777]);
    // Previous check runs only after slot 2 was accepted.
    assert_eq!(h.checked, vec![3, 19]);
    // Blocking from slot 3 onward drops later models.
    let mut items = vec![None; 20];
    items[2] = Some(3);
    items[3] = Some(4);
    let mut h = ModelFake { items, blocked_from: Some(3), models: vec![], weapon: None, checked: vec![] };
    assert_eq!(build_model_list(&mut h, true, false), vec![503]);
    // Neither flag: empty. Weapon without value: empty.
    let mut h = ModelFake { items: vec![None; 20], blocked_from: None, models: vec![], weapon: Some(None), checked: vec![] };
    assert_eq!(build_model_list(&mut h, false, false), Vec::<u32>::new());
    assert_eq!(build_model_list(&mut h, false, true), Vec::<u32>::new());
}

// ---- 0055F490 ----
#[test]
fn body_name_forms() {
    let nodes = vec![
        RefNode { parent: None, id_word: 0xFF12_3456, predicate: 0, flag: false },
        RefNode { parent: Some(0), id_word: 1, predicate: 1, flag: false },
        RefNode { parent: Some(1), id_word: 2, predicate: -1, flag: true },
    ];
    // Canon formats are %08x / %08X: zero-padded to width 8.
    assert_eq!(body_file_name(&nodes, 1, 0xFF00_00AB), "00123456ModBodyFemale");
    assert_eq!(body_file_name(&nodes, 2, 0xFF00_00AB), "000000ab_00123456ModBodyMale");
    assert_eq!(body_file_name(&nodes, 0, 0), "00123456ModBodyMale");
}

// ---- 0055F640 ----
fn names_with(row: usize, entries: [(u16, &str); 3]) -> [[TexName; 3]; 24] {
    let mut names: [[TexName; 3]; 24] = Default::default();
    for (i, (len, text)) in entries.iter().enumerate() {
        names[row][i] = TexName { text: Some(text.to_string()), len: *len };
    }
    names
}

#[test]
fn texture_path_types_and_fallback() {
    // Types 1 and 5 are out of range; 2..=4 are in range.
    let names = names_with(21, [(1, "a"), (1, "b"), (1, "c")]);
    let elems: Vec<Option<String>> = (0..9).map(|i| Some(format!("e{i}.dds"))).collect();
    let mut out = String::new();
    assert!(!texture_path(&names, &elems, None, None, 0, 1, &mut out));
    assert!(!texture_path(&names, &elems, None, None, 0, 5, &mut out));
    assert!(texture_path(&names, &elems, None, None, 0, 2, &mut out));
    assert_eq!(out, "Textures\\e0.dds");
    // Empty name at index 2 demotes to 1.
    let names = names_with(21, [(1, "a"), (1, "b"), (0, "")]);
    assert!(texture_path(&names, &elems, None, None, 0, 4, &mut out));
    assert_eq!(out, "Textures\\e1.dds");
    // Both empty fails.
    let names = names_with(21, [(1, "a"), (0, ""), (0, "")]);
    assert!(!texture_path(&names, &elems, None, None, 0, 4, &mut out));
    // Length word 0xFFFF uses the string length.
    let names = names_with(21, [(0xFFFF, "abc"), (1, "b"), (1, "c")]);
    assert!(texture_path(&names, &elems, None, None, 0, 2, &mut out));
    let names = names_with(21, [(0xFFFF, ""), (1, "b"), (1, "c")]);
    assert!(!texture_path(&names, &elems, None, None, 0, 2, &mut out));
}

#[test]
fn texture_path_player_variant() {
    // Predicate 1 selects row 22; form equals player form.
    let mut names: [[TexName; 3]; 24] = Default::default();
    names[22][1] = TexName { text: Some("x".into()), len: 1 };
    names[22][2] = TexName { text: Some("y".into()), len: 1 };
    let mut elems: Vec<Option<String>> = vec![None; 9];
    elems[3 + 2] = Some("skin.dds".into());
    let mut out = String::new();
    assert!(texture_path(&names, &elems, Some(7), Some(7), 1, 4, &mut out));
    assert_eq!(out, "Textures\\skin_1st.dds");
    // Non-player form keeps the plain path.
    assert!(texture_path(&names, &elems, Some(7), Some(8), 1, 4, &mut out));
    assert_eq!(out, "Textures\\skin.dds");
    // No dot in the element text: no rewrite.
    elems[5] = Some("skin".into());
    assert!(texture_path(&names, &elems, Some(7), Some(7), 1, 4, &mut out));
    assert_eq!(out, "Textures\\skin");
}
