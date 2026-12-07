//! Manager creation, manager construction and the cached model loader
//! (addresses in MAPPING.md). Unidentified globals/callees are seam
//! parameters or seam result tokens; nothing is invented.

// ---------- 0058ee80 ----------
// Canon: a scoped context sets the thread tag to 55 (restored on exit);
// when the manager global is null it is constructed (see the ctor
// below) and stored. Nothing else runs.
pub fn ensure_manager(manager_present_before: bool) -> (bool, u32) {
    // returns (created, tag_during)
    (!manager_present_before, 55)
}

// ---------- 0058ea10 ----------
// Canon (manager ctor): alpha/detail handles start null; a memory
// context sets tag 55 for the whole ctor. The control file load (path
// seam "FACEGEN\SI.CTL", outputs: sam record, sam texture field, info
// array, control tables, model tables) runs once; on failure it runs a
// second time with the result ignored. Then for i, j in 0..2 (i outer):
// when the control table [i][j] is non-empty, the first block's matrix
// dimensions are applied to the coord matrix as
// set-dimensions(column-count, row-count) — note the swap: the setter
// takes (rows, columns), so the coord row count becomes the block's
// column count and vice versa, and the storage is zero-filled to
// rows * columns; empty tables set dimensions (0, 0). The model cache
// pointer is nulled. The alpha property is created (ctor: flags 0xec,
// test ref 0), flag-512 is set true (flags |= 0x200), flags are set to 4
// (flags = (flags & !0x1c00) | (4 << 10)), test ref is set to 100. A
// 32x32 base pixel record is filled with byte 128 over 4096 bytes,
// revision-bumped, marked owning, and turned into the base texture
// (name seam "DefaultBaseModFaceGenTexture"). A 32x32 detail record is
// filled per pixel with bytes (62, 65, 62, 64) for 1024 pixels,
// revision-bumped, marked owning, and turned into the detail texture
// (name seam "DefaultDetailModFaceGenTexture"). The ready global is set
// true last.
pub struct ManagerCtorIn {
    pub load_results: [bool; 2], // first result; second used only on failure
    pub ctl_sizes: [[usize; 2]; 2],
    pub ctl_dims: [[(u32, u32); 2]; 2], // (column count, row count) per table
}
pub struct ManagerCtorOut {
    pub load_calls: u32,
    pub coord_dims: [[(u32, u32); 2]; 2], // (rows, columns) after the swap
    pub alpha_flags: u16,
    pub alpha_test_ref: u8,
    pub base_bytes: Vec<u8>,
    pub detail_bytes: Vec<u8>,
    pub ready: bool,
    pub tag_during: u32,
    pub log: Vec<&'static str>,
}
pub fn manager_ctor(input: &ManagerCtorIn) -> ManagerCtorOut {
    let mut log = vec!["mem_context55", "load_ctl"];
    let mut load_calls = 1;
    if !input.load_results[0] {
        load_calls = 2;
        log.push("load_ctl_retry");
    }
    let mut coord_dims = [[(0u32, 0u32); 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            if input.ctl_sizes[i][j] != 0 {
                let (cols, rows) = input.ctl_dims[i][j];
                coord_dims[i][j] = (cols, rows); // setter(rows=cols, columns=rows)
            } else {
                coord_dims[i][j] = (0, 0);
            }
        }
    }
    log.push("coords_done");
    log.push("cache_null");
    let mut flags: u16 = 0xec;
    flags |= 0x200;
    flags = (flags & !0x1c00) | (4 << 10);
    log.push("alpha_done");
    let base_bytes = vec![128u8; 4096];
    log.push("base_texture");
    let mut detail_bytes = Vec::with_capacity(4096);
    for _ in 0..1024 {
        detail_bytes.extend_from_slice(&[62, 65, 62, 64]);
    }
    log.push("detail_texture");
    ManagerCtorOut {
        load_calls,
        coord_dims,
        alpha_flags: flags,
        alpha_test_ref: 100,
        base_bytes,
        detail_bytes,
        ready: true,
        tag_during: 55,
        log,
    }
}

// ---------- 0058ef70 ----------
// Canon (cached model loader): memory context 0x37 first. Null key and
// null fallback -> return null. The manager is ensured (created when
// missing). When the cache is missing it is created and both limits are
// set from global seams (each setter also runs the trim pass). With a
// key: the cache lookup (critical section; counter incremented inside;
// on a hit the entry stamp is set from the tick seam, the model is
// assigned out, the trim pass runs on the entry, the model's two refresh
// calls run, the cache dirty flag is set true, the section is left, the
// counter decremented and the entry handle released) — on a hit, when a
// fallback exists and the model's handle field is null or points to a
// zero value, the fallback is registered on the model, and the model is
// returned. Without a key but with a fallback, a fallback hit returns at
// once. On a miss, when create is true a new model is constructed and
// loaded with (key, a2, a3, fallback, index, flag) seam arguments; a
// successful load stores it under the key (or the fallback when the key
// is null), a failed load clears the result to null. The result handle
// is returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lookup {
    Hit { handle_null: bool, handle_zero: bool },
    Miss,
}
pub struct CachedLoadIn {
    pub key: Option<i32>,
    pub fallback: Option<i32>,
    pub create: bool,
    pub manager_present: bool,
    pub cache_present: bool,
    pub lookup_key: Lookup,
    pub lookup_fallback: Lookup,
    pub load_ok: bool,
    pub model_id: i32,
}
pub struct CachedLoadOut {
    pub model: Option<i32>,
    pub cache_created: bool,
    pub fallback_registered: bool,
    pub stored_key: Option<i32>,
    pub log: Vec<&'static str>,
}
fn lookup_steps(hit: bool, log: &mut Vec<&'static str>) {
    log.push("enter_cs");
    log.push("counter_inc");
    if hit {
        log.push("stamp_tick");
        log.push("assign_out");
        log.push("trim_entry");
        log.push("refresh_a");
        log.push("refresh_b");
        log.push("dirty_true");
    }
    log.push("leave_cs");
    log.push("counter_dec");
    if hit {
        log.push("release_entry");
    }
}
pub fn cached_model_load(input: &CachedLoadIn) -> CachedLoadOut {
    let mut out = CachedLoadOut {
        model: None,
        cache_created: false,
        fallback_registered: false,
        stored_key: None,
        log: vec!["mem_context37"],
    };
    if input.key.is_none() && input.fallback.is_none() {
        return out;
    }
    if !input.manager_present {
        out.log.push("ensure_manager");
    }
    if !input.cache_present {
        out.cache_created = true;
        out.log.push("create_cache");
        out.log.push("set_limit_a");
        out.log.push("set_limit_b");
    }
    if input.key.is_some() {
        let hit = matches!(input.lookup_key, Lookup::Hit { .. });
        lookup_steps(hit, &mut out.log);
        if let Lookup::Hit { handle_null, handle_zero } = input.lookup_key {
            if input.fallback.is_some() && (handle_null || handle_zero) {
                out.fallback_registered = true;
                out.log.push("register_fallback");
            }
            out.model = Some(input.model_id);
            return out;
        }
    } else if input.fallback.is_some() {
        let hit = matches!(input.lookup_fallback, Lookup::Hit { .. });
        lookup_steps(hit, &mut out.log);
        if hit {
            out.model = Some(input.model_id);
            return out;
        }
    }
    if input.create {
        out.log.push("create_model");
        out.log.push("load_model");
        if input.load_ok {
            out.stored_key = Some(input.key.or(input.fallback).unwrap());
            out.log.push("store_model");
            out.model = Some(input.model_id);
        } else {
            out.log.push("clear_result");
        }
    }
    out
}
