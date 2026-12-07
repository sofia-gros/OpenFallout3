//! Save / load sequences for actor change records (007003c0, 00700bb0,
//! 00709a40, 0070f4c0, 0070fd50, 0070fb50). Stream and form-resolution
//! callees are seams; the write/read order, version gates and count
//! back-patching are the computation trace.

/// One recorded stream operation in the save path of 007003c0.
#[derive(Clone, Debug, PartialEq)]
pub enum SaveEv {
    BaseSave(u32),
    Marker(u32),
    ChunkSizePlaceholder,
    Write(&'static str, u32),
    WritePackedFlag(u8),
    CountPlaceholder,
    WriteFormId(u32),
    WriteRaw(u32),
    CountBack(u16),
    ExtraSave,
    WriteChanged(u32),
    DebugRecord { size: i64, id: u32, extra: u32 },
    ChunkOverflowError,
    ChunkSizeBack(u64),
}

pub struct SaveInput {
    pub flags: u32,
    pub stream_open: bool,
    pub debug_mode: bool,
    pub version: u32,
    pub packed_flag: u8,
    /// list1 entries: Some(form id) when the entry value is non-null.
    pub list1: Vec<Option<u32>>,
    /// list2 entries: (form id or None, raw value).
    pub list2: Vec<(Option<u32>, u32)>,
    pub form_b8: Option<u32>,
    pub form_13c: Option<u32>,
    pub form_68: Option<u32>,
    pub debug_id: u32,
    pub debug_extra: u32,
    /// Final stream position minus chunk start (for the size back-patch).
    pub chunk_span: u64,
}

/// 007003c0: write the actor change record.
pub fn save_actor_changes(inp: &SaveInput) -> Vec<SaveEv> {
    let mut ev = Vec::new();
    let saved_flags = inp.flags;
    ev.push(SaveEv::BaseSave(saved_flags));
    if inp.stream_open {
        ev.push(SaveEv::Marker(0x424c4f4b));
        ev.push(SaveEv::ChunkSizePlaceholder);
    }
    ev.push(SaveEv::Write("field108", 4));
    ev.push(SaveEv::Write("field118", 1));
    ev.push(SaveEv::Write("field119", 1));
    ev.push(SaveEv::Write("fieldb4", 1));
    if saved_flags & 0x400 != 0 {
        ev.push(SaveEv::WritePackedFlag(inp.packed_flag));
    }
    if saved_flags & 0x80000 != 0 {
        ev.push(SaveEv::CountPlaceholder);
        let mut count: u16 = 0;
        for entry in &inp.list1 {
            if let Some(id) = entry {
                ev.push(SaveEv::WriteFormId(*id));
                ev.push(SaveEv::Write("list1_item", 4));
                count = count.wrapping_add(1);
            }
        }
        ev.push(SaveEv::CountBack(count));
    }
    {
        ev.push(SaveEv::CountPlaceholder);
        let mut count: u32 = 0;
        for (form, value) in &inp.list2 {
            ev.push(SaveEv::WriteFormId(form.unwrap_or(0)));
            ev.push(SaveEv::WriteRaw(*value));
            count += 1;
        }
        ev.push(SaveEv::CountBack(count as u16));
    }
    if inp.version >= 50 {
        ev.push(SaveEv::WriteFormId(inp.form_b8.unwrap_or(0)));
    }
    if inp.version >= 60 {
        ev.push(SaveEv::WriteFormId(inp.form_13c.unwrap_or(0)));
    }
    if inp.version >= 68 && (inp.flags & 0x800000) != 0 {
        ev.push(SaveEv::ExtraSave);
    }
    if inp.version >= 69 {
        ev.push(SaveEv::Write("fieldbc", 1));
        ev.push(SaveEv::WriteChanged(0));
    }
    if inp.version >= 97 {
        ev.push(SaveEv::WriteChanged(inp.form_68.unwrap_or(0)));
    }
    if inp.version >= 101 {
        ev.push(SaveEv::Write("fieldc0", 4));
    }
    if inp.version >= 113 {
        ev.push(SaveEv::Write("field11a", 1));
        ev.push(SaveEv::Write("field140", 1));
        ev.push(SaveEv::Write("field14c", 4));
        ev.push(SaveEv::Write("field6c", 4));
    }
    if inp.version >= 115 {
        ev.push(SaveEv::Write("field168", 1));
    }
    if inp.version >= 123 {
        ev.push(SaveEv::Write("field10c", 1));
    }
    if inp.debug_mode {
        ev.push(SaveEv::DebugRecord {
            size: inp.chunk_span as i64,
            id: inp.debug_id,
            extra: inp.debug_extra,
        });
    }
    if inp.stream_open {
        if inp.chunk_span > 0xffff {
            ev.push(SaveEv::ChunkOverflowError);
        }
        ev.push(SaveEv::ChunkSizeBack(inp.chunk_span));
    }
    ev
}

/// One recorded stream operation in 00700bb0.
#[derive(Clone, Debug, PartialEq)]
pub enum StreamWriteEv {
    BaseSave,
    WriteValue { tag: &'static str, size: u32 },
    WriteClockDelta(f32),
    WriteForm(&'static str),
    WriteListForm(u32),
    CountPlaceholder,
    CountBack(i32),
    ExtraSave(char),
    TailCall,
}

pub struct StreamSaveInput {
    pub clock_now: f32,
    pub field_108: f32,
    pub has_flag: [bool; 24],
    /// flag-19 list entries: Some(form id of the data's first field).
    pub list: Vec<Option<u32>>,
}

/// 00700bb0: write the actor record through the change stream.
pub fn save_actor_stream(inp: &StreamSaveInput) -> Vec<StreamWriteEv> {
    let mut ev = Vec::new();
    ev.push(StreamWriteEv::BaseSave);
    ev.push(StreamWriteEv::WriteClockDelta(inp.clock_now - inp.field_108));
    let fields: [(&str, u32); 30] = [
        ("unk118", 1), ("unk119", 1), ("unk0b4", 1), ("unk0bc", 1), ("unk0c0", 4),
        ("unk075", 1), ("unk104", 4), ("unk10c", 1), ("unk11a", 1), ("unk139", 1),
        ("unk13a", 1), ("unk140", 1), ("unk141", 1), ("unk144", 4), ("unk148", 4),
        ("unk14c", 4), ("unk168", 1), ("unk169", 1), ("unk181", 1), ("unk194", 4),
        ("unk198", 4), ("unk0e4", 1), ("unk0e5", 1), ("unk100", 4), ("unk128", 1),
        ("unk12c", 4), ("unk138", 1), ("unk130", 4), ("unk134", 4), ("unk114", 4),
    ];
    for (tag, size) in fields {
        ev.push(StreamWriteEv::WriteValue { tag, size });
    }
    ev.push(StreamWriteEv::WriteForm("unk0b8"));
    ev.push(StreamWriteEv::WriteForm("unk13c"));
    ev.push(StreamWriteEv::WriteForm("unk068"));
    if inp.has_flag[10] {
        ev.push(StreamWriteEv::WriteValue { tag: "unk0fc", size: 1 });
    }
    if inp.has_flag[19] {
        ev.push(StreamWriteEv::CountPlaceholder);
        let mut count: i32 = 0;
        for entry in &inp.list {
            if let Some(id) = entry {
                ev.push(StreamWriteEv::WriteListForm(*id));
                ev.push(StreamWriteEv::WriteValue { tag: "list_data", size: 4 });
                count += 1;
            }
        }
        ev.push(StreamWriteEv::CountBack(count));
    }
    if inp.has_flag[23] {
        ev.push(StreamWriteEv::ExtraSave('c'));
    }
    if inp.has_flag[22] {
        ev.push(StreamWriteEv::ExtraSave('d'));
    }
    ev.push(StreamWriteEv::TailCall);
    ev
}

/// One recorded operation in the load path of 00709a40.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadEv {
    BaseLoad,
    ClearProcessFlags,
    Read(&'static str, u32),
    AdjustTime(f32),
    ReadRef(&'static str),
    ReadLifeState(u8),
    ModifierCount(u32),
    ModifierEntry,
    ModifiersLoad(char),
    MoverLoad,
    SlotMismatch(usize),
    ClearCriticalStage,
}

pub struct LoadInput {
    pub version: u32,
    pub clock_now: f32,
    pub saved_time: f32,
    pub has_change: [bool; 24],
    pub life_state_byte: u8,
    pub modifier_count: u32,
    pub has_3d_and_process: bool,
    /// Per-slot comparison outcome: true when biped item and change entry differ.
    pub slot_differs: [bool; 19],
    pub is_dead: bool,
    pub critical_stage: i32,
}

/// 00709a40: load the actor record.
pub fn load_actor(inp: &LoadInput) -> (Vec<LoadEv>, i32) {
    let mut ev = Vec::new();
    ev.push(LoadEv::BaseLoad);
    ev.push(LoadEv::ClearProcessFlags);
    ev.push(LoadEv::Read("time108", 4));
    ev.push(LoadEv::AdjustTime(inp.clock_now - inp.saved_time));
    let reads: [(&str, u32); 21] = [
        ("byte118", 1), ("byte119", 1), ("byte0b4", 1), ("byte0bc", 1), ("value0c0", 4),
        ("byte075", 1), ("value104", 4), ("byte10c", 1), ("byte11a", 1), ("byte139", 1),
        ("byte13a", 1), ("byte140", 1), ("byte141", 1), ("value144", 4), ("value148", 4),
        ("value14c", 4), ("byte168", 1), ("byte169", 1), ("byte181", 1), ("value194", 4),
        ("value198", 4),
    ];
    for (tag, size) in reads {
        ev.push(LoadEv::Read(tag, size));
    }
    ev.push(LoadEv::Read("byte0e4", 1));
    ev.push(LoadEv::Read("byte0e5", 1));
    if inp.version >= 8 {
        ev.push(LoadEv::Read("critical_stage", 4));
    }
    if inp.version >= 9 {
        ev.push(LoadEv::Read("byte128", 1));
        ev.push(LoadEv::Read("value12c", 4));
        ev.push(LoadEv::Read("byte138", 1));
        ev.push(LoadEv::Read("value130", 4));
        ev.push(LoadEv::Read("value134", 4));
    }
    if inp.version >= 13 {
        ev.push(LoadEv::Read("value114", 4));
    }
    ev.push(LoadEv::ReadRef("ref0b8"));
    ev.push(LoadEv::ReadRef("actor_base"));
    ev.push(LoadEv::ReadRef("ref068"));
    if inp.has_change[10] {
        ev.push(LoadEv::ReadLifeState(inp.life_state_byte));
    }
    if inp.has_change[19] {
        ev.push(LoadEv::ModifierCount(inp.modifier_count));
        for _ in 0..inp.modifier_count {
            ev.push(LoadEv::ModifierEntry);
        }
    }
    if inp.has_change[23] {
        ev.push(LoadEv::ModifiersLoad('a'));
    }
    if inp.has_change[22] {
        ev.push(LoadEv::ModifiersLoad('b'));
    }
    ev.push(LoadEv::MoverLoad);
    if inp.has_3d_and_process {
        for slot in 0..19 {
            if inp.slot_differs[slot] {
                ev.push(LoadEv::SlotMismatch(slot));
                break;
            }
        }
    }
    let mut critical = inp.critical_stage;
    if !inp.is_dead && critical != 0 {
        critical = 0;
        ev.push(LoadEv::ClearCriticalStage);
    }
    (ev, critical)
}

/// One recorded operation in 0070f4c0.
#[derive(Clone, Debug, PartialEq)]
pub enum ChangeLoadEv {
    ApplyCreature { saved: bool },
    ApplyNpc { saved: bool },
    RefreshActor,
    RefreshNode,
    SetGlobalFlag(bool),
    BaseLoadChanges,
    MarkerMismatch { with_header: bool },
    Read(&'static str, u32),
    ReadChanged(&'static str),
    SetLifeState(u8),
    List1Entry,
    List2Entry,
    SetKiller(u32),
    SetTemplate(bool),
    ModifiersLoad,
    SizeError { over: bool, with_header: bool },
}

pub struct ChangeLoadInput {
    pub arg0: u32,
    pub arg1: u32,
    pub base_form_type: u32,
    pub package_blocks: bool,
    pub base_can_spawn: bool,
    pub old_life_state: i32,
    pub stream_open: bool,
    pub marker_ok: bool,
    pub has_header: bool,
    pub version: u32,
    pub new_life_state: u8,
    pub list1_count: u16,
    pub list2_count: u16,
    pub killer_id: u32,
    pub template_id: u32,
    pub chunk_size: u32,
    pub start_pos: u32,
    pub end_pos: u32,
}

/// 0070f4c0: load actor changes with flag-driven sections.
pub fn load_actor_changes(inp: &ChangeLoadInput) -> Vec<ChangeLoadEv> {
    let mut ev = Vec::new();
    if (inp.arg1 & 0x20) != 0 && (inp.arg0 & 0x20) == 0 {
        let saved = !inp.package_blocks;
        match inp.base_form_type {
            0x2a => ev.push(ChangeLoadEv::ApplyCreature { saved }),
            0x2b => ev.push(ChangeLoadEv::ApplyNpc { saved }),
            _ => {}
        }
    }
    if (inp.arg0 & 0x400) == 0 && (inp.arg1 & 0x400) != 0 {
        if !inp.base_can_spawn {
            ev.push(ChangeLoadEv::RefreshActor);
            ev.push(ChangeLoadEv::RefreshNode);
        } else {
            ev.push(ChangeLoadEv::RefreshNode);
        }
    }
    ev.push(ChangeLoadEv::SetGlobalFlag(true));
    ev.push(ChangeLoadEv::BaseLoadChanges);
    ev.push(ChangeLoadEv::SetGlobalFlag(false));
    if inp.stream_open {
        if !inp.marker_ok {
            ev.push(ChangeLoadEv::MarkerMismatch { with_header: inp.has_header });
        }
        ev.push(ChangeLoadEv::Read("chunk_size", 2));
    }
    ev.push(ChangeLoadEv::Read("field108", 4));
    ev.push(ChangeLoadEv::Read("field118", 1));
    ev.push(ChangeLoadEv::Read("field119", 1));
    if inp.version >= 0x25 {
        ev.push(ChangeLoadEv::Read("fieldb4", 1));
    }
    if (inp.arg0 & 0x400) != 0 {
        ev.push(ChangeLoadEv::Read("life_state", 1));
        if inp.old_life_state != inp.new_life_state as i32 {
            ev.push(ChangeLoadEv::SetLifeState(inp.new_life_state));
            let new_special = matches!(inp.new_life_state, 2 | 1 | 6);
            let old_special = matches!(inp.old_life_state, 2 | 1 | 6);
            if !new_special && old_special {
                ev.push(ChangeLoadEv::RefreshActor);
            }
        }
    }
    if (inp.arg0 & 0x80000) != 0 {
        ev.push(ChangeLoadEv::Read("list1_count", 2));
        for _ in 0..inp.list1_count {
            ev.push(ChangeLoadEv::List1Entry);
        }
    }
    if inp.version >= 0x14 {
        ev.push(ChangeLoadEv::Read("list2_count", 2));
        for _ in 0..inp.list2_count {
            ev.push(ChangeLoadEv::List2Entry);
        }
    }
    if inp.version >= 0x32 {
        ev.push(ChangeLoadEv::ReadChanged("killer"));
        ev.push(ChangeLoadEv::SetKiller(inp.killer_id));
    }
    if inp.version >= 0x3c {
        ev.push(ChangeLoadEv::ReadChanged("template"));
        ev.push(ChangeLoadEv::SetTemplate(inp.template_id != 0));
    }
    if inp.version >= 0x44 && (inp.arg0 & 0x800000) != 0 {
        ev.push(ChangeLoadEv::ModifiersLoad);
    }
    if inp.version >= 0x45 {
        ev.push(ChangeLoadEv::Read("fieldbc", 1));
        ev.push(ChangeLoadEv::ReadChanged("unused"));
    }
    if inp.version >= 0x61 {
        ev.push(ChangeLoadEv::ReadChanged("target"));
    }
    if inp.version >= 0x65 {
        ev.push(ChangeLoadEv::Read("fieldc0", 4));
    }
    if inp.version >= 0x71 {
        ev.push(ChangeLoadEv::Read("field11a", 1));
        ev.push(ChangeLoadEv::Read("field140", 1));
        ev.push(ChangeLoadEv::Read("field14c", 4));
        ev.push(ChangeLoadEv::Read("field6c", 4));
    }
    if inp.version >= 0x73 {
        ev.push(ChangeLoadEv::Read("field168", 1));
    }
    if inp.version >= 0x7b {
        ev.push(ChangeLoadEv::Read("has_updated", 1));
    }
    if inp.stream_open {
        let expected = (inp.chunk_size & 0xffff) + inp.start_pos;
        if inp.end_pos > expected {
            ev.push(ChangeLoadEv::SizeError { over: true, with_header: inp.has_header });
        } else if inp.end_pos < expected {
            ev.push(ChangeLoadEv::SizeError { over: false, with_header: inp.has_header });
        }
    }
    ev
}

/// One recorded operation in 0070fd50.
#[derive(Clone, Debug, PartialEq)]
pub enum PostLoadEv {
    BaseResolve,
    FreePair(usize),
    Update3D,
    CellAttach,
    CreateProcess(i32),
}

/// Filter a saved pair list through form resolution; returns the surviving
/// items (as their resolution results) in order. Mirrors the head-node
/// surgery: survivors keep their relative order.
pub fn resolve_pair_list(resolved: &[Option<u32>]) -> Vec<u32> {
    resolved.iter().filter_map(|r| *r).collect()
}

pub struct PostLoadInput {
    pub load_flags: u32,
    pub version: u32,
    pub list1_resolved: Vec<Option<u32>>,
    pub list2_resolved: Vec<Option<u32>>,
    pub killer_resolved: Option<u32>,
    pub form68_resolved: Option<u32>,
    pub process_present: bool,
    pub process_pending: bool,
    pub parent_cell_state: Option<i32>,
    pub has_parent_ref: bool,
    pub worldspace_present: bool,
    pub found_cell_state: Option<i32>,
    pub flag_bit5: bool,
    pub flag_bit11: bool,
    pub level_kind: i32,
}

/// 0070fd50: resolve saved references after load.
pub fn post_load_resolve(inp: &PostLoadInput) -> Vec<PostLoadEv> {
    let mut ev = Vec::new();
    ev.push(PostLoadEv::BaseResolve);
    if (inp.load_flags & 0x80000) != 0 {
        for (i, r) in inp.list1_resolved.iter().enumerate() {
            if r.is_none() {
                ev.push(PostLoadEv::FreePair(i));
            }
        }
    }
    if inp.version >= 20 {
        for (i, r) in inp.list2_resolved.iter().enumerate() {
            if r.is_none() {
                ev.push(PostLoadEv::FreePair(100 + i));
            }
        }
    }
    if inp.process_present && inp.process_pending {
        match inp.parent_cell_state {
            Some(6) => ev.push(PostLoadEv::Update3D),
            Some(_) => {}
            None => {
                if inp.has_parent_ref && inp.worldspace_present {
                    if inp.found_cell_state == Some(6) {
                        ev.push(PostLoadEv::Update3D);
                        ev.push(PostLoadEv::CellAttach);
                    }
                }
            }
        }
    }
    if !inp.process_present && !inp.flag_bit5 && !inp.flag_bit11 {
        ev.push(PostLoadEv::CreateProcess(inp.level_kind));
        match inp.level_kind {
            0 => ev.push(PostLoadEv::Update3D),
            _ => {}
        }
    }
    let _ = inp.killer_resolved;
    let _ = inp.form68_resolved;
    ev
}

/// One recorded operation in 0070fb50.
#[derive(Clone, Debug, PartialEq)]
pub enum ResetEv {
    StopAnimSelf,
    StopAnimOther,
    DeleteSoundObject,
    BaseReset(u32),
    FreeList,
    ModifiersClear,
    ProcessReset,
    ProcessStop,
    ClearDeferred,
    SetFields,
}

/// 0070fb50: reset the actor for unload/reload.
pub fn reset_actor(flags: u32, is_player: bool, loading: bool, has_process: bool) -> Vec<ResetEv> {
    let mut ev = Vec::new();
    if !loading {
        ev.push(if is_player {
            ResetEv::StopAnimSelf
        } else {
            ResetEv::StopAnimOther
        });
        ev.push(ResetEv::DeleteSoundObject);
    }
    ev.push(ResetEv::BaseReset(flags));
    if (flags & 0x80000) != 0 {
        ev.push(ResetEv::FreeList);
    }
    if (flags & (1 << 23)) != 0 {
        ev.push(ResetEv::ModifiersClear);
    }
    if !loading {
        if has_process {
            ev.push(ResetEv::ProcessReset);
            ev.push(ResetEv::ProcessStop);
        }
        ev.push(ResetEv::ClearDeferred);
        ev.push(ResetEv::SetFields);
    }
    ev
}
