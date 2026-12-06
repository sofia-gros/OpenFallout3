//! ワールドからの物理システム構築と関連する小さな呼び出しの下書き群。
//!
//! 根拠: 台帳 G025 行 51〜74 のトレースと正典本体。確保・生成・
//! 登録などの未モデル化処理はシームに分離し、呼び出し順序と
//! フィールド代入 (確保サイズの格納など) を写す。

/// VA 009035e0 の流れで使うワールド状態のモデル。
#[derive(Clone, Debug, Default)]
pub struct WorldState {
    /// 境界オブジェクトの 6 本のファントム (不在なら None)。
    pub border_phantoms: Option<[u64; 6]>,
    /// ワールドのファントム列。
    pub phantoms: Vec<u64>,
    /// アクティブな島の列。
    pub active_islands: Vec<u64>,
    /// 非アクティブな島の列。
    pub inactive_islands: Vec<u64>,
}

/// VA 009035e0 本体とインライン展開された 3 つの下位処理。
/// シーム: alloc_system (確保+生成し、確保サイズ格納後の識別子を返す)、
/// compute_active (result フラグ経由で active を決める)、add_phantom、
/// add_island、finish (最後の下位処理)。
/// 順序: 生成 → active 決定 → ファントム登録 → 島登録 (active 列の後
/// inactive 列) → 仕上げ。
pub fn va_009035e0_build_system(
    world: &WorldState,
    alloc_system: impl Fn() -> u64,
    compute_active: impl Fn(&WorldState, u64) -> u8,
    add_phantom: impl Fn(u64, u64),
    add_island: impl Fn(u64, u64),
    finish: impl Fn(&WorldState, u64),
) -> (u64, u8) {
    let system = alloc_system();
    let active = compute_active(world, system);
    // ファントム登録: 境界がある場合は境界の 6 本と一致するものを除く。
    match &world.border_phantoms {
        Some(border) => {
            for &p in world.phantoms.iter() {
                if !border.contains(&p) {
                    add_phantom(system, p);
                }
            }
        }
        None => {
            for &p in world.phantoms.iter() {
                add_phantom(system, p);
            }
        }
    }
    // 島登録: active 列を先に、inactive 列を後に、要素順どおり。
    for &island in world.active_islands.iter() {
        add_island(island, system);
    }
    for &island in world.inactive_islands.iter() {
        add_island(island, system);
    }
    finish(world, system);
    (system, active)
}

/// VA 00903630: unk84 が非 0 なら {種別 0x22, obj, value} の
/// コマンドを組み立てて送信シームへ渡し、0 なら obj の仮想 3 を
/// value で呼ぶ。どちらの分岐でも obj をそのまま返す。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ev903630 {
    /// コマンド送信 (種別, 値)。
    SendCmd(u8, i32),
    /// 仮想 3 呼び出し (値)。
    CallV3(i32),
}

/// VA 00903630 本体。戻り値は obj の識別子そのもの。
pub fn va_00903630_dispatch(unk84: i32, obj: u64, value: i32, events: &mut Vec<Ev903630>) -> u64 {
    if unk84 != 0 {
        events.push(Ev903630::SendCmd(0x22, value));
    } else {
        events.push(Ev903630::CallV3(value));
    }
    obj
}

/// VA 00904410: ローカル構造体を組み立てて 9 引数の呼び出しシームへ渡す。
/// loc.unk00 = 0x00e34bb8、loc.unk80 = グローバル float (シーム値)、
/// p = unk70 が非 0 なら unk70 + 8、そうでなければ 0。
/// 引数列: (unk54, a1, a2, p, unk6c 本体, unk6c の unk6c, 0, a3, a4)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loc904410 {
    pub unk00: i32,
    pub unk80: f32,
}

/// VA 00904410 本体。call は 9 引数シーム。
#[allow(clippy::too_many_arguments)]
pub fn va_00904410_call(
    unk54: i32,
    unk6c_id: i64,
    unk6c_inner: i32,
    unk70: i32,
    global_float: f32,
    a1: i32,
    a2: i32,
    a3: i32,
    a4: i32,
    call: impl Fn(i32, i32, i32, i32, i64, i32, i32, i32, i32),
) -> Loc904410 {
    let mut loc = Loc904410 { unk00: 0, unk80: 0.0 };
    let t = unk70;
    loc.unk00 = 0x00e3_4bb8;
    loc.unk80 = global_float;
    let p: i32 = if t != 0 { t + 8 } else { 0 };
    call(unk54, a1, a2, p, unk6c_id, unk6c_inner, 0, a3, a4);
    loc
}

/// 配列ディスクリプタの Init: data = 0、size = 0、
/// capacityAndFlags = 0x8000_0000。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayDescriptor {
    pub data: u64,
    pub size: i32,
    pub capacity_and_flags: u32,
}

impl ArrayDescriptor {
    /// Init 本体。
    pub fn init(&mut self) {
        self.data = 0;
        self.size = 0;
        self.capacity_and_flags = 0x8000_0000;
    }
}

/// VA 00904560: コンストラクタ。referenceCount = 1、vtable 格納
/// (値はデータ側のシーム)、配列 3 本 Init、unk98 = -47、unk9c = 0、
/// 配列 13 本 Init の順。
#[derive(Clone, Debug, PartialEq)]
pub struct Obj904560 {
    pub reference_count: u16,
    pub arrays_head: [ArrayDescriptor; 3],
    pub unk98: i32,
    pub unk9c: u16,
    pub arrays_tail: [ArrayDescriptor; 13],
}

/// VA 00904560 本体 (引数の finishFlag は本体で使われない)。
pub fn va_00904560_ctor() -> Obj904560 {
    let dirty = ArrayDescriptor { data: 0xdead, size: -1, capacity_and_flags: 0 };
    let mut o = Obj904560 {
        reference_count: 0,
        arrays_head: [dirty; 3],
        unk98: 0,
        unk9c: 0xff,
        arrays_tail: [dirty; 13],
    };
    o.reference_count = 1;
    for a in o.arrays_head.iter_mut() {
        a.init();
    }
    o.unk98 = -47;
    o.unk9c = 0;
    for a in o.arrays_tail.iter_mut() {
        a.init();
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn build_system_order_and_border_filter() {
        let world = WorldState {
            border_phantoms: Some([10, 11, 12, 13, 14, 15]),
            phantoms: vec![10, 99, 12, 98],
            active_islands: vec![1, 2],
            inactive_islands: vec![3],
        };
        let log = RefCell::new(Vec::new());
        let (sys, active) = va_009035e0_build_system(
            &world,
            || 555,
            |_, _| 1u8,
            |s, p| log.borrow_mut().push(format!("phantom {} {}", s, p)),
            |i, s| log.borrow_mut().push(format!("island {} {}", i, s)),
            |_, _| log.borrow_mut().push("finish".to_string()),
        );
        assert_eq!(sys, 555);
        assert_eq!(active, 1);
        assert_eq!(
            *log.borrow(),
            vec!["phantom 555 99", "phantom 555 98", "island 1 555", "island 2 555", "island 3 555", "finish"]
        );
    }

    #[test]
    fn build_system_no_border_adds_all() {
        let world = WorldState { border_phantoms: None, phantoms: vec![5, 6], ..Default::default() };
        let log = RefCell::new(Vec::new());
        va_009035e0_build_system(
            &world,
            || 1,
            |_, _| 0u8,
            |_, p| log.borrow_mut().push(p),
            |_, _| {},
            |_, _| {},
        );
        assert_eq!(*log.borrow(), vec![5, 6]);
    }

    #[test]
    fn dispatch_00903630_branches() {
        let mut ev = Vec::new();
        let r = va_00903630_dispatch(1, 77, 5, &mut ev);
        assert_eq!(r, 77);
        assert_eq!(ev, vec![Ev903630::SendCmd(0x22, 5)]);
        let mut ev = Vec::new();
        va_00903630_dispatch(0, 77, 5, &mut ev);
        assert_eq!(ev, vec![Ev903630::CallV3(5)]);
    }

    #[test]
    fn call_00904410_args() {
        let got = RefCell::new(Vec::new());
        let loc = va_00904410_call(10, 20, 30, 0, 2.5, 1, 2, 3, 4, |a, b, c, d, e, f, g, h, i| {
            got.borrow_mut().push((a, b, c, d, e, f, g, h, i))
        });
        assert_eq!(loc, Loc904410 { unk00: 0x00e3_4bb8, unk80: 2.5 });
        // unk70 = 0 なので p = 0。
        assert_eq!(*got.borrow(), vec![(10, 1, 2, 0, 20, 30, 0, 3, 4)]);
        let got2 = RefCell::new(Vec::new());
        va_00904410_call(10, 20, 30, 100, 2.5, 1, 2, 3, 4, |a, b, c, d, e, f, g, h, i| {
            got2.borrow_mut().push((a, b, c, d, e, f, g, h, i))
        });
        // unk70 = 100 なので p = 108。
        assert_eq!(got2.borrow()[0].3, 108);
    }

    #[test]
    fn ctor_00904560_inits() {
        let o = va_00904560_ctor();
        assert_eq!(o.reference_count, 1);
        assert_eq!(o.unk98, -47);
        assert_eq!(o.unk9c, 0);
        let init = ArrayDescriptor { data: 0, size: 0, capacity_and_flags: 0x8000_0000 };
        assert!(o.arrays_head.iter().all(|a| *a == init));
        assert!(o.arrays_tail.iter().all(|a| *a == init));
    }
}
