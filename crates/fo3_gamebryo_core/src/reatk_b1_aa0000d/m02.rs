// Module m02: emitter viewer strings (0x00ab7460), thread-local stamped
// construction (0x00aa5160), set fan-out (0x00ab5e70), manager-driven load
// with buffer sizing (0x00aba2e0).

// ---- 0x00ab7460: emit viewer strings for a mesh emitter ----
/// Trace: base emission first, then the type name, "Index" with the max
/// count, "Max Emitter Objs" with the short index, the literal header
/// "Emitter Objs", then one pointer entry per list node in list order,
/// using the node's name or "No Name" when the name is null. All string
/// construction goes through the format seams; every result is appended
/// through the add seam in order.
#[allow(clippy::too_many_arguments)]
pub fn emit_mesh_strings<S, U, H, P, A, B>(
    type_name: &str,
    max_count: u32,
    max_emitter_objs: u16,
    nodes: &[(Option<String>, usize)],
    format_name: S,
    format_u32: U,
    format_u16: H,
    format_ptr: P,
    mut add: A,
    mut base_emit: B,
) where
    S: Fn(&str) -> String,
    U: Fn(&str, u32) -> String,
    H: Fn(&str, u16) -> String,
    P: Fn(&str, usize) -> String,
    A: FnMut(String),
    B: FnMut(),
{
    base_emit();
    add(format_name(type_name));
    add(format_u32("Index", max_count));
    add(format_u16("Max Emitter Objs", max_emitter_objs));
    add(format_name("Emitter Objs"));
    for (name, id) in nodes {
        let label: &str = match name {
            Some(n) => n.as_str(),
            None => "No Name",
        };
        add(format_ptr(label, *id));
    }
}

// ---- 0x00aa5160: construction stamping a thread-local value ----
pub struct TlsStamped {
    pub base_arg: i32,
    pub ptr_is_null: bool,
    pub field18: i32,
    pub field20: i32,
    pub field24: i32,
}

/// Trace: the base is constructed with the argument first; the smart
/// pointer member is set to null and its (dead) non-null increment check
/// therefore never fires; the two trailing fields are zeroed; finally the
/// stamp field receives the thread-local value read through the seam.
pub fn construct_with_tls<R: Fn() -> i32>(arg: i32, read_tls: R) -> TlsStamped {
    let ptr_is_null = true;
    TlsStamped {
        base_arg: arg,
        ptr_is_null,
        field18: read_tls(),
        field20: 0,
        field24: 0,
    }
}

// ---- 0x00ab5e70: fan a value out over a node set ----
#[derive(Clone, Copy, Debug)]
pub struct NodeEntry {
    pub result: i32,
    /// Field at the sub-object's pointer slot: Some(marker) when the
    /// sub-object and its pointer member are both present.
    pub sub_ptr_field: Option<i32>,
}

/// Trace: null set returns; zero value returns; each present node is
/// queried: a nonzero result goes to the owner's two-argument slot with
/// (result, value); a zero result fetches the sub-object, and when both it
/// and its pointer member are present, the value is written through the
/// write seam (representing the pointer member's field store).
pub fn apply_to_set<S: FnMut(i32, i32), W: FnMut(i32)>(
    set: Option<&[NodeEntry]>,
    value: i32,
    mut slot_call: S,
    mut field_write: W,
) {
    let nodes = match set {
        None => return,
        Some(n) => n,
    };
    if value == 0 {
        return;
    }
    for node in nodes {
        if node.result != 0 {
            slot_call(node.result, value);
        } else if node.sub_ptr_field.is_some() {
            field_write(value);
        }
    }
}

// ---- 0x00aba2e0: manager load loop plus buffer set-size ----
#[derive(Clone, Copy, Debug, Default)]
pub struct BufferState {
    pub base: usize,
    pub size: u32,
    pub capacity: u32,
}

impl BufferState {
    /// The buffer sizing helper exactly as traced: zero frees and clears;
    /// growing past capacity allocates when empty, otherwise reallocates and
    /// updates both fields; shrinking below size adjusts size and, at or
    /// below a quarter of capacity, reallocates down; otherwise only size.
    pub fn set_size<A: FnMut(u32) -> usize, R: FnMut(u32, u32), F: FnMut(usize)>(
        &mut self,
        n: u32,
        mut alloc: A,
        mut realloc_to: R,
        mut free: F,
    ) {
        if n == 0 {
            if self.base != 0 {
                free(self.base);
                self.base = 0;
                self.capacity = 0;
                self.size = 0;
            }
            return;
        }
        if n > self.capacity {
            if self.capacity == 0 {
                let ptr = alloc(n);
                self.size = n;
                self.capacity = n;
                self.base = ptr;
                return;
            }
            realloc_to(n, self.size);
            self.size = n;
            self.capacity = n;
            return;
        }
        if n < self.size {
            self.size = n;
            if n <= (self.capacity >> 2) {
                realloc_to(n, n);
                self.capacity = n;
            }
        } else {
            self.size = n;
        }
    }
}

pub struct ManagerLoadOwner {
    pub buf: BufferState,
}

impl ManagerLoadOwner {
    /// Trace: the global manager registration runs first, the count is
    /// read, the manager step runs once per count, and only then is the
    /// buffer sized to the count.
    pub fn load<G: FnMut(), Rd: FnMut() -> i32, S: FnMut(), A: FnMut(u32) -> usize, R: FnMut(u32, u32), F: FnMut(usize)>(
        &mut self,
        mut global_register: G,
        mut read_count: Rd,
        mut manager_step: S,
        alloc: A,
        realloc_to: R,
        free: F,
    ) {
        global_register();
        let count = read_count();
        let mut i = 0;
        while i < count {
            manager_step();
            i += 1;
        }
        self.buf.set_size(count as u32, alloc, realloc_to, free);
    }
}
