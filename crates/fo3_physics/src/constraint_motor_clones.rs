//! 制約モーターの複製本体群: 位置モーター、ばねダンパーモーター、
//! 速度モーターの 3 つの複製関数。
//!
//! 3 本とも同型で、順序は完全に一致する: (1) スレッド局所ヒープを
//! 取得する、(2) 型ごとのサイズでブロックを確保する (第 2 引数は
//! 常に 0x2c)、(3) 基底テーブル語を +0 に書く、(4) サイズを u16 で
//! +4 に、1 を u16 で +6 に書く、(5) 元オブジェクト +8 のバイトを
//! 読む、(6) 第 2 テーブル語を +0 に書く、(7) そのバイトを +8 に
//! 書く、(8) f32 フィールドをオフセット昇順にコピーする (最終
//! テーブル語の書き込みは +0x10 の読み込みと格納の間に挟まる)、
//! (9) ブロックを返す。型で違うのはサイズ、コピーするフィールド
//! の集合、最終テーブル語だけである。
//!
//! ヒープ取得と確保はシーム (名前つきフック) として外に出す。
//! テーブル語とフィールドのコピーは本体の中核計算としてここに置く。

/// 基底テーブル語 (3 型共通、最初に +0 へ書く)。
pub const MOTOR_BASE_TABLE_WORD: usize = 0xe7c16c;
/// 第 2 テーブル語 (3 型共通、バイトコピーの直前に +0 へ書く)。
pub const MOTOR_SECOND_TABLE_WORD: usize = 0xe7c180;
/// 位置モーターの最終テーブル語。
pub const POSITION_MOTOR_TABLE_WORD: usize = 0xe7c198;
/// ばねダンパーモーターの最終テーブル語。
pub const SPRING_DAMPER_MOTOR_TABLE_WORD: usize = 0xe84834;
/// 速度モーターの最終テーブル語。
pub const VELOCITY_MOTOR_TABLE_WORD: usize = 0xe7cf30;

/// 確保時に常に渡される第 2 引数。
pub const MOTOR_ALLOC_KIND: u32 = 0x2c;
/// 位置モーターのサイズフィールド。
pub const POSITION_MOTOR_SIZE: u32 = 0x24;
/// ばねダンパーモーターのサイズフィールド。
pub const SPRING_DAMPER_MOTOR_SIZE: u32 = 0x1c;
/// 速度モーターのサイズフィールド。
pub const VELOCITY_MOTOR_SIZE: u32 = 0x20;

/// 複製本体が使うヒープ側シーム。
pub struct ConstraintMotorCloneHooks {
    /// スレッド局所スロットから現在のヒープを取り出す。
    pub thread_heap: fn() -> *mut u8,
    /// ヒープからブロックを確保する: (ヒープ, サイズ, 種別)。
    pub heap_alloc: fn(*mut u8, u32, u32) -> *mut u8,
}

/// 3 型共通の前半: 確保し、基底テーブル語・サイズ・個数 1・
/// 第 2 テーブル語・+8 バイトまでを元の順序で書く。
unsafe fn clone_motor_prefix(
    source: *const u8,
    size: u32,
    hooks: &ConstraintMotorCloneHooks,
) -> *mut u8 {
    let heap = (hooks.thread_heap)();
    let block = (hooks.heap_alloc)(heap, size, MOTOR_ALLOC_KIND);
    (block as *mut u32).write_unaligned(MOTOR_BASE_TABLE_WORD as u32);
    (block.add(4) as *mut u16).write_unaligned(size as u16);
    (block.add(6) as *mut u16).write_unaligned(1);
    let flag_byte = source.add(8).read_unaligned();
    (block as *mut u32).write_unaligned(MOTOR_SECOND_TABLE_WORD as u32);
    block.add(8).write_unaligned(flag_byte);
    block
}

/// f32 フィールド 1 個を元から複製先の同じオフセットへコピーする。
unsafe fn copy_motor_field(source: *const u8, block: *mut u8, offset: usize) {
    let value = (source.add(offset) as *const f32).read_unaligned();
    (block.add(offset) as *mut f32).write_unaligned(value);
}

/// 位置モーターの複製: サイズ 0x24、f32 は +0x0c から +0x20 まで
/// 4 バイト刻みで 6 個。最終テーブル語は +0x10 の読み込み後に書く。
pub unsafe fn clone_position_constraint_motor(
    source: *const u8,
    hooks: &ConstraintMotorCloneHooks,
) -> *mut u8 {
    let block = clone_motor_prefix(source, POSITION_MOTOR_SIZE, hooks);
    copy_motor_field(source, block, 0x0c);
    let field_0x10 = (source.add(0x10) as *const f32).read_unaligned();
    (block as *mut u32).write_unaligned(POSITION_MOTOR_TABLE_WORD as u32);
    (block.add(0x10) as *mut f32).write_unaligned(field_0x10);
    copy_motor_field(source, block, 0x14);
    copy_motor_field(source, block, 0x18);
    copy_motor_field(source, block, 0x1c);
    copy_motor_field(source, block, 0x20);
    block
}

/// ばねダンパーモーターの複製: サイズ 0x1c、f32 は +0x0c から
/// +0x18 まで 4 個。最終テーブル語は +0x10 の読み込み後に書く。
pub unsafe fn clone_spring_damper_constraint_motor(
    source: *const u8,
    hooks: &ConstraintMotorCloneHooks,
) -> *mut u8 {
    let block = clone_motor_prefix(source, SPRING_DAMPER_MOTOR_SIZE, hooks);
    copy_motor_field(source, block, 0x0c);
    let field_0x10 = (source.add(0x10) as *const f32).read_unaligned();
    (block as *mut u32).write_unaligned(SPRING_DAMPER_MOTOR_TABLE_WORD as u32);
    (block.add(0x10) as *mut f32).write_unaligned(field_0x10);
    copy_motor_field(source, block, 0x14);
    copy_motor_field(source, block, 0x18);
    block
}

/// 速度モーターの複製: サイズ 0x20、f32 は +0x0c から +0x18 まで
/// 4 個に加え、+0x1c のバイトを 1 個コピーする。最終テーブル語は
/// +0x10 の読み込み後に書く。
pub unsafe fn clone_velocity_constraint_motor(
    source: *const u8,
    hooks: &ConstraintMotorCloneHooks,
) -> *mut u8 {
    let block = clone_motor_prefix(source, VELOCITY_MOTOR_SIZE, hooks);
    copy_motor_field(source, block, 0x0c);
    let field_0x10 = (source.add(0x10) as *const f32).read_unaligned();
    (block as *mut u32).write_unaligned(VELOCITY_MOTOR_TABLE_WORD as u32);
    (block.add(0x10) as *mut f32).write_unaligned(field_0x10);
    copy_motor_field(source, block, 0x14);
    copy_motor_field(source, block, 0x18);
    let tail_byte = source.add(0x1c).read_unaligned();
    block.add(0x1c).write_unaligned(tail_byte);
    block
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static BLOCK: RefCell<Vec<u8>> = RefCell::new(vec![0u8; 64]);
        static ALLOC_ARGS: RefCell<Vec<(u32, u32)>> = const { RefCell::new(Vec::new()) };
    }

    fn fake_heap() -> *mut u8 {
        BLOCK.with(|b| b.borrow_mut().as_mut_ptr())
    }

    fn fake_alloc(_heap: *mut u8, size: u32, kind: u32) -> *mut u8 {
        ALLOC_ARGS.with(|a| a.borrow_mut().push((size, kind)));
        fake_heap()
    }

    fn hooks() -> ConstraintMotorCloneHooks {
        ConstraintMotorCloneHooks { thread_heap: fake_heap, heap_alloc: fake_alloc }
    }

    fn read_u32(block: *const u8, offset: usize) -> u32 {
        unsafe { (block.add(offset) as *const u32).read_unaligned() }
    }

    fn read_u16(block: *const u8, offset: usize) -> u16 {
        unsafe { (block.add(offset) as *const u16).read_unaligned() }
    }

    fn read_f32(block: *const u8, offset: usize) -> f32 {
        unsafe { (block.add(offset) as *const f32).read_unaligned() }
    }

    fn reset() {
        BLOCK.with(|b| b.borrow_mut().iter_mut().for_each(|x| *x = 0));
        ALLOC_ARGS.with(|a| a.borrow_mut().clear());
    }

    #[test]
    fn position_clone_writes_header_fields_and_final_table() {
        reset();
        let mut source = [0u8; 0x24];
        source[8] = 0x5a;
        for (i, v) in [1.5f32, -2.25, 3.0, 4.75, -5.5, 6.125].iter().enumerate() {
            source[0x0c + i * 4..0x10 + i * 4].copy_from_slice(&v.to_ne_bytes());
        }
        let block = unsafe { clone_position_constraint_motor(source.as_ptr(), &hooks()) };
        assert_eq!(read_u32(block, 0), 0xe7c198);
        assert_eq!(read_u16(block, 4), 0x24);
        assert_eq!(read_u16(block, 6), 1);
        assert_eq!(unsafe { *block.add(8) }, 0x5a);
        for (i, v) in [1.5f32, -2.25, 3.0, 4.75, -5.5, 6.125].iter().enumerate() {
            assert_eq!(read_f32(block, 0x0c + i * 4), *v);
        }
        ALLOC_ARGS.with(|a| assert_eq!(*a.borrow(), vec![(0x24, 0x2c)]));
    }

    #[test]
    fn spring_damper_clone_writes_header_fields_and_final_table() {
        reset();
        let mut source = [0u8; 0x1c];
        source[8] = 0xa5;
        for (i, v) in [7.5f32, 8.25, -9.0, 10.5].iter().enumerate() {
            source[0x0c + i * 4..0x10 + i * 4].copy_from_slice(&v.to_ne_bytes());
        }
        let block = unsafe { clone_spring_damper_constraint_motor(source.as_ptr(), &hooks()) };
        assert_eq!(read_u32(block, 0), 0xe84834);
        assert_eq!(read_u16(block, 4), 0x1c);
        assert_eq!(read_u16(block, 6), 1);
        assert_eq!(unsafe { *block.add(8) }, 0xa5);
        for (i, v) in [7.5f32, 8.25, -9.0, 10.5].iter().enumerate() {
            assert_eq!(read_f32(block, 0x0c + i * 4), *v);
        }
        ALLOC_ARGS.with(|a| assert_eq!(*a.borrow(), vec![(0x1c, 0x2c)]));
    }

    #[test]
    fn velocity_clone_copies_tail_byte_and_final_table() {
        reset();
        let mut source = [0u8; 0x20];
        source[8] = 0x3c;
        source[0x1c] = 0xc3;
        for (i, v) in [-1.0f32, 2.0, -3.5, 4.25].iter().enumerate() {
            source[0x0c + i * 4..0x10 + i * 4].copy_from_slice(&v.to_ne_bytes());
        }
        let block = unsafe { clone_velocity_constraint_motor(source.as_ptr(), &hooks()) };
        assert_eq!(read_u32(block, 0), 0xe7cf30);
        assert_eq!(read_u16(block, 4), 0x20);
        assert_eq!(read_u16(block, 6), 1);
        assert_eq!(unsafe { *block.add(8) }, 0x3c);
        assert_eq!(unsafe { *block.add(0x1c) }, 0xc3);
        for (i, v) in [-1.0f32, 2.0, -3.5, 4.25].iter().enumerate() {
            assert_eq!(read_f32(block, 0x0c + i * 4), *v);
        }
        ALLOC_ARGS.with(|a| assert_eq!(*a.borrow(), vec![(0x20, 0x2c)]));
    }
}
