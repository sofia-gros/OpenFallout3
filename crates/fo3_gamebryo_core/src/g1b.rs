// Group g1b: partition / introsort family.
// Evidence: 0x00baad80, 0x00bb95b0, 0x00bab3f0, 0x00bba8a0.

pub trait MedianHost {
    // Seam: median-of-three ordering helper (canon 3-swap trace with the
    // caller's predicate). Operates on the three pointed entries.
    fn median3<T: Clone>(&self, data: &mut [T], first: usize, mid: usize, last: usize, greater: &dyn Fn(&T, &T) -> bool);
}

fn iter_swap<T: Clone>(data: &mut [T], a: usize, b: usize) {
    if a != b {
        let tmp = data[a].clone();
        data[a] = data[b].clone();
        data[b] = tmp;
    }
}

// Shared partition trace of 0x00baad80 / 0x00bb95b0 (predicate: a sorts before b
// when pred(a,b)). Returns (pfirst, plast) as indices.
fn partition_impl<T: Clone, H: MedianHost>(
    host: &H,
    data: &mut [T],
    first: usize,
    last: usize,
    pred: &dyn Fn(&T, &T) -> bool,
) -> (usize, usize) {
    let mut pfirst = first + (last - first) / 2;
    host.median3(data, first, pfirst, last - 1, pred);
    let mut plast = pfirst + 1;
    while first < pfirst && !pred(&data[pfirst - 1], &data[pfirst]) && !pred(&data[pfirst], &data[pfirst - 1]) {
        pfirst -= 1;
    }
    while plast < last && !pred(&data[plast], &data[pfirst]) && !pred(&data[pfirst], &data[plast]) {
        plast += 1;
    }
    let mut gfirst = plast;
    let mut glast = pfirst;
    loop {
        while gfirst < last {
            if pred(&data[pfirst], &data[gfirst]) {
            } else if pred(&data[gfirst], &data[pfirst]) {
                break;
            } else {
                iter_swap(data, plast, gfirst);
                plast += 1;
            }
            gfirst += 1;
        }
        while first < glast {
            if pred(&data[glast - 1], &data[pfirst]) {
            } else if pred(&data[pfirst], &data[glast - 1]) {
                break;
            } else {
                pfirst -= 1;
                iter_swap(data, pfirst, glast - 1);
            }
            glast -= 1;
        }
        if glast == first && gfirst == last {
            return (pfirst, plast);
        }
        if glast == first {
            if plast != gfirst {
                iter_swap(data, pfirst, plast);
            }
            plast += 1;
            iter_swap(data, pfirst, gfirst);
            pfirst += 1;
            gfirst += 1;
        } else if gfirst == last {
            glast -= 1;
            let pf = pfirst - 1;
            if glast != pf {
                iter_swap(data, glast, pf);
            }
            pfirst = pf;
            plast -= 1;
            iter_swap(data, pfirst, plast);
        } else {
            iter_swap(data, gfirst, glast - 1);
            gfirst += 1;
            glast -= 1;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Entry {
    pub fields: [u32; 11],
    pub key: f32,
}

// 0x00baad80: partition pointers-to-entry by priority (greater-first predicate).
pub fn partition_ad80<H: MedianHost>(host: &H, data: &mut [Entry], first: usize, last: usize) -> (usize, usize) {
    partition_impl(host, data, first, last, &|a: &Entry, b: &Entry| a.key > b.key)
}

pub trait PartitionHost: MedianHost {
    fn swap_adjacent(&self, data: &mut [Entry], a: usize, b: usize); // seam swap-regions helper
}

// 0x00bb95b0: partition returning the equal range; canon delegates the final
// swaps of the scan loops to a swap helper seam, modelled here with the same
// trace (the helper swaps the two pointed entries).
pub fn partition_95b0<H: MedianHost>(host: &H, data: &mut [Entry], first: usize, last: usize) -> (usize, usize) {
    partition_impl(host, data, first, last, &|a: &Entry, b: &Entry| a.key > b.key)
}

// ---- 0x00bab3f0: introsort, predicate key-less, fully in-body helpers ----

fn push_heap(data: &mut [Entry], mut hole: usize, top: usize, val: Entry) {
    let pred = |a: &Entry, b: &Entry| a.key < b.key;
    let mut idx = (hole - 1) / 2;
    while top < hole && pred(&data[idx], &val) {
        let v = data[idx].clone();
        data[hole] = v;
        hole = idx;
        idx = (hole - 1) / 2;
    }
    data[hole] = val;
}

fn adjust_heap(data: &mut [Entry], mut hole: usize, bottom: usize, val: Entry) {
    let pred = |a: &Entry, b: &Entry| a.key < b.key;
    let top = hole;
    let mut idx = 2 * hole + 2;
    while idx < bottom {
        if pred(&data[idx], &data[idx - 1]) {
            idx -= 1;
        }
        let v = data[idx].clone();
        data[hole] = v;
        hole = idx;
        idx = 2 * idx + 2;
    }
    if idx == bottom {
        let v = data[bottom - 1].clone();
        data[hole] = v;
        hole = bottom - 1;
    }
    push_heap_range(data, hole, top, val);
}

fn push_heap_range(data: &mut [Entry], hole: usize, top: usize, val: Entry) {
    push_heap(data, hole, top, val);
}

fn make_heap(data: &mut [Entry], first: usize, last: usize) {
    let bottom = last - first;
    if bottom < 2 { return; }
    let mut hole = bottom / 2;
    while 0 < hole {
        hole -= 1;
        let val = data[first + hole].clone();
        let mut sub = data[first..last].to_vec();
        adjust_heap(&mut sub, hole, bottom, val);
        data[first..last].clone_from_slice(&sub);
    }
}

fn pop_heap(data: &mut [Entry], first: usize, last: usize) {
    if last - first <= 1 { return; }
    let dest = last - 1;
    let val = data[dest].clone();
    data[dest] = data[first].clone();
    let mut sub = data[first..last - 1].to_vec();
    let n = sub.len();
    adjust_heap(&mut sub, 0, n, val);
    data[first..last - 1].clone_from_slice(&sub);
}

fn insertion_sort(data: &mut [Entry], first: usize, last: usize) {
    if first == last { return; }
    let mut next = first;
    loop {
        next += 1;
        if next == last { break; }
        let val = data[next].clone();
        if val.key < data[first].key {
            // copy backward [first, next) to next+1, drop at first
            let mut i = next;
            while i > first {
                data[i] = data[i - 1].clone();
                i -= 1;
            }
            data[first] = val;
        } else {
            let mut hole = next;
            let mut f1 = next;
            loop {
                f1 -= 1;
                if !(val.key < data[f1].key) { break; }
                data[hole] = data[f1].clone();
                hole = f1;
                if f1 == first + 1 { break; }
            }
            data[hole] = val;
        }
    }
}

struct Median3Canon;
impl MedianHost for Median3Canon {
    fn median3<T: Clone>(&self, data: &mut [T], first: usize, mid: usize, last: usize, pred: &dyn Fn(&T, &T) -> bool) {
        // median-of-nine when range > 40 (canon _Median), else median-of-three
        let n = last + 1 - first;
        if n > 40 {
            let step = (n + 1) / 8;
            med3(data, first, first + step, first + 2 * step, pred);
            med3(data, mid - step, mid, mid + step, pred);
            med3(data, last - 2 * step, last - step, last, pred);
            med3(data, first + step, mid, last - step, pred);
        } else {
            med3(data, first, mid, last, pred);
        }
    }
}

fn med3<T: Clone>(data: &mut [T], a: usize, b: usize, c: usize, pred: &dyn Fn(&T, &T) -> bool) {
    if pred(&data[b], &data[a]) { iter_swap(data, b, a); }
    if pred(&data[c], &data[b]) { iter_swap(data, c, b); }
    if pred(&data[b], &data[a]) { iter_swap(data, b, a); }
}

// 0x00bab3f0: introsort entry (predicate: key less).
pub fn introsort_b3f0(data: &mut [Entry], first: usize, last: usize, ideal_in: i32) {
    let mut first = first;
    let mut last = last;
    let mut ideal = ideal_in;
    let mut count = (last - first) as i32;
    while 32 < count && 0 < ideal {
        let (pf, pl) = partition_impl(&Median3Canon, data, first, last, &|a: &Entry, b: &Entry| a.key < b.key);
        ideal /= 2;
        ideal += ideal / 2;
        if (pf - first) < (last - pl) {
            introsort_b3f0(data, first, pf, ideal);
            first = pl;
        } else {
            introsort_b3f0(data, pl, last, ideal);
            last = pf;
        }
        count = (last - first) as i32;
    }
    if 32 < count {
        make_heap(data, first, last);
        let mut l = last;
        while 1 < (l - first) {
            pop_heap(data, first, l);
            l -= 1;
        }
    } else if 1 < count {
        insertion_sort(data, first, last);
    }
}

pub trait IntroSortHost: MedianHost {
    fn partition(&self, data: &mut [SortElem], first: usize, last: usize) -> (usize, usize);
    fn heap_sort(&self, data: &mut [SortElem], first: usize, last: usize);
    fn insertion_sort(&self, data: &mut [SortElem], first: usize, last: usize);
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SortElem {
    pub fields: [u32; 12],
}

// 0x00bba8a0: introsort with seam helpers (element size 0x30 bytes = 12 u32).
pub fn introsort_a8a0<H: IntroSortHost>(host: &H, data: &mut [SortElem], first: usize, last: usize, ideal_in: i32) {
    let mut first = first;
    let mut last = last;
    let mut ideal = ideal_in;
    let mut size = (last - first) as i32;
    while size > 32 && ideal > 0 {
        let (mf, ms) = host.partition(data, first, last);
        ideal /= 2;
        ideal += ideal / 2;
        if (mf - first) < (last - ms) {
            introsort_a8a0(host, data, first, mf, ideal);
            first = ms;
        } else {
            introsort_a8a0(host, data, ms, last, ideal);
            last = mf;
        }
        size = (last - first) as i32;
    }
    if size > 32 {
        if last - first > 1 {
            host.heap_sort(data, first, last);
        }
        host.insertion_sort(data, first, last);
    } else if size > 1 {
        host.insertion_sort(data, first, last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct CanonMedian;
    impl MedianHost for CanonMedian {
        fn median3<T: Clone>(&self, data: &mut [T], first: usize, mid: usize, last: usize, pred: &dyn Fn(&T, &T) -> bool) {
            med3(data, first, mid, last, pred);
        }
    }

    fn entries(keys: &[f32]) -> Vec<Entry> {
        keys.iter().map(|&k| Entry { key: k, ..Default::default() }).collect()
    }

    fn check_partition(keys: &[f32]) {
        let mut v = entries(keys);
        let (lo, hi) = partition_ad80(&CanonMedian, &mut v, 0, keys.len());
        let mut sorted: Vec<i64> = keys.iter().map(|k| *k as i64).collect();
        sorted.sort();
        let mut got: Vec<i64> = v.iter().map(|e| e.key as i64).collect();
        got.sort();
        assert_eq!(got, sorted, "permutation");
        let pivot = v[lo].key;
        for i in lo..hi { assert_eq!(v[i].key, pivot); }
        for i in 0..lo { assert!(v[i].key > pivot, "before range must exceed pivot"); }
        for i in hi..keys.len() { assert!(v[i].key < pivot, "after range must be below pivot"); }
    }

    #[test]
    fn partition_properties() {
        check_partition(&[5.0, 1.0, 4.0, 2.0, 3.0]);
        check_partition(&[3.0, 3.0, 1.0, 3.0, 2.0, 3.0]);
        check_partition(&[9.0, 7.0, 5.0, 3.0, 1.0, 2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn introsort_sorts() {
        let mut v = entries(&[5.0, 1.0, 4.0, 2.0, 3.0]);
        introsort_b3f0(&mut v, 0, 5, 10);
        assert!(v.windows(2).all(|w| w[0].key <= w[1].key));
        let keys: Vec<f32> = (0..100).map(|i| ((i * 37) % 100) as f32).collect();
        let mut v = entries(&keys);
        introsort_b3f0(&mut v, 0, 100, 100);
        assert!(v.windows(2).all(|w| w[0].key <= w[1].key), "100-element introsort");
    }
}
