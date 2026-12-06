// ---- 0x005b5d80: release pooled buffers and clear array -------------------
pub trait ReleaseSeams {
    fn pool_free(&mut self, item: usize);
    fn global_free(&mut self, item: usize);
    fn heap_free(&mut self, item: usize);
    fn array_clear(&mut self);
}

pub struct BufferOwner {
    pub flag: bool,
    pub a: usize,
    pub b: usize,
    pub c: usize,
    pub d: usize,
    pub e: usize,
    pub f: usize,
    pub array: Vec<usize>,
}

// 0x005b5d80
pub fn release_buffers<S: ReleaseSeams>(owner: &mut BufferOwner, seams: &mut S) {
    if !owner.flag {
        if owner.a != 0 { seams.pool_free(owner.a); }
        if owner.b != 0 { seams.pool_free(owner.b); }
        if owner.c != 0 { seams.pool_free(owner.c); }
        if owner.d != 0 { seams.pool_free(owner.d); }
        if owner.e != 0 { seams.pool_free(owner.e); }
        if owner.f != 0 { seams.global_free(owner.f); }
        owner.a = 0; owner.b = 0; owner.c = 0; owner.d = 0; owner.e = 0; owner.f = 0;
    }
    let n = owner.array.len();
    for i in 0..n {
        let item = owner.array[i];
        if item != 0 { seams.heap_free(item); }
        owner.array[i] = 0;
    }
    seams.array_clear();
}

