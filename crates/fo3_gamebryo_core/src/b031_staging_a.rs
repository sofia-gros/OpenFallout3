//! 衝突プリミティブ構築・能力値オフセット・フォーム能力判定・
//! モード切替・識別子正規化等の下書き。

/// 能力値種別から値へのオフセット。種別0..5以外は0。
pub fn actor_value_offset(kind: i32, value: i32) -> i32 {
    match kind {
        0 => value - 5,
        1 => value - 12,
        2 => value - 32,
        3 => value,
        4 => value - 25,
        5 => value - 46,
        _ => 0,
    }
}

/// フォーム能力判定の追加条件。
#[derive(Clone, Copy, Debug, Default)]
pub struct FormCapabilityExtra {
    /// 種別47で kind=18 のときの追加述語
    pub kind47_extra: bool,
    /// 種別29で kind=18 のとき参照するバイトのビット1
    pub byte_a0_bit1: bool,
    /// 種別22/23系サブタイプ
    pub subtype_f4: u8,
    /// 能力フラグ群の3述語（種別25/26/27相当）
    pub cap_flags: [bool; 3],
}

/// フォーム種別と要求種別から許可を判定する。
/// フォームが無い、または要求が0なら不許可。
pub fn form_capability(form_type: Option<i32>, kind: i32, extra: FormCapabilityExtra) -> bool {
    let Some(t) = form_type else { return false };
    if kind == 0 {
        return false;
    }
    match t {
        21 => kind == 1,
        25 => kind == 3,
        27 => kind == 5,
        28 => kind == 6,
        30 => kind == 8,
        31 | 50 => kind == 9,
        38 => kind == 10,
        39 => kind == 11,
        42 => kind == 14 || kind == 28,
        43 => kind == 15 || kind == 28,
        46 => kind == 16,
        47 => kind == 17 || (kind == 18 && extra.kind47_extra),
        29 => kind == 7 || (kind == 18 && extra.byte_a0_bit1),
        26 => kind == 4 || kind == 20,
        24 => matches!(kind, 2 | 19 | 20),
        40 => matches!(kind, 12 | 19 | 20),
        22 | 23 => {
            let st = extra.subtype_f4;
            (st <= 2 && kind == 22) || (st.wrapping_sub(3) <= 9 && kind == 23)
        }
        41 => matches!(kind, 13 | 19 | 20),
        20 => match kind {
            24 => true,
            25 => extra.cap_flags[0],
            26 => extra.cap_flags[1],
            27 => extra.cap_flags[2],
            _ => false,
        },
        _ => false,
    }
}

/// モード切替の対象状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModeState {
    /// 現在モード
    pub mode: i32,
    /// 副フィールドA
    pub field04: i32,
    /// 副フィールドB
    pub field08: i32,
}

impl ModeState {
    /// モードが変わるときだけ切替える。0,2..6ではBを0に、
    /// 1ではBとAの両方を0にする。その他の値では何もしない。
    pub fn set_mode(&mut self, new_mode: i32) {
        if new_mode != self.mode {
            self.mode = new_mode;
            match self.mode {
                0 | 2 | 3 | 4 | 5 | 6 => self.field08 = 0,
                1 => {
                    self.field08 = 0;
                    self.field04 = 0;
                }
                _ => {}
            }
        }
    }
}

/// 識別子正規化の対象状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdRecord {
    /// 12バイト領域（先頭2バイトへ正規化済み索引を書く）
    pub block: [u8; 12],
    /// フラグバイト
    pub flags: u8,
    /// 値フィールド
    pub value: f32,
    /// 種別フィールド
    pub kind: u8,
}

impl IdRecord {
    /// 識別子を設定する。0x1000..0x1237 は 0x1000 を引いて正規化し、
    /// 0..0x237 は 0x1000 を足した値で分岐する。範囲外では何もしない。
    /// 正規化側の索引は書込み分岐では使われないため割当ての警告を抑える。
    #[allow(unused_assignments)]
    pub fn set_id(&mut self, raw: i32) {
        let mut idx = raw;
        let mut key = raw;
        if (0x1000..=0x1237).contains(&raw) {
            idx = raw - 0x1000;
        } else if (0..=0x237).contains(&raw) {
            key = raw + 0x1000;
            if (0..=0x237).contains(&idx) {
                self.block = [0; 12];
                self.block[0..2].copy_from_slice(&(idx as i16).to_le_bytes());
                match key {
                    0x1001 => {
                        self.flags = (self.flags & 0x1f) | 0x80;
                        if self.flags & 4 == 0 {
                            self.value = 100.0;
                        }
                    }
                    0x106b => {
                        self.flags = (self.flags & 0x1f) | 0x20;
                        if self.flags & 4 == 0 {
                            self.value = 0.0;
                        }
                    }
                    0x10f7 => self.kind = 0x28,
                    0x103e | 0x1040 | 0x1043 | 0x1044 | 0x1045 | 0x1046 | 0x1047 | 0x1048 | 0x105b
                    | 0x1065 | 0x1066 | 0x1067 | 0x106a | 0x106f | 0x1070 | 0x1136 => {
                        self.flags &= 0x1f;
                        if self.flags & 4 == 0 {
                            self.value = 1.0;
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

/// 生成レコードの初期化引数と保持フィールド。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneratedRecord {
    /// 参照カウンタ相当（0初期化）
    pub reference: u32,
    /// 種別
    pub kind: u32,
    /// 有効フラグ
    pub enabled: bool,
    /// 準備完了フラグ（false初期化）
    pub ready: bool,
    /// 後段初期化へ渡す引数群
    pub init_args: (u32, u32, u32, u32, u32, f32, u32),
}

impl GeneratedRecord {
    /// 基底初期化（先頭2引数）の後に各フィールドを設定する。
    pub fn new(kind: u32, enabled: bool, init_args: (u32, u32, u32, u32, u32, f32, u32)) -> Self {
        Self { reference: 0, kind, enabled, ready: false, init_args }
    }
}

/// 破棄時のクリア順序を表す名前つきシーム。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearStep {
    /// 集合Aを空にする
    ClearA,
    /// 集合Bを空にする
    ClearB,
    /// 集合Cを空にする
    ClearC,
    /// 集合Dを空にする
    ClearD,
    /// 集合Eを空にする
    ClearE,
    /// 副オブジェクトの後処理
    FinalizePartner,
    /// 保持オブジェクトへ0で通知する
    NotifyHeld,
    /// 保持オブジェクトを破棄する
    DestroyHeld,
}

/// 破棄手順: 5集合を順に空にし、副オブジェクト後処理の後、
/// 保持オブジェクトがあれば通知し、内側保持があれば破棄する。
pub fn destruction_steps(has_held: bool, has_inner: bool) -> Vec<ClearStep> {
    let mut v = vec![
        ClearStep::ClearA,
        ClearStep::ClearB,
        ClearStep::ClearC,
        ClearStep::ClearD,
        ClearStep::ClearE,
        ClearStep::FinalizePartner,
    ];
    if has_held {
        v.push(ClearStep::NotifyHeld);
        if has_inner {
            v.push(ClearStep::DestroyHeld);
        }
    }
    v
}

/// 単一プリミティブの形状パラメータ計算結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PrimitiveShape {
    /// 球: 半径
    Sphere { radius: f32 },
    /// カプセル: 両端点と半径
    Capsule { end_a: [f32; 3], end_b: [f32; 3], radius: f32 },
    /// 箱: 半extentと中心（zは寸法分ずらす）
    Box { half: [f32; 3], center: [f32; 3] },
}

/// 単一プリミティブの形状計算。中心と寸法は係数で拡縮済みの値を受ける。
/// 種別2の箱では寸法を順に半分にしながら中心zへ寸法zを加える。
pub fn single_primitive_shape(kind: i32, center: [f32; 3], dims: [f32; 3]) -> Option<PrimitiveShape> {
    match kind {
        0 => Some(PrimitiveShape::Sphere { radius: dims[0] }),
        1 => Some(PrimitiveShape::Capsule {
            end_a: [center[0], center[1], dims[0] + center[2]],
            end_b: [center[0], center[1], center[2] + dims[1] - dims[0]],
            radius: dims[0],
        }),
        2 => {
            let mut d = dims;
            for i in 0..3 {
                d[i] *= 0.5;
                let _ = i;
            }
            // 原典はループ内で毎回 shiftedZ を再計算するが値は同一
            let shifted_z = dims[2] + center[2];
            Some(PrimitiveShape::Box { half: d, center: [center[0], center[1], shifted_z] })
        }
        _ => None,
    }
}

/// 複数プリミティブ時: 種別0のものだけ球として集める。
/// 拡縮は中心へ係数、半径へ係数×追加係数を掛ける。
pub fn collect_multi_spheres(items: &[(i32, [f32; 3], [f32; 3])], unit: f32, scale: f32) -> Vec<([f32; 3], f32)> {
    let mut out = Vec::new();
    for &(kind, center, dims) in items {
        if kind == 0 {
            let c = [center[0] * unit * scale, center[1] * unit * scale, center[2] * unit * scale];
            out.push((c, dims[0] * unit * scale));
        }
    }
    out
}

/// 衝突ボディのフィルタ情報（複数時の固定値）。
pub fn multi_filter_info() -> u32 {
    0x40009
}

/// 高さ系結果計算の末尾分岐: 種別が除外集合なら加算しない。
pub fn is_height_excluded_type(t: i32) -> bool {
    matches!(t, 0x15 | 0x1b | 0x20 | 0x21)
}

/// 調整済み高さが対象より高く、差が標本zの半分未満なら半分を加算する。
pub fn height_bonus(adjusted: f32, target_z: f32, sample_z: f32) -> i32 {
    if adjusted > target_z {
        let delta = adjusted - target_z;
        if delta < sample_z * 0.5 {
            return (sample_z * 0.5) as i32;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets() {
        assert_eq!(actor_value_offset(0, 10), 5);
        assert_eq!(actor_value_offset(1, 10), -2);
        assert_eq!(actor_value_offset(2, 10), -22);
        assert_eq!(actor_value_offset(3, 10), 10);
        assert_eq!(actor_value_offset(4, 10), -15);
        assert_eq!(actor_value_offset(5, 10), -36);
        assert_eq!(actor_value_offset(9, 10), 0);
    }
    #[test]
    fn capability() {
        let e = FormCapabilityExtra::default();
        assert!(form_capability(Some(21), 1, e));
        assert!(!form_capability(Some(21), 2, e));
        assert!(form_capability(Some(42), 28, e));
        assert!(form_capability(Some(31), 9, e));
        assert!(!form_capability(None, 1, e));
        assert!(!form_capability(Some(21), 0, e));
        let e2 = FormCapabilityExtra { subtype_f4: 5, ..Default::default() };
        assert!(form_capability(Some(22), 23, e2));
        assert!(!form_capability(Some(22), 22, e2));
    }
    #[test]
    fn mode_and_id() {
        let mut m = ModeState { mode: 9, field04: 3, field08: 4 };
        m.set_mode(1);
        assert_eq!((m.field04, m.field08), (0, 0));
        m.field08 = 7;
        m.set_mode(3);
        assert_eq!(m.field08, 0);
        let mut r = IdRecord { flags: 0xf8, value: 9.0, ..Default::default() };
        r.set_id(0x001);
        assert_eq!(r.flags, 0x98);
        assert_eq!(r.value, 100.0);
        assert_eq!(i16::from_le_bytes([r.block[0], r.block[1]]), 1);
        let mut r2 = IdRecord::default();
        r2.set_id(0x10f7);
        // 0x10f7 は正規化範囲だが書込み分岐は低域側のみ
        assert_eq!(r2.kind, 0);
    }
    #[test]
    fn shapes() {
        assert_eq!(single_primitive_shape(0, [0.0; 3], [2.0, 0.0, 0.0]), Some(PrimitiveShape::Sphere { radius: 2.0 }));
        match single_primitive_shape(1, [1.0, 2.0, 3.0], [0.5, 4.0, 0.0]) {
            Some(PrimitiveShape::Capsule { end_a, end_b, radius }) => {
                assert_eq!(end_a, [1.0, 2.0, 3.5]);
                assert_eq!(end_b, [1.0, 2.0, 6.5]);
                assert_eq!(radius, 0.5);
            }
            _ => panic!(),
        }
        match single_primitive_shape(2, [1.0, 2.0, 3.0], [2.0, 4.0, 6.0]) {
            Some(PrimitiveShape::Box { half, center }) => {
                assert_eq!(half, [1.0, 2.0, 3.0]);
                assert_eq!(center, [1.0, 2.0, 9.0]);
            }
            _ => panic!(),
        }
        assert_eq!(destruction_steps(true, true).len(), 8);
        assert_eq!(destruction_steps(false, true).len(), 6);
        assert_eq!(height_bonus(10.0, 9.0, 4.0), 2);
        assert_eq!(height_bonus(10.0, 5.0, 4.0), 0);
    }
}
