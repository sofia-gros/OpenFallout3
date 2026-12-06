//! f3blk_005a0000_o2.cpp 対象13関数の下書き。
//! doc コメントは日本語で、根拠は f3_decomp の当該ファイルの本体。

/// 005ad370: status が 0..=4 のときだけ stored_value を変換 callee の結果で置き換える。
pub struct StatusHolder {
    pub status: i8,
    pub stored_value: i32,
}
impl StatusHolder {
    pub fn apply_transform(&mut self, transform: impl Fn(i32) -> i32) {
        match self.status {
            0 | 1 | 2 | 3 | 4 => {
                let original_value = self.stored_value;
                self.stored_value = transform(original_value);
            }
            _ => {}
        }
    }
}

/// 005ad440: type<=4 のとき、id が非0なら lookup 結果を、0なら 0 を pointer に入れる。
pub struct IdResolver {
    pub type_code: u8,
    pub id: u32,
    pub pointer: usize,
}
impl IdResolver {
    pub fn resolve(&mut self, lookup: impl Fn(u32) -> usize) {
        if self.type_code <= 4 {
            self.pointer = if self.id != 0 { lookup(self.id) } else { 0 };
        }
    }
}

/// 005af350: コンストラクタ。value08=second, value0c=first, value10=0.0, flag14=0。
pub struct Af350 {
    pub value08: f32,
    pub value0c: u32,
    pub value10: f32,
    pub flag14: u8,
}
impl Af350 {
    pub fn new(first: u32, second: f32) -> Self {
        Self { value08: second, value0c: first, value10: 0.0, flag14: 0 }
    }
}

/// 005b90b0: 容量不足時に確保/拡張してスロットを1つ追加し、旧 count を返す。
/// 初回確保は vtable seam (alloc_first, 引数4)、拡張は resize seam。
/// 拡張後の容量は capacity>1024 なら +1024、そうでなければ 2 倍。
pub struct GrowOwner {
    pub data_token: u32,
    pub count: u32,
    pub capacity: u32,
}
impl GrowOwner {
    pub fn push_slot(
        &mut self,
        alloc_first: impl Fn(u32) -> u32,
        resize: impl Fn(u32, u32),
    ) -> u32 {
        if self.count == self.capacity {
            if self.capacity == 0 {
                self.data_token = alloc_first(4);
                self.capacity = 4;
            } else {
                let next = if self.capacity > 1024 {
                    self.capacity + 1024
                } else {
                    self.capacity * 2
                };
                resize(next, self.count);
                self.capacity = next;
            }
        }
        self.count += 1;
        self.count - 1
    }
}

/// 005b9270 の三角形: flags の下位3ビットが辺の有効フラグ、adj が隣接頂点番号。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tri {
    pub v: [u16; 3],
    pub adj: [u16; 3],
    pub flags: u32,
}
impl Tri {
    pub fn clear_edge(&mut self, k: usize) {
        self.flags &= !(1 << k);
        self.adj[k] = 0xffff;
    }
    pub fn set_edge(&mut self, k: usize, v: u16) {
        self.flags |= 1 << k;
        self.adj[k] = v;
    }
}

/// 005b9270: 頂点を1つ除去し、全三角形の隣接参照を本体どおりに直す。
/// 頂点配列の除去は min(count-i-1, 1) 要素を末尾側 (data[count-n]) からコピーする本体形。
pub struct VertMesh {
    pub verts: Vec<[f32; 3]>,
    pub vert_count: u32,
    pub tris: Vec<Tri>,
}
impl VertMesh {
    pub fn remove_vertex(&mut self, idx: u16) {
        // verts.RemoveAt(idx)
        let i = idx as usize;
        let n = std::cmp::min(self.vert_count - i as u32 - 1, 1) as usize;
        let src = self.vert_count as usize - n;
        self.verts[i] = self.verts[src];
        self.vert_count -= 1;
        // 三角形走査
        let tri_n = self.tris.len();
        for t in 0..tri_n {
            if self.tris[t].flags & 7 != 0 {
                for k in 0..3 {
                    if self.tris[t].flags & (1 << k) != 0 {
                        if self.tris[t].adj[k] == idx {
                            self.tris[t].clear_edge(k);
                        } else if self.tris[t].adj[k] as u32 == self.vert_count {
                            self.tris[t].set_edge(k, idx);
                        }
                    }
                }
            }
        }
    }
}

/// 005bafb0: まず基底 seam を呼び、有効かつ対象があれば対象へ true で適用する。
pub struct ApplyOwner {
    pub has_target: bool,
}
impl ApplyOwner {
    pub fn apply_setting(
        &self,
        enabled: bool,
        base: impl Fn(bool),
        target_apply: impl Fn(bool),
    ) {
        base(enabled);
        if enabled && self.has_target {
            target_apply(true);
        }
    }
}

/// 要素移動 seam の既定実装 (005bb270 相当: 要素ごとコピー)。
pub fn copy_items<T: Copy>(dst: &mut [T], dst_i: usize, src: &[T], src_i: usize, count: usize) {
    for k in 0..count {
        dst[dst_i + k] = src[src_i + k];
    }
}

/// 005bb620: 要素除去。shrink 条件を満たせば縮小確保してから詰め、そうでなければその場で詰める。
/// 縮小時の第2移動の要素数は本体どおり size-1 (index ではない)。
pub struct ItemArray {
    pub data: Vec<[i32; 2]>,
    pub size: u32,
    pub capacity: u32,
}
impl ItemArray {
    pub fn should_shrink(&self) -> bool {
        if self.capacity > 0x400 {
            if self.size <= self.capacity.wrapping_sub(0x800) {
                return true;
            }
        } else if self.size <= (self.capacity >> 2) {
            return true;
        }
        false
    }
    pub fn shrink_capacity(&self) -> u32 {
        if self.capacity > 0x800 { self.capacity - 0x400 } else { self.capacity >> 1 }
    }
    pub fn remove_at(
        &mut self,
        index: u32,
        shrink: bool,
        allocate: impl Fn(u32) -> Vec<[i32; 2]>,
        deallocate: impl Fn(),
    ) {
        let index = index as usize;
        if shrink && self.should_shrink() {
            let new_capacity = self.shrink_capacity();
            let mut new_data = allocate(new_capacity);
            let old = std::mem::take(&mut self.data);
            copy_items(&mut new_data, 0, &old, 0, index);
            copy_items(
                &mut new_data,
                index,
                &old,
                index + 1,
                (self.size - 1) as usize,
            );
            deallocate();
            self.size -= 1;
            self.data = new_data;
            self.capacity = new_capacity;
        } else {
            let count = (self.size - index as u32 - 1) as usize;
            let old = std::mem::take(&mut self.data);
            let mut data = old.clone();
            copy_items(&mut data, index, &old, index + 1, count);
            self.data = data;
            self.size -= 1;
        }
    }
}

/// 005bb6f0: ポインタ配列の再確保。本体どおり、付け替え分岐では capacity を更新しない。
pub struct PointerArray {
    pub buffer: Option<Vec<usize>>,
    pub size: u32,
    pub capacity: u32,
}
impl PointerArray {
    pub fn resize_buffer(
        &mut self,
        new_capacity: u32,
        preserve_count: u32,
        allocate: impl Fn(u32) -> Vec<usize>,
        reallocate: impl Fn(Vec<usize>, u32) -> Vec<usize>,
        deallocate: impl Fn(),
    ) {
        if self.buffer.is_some() {
            if preserve_count == self.capacity {
                let old = self.buffer.take().unwrap();
                self.buffer = Some(reallocate(old, new_capacity));
            } else {
                let mut new_buffer = allocate(new_capacity);
                let old = self.buffer.take().unwrap();
                copy_items(&mut new_buffer, 0, &old, 0, preserve_count as usize);
                deallocate();
                self.buffer = None;
                self.buffer = Some(new_buffer);
            }
        } else {
            self.buffer = Some(allocate(new_capacity));
            self.capacity = new_capacity;
        }
    }
}

/// 005bb800: 範囲所有者の要求処理。本体内の加算 helper は a2+a3。
/// alloc seam が仮想確保 (V4)、release seam が仮想解放 (V8)。
pub struct RangeOwner {
    pub ptr: u32,
    pub lo: u32,
    pub hi: u32,
}
impl RangeOwner {
    pub fn request(
        &mut self,
        a2: u32,
        a3: u8,
        alloc: impl Fn(u32) -> u32,
        release: impl Fn(u32) -> u32,
    ) -> u32 {
        if a2 == 0 {
            let mut result = self.ptr;
            if result != 0 {
                if a3 != 0 {
                    result = release(self.ptr);
                    self.ptr = 0;
                    self.hi = 0;
                }
                self.lo = 0;
            }
            return result;
        }
        let mut result = self.hi;
        if a2 > result {
            if result == 0 {
                let new_ptr = alloc(a2);
                self.hi = a2;
                self.lo = a2;
                self.ptr = new_ptr;
                return new_ptr;
            }
            result = a2.wrapping_add(self.lo);
            self.hi = a2;
        } else if a2 < self.lo {
            self.lo = a2;
            if a3 != 0 {
                result >>= 2;
                if a2 <= result {
                    result = a2.wrapping_add(a2);
                    self.hi = a2;
                }
            }
            return result;
        }
        self.lo = a2;
        result
    }
}

