//! パスリストの生成・種別選択と、面方向ごとのレイ始点/方向の決定。
//!
//! パス追加呼び出しは (対象, 種別, フラグ, フラグ, 値, 0, 0, 0) の
//! 形で統一され、種別定数の選び分けが各行の中心になる。面レイは
//! 3 つの軸定数ベクトルと面番号から始点と方向を決める。
//!
//! 部分着地: フィールドコピー行・リセット列行・コンストラクタ行は、
//! 対象オブジェクト内部の呼び出しを名前つきシームとして残し、
//! 代入順序と条件分岐を中核として着地させる。

/// パス追加呼び出しの引数一式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassCall {
    /// 対象ジオメトリ番号。
    pub geom: i32,
    /// パス種別。
    pub kind: u32,
    /// フラグ 1。
    pub flag1: i32,
    /// フラグ 2。
    pub flag2: i32,
    /// 値。
    pub value: i32,
    /// 予備 1（常に 0）。
    pub zero1: i32,
    /// 予備 2（常に 0）。
    pub zero2: i32,
    /// 予備 3（常に 0）。
    pub zero3: i32,
}

/// パスレコード。追加呼び出しと末尾フラグを持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassRecord {
    /// 追加時の呼び出し内容。
    pub call: PassCall,
    /// 末尾レコードに立つフラグ。
    pub tail_flag: u8,
}

/// パスリスト所有者。
#[derive(Clone, Debug, Default)]
pub struct PassListOwner {
    /// パスレコード列。
    pub passes: Vec<PassRecord>,
}

impl PassListOwner {
    /// リストを用意して返す。空なら種別 0x242 のパスを 1 件追加し、
    /// 末尾レコードのフラグへ 1 を立てる。用意の前に準備シームを
    /// 引数 1 で 1 回呼ぶ。
    pub fn ensure_pass_list(&mut self, geom: i32, mut prepare: impl FnMut(i32)) -> &[PassRecord] {
        prepare(1);
        if self.passes.is_empty() {
            self.passes.push(PassRecord {
                call: PassCall {
                    geom,
                    kind: 0x242,
                    flag1: 1,
                    flag2: 0,
                    value: 0,
                    zero1: 0,
                    zero2: 0,
                    zero3: 0,
                },
                tail_flag: 0,
            });
            if let Some(last) = self.passes.last_mut() {
                last.tail_flag = 1;
            }
        }
        &self.passes
    }
}

/// パス追加のシーム。
pub trait PassSink {
    /// パス追加呼び出しを行う。
    fn add_pass(&mut self, call: PassCall);
}

/// 3 値フラグで種別を選ぶ行。対象フィールドが 0 のときだけ追加する。
/// c が真なら 0x1ee、b が偽なら 0x1ec、そうでなければ 0x1ed。
pub fn select_pass_by_flags(field_is_zero: bool, a: i32, b: bool, c: bool, sink: &mut dyn PassSink) {
    if field_is_zero {
        let kind = if c {
            0x1ee
        } else if !b {
            0x1ec
        } else {
            0x1ed
        };
        sink.add_pass(PassCall {
            geom: a,
            kind,
            flag1: 1,
            flag2: 0,
            value: 0,
            zero1: 0,
            zero2: 0,
            zero3: 0,
        });
    }
}

/// 2 値フラグと外部値で種別を選ぶ行。(b, c) の組み合わせで
/// 0x10 / 0x11 / 0x12 / 0x13 を選び、値スロットへ外部値を渡す。
pub fn select_pass_by_flags_with_value(a: i32, b: bool, c: bool, value: i32, sink: &mut dyn PassSink) {
    let kind = match (b, c) {
        (false, false) => 0x10,
        (false, true) => 0x11,
        (true, false) => 0x12,
        (true, true) => 0x13,
    };
    sink.add_pass(PassCall {
        geom: a,
        kind,
        flag1: 1,
        flag2: 1,
        value,
        zero1: 0,
        zero2: 0,
        zero3: 0,
    });
}

/// 3 成分ベクトル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3f {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

impl Vec3f {
    fn add(self, o: Vec3f) -> Vec3f {
        Vec3f {
            x: self.x + o.x,
            y: self.y + o.y,
            z: self.z + o.z,
        }
    }
    fn sub(self, o: Vec3f) -> Vec3f {
        Vec3f {
            x: self.x - o.x,
            y: self.y - o.y,
            z: self.z - o.z,
        }
    }
    fn neg(self) -> Vec3f {
        Vec3f {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

/// 面番号ごとにレイの始点と方向を決めて発行シームへ渡す。
///
/// 定数ベクトルは 3 つ: 第 1 定数 c1、第 2 定数 c2、第 3 定数 c3。
/// 面 0: 方向 -c1 / 始点 pos-c1、面 1: 方向 -c1 / 始点 pos+c2、
/// 面 2: 方向 c3 / 始点 pos-c1、面 3: 方向 -c3 / 始点 pos+c1、
/// 面 4: 方向 -c1 / 始点 pos-c3、面 5: 方向 -c1 / 始点 pos+c3。
pub fn emit_face_ray(
    face: u32,
    position: Vec3f,
    c1: Vec3f,
    c2: Vec3f,
    c3: Vec3f,
    mut emit: impl FnMut(Vec3f, Vec3f),
) {
    match face {
        0 => emit(position.sub(c1), c1.neg()),
        1 => emit(position.add(c2), c1.neg()),
        2 => emit(position.sub(c1), c3),
        3 => emit(position.add(c1), c3.neg()),
        4 => emit(position.sub(c3), c1.neg()),
        5 => emit(position.add(c3), c1.neg()),
        _ => {}
    }
}

/// フラグ適用のシーム。4 成分値を対象へ書き込む。
pub trait FlagValueSink {
    /// (0, 値 4 成分) の形で適用する。
    fn apply(&mut self, zero: i32, value: [f32; 4]);
}

/// 供給元の 4 成分値を読み、シームへ (0, 値) で適用して true を返す。
pub fn apply_flag_value(source_value: [f32; 4], sink: &mut dyn FlagValueSink) -> bool {
    sink.apply(0, source_value);
    true
}
