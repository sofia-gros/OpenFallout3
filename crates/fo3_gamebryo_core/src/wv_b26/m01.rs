//! Argument-forwarding wrappers, global pair construction, destructor
//! shells, an aligned-allocation factory, a rate limiter and a log
//! forwarding call.

// ---- wrapper: forward three arguments, zero-fill the rest ----

pub struct ForwardWrapper {
    pub id: u64,
}

impl ForwardWrapper {
    pub fn call3(
        &self,
        a: i32,
        b: i32,
        c: i32,
        inner: &mut dyn FnMut(u64, i32, i32, i32, i32, i32, i32) -> i32,
    ) -> i32 {
        inner(self.id, a, b, c, 0, 0, 0)
    }

    pub fn call6(
        &self,
        a: i32,
        b: i32,
        c: i32,
        d: i32,
        e: i32,
        f: i32,
        inner: &mut dyn FnMut(u64, i32, i32, i32, i32, i32, i32) -> i32,
    ) -> i32 {
        inner(self.id, a, b, c, d, e, f)
    }
}

// ---- call a global singleton method at the +0x30 member ----

pub fn call_global_member(owner: u64, call: &mut dyn FnMut(u64)) {
    call(owner + 0x30);
}

// ---- wrapper with an invalid flag: zero result when invalid ----

pub struct ValidatedWrapper {
    pub id: u64,
}

impl ValidatedWrapper {
    pub fn call_validated(
        &self,
        a: i32,
        b: i32,
        inner: &mut dyn FnMut(u64, &mut bool, i32, i32, i32, i32, i32) -> u32,
    ) -> u32 {
        let mut invalid = false;
        let result = inner(self.id, &mut invalid, a, b, 0, 0, 0);
        if invalid {
            0
        } else {
            result
        }
    }
}

// ---- global pair construction: second, first, then second again ----

pub struct GlobalPair {
    pub first: u64,
    pub second: u64,
}

pub fn construct_global_pair(pair: &mut GlobalPair, first_global: u64, second_global_a: u64, second_global_b: u64) {
    pair.second = second_global_a;
    pair.first = first_global;
    pair.second = second_global_b;
}

// ---- two-stage destroy: base part first, then the member ----

pub struct TwoStageOwner {
    pub pad: [u8; 8],
}

impl TwoStageOwner {
    pub fn destroy(&mut self, base: &mut dyn FnMut(), member: &mut dyn FnMut()) {
        base();
        member();
    }
}

// ---- destructor shell: reset the table, run the base, free the member ----

pub struct ShellOwner {
    pub table: u64,
    pub field_04: i32,
    pub member: Option<u64>,
}

impl ShellOwner {
    pub fn destroy(
        &mut self,
        table_token: u64,
        base: &mut dyn FnMut(),
        free: &mut dyn FnMut(u64),
    ) {
        self.table = table_token;
        base();
        if let Some(member) = self.member {
            free(member);
        }
    }
}

// ---- array destructor shell: reset the table, delete the items ----

pub struct ArrayShellOwner {
    pub table: u64,
    pub items: Option<u64>,
}

impl ArrayShellOwner {
    pub fn destroy(&mut self, table_token: u64, delete_items: &mut dyn FnMut(u64)) {
        self.table = table_token;
        if let Some(items) = self.items {
            delete_items(items);
        }
    }
}

// ---- aligned allocation factory (16-byte alignment, pad byte stored) ----

pub fn create_aligned(
    a1: i32,
    a2: i32,
    allocate: &mut dyn FnMut(u32) -> u64,
    store_byte: &mut dyn FnMut(u64, u8),
    construct: &mut dyn FnMut(u64, i32, i32) -> u64,
) -> u64 {
    let raw = allocate(0x60);
    let pad = (0x10u32 - ((raw & 0xf) as u32)) as u8;
    let aligned = raw + pad as u64;
    store_byte(aligned - 1, pad);
    construct(aligned, a1, a2)
}

// ---- rate limiter over a stored deadline ----

pub struct RateLimiter {
    pub fields: [i32; 6],
    pub deadline: u32,
    pub deadline_flag: bool,
}

impl RateLimiter {
    pub fn try_pass(&mut self, delay: u32, clock: &mut dyn FnMut() -> u32) -> bool {
        let now = clock();
        let mut deadline = self.deadline;
        if deadline > 0x8000_0000 {
            deadline = 0x8000_0000;
        }
        if now > deadline {
            self.deadline = now + delay;
            return true;
        }
        false
    }
}

// ---- log forwarding with reordered arguments ----

pub fn forward_log(
    param1: &str,
    _param2: i32,
    param3: &str,
    param4: &str,
    param5: i32,
    format_token: u64,
    log: &mut dyn FnMut(i32, u64, &str, i32, &str, &str),
) {
    log(1, format_token, param4, param5, param1, param3);
}

// ---- deleting destructor: base first, conditional heap destroy ----

pub struct DeletingOwner {
    pub field_00: i32,
    pub size: u16,
}

impl DeletingOwner {
    pub fn destroy(
        &mut self,
        id: u64,
        flags: u32,
        base: &mut dyn FnMut(),
        heap_destroy: &mut dyn FnMut(u64, u16, u32),
    ) -> u64 {
        base();
        if flags & 1 != 0 {
            heap_destroy(id, self.size, 0x1a);
        }
        id
    }
}

// ---- deleting destructor for an owner with an embedded part ----

pub struct PartOwner {
    pub fields: [i32; 5],
    pub part_table: u64,
}

impl PartOwner {
    pub fn destroy(
        &mut self,
        id: u64,
        present: bool,
        flags: u32,
        table_token: u64,
        base: &mut dyn FnMut(),
        free: &mut dyn FnMut(u64),
    ) -> u64 {
        if present {
            self.part_table = table_token;
        }
        base();
        if flags & 1 != 0 {
            free(id);
        }
        id
    }
}

// ---- guarded cleanup: set the table, release the reference, destroy ----

pub struct GuardedOwner {
    pub table: u64,
    pub reference: Option<u64>,
}

impl GuardedOwner {
    pub fn cleanup(
        &mut self,
        table_token: u64,
        release: &mut dyn FnMut(u64),
        destroy: &mut dyn FnMut(),
    ) {
        self.table = table_token;
        if let Some(reference) = self.reference.take() {
            release(reference);
        }
        destroy();
    }
}
