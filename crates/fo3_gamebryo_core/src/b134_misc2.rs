//! B134 バンドルの小物ヘルパー続き（ポインタ配列・SetAt・積分）。

use crate::b134_geo::Point3;

/// スマートポインタ風の要素配列（00ab8130 / 00ab8300 の対象形）。
pub struct PtrArray<T: Copy + PartialEq + Default> {
    pub base: Vec<T>,
    pub size: u16,
    pub max_size: u16,
    pub effective_size: u16,
}

impl<T: Copy + PartialEq + Default> PtrArray<T> {
    pub fn new(base: Vec<T>, size: u16, max_size: u16, effective_size: u16) -> Self {
        PtrArray { base, size, max_size, effective_size }
    }

    /// 00ab8130: サイズ変更。縮小時は切り捨て範囲の非空要素を数えて実効サイズを減らす。
    pub fn resize(&mut self, new_max: u32) {
        if new_max == self.max_size as u32 {
            return;
        }
        if new_max < self.size as u32 {
            let mut i = new_max as u16;
            while i < self.size {
                if self.base[i as usize] != T::default() {
                    self.base[i as usize] = T::default();
                    self.effective_size -= 1;
                }
                i += 1;
            }
            self.size = new_max as u16;
        }
        let saved = std::mem::take(&mut self.base);
        self.max_size = new_max as u16;
        if new_max > 0 {
            let mut next = vec![T::default(); new_max as usize];
            for i in 0..self.size as usize {
                next[i] = saved[i];
            }
            self.base = next;
        } else {
            self.base = Vec::new();
        }
    }

    /// 00ab8300: 空要素を詰めて実効サイズへ縮める。
    pub fn compact(&mut self) {
        if self.effective_size == self.size {
            return;
        }
        if self.effective_size != 0 {
            let mut j = 0usize;
            for i in 0..self.size as usize {
                if self.base[i] != T::default() {
                    if self.base[j] != self.base[i] {
                        self.base[j] = self.base[i];
                    }
                    j += 1;
                }
            }
        }
        let saved = std::mem::take(&mut self.base);
        self.max_size = self.effective_size;
        self.size = self.effective_size;
        if self.max_size > 0 {
            let mut next = vec![T::default(); self.max_size as usize];
            for i in 0..self.size as usize {
                next[i] = saved[i];
            }
            self.base = next;
        } else {
            self.base = Vec::new();
        }
    }
}

/// 空要素センチネル付き SetAt 配列（00abd420 / 00ab0270 の共通形、センチネルは 0 相当）。
pub struct SetAtArray<T: Copy + PartialEq + Default> {
    pub base: Vec<T>,
    pub size: u16,
    pub used: u16,
}

impl<T: Copy + PartialEq + Default> SetAtArray<T> {
    pub fn new(base: Vec<T>, size: u16, used: u16) -> Self {
        SetAtArray { base, size, used }
    }

    /// 添字が範囲外なら size を広げ、空⇔非空の遷移で used を増減させてから格納する。
    pub fn set_at(&mut self, index: usize, elem: T) {
        let empty = T::default();
        if index >= self.size as usize {
            self.size = (index + 1) as u16;
            if self.base.len() < self.size as usize {
                self.base.resize(self.size as usize, empty);
            }
            if elem != empty {
                self.used += 1;
            }
        } else if elem != empty {
            if self.base[index] == empty {
                self.used += 1;
            }
        } else if self.base[index] != empty {
            self.used -= 1;
        }
        self.base[index] = elem;
    }
}

/// 00ab8ab0: 末尾追加。容量不足なら成長シーム経由で広げてから格納し、添字を返す。
pub fn append_with_grow<T: Copy>(
    size: usize,
    capacity: usize,
    growth: usize,
    value: T,
    resize: &mut dyn FnMut(usize),
    set_at: &mut dyn FnMut(usize, T),
) -> usize {
    let index = size;
    if index >= capacity {
        resize(index + growth);
    }
    set_at(index, value);
    index
}

/// 00ab8f60 の積分対象データ。
pub struct IntegrateData {
    pub a: Vec<IntegratePair>,
    pub b: Vec<Point3>,
}

#[derive(Clone, Copy, Default)]
pub struct IntegratePair {
    pub v: Point3,
}

/// 00ab8f60: a.v += v、b -= v * s の順序を保持する。
pub struct Integrator {
    pub v: Point3,
    pub s: f32,
}

impl Integrator {
    pub fn step(&self, d: &mut IntegrateData, i: usize) {
        let pa = &mut d.a[i].v;
        pa.x = self.v.x + pa.x;
        pa.y = self.v.y + pa.y;
        pa.z = self.v.z + pa.z;
        let s2 = self.s;
        let t = Point3 { x: self.v.x * s2, y: self.v.y * s2, z: self.v.z * s2 };
        let pb = &mut d.b[i];
        pb.x -= t.x;
        pb.y -= t.y;
        pb.z -= t.z;
    }
}
