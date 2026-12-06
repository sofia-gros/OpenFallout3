//! B033 ドラフト: 0046 台帳ブロックの小物コンストラクタ群と
//! 全域単体の後始末。

/// 0046 小物オブジェクト (基底で 0.0 を持ち、末尾に 7)。
#[derive(Clone, Copy, Debug)]
pub struct Obj46c770 {
    /// 基底フィールド (0.0)
    pub field_14: f32,
    /// フィールド 24 (0)
    pub field_24: i32,
    /// フィールド 28 (0)
    pub field_28: i32,
    /// フィールド 2c (0)
    pub field_2c: i32,
    /// フィールド 30 (7)
    pub field_30: i32,
}

/// 小物オブジェクトを生成する。
pub fn obj46c770_new() -> Obj46c770 {
    Obj46c770 {
        field_14: 0.0,
        field_24: 0,
        field_28: 0,
        field_2c: 0,
        field_30: 7,
    }
}

/// 平面オブジェクト。
#[derive(Clone, Debug)]
pub struct PlaneObject {
    /// 名前
    pub name: String,
    /// 更新済みかどうか
    pub updated: bool,
}

/// 平面所有者の初期化。平面を生成して "Plane" と名付け、更新する。
pub fn plane_owner_init() -> PlaneObject {
    let mut plane = PlaneObject {
        name: String::new(),
        updated: false,
    };
    plane.name = "Plane".to_string();
    plane.updated = true;
    plane
}

/// プリミティブボックス (種別 1)。
#[derive(Clone, Copy, Debug)]
pub struct PrimitiveBox {
    /// フィールド 24 (0)
    pub field_24: i32,
    /// フィールド 2c (0)
    pub field_2c: i32,
    /// 種別 (1)
    pub prim_type: i32,
}

/// プリミティブボックスを生成する。
pub fn primitive_box_new() -> PrimitiveBox {
    PrimitiveBox {
        field_24: 0,
        field_2c: 0,
        prim_type: 1,
    }
}

/// 全域単体の後始末。並んだスロットを先頭から順に取り出す
/// (原典では 52 個の全域ポインタをアドレス順に delete する)。
/// 戻り値は取り出した個数。
pub fn delete_global_singletons(slots: &mut [Option<u64>]) -> usize {
    let mut count = 0;
    for slot in slots.iter_mut() {
        if slot.take().is_some() {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_ctors_and_cleanup() {
        assert_eq!(obj46c770_new().field_30, 7);
        let plane = plane_owner_init();
        assert_eq!(plane.name, "Plane");
        assert!(plane.updated);
        assert_eq!(primitive_box_new().prim_type, 1);
        let mut slots = vec![Some(1), None, Some(3)];
        assert_eq!(delete_global_singletons(&mut slots), 2);
        assert_eq!(slots, vec![None, None, None]);
    }
}
