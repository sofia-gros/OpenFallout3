//! memcpy 系 callee を使う要素移動関数群。
//! 本体トレース共通形: count>0 のときだけ、dest<source なら前方向に要素ごとコピー、
//! dest>source なら後方向に要素ごとコピー、dest==source なら何もしない。

/// 要素型 T に対する本体共通の移動処理。コピー順序が副作用として観測できる形で再現する。
///
/// # Safety
/// dest/source は count 要素分だけ読み書き可能でなければならない (原典の前提と同じ)。
pub unsafe fn move_elements<T: Copy>(dest: *mut T, source: *const T, count: usize) {
    if count > 0 {
        if dest < source as *mut T {
            for i in 0..count {
                unsafe {
                    std::ptr::copy_nonoverlapping(source.add(i), dest.add(i), 1);
                }
            }
        } else if dest > source as *mut T {
            let mut i = count as isize - 1;
            while i >= 0 {
                unsafe {
                    std::ptr::copy_nonoverlapping(source.offset(i), dest.offset(i), 1);
                }
                i -= 1;
            }
        }
    }
}

/// 16 バイト要素の移動 (005b8560)。
///
/// # Safety
/// move_elements と同じ前提。
pub unsafe fn move_element_16(dest: *mut [u32; 4], source: *const [u32; 4], count: usize) {
    unsafe { move_elements(dest, source, count) }
}

/// 48 バイト要素の移動 (005eaae0)。
///
/// # Safety
/// move_elements と同じ前提。
pub unsafe fn move_value_48(dest: *mut [u32; 12], source: *const [u32; 12], count: usize) {
    unsafe { move_elements(dest, source, count) }
}

/// 40 バイト要素の移動 (005eab60)。
///
/// # Safety
/// move_elements と同じ前提。
pub unsafe fn move_entry_40(dest: *mut [u32; 10], source: *const [u32; 10], count: usize) {
    unsafe { move_elements(dest, source, count) }
}

/// 24 バイト要素の移動 (005eabd0)。
///
/// # Safety
/// move_elements と同じ前提。
pub unsafe fn move_entry_24(dest: *mut [u32; 6], source: *const [u32; 6], count: usize) {
    unsafe { move_elements(dest, source, count) }
}

/// 1 バイト要素の移動 (005eac40)。
///
/// # Safety
/// move_elements と同じ前提。
pub unsafe fn move_bytes(dest: *mut u8, source: *const u8, count: usize) {
    unsafe { move_elements(dest, source, count) }
}

/// 84 バイト (0x54) 要素の移動 (005f13e0)。
///
/// # Safety
/// move_elements と同じ前提。
pub unsafe fn move_record_84(dest: *mut [u32; 21], source: *const [u32; 21], count: usize) {
    unsafe { move_elements(dest, source, count) }
}
