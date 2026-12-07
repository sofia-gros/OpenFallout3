//! Tenth batch: file buffering, path location, directory scan,
//! archive lookup, audio job submission, and matrix noise fill.

/// ASCII case-insensitive equality (the CRT stricmp shape).
pub fn ascii_case_insensitive_equal(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .all(|(x, y)| x.to_ascii_lowercase() == y.to_ascii_lowercase())
}

/// File buffer setup: a closed file marks good=false. An open file
/// marks good=true; with a positive allocation size and no buffer,
/// the buffer is allocated under a memory-context guard seam — a
/// size of 0xffffffff first becomes the file size (read-all mode),
/// and in read-all mode the whole buffer is read at once, a short
/// read marking good=false.
pub struct FileBuffer {
    pub is_open: bool,
    pub good: bool,
    pub alloc_size: u32,
    pub read_size: u32,
    pub pos: u32,
    pub buffer: Option<usize>,
}

pub fn setup_file_buffer(
    state: &mut FileBuffer,
    file_size: &mut dyn FnMut() -> u32,
    alloc: &mut dyn FnMut(u32) -> usize,
    read: &mut dyn FnMut(usize, u32) -> u32,
    guard_enter: &mut dyn FnMut(i32),
    guard_exit: &mut dyn FnMut(),
) {
    if state.is_open {
        state.good = true;
        if state.alloc_size > 0 && state.buffer.is_none() {
            guard_enter(0x17);
            let read_all = state.alloc_size == 0xffff_ffff;
            if read_all {
                state.alloc_size = file_size();
            }
            let mem = alloc(state.alloc_size);
            state.buffer = Some(mem);
            if read_all {
                state.read_size = state.alloc_size;
                state.pos = 0;
                let got = read(mem, state.alloc_size);
                if got != state.alloc_size {
                    state.good = false;
                }
            }
            guard_exit();
        }
    } else {
        state.good = false;
    }
}

/// File-time fetch: a successful find copies the last-write time to
/// the out pair and closes the handle; failure returns false.
pub fn fetch_file_time(
    path: &str,
    out: &mut (u32, u32),
    find_first: &mut dyn FnMut(&str) -> Option<usize>,
    read_time: &mut dyn FnMut(usize) -> (u32, u32),
    close: &mut dyn FnMut(usize),
) -> bool {
    match find_first(path) {
        Some(handle) => {
            *out = read_time(handle);
            close(handle);
            true
        }
        None => false,
    }
}

/// Destructor with a held reference: the release seam runs on the
/// object when present, then the reference's own decrement seam
/// runs (member destruction order).
pub fn destroy_with_ref_release(
    object: Option<usize>,
    release: &mut dyn FnMut(usize),
    decref: &mut dyn FnMut(usize),
) {
    if let Some(object) = object {
        release(object);
        decref(object);
    }
}

/// Audio job submission: only when the settings flag is set — the
/// TLS slot is saved and set to 0xb, the lock is taken, a job is
/// taken from the pool and initialised, appended to the list chosen
/// by the index field, the lock released, and the TLS slot restored.
/// The caller's smart-pointer argument increfs on entry and decrefs
/// on exit when present.
#[derive(Default)]
pub struct JobList {
    /// (job, next index, prev index) per node, in allocation order.
    pub nodes: Vec<(usize, Option<usize>, Option<usize>)>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub count: i32,
}

impl JobList {
    /// The list append from the original body: a fresh node takes
    /// the job, its next is null and its prev is the old tail; the
    /// old tail links forward (or the head is set when empty); the
    /// count increments and the node becomes the tail.
    pub fn append(&mut self, job: usize, alloc_node: &mut dyn FnMut() -> usize) {
        let _ = alloc_node();
        let idx = self.nodes.len();
        self.nodes.push((job, None, self.tail));
        if let Some(tail) = self.tail {
            self.nodes[tail].1 = Some(idx);
        } else {
            self.head = Some(idx);
        }
        self.count += 1;
        self.tail = Some(idx);
    }
}

pub struct AudioQueue {
    pub list_index: i32,
    pub lists: [JobList; 2],
}

#[allow(clippy::too_many_arguments)]
pub fn submit_audio_job(
    queue: &mut AudioQueue,
    settings_enabled: bool,
    tls_slot: &mut i32,
    object: Option<usize>,
    args: (i32, i32, i32, i32),
    point: [f32; 3],
    incref: &mut dyn FnMut(usize),
    decref: &mut dyn FnMut(usize),
    lock: &mut dyn FnMut(),
    unlock: &mut dyn FnMut(),
    pool_get: &mut dyn FnMut() -> usize,
    job_init: &mut dyn FnMut(usize, (i32, i32, i32, i32), Option<usize>, [f32; 3]),
    alloc_node: &mut dyn FnMut() -> usize,
) {
    if let Some(object) = object {
        incref(object);
    }
    if settings_enabled {
        let saved = *tls_slot;
        *tls_slot = 0xb;
        lock();
        let job = pool_get();
        job_init(job, args, object, point);
        let idx = queue.list_index as usize;
        queue.lists[idx].append(job, alloc_node);
        unlock();
        *tls_slot = saved;
    }
    if let Some(object) = object {
        decref(object);
    }
}

/// Audio forward with code 0x23 and the two floats scaled by 1000
/// (double multiply, unsigned cast) and the global origin point.
pub fn audio_call_scaled_pair(
    call: crate::wv_b03::batch9::AudioCall,
    origin: [f32; 3],
    a: i32,
    fb: f32,
    fc: f32,
) {
    call(
        0x23,
        a,
        (fb as f64 * 1000.0) as u32 as i32,
        (fc as f64 * 1000.0) as u32 as i32,
        None,
        origin,
    );
}

/// Path location: without flag 1, an archive hit returns 2 at once.
/// The globals may zero the flags. A direct-path check plus an
/// access success returns 1. Otherwise each search path whose prefix
/// does NOT case-insensitively match the path is prepended and
/// probed; a hit copies the combined path back and returns 1.
/// Nothing found returns 0.
#[allow(clippy::too_many_arguments)]
pub fn locate_in_paths(
    path: &mut String,
    flags: u32,
    arg3: u32,
    search_paths: &[Option<String>],
    globals_block: bool,
    archive_check: &mut dyn FnMut(&str, u32) -> bool,
    check_direct: &mut dyn FnMut(u32, u32) -> bool,
    check_listed: &mut dyn FnMut(u32, u32) -> bool,
    access: &mut dyn FnMut(&str) -> i32,
) -> i32 {
    if (flags & 1) == 0 && archive_check(path, arg3) {
        return 2;
    }
    let mut flags = flags;
    if globals_block {
        flags = 0;
    }
    if check_direct(flags, arg3) && access(path) != -1 {
        return 1;
    }
    if check_listed(flags, arg3) {
        let n = search_paths.len();
        for item in search_paths.iter().take(n) {
            if let Some(item) = item {
                let prefix_len = item.len();
                let differs = !ascii_case_insensitive_equal(
                    &path[..prefix_len.min(path.len())],
                    item,
                ) || path.len() < prefix_len;
                if differs {
                    let combined = format!("{}{}", item, path);
                    if access(&combined) != -1 {
                        *path = combined;
                        return 1;
                    }
                }
            }
        }
    }
    0
}

/// Global settings initialisation: the global pointer takes the
/// address of the function-local static object (modelled as a
/// token).
pub fn init_settings_global(global: &mut Option<usize>, static_token: usize) {
    *global = Some(static_token);
}

/// Speed tracker update: the elapsed milliseconds (unsigned
/// subtraction) scale the travelled length into the speed field via
/// the unit factor; position and timestamp then update.
pub struct SpeedTracker {
    pub position: [f32; 3],
    pub last_time: u32,
    pub speed: f32,
}

pub fn update_speed(
    tracker: &mut SpeedTracker,
    next: [f32; 3],
    unit_factor: f64,
    time_now: &mut dyn FnMut() -> u32,
) {
    let now = time_now();
    let dx = next[0] - tracker.position[0];
    let dy = next[1] - tracker.position[1];
    let dz = next[2] - tracker.position[2];
    // Length in float (square root of the float sum of squares); the
    // elapsed product is 32-bit wrapping arithmetic; the division is
    // float, and only the final scaling by the unit factor is double.
    let length = (dx * dx + dy * dy + dz * dz).sqrt();
    let elapsed_ms = now.wrapping_sub(tracker.last_time).wrapping_mul(1000);
    let quotient = length / elapsed_ms as f32;
    tracker.speed = (quotient as f64 * unit_factor) as f32;
    tracker.position = next;
    tracker.last_time = now;
}

/// Manager audio call with code 0xd and the global origin point.
pub fn audio_call_simple(call: crate::wv_b03::batch9::AudioCall, origin: [f32; 3]) {
    call(0xd, 0, 0, 0, None, origin);
}

/// Sub-object string/field copy: both buffers start emptied; a
/// present source name copies into the name buffer and a present
/// source path into the path buffer; the numeric fields then copy
/// in layout order.
#[derive(Clone, PartialEq, Default)]
pub struct SubCopy {
    pub name: String,
    pub path: String,
    pub float_at_210: f32,
    pub float_at_214: f32,
    pub position: [f32; 3],
    pub word_at_224: i32,
    pub float_at_228: f32,
    pub float_at_22c: f32,
    pub word_at_230: i32,
    pub word_at_234: i32,
    pub word_at_238: i32,
}

pub fn copy_sub_object(dest: &mut SubCopy, src: &SubCopy, src_name: Option<&str>, src_path: Option<&str>) {
    dest.name.clear();
    dest.path.clear();
    if let Some(name) = src_name {
        dest.name.push_str(name);
    }
    if let Some(path) = src_path {
        dest.path.push_str(path);
    }
    dest.float_at_210 = src.float_at_210;
    dest.float_at_214 = src.float_at_214;
    dest.position = src.position;
    dest.word_at_224 = src.word_at_224;
    dest.float_at_228 = src.float_at_228;
    dest.float_at_22c = src.float_at_22c;
    dest.word_at_230 = src.word_at_230;
    dest.word_at_234 = src.word_at_234;
    dest.word_at_238 = src.word_at_238;
}

/// Head-insertion list used by the directory scan: the head item
/// lives in the list head; insertion pushes the old head item into
/// a fresh node ahead of the existing chain.
#[derive(Default)]
pub struct ScanList {
    pub item: Option<String>,
    pub chain: Vec<String>,
}

impl ScanList {
    pub fn add_head(&mut self, value: String) {
        if let Some(old) = self.item.take() {
            self.chain.insert(0, old);
        }
        self.item = Some(value);
    }
}

/// Directory scan: the find seam enumerates file names for the
/// pattern; the directory length is the path length minus its final
/// component; each entry text is the path prefix up to that length,
/// and when it still contains a backslash the file name replaces
/// the tail and the text is head-inserted into the list.
pub fn scan_directory(
    pattern: &str,
    path: &str,
    list: &mut ScanList,
    enumerate: &mut dyn FnMut(&str) -> Vec<String>,
) {
    let names = enumerate(pattern);
    if names.is_empty() {
        return;
    }
    let mut dir_length = path.len();
    if let Some(slash) = path.rfind('\\') {
        dir_length -= path.len() - slash - 1;
    }
    for name in &names {
        let mut text = path[..dir_length].to_string();
        if let Some(name_pos) = text.rfind('\\') {
            text.truncate(name_pos + 1);
            text.push_str(name);
            list.add_head(text);
        }
    }
}

/// Guarded thing update: under the TLS guard (slot set to 0xb,
/// restored on exit), a clear global flag just clears two fields;
/// otherwise the sub-object seam runs, the manager seam runs when
/// the third field is set, and the second field sets.
pub struct ThingState {
    pub flag_a: bool,
    pub flag_b: bool,
    pub flag_c: bool,
}

pub fn update_thing(
    state: &mut ThingState,
    global_ready: bool,
    tls_slot: &mut i32,
    sub_update: &mut dyn FnMut(),
    manager_update: &mut dyn FnMut(),
) {
    let saved = *tls_slot;
    *tls_slot = 0xb;
    if !global_ready {
        state.flag_a = false;
        state.flag_b = false;
    } else {
        sub_update();
        if state.flag_c {
            manager_update();
        }
        state.flag_b = true;
    }
    *tls_slot = saved;
}

/// Archive lookup by name: the node chain is walked; each archive
/// is reference-held during its check (incref then decref seams), a
/// case-insensitive name match returns it, and the walk ends with
/// none.
pub fn find_archive(
    nodes: &[(usize, String)],
    name: &str,
    incref: &mut dyn FnMut(usize),
    decref: &mut dyn FnMut(usize),
) -> Option<usize> {
    for (object, archive_name) in nodes {
        incref(*object);
        let matched = ascii_case_insensitive_equal(archive_name, name);
        decref(*object);
        if matched {
            return Some(*object);
        }
    }
    None
}

/// Single-file search: the list is the argument or a fresh one.
/// When the global gate and the existence seam pass, or the archive
/// seam passes, the entry built from the base directory plus the
/// path's file name is added through the seam. An empty list at the
/// end is deleted and reported as none.
#[allow(clippy::too_many_arguments)]
pub fn search_single_file(
    path: &str,
    base: &str,
    mode: u32,
    list_arg: Option<usize>,
    global_gate: bool,
    exists: &mut dyn FnMut(&str) -> bool,
    archive_check: &mut dyn FnMut(&str, u32) -> bool,
    create_list: &mut dyn FnMut() -> usize,
    add_entry: &mut dyn FnMut(usize, String),
    is_empty: &mut dyn FnMut(usize) -> bool,
    delete_list: &mut dyn FnMut(usize),
) -> Option<usize> {
    let list = match list_arg {
        Some(list) => list,
        None => create_list(),
    };
    if (global_gate && exists(path)) || archive_check(path, mode) {
        let base_name = base.rfind('\\');
        let name = path.rfind('\\');
        if let (Some(base_name), Some(name)) = (base_name, name) {
            let dir_len = base.len() - (base.len() - base_name - 1);
            let mut entry = base[..dir_len].to_string();
            entry.push_str(&path[name + 1..]);
            add_entry(list, entry);
        }
    }
    if is_empty(list) {
        delete_list(list);
        return None;
    }
    Some(list)
}

/// Matrix noise fill: for each of the four sub-matrices in order,
/// the destination resizes to the source shape (zero-filled); in
/// column block 0 each cell gains a noise draw times the scale
/// times the unit constant; in column block 1 each cell becomes 0.
pub struct Matrix {
    pub rows: u32,
    pub cols: u32,
    pub data: Vec<f32>,
}

impl Matrix {
    pub fn at(&self, r: u32, c: u32) -> f32 {
        self.data[(r * self.cols + c) as usize]
    }
    pub fn set(&mut self, r: u32, c: u32, value: f32) {
        let idx = (r * self.cols + c) as usize;
        self.data[idx] = value;
    }
    pub fn resize(&mut self, rows: u32, cols: u32) {
        self.rows = rows;
        self.cols = cols;
        self.data = vec![0.0; (rows * cols) as usize];
    }
}

pub fn fill_matrix_noise(
    scale: f32,
    src: &[Matrix; 4],
    dst: &mut [Matrix; 4],
    unit_constant: f64,
    noise: &mut dyn FnMut() -> f32,
) {
    for i in 0..2 {
        for j in 0..2 {
            let idx = i * 2 + j;
            let (rows, cols) = (src[idx].rows, src[idx].cols);
            dst[idx].resize(rows, cols);
            for r in 0..rows {
                for c in 0..cols {
                    if j == 0 {
                        // The first product is f32 (both operands are
                        // f32) and is widened to f64 only for the second
                        // multiplication; the addition also runs in f64
                        // and is rounded to f32 once, at the store.
                        let n = (noise() * scale) as f64 * unit_constant;
                        let v = (src[idx].at(r, c) as f64 + n) as f32;
                        dst[idx].set(r, c, v);
                    } else {
                        dst[idx].set(r, c, 0.0);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_read_all() {
        let mut s = FileBuffer {
            is_open: true,
            good: false,
            alloc_size: 0xffff_ffff,
            read_size: 0,
            pos: 9,
            buffer: None,
        };
        setup_file_buffer(
            &mut s,
            &mut || 100,
            &mut |n| {
                assert_eq!(n, 100);
                55
            },
            &mut |_, n| n,
            &mut |ctx| assert_eq!(ctx, 0x17),
            &mut || {},
        );
        assert!(s.good);
        assert_eq!((s.alloc_size, s.read_size, s.pos), (100, 100, 0));
        assert_eq!(s.buffer, Some(55));
    }

    #[test]
    fn locate_paths() {
        let mut path = String::from("foo.txt");
        let r = locate_in_paths(
            &mut path,
            0,
            7,
            &[Some(String::from("data\\"))],
            false,
            &mut |_, _| false,
            &mut |_, _| false,
            &mut |_, _| true,
            &mut |p| if p == "data\\foo.txt" { 0 } else { -1 },
        );
        assert_eq!(r, 1);
        assert_eq!(path, "data\\foo.txt");
    }

    #[test]
    fn scan_and_add_head() {
        let mut list = ScanList::default();
        scan_directory("*.txt", "data\\sub\\", &mut list, &mut |_| {
            vec!["a.txt".to_string(), "b.txt".to_string()]
        });
        // dir length keeps "data\sub\" minus final component "" → the
        // prefix is the whole string; entries replace after last '\'.
        assert_eq!(list.item.as_deref(), Some("data\\sub\\b.txt"));
        assert_eq!(list.chain, vec!["data\\sub\\a.txt".to_string()]);
    }

    #[test]
    fn speed_elapsed_product_wraps_32bit() {
        // 5_000_000 ms elapsed: the canon 32-bit product wraps to
        // 705032704, so speed = 1/705032704 ≈ 1.418e-9. The pre-fix
        // draft used a 64-bit product (5e9) giving 2e-10.
        let mut t = SpeedTracker {
            position: [0.0, 0.0, 0.0],
            last_time: 0,
            speed: 0.0,
        };
        update_speed(&mut t, [1.0, 0.0, 0.0], 1.0, &mut || 5_000_000);
        assert!((t.speed - 1.418e-9).abs() < 1e-11, "speed={}", t.speed);
    }

    #[test]
    fn speed_update() {
        let mut t = SpeedTracker {
            position: [0.0, 0.0, 0.0],
            last_time: 1000,
            speed: 0.0,
        };
        update_speed(&mut t, [3.0, 4.0, 0.0], 2.0, &mut || 1002);
        // length 5, elapsed 2 → 5/(2000)*2 = 0.005
        assert!((t.speed - 0.005).abs() < 1e-6);
        assert_eq!(t.last_time, 1002);
    }

    #[test]
    fn matrix_noise() {
        let mk = || Matrix {
            rows: 1,
            cols: 2,
            data: vec![1.0, 2.0],
        };
        let src = [mk(), mk(), mk(), mk()];
        let mut dst = [
            Matrix { rows: 0, cols: 0, data: vec![] },
            Matrix { rows: 0, cols: 0, data: vec![] },
            Matrix { rows: 0, cols: 0, data: vec![] },
            Matrix { rows: 0, cols: 0, data: vec![] },
        ];
        fill_matrix_noise(2.0, &src, &mut dst, 0.5, &mut || 1.0);
        // j==0 blocks: +1.0*2.0*0.5 = +1; j==1 blocks: 0.
        assert_eq!(dst[0].data, vec![2.0, 3.0]);
        assert_eq!(dst[1].data, vec![0.0, 0.0]);
        assert_eq!(dst[2].data, vec![2.0, 3.0]);
        assert_eq!(dst[3].data, vec![0.0, 0.0]);
    }

    // VV-84 (00bdccc0) precision: the first product rounds in f32 and
    // the addition runs in f64, rounded once at the store. With noise
    // -1.46254301071167, scale 1.3897349834442139, unit 1.5 and src
    // 0.5275492668151855 the stored value's bits are 0xc0215c84; the
    // old shape (full f64 product, f32 noise, f32 addition) produced
    // 0xc0215c83, one ulp lower.
    #[test]
    fn matrix_noise_precision() {
        let mk = || Matrix {
            rows: 1,
            cols: 1,
            data: vec![0.5275492668151855],
        };
        let src = [mk(), mk(), mk(), mk()];
        let mut dst = [
            Matrix { rows: 0, cols: 0, data: vec![] },
            Matrix { rows: 0, cols: 0, data: vec![] },
            Matrix { rows: 0, cols: 0, data: vec![] },
            Matrix { rows: 0, cols: 0, data: vec![] },
        ];
        fill_matrix_noise(1.3897349834442139, &src, &mut dst, 1.5, &mut || -1.46254301071167);
        assert_eq!(dst[0].data[0].to_bits(), 0xc0215c84);
        assert_eq!(dst[2].data[0].to_bits(), 0xc0215c84);
        assert_eq!(dst[1].data, vec![0.0]);
    }
}
