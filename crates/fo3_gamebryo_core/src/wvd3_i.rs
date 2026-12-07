// WV-D3 bundle A continued: collector variant, hash-map set, map
// clear and bound-object constructor (0x0056cxxx-0x0056dxxx).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const RAW_ALLOC: u32 = 0x0089_e810;
/// Collector member initialisation (variant).
pub const COLLECTOR_INIT_VARIANT: u32 = 0x0056_c6e0;
/// Named seams used by this module.
pub const SEAM_SET_VALUE: u32 = 0xFFFF_0060;
pub const SEAM_MAP_REMOVE_ALL: u32 = 0xFFFF_0061;
pub const SEAM_MEMSET: u32 = 0xFFFF_0011;

/// 0x0056c880 - collector constructor (variant): same member state
/// as 0x0056a0f0 (early-out float maximum at +0x00, array data word
/// at +0x04 holding the self-storage offset +0x10, size 0 at +0x08,
/// capacity/flags 0x80000008 at +0x0c), then the member
/// initialisation 0x0056c6e0 runs with (a, b).
pub fn und_56c880(seam: Seam, obj: &mut Obj, a: f32, b: i64) {
    obj.set_f32(0x00, f32::MAX);
    obj.set_word(0x04, 0x10);
    obj.set_word(0x08, 0);
    obj.set_word(0x0c, 0x8000_0008);
    seam_call(seam, COLLECTOR_INIT_VARIANT, obj, &[a.to_bits() as i64, b]);
}

/// 0x0056ca80 - hash map set-value: compute the bucket index through
/// the Hash virtual (byte offset 0x04) and walk that bucket's chain
/// (buckets are words of the bucket block; items have next at +0x00,
/// key at +0x04, value unsigned short at +0x08): when the keys-equal
/// virtual (byte offset 0x08) matches an item's key, store the value
/// into it and return. Otherwise create an item through the NewItem
/// virtual (byte offset 0x10), set its value (named seam), link it at
/// the bucket head and increment the map count (at map +0x0c).
pub fn und_56ca80(
    seam: Seam,
    map: &mut Obj,
    buckets: &mut Obj,
    items: &mut [Obj],
    key: i64,
    value: u16,
) {
    let idx = vdispatch(seam, map, 0x04, &[key]) as u32;
    let mut item_id = buckets.word(idx as usize * 4) as i64;
    while item_id != 0 {
        let item = &items[(item_id - 1) as usize];
        let item_key = item.word(0x04) as i64;
        let next = item.word(0x00) as i64;
        let eq = vdispatch(seam, map, 0x08, &[key, item_key]);
        if eq != 0 {
            items[(item_id - 1) as usize].set_u16(0x08, value);
            return;
        }
        item_id = next;
    }
    let new_id = vdispatch(seam, map, 0x10, &[]);
    seam_call(seam, SEAM_SET_VALUE, &mut items[(new_id - 1) as usize], &[key, value as i64]);
    let head = buckets.word(idx as usize * 4);
    items[(new_id - 1) as usize].set_word(0x00, head);
    buckets.set_word(idx as usize * 4, new_id as u32);
    let c = map.word(0x0c) + 1;
    map.set_word(0x0c, c);
}

/// Release one shader pointer slot for 0x0056cc80: decrement the
/// shader's reference count (at +0x04) and dispatch its slot-1
/// (byte offset 0x04) when it reaches zero.
fn release_shader(seam: Seam, shader: &mut Obj) {
    let refs = (shader.word(0x04) as i32).wrapping_sub(1);
    shader.set_word(0x04, refs as u32);
    if refs == 0 {
        vdispatch(seam, shader, 0x04, &[]);
    }
}

/// 0x0056cc80 - clear: store 0 at +0x20; assign null to each of the
/// six smart pointers at +0x08..+0x20 (releasing each old shader as
/// above; the slot word is zeroed before the release runs, matching
/// the assignment order of clearing the member after the old value
/// was taken); then RemoveAll on the map member at +0x24 (named
/// seam).
pub fn und_56cc80(seam: Seam, obj: &mut Obj, shaders: &mut [Obj], map: &mut Obj) {
    obj.set_word(0x20, 0);
    for i in 0..6usize {
        let off = 0x08 + i * 4;
        let old = obj.word(off);
        if old != 0 {
            obj.set_word(off, 0);
            release_shader(seam, &mut shaders[(old - 1) as usize]);
        }
    }
    seam_call(seam, SEAM_MAP_REMOVE_ALL, map, &[]);
}

/// 0x0056d7f0 - bound-object constructor: the base construction sets
/// the reference count (at +0x04) to 0 and increments the global
/// object counter (premise globals block). Member order: the word at
/// +0x20 starts 0; the bodies map (at +0x24) is built with hash size
/// 37 - its vtable word at +0x24 (premise), size 37 at +0x28, bucket
/// table allocated (37 words through 0x0089e810) at +0x2c, zeroed
/// through the memset seam, count 0 at +0x30; the floats at
/// +0x34/+0x38/+0x3c/+0x40 take x, y, z, w. The body then stores 0
/// into the six bound pointers at +0x08..+0x20 (freshly null, so no
/// releases).
pub fn und_56d7f0(
    seam: Seam,
    obj: &mut Obj,
    globals: &mut Obj,
    map_vtable: u32,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
) {
    obj.set_word(0x04, 0);
    let g = globals.word(0x00) + 1;
    globals.set_word(0x00, g);
    obj.set_word(0x20, 0);
    obj.set_word(0x24, map_vtable);
    obj.set_word(0x28, 37);
    let table = seam_call(seam, RAW_ALLOC, obj, &[37 * 4]);
    seam_call(seam, SEAM_MEMSET, obj, &[table, 0, 37 * 4]);
    obj.set_word(0x2c, table as u32);
    obj.set_word(0x30, 0);
    obj.set_f32(0x34, x);
    obj.set_f32(0x38, y);
    obj.set_f32(0x3c, z);
    obj.set_f32(0x40, w);
    for i in 0..6usize {
        obj.set_word(0x08 + i * 4, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_set_existing_and_new() {
        let mut seam = |c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            if c == 0 {
                // vdispatch targets resolve to 0 without a layout; the
                // seam distinguishes by argument count instead
                let _ = a;
                0
            } else {
                0
            }
        };
        // Use a layout-free seam that answers Hash=0, IsKeysEqual by
        // comparing args, NewItem=2.
        let mut seam2 = |_c: u32, _o: &mut Obj, a: &[i64]| -> i64 {
            match a.len() {
                1 => 0,                    // Hash -> bucket 0
                2 => (a[0] == a[1]) as i64, // IsKeysEqual
                _ => 2,                    // NewItem -> id 2
            }
        };
        let _ = &mut seam;
        let mut map = Obj::new(None);
        let mut buckets = Obj::new(None);
        let mut items = vec![Obj::new(None), Obj::new(None)];
        items[0].set_word(0x04, 5);
        buckets.set_word(0x00, 1);
        und_56ca80(&mut seam2, &mut map, &mut buckets, &mut items, 5, 0x1234);
        assert_eq!(items[0].u16_at(0x08), 0x1234);
        und_56ca80(&mut seam2, &mut map, &mut buckets, &mut items, 7, 0x99);
        assert_eq!(buckets.word(0x00), 2);
        assert_eq!(items[1].word(0x00), 1);
        assert_eq!(map.word(0x0c), 1);
    }
}
