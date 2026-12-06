//! セル構築とセル中心座標のモデル。
//!
//! 本モジュールはセル系の所有者構造体に属する構築処理と、
//! セルの格子座標からワールド中心座標を求める処理を集めたものである。
//! 未モデル化の相手 (基底初期化、テクスチャ初期化、座標調整) は
//! 名前つきシームとして引数で分離し、呼び出し順序は原典の
//! 計算トレースどおりに保つ。

/// セル構築時のシーム。
pub trait CellCtorSeams {
    /// 基底側の初期化。引数は原典どおり 1。
    fn base_init(&mut self, arg: i32);
    /// テクスチャの初期化。
    fn texture_initialize(&mut self);
}

/// セルのフィールド群。構築トレースに現れる代入だけを保持する。
#[derive(Debug, Clone, PartialEq)]
pub struct CellFields {
    pub water_height: f32,
    pub value_c8: i32,
    pub flag_24: u8,
    pub flag_26: u8,
    pub field_dc: u32,
    pub field_d8: u32,
    pub field_44: u32,
    pub field_48: u32,
    pub field_60: u32,
    pub form_type: u32,
    pub field_c0: u32,
    pub flag_25: u8,
    pub field_c4: u32,
    pub field_a4: u32,
    pub field_a0: u32,
    pub field_a8: u32,
    pub field_aa: u16,
    pub flag_cc: u8,
    pub flag_cd: u8,
    pub flag_50: u8,
    pub flag_cf: u8,
    pub flag_ce: u8,
    pub flag_d0: u8,
    pub flag_d1: u8,
    pub flag_d2: u8,
    pub scene: u32,
}

impl CellFields {
    /// セル構築。代入順序はトレースどおり:
    /// 水位・各フィールドの初期化の後、基底初期化を呼び、
    /// シーンを 0 にしてからテクスチャを初期化する。
    pub fn new<S: CellCtorSeams>(seams: &mut S) -> Self {
        let mut cell = CellFields {
            water_height: 3.4028234663852886e38_f32,
            value_c8: 0,
            flag_24: 0,
            flag_26: 0,
            field_dc: 0x9f,
            field_d8: 0,
            field_44: 0,
            field_48: 0,
            field_60: 0,
            form_type: 0x39,
            field_c0: 0,
            flag_25: 0,
            field_c4: 0,
            field_a4: 0,
            field_a0: 0,
            field_a8: 0,
            field_aa: 0,
            flag_cc: 0,
            flag_cd: 0,
            flag_50: 0,
            flag_cf: 0,
            flag_ce: 0,
            flag_d0: 0,
            flag_d1: 0,
            flag_d2: 0,
            scene: 0,
        };
        seams.base_init(1);
        cell.scene = 0;
        seams.texture_initialize();
        cell
    }
}

/// 小さな記録オブジェクトの構築シーム。
pub trait SmallRecordCtorSeams {
    /// 基底部分の構築後に呼ばれる初期化。
    fn init_after_base(&mut self);
}

/// 基底部分を持つ小さな記録オブジェクト。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmallRecord {
    pub base_constructed: bool,
    pub field_04: u32,
    pub field_5c: u32,
    pub field_1c: u32,
    pub field_3c: u32,
}

impl SmallRecord {
    /// 構築トレース: 基底を構築し、種別値を格納し、
    /// 残りフィールドを 0 にする前に初期化シームを呼ぶ。
    pub fn new<S: SmallRecordCtorSeams>(seams: &mut S) -> Self {
        let mut rec = SmallRecord {
            base_constructed: true,
            field_04: 0x3a,
            field_5c: 0,
            field_1c: 0,
            field_3c: 0,
        };
        seams.init_after_base();
        rec.field_1c = 0;
        rec.field_3c = 0;
        rec
    }
}

/// 三次元座標。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// セル中心計算のシーム。
pub trait CellCenterSeams {
    /// 格子 X 座標。
    fn grid_x(&self) -> i32;
    /// 格子 Y 座標。
    fn grid_y(&self) -> i32;
    /// 内装セルかどうか。
    fn is_interior(&self) -> bool;
    /// 既定回転 (大域値の複写)。
    fn default_rotation(&self) -> Point3;
    /// 大域フラグが存在するかどうか。
    fn global_flag_present(&self) -> bool;
    /// 座標調整の呼び出し。位置と回転への参照を渡す。
    fn adjust(&mut self, pos: &mut Point3, rot: &mut Point3);
}

/// セルの中心座標と回転を求める。
/// 位置は (格子座標 << 12) + 0x800 を単精度へ変換したもの、
/// Z は 0。回転は既定回転の複写。
/// 大域フラグが無いか内装セルの場合にだけ調整シームを呼ぶ。
pub fn cell_center<S: CellCenterSeams>(seams: &mut S) -> (Point3, Point3) {
    let mut pos = Point3 {
        x: ((seams.grid_x() << 12) + 0x800) as f32,
        y: ((seams.grid_y() << 12) + 0x800) as f32,
        z: 0.0,
    };
    let mut rot = seams.default_rotation();
    if !seams.global_flag_present() || seams.is_interior() {
        seams.adjust(&mut pos, &mut rot);
    }
    (pos, rot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct CtorRec {
        log: Vec<String>,
    }
    impl CellCtorSeams for CtorRec {
        fn base_init(&mut self, arg: i32) {
            self.log.push(format!("base:{arg}"));
        }
        fn texture_initialize(&mut self) {
            self.log.push("tex".to_string());
        }
    }

    #[test]
    fn cell_ctor_field_values_and_call_order() {
        let mut rec = CtorRec::default();
        let cell = CellFields::new(&mut rec);
        assert_eq!(cell.water_height, f32::MAX);
        assert_eq!(cell.form_type, 0x39);
        assert_eq!(cell.field_dc, 0x9f);
        assert_eq!(cell.scene, 0);
        assert_eq!(cell.value_c8, 0);
        assert_eq!(cell.field_d8, 0);
        assert_eq!(rec.log, vec!["base:1".to_string(), "tex".to_string()]);
    }

    struct SmallRec {
        log: Vec<String>,
    }
    impl SmallRecordCtorSeams for SmallRec {
        fn init_after_base(&mut self) {
            self.log.push("init".to_string());
        }
    }

    #[test]
    fn small_record_ctor_values() {
        let mut rec = SmallRec { log: Vec::new() };
        let obj = SmallRecord::new(&mut rec);
        assert!(obj.base_constructed);
        assert_eq!(obj.field_04, 0x3a);
        assert_eq!(obj.field_5c, 0);
        assert_eq!(obj.field_1c, 0);
        assert_eq!(obj.field_3c, 0);
        assert_eq!(rec.log.len(), 1);
    }

    struct CenterRec {
        gx: i32,
        gy: i32,
        interior: bool,
        global_present: bool,
        adjusted: bool,
    }
    impl CellCenterSeams for CenterRec {
        fn grid_x(&self) -> i32 {
            self.gx
        }
        fn grid_y(&self) -> i32 {
            self.gy
        }
        fn is_interior(&self) -> bool {
            self.interior
        }
        fn default_rotation(&self) -> Point3 {
            Point3 { x: 0.0, y: 0.0, z: 1.5 }
        }
        fn global_flag_present(&self) -> bool {
            self.global_present
        }
        fn adjust(&mut self, _pos: &mut Point3, _rot: &mut Point3) {
            self.adjusted = true;
        }
    }

    #[test]
    fn cell_center_math_and_condition() {
        let mut s = CenterRec { gx: 1, gy: 2, interior: false, global_present: true, adjusted: false };
        let (pos, rot) = cell_center(&mut s);
        assert_eq!(pos, Point3 { x: 6144.0, y: 10240.0, z: 0.0 });
        assert_eq!(rot.z, 1.5);
        assert!(!s.adjusted);
        let mut s2 = CenterRec { gx: 0, gy: 0, interior: true, global_present: true, adjusted: false };
        let _ = cell_center(&mut s2);
        assert!(s2.adjusted);
        let mut s3 = CenterRec { gx: 0, gy: 0, interior: false, global_present: false, adjusted: false };
        let _ = cell_center(&mut s3);
        assert!(s3.adjusted);
    }
}
