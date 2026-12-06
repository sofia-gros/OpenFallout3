//! ストリーム読み書きの下書き群 (前半)。

/// スクリプト対象情報の供給元。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScriptTargetInner {
    /// オフセット 0x34 相当の値。
    pub value34: f32,
    /// オフセット 0x20 から 4 要素の値列。
    pub values: [f32; 4],
    /// オフセット 0x30 相当の位置値。
    pub position30: f32,
}
/// スクリプト対象情報の出力先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScriptTargetOutput {
    /// 値列 0 番の出力。
    pub out10: f32,
    /// 値列 1 番の出力。
    pub out14: f32,
    /// 値列 2 番の出力。
    pub out18: f32,
    /// 値列 3 番の出力。
    pub out1c: f32,
    /// 位置値の出力。
    pub out20: f32,
    /// 単一値の出力。
    pub out24: f32,
}
/// スクリプト対象情報の書き出し元。
pub struct ScriptTargetSource {
    /// 内部対象 (無ければフォールバックを使う)。
    pub inner: Option<ScriptTargetInner>,
}
impl ScriptTargetSource {
    /// 先に情報書き出しシームを呼び、単一値・値列・位置値を順に出力へ格納する。
    /// 内部対象が無ければ単一値と位置値は 0、値列はフォールバック列を使う。
    pub fn write_output(&self, out: &mut ScriptTargetOutput, fallback_values: &[f32; 4], write_info: &mut dyn FnMut(&mut ScriptTargetOutput)) {
        write_info(out);
        out.out24 = self.inner.map(|i| i.value34).unwrap_or(0.0);
        let values = self.inner.as_ref().map(|i| &i.values).unwrap_or(fallback_values);
        out.out10 = values[0];
        out.out14 = values[1];
        out.out18 = values[2];
        out.out1c = values[3];
        out.out20 = self.inner.map(|i| i.position30).unwrap_or(0.0);
    }
}

/// 読み込みストリーム (位置は読み込み量で前進する)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadStreamState {
    /// 現在位置。
    pub position: u32,
}
/// サブデータ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubData {
    /// 第 2 シームへ渡すフィールド。
    pub field18: u32,
    /// 4 バイト読み込み先。
    pub block20: [u8; 4],
    /// 1 バイト読み込み先。
    pub byte24: u8,
}
/// サブデータ読み込み: 基底シーム、第 2 シーム (フィールド 0x18) の順に呼び、
/// ストリームから 4 バイト読み込みで位置を進め、再度ストリームを取り直して 1 バイト読み込みで位置を進める。
pub fn load_sub_data(data: &mut SubData, stream: &mut ReadStreamState, base: &mut dyn FnMut(), second: &mut dyn FnMut(u32), read: &mut dyn FnMut(&mut ReadStreamState, u32) -> u32) {
    base();
    second(data.field18);
    let mut count4: u32 = 4;
    stream.position += read(stream, 4);
    let _ = &mut count4;
    let mut count1: u32 = 1;
    stream.position += read(stream, 1);
    let _ = &mut count1;
}

/// 制約データの読み込み対象。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstraintLoadData {
    /// 回転ブロック A。
    pub rotation_a: [u8; 16],
    /// 回転ブロック B。
    pub rotation_b: [u8; 16],
    /// スカラー 5 個 (A0, B0, B4, 88, 8C の順)。
    pub scalars: [f32; 5],
}
/// 回転データ読み込み: 基底シーム、回転 A・B の読み込みの順に行い、
/// リトルエンディアンでなければ A・B を交換し、スカラー読み込みシームを 5 回順に呼ぶ。
pub fn load_constraint_data(little_endian: u8, base: &mut dyn FnMut(), read_rotation: &mut dyn FnMut(bool), swap_rotation: &mut dyn FnMut(bool), load_scalar: &mut dyn FnMut(usize)) {
    base();
    read_rotation(true);
    read_rotation(false);
    if little_endian != 1 {
        swap_rotation(true);
        swap_rotation(false);
    }
    for index in 0..5 {
        load_scalar(index);
    }
}
/// 制約データ保存: リトルエンディアンでなければ A・B を交換し、0x30 バイトのブロックを 2 回と
/// 4 バイト値を 5 回書き込み、必要なら再度 A・B を交換して戻す。
pub fn save_constraint_data(little_endian: u8, base: &mut dyn FnMut(), swap_block: &mut dyn FnMut(bool), write: &mut dyn FnMut(u32, u32)) {
    base();
    if little_endian != 1 {
        swap_block(true);
        swap_block(false);
    }
    write(0x30, 0);
    write(0x30, 1);
    for index in 0..5 {
        write(4, 2 + index);
    }
    if little_endian != 1 {
        swap_block(true);
        swap_block(false);
    }
}

/// 保存対象の本体データ。
impl Default for SaveBody {
    fn default() -> Self { Self { transform: [0; 64], inverse: [0; 64], fields: [0; 6], shape: None, enabled: 0 } }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveBody {
    /// 変換行列 64 バイト。
    pub transform: [u8; 64],
    /// 逆行列 64 バイト。
    pub inverse: [u8; 64],
    /// 4 バイトフィールド 6 個 (11c, 12c, 130, 104, 108, 0f8 の順)。
    pub fields: [u32; 6],
    /// 形状識別子 (無ければ保存しない)。
    pub shape: Option<u32>,
    /// 有効バイト。
    pub enabled: u8,
}
/// 本体保存: 基底シームの後、変換・逆行列を各 64 バイト、4 バイトフィールド 6 個を順に書き込み、
/// 形状保存シームを呼び、形状があれば有効バイトを 1 バイト書き込む。
pub fn save_body(body: &SaveBody, base: &mut dyn FnMut(), write: &mut dyn FnMut(u32, u32), save_shape: &mut dyn FnMut(Option<u32>)) {
    base();
    write(64, 0);
    write(64, 1);
    for (index, _) in body.fields.iter().enumerate() {
        write(4, 2 + index as u32);
    }
    save_shape(body.shape);
    if body.shape.is_some() {
        write(1, 8);
    }
}

/// 判定対象ノード F。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagNode {
    /// オフセット 0xb4 相当の浮動小数。
    pub value_b4: f32,
}
/// 判定対象ノード B。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeB {
    /// F への参照。
    pub node: Option<FlagNode>,
    /// フラグバイト (オフセット 0x1d)。
    pub flag1d: u8,
}
/// 判定対象ノード C。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeC {
    /// F への参照。
    pub node: Option<FlagNode>,
}
/// 呼び出し後に参照先をたどってフラグを立てる対象。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlagProbe {
    /// B への参照 (オフセット 0x08)。
    pub node_b: Option<NodeB>,
    /// C への参照 (オフセット 0x0c)。
    pub node_c: Option<NodeC>,
}
impl FlagProbe {
    /// 先に呼び出しシームを実行する。B があればその F を、無ければ C の F を取り、
    /// F が存在し値が 0.0 でなければ B のフラグへ 1 を格納する。
    pub fn probe(&mut self, arg: i32, call: &mut dyn FnMut(i32)) {
        call(arg);
        let value_b4: Option<f32> = if let Some(b) = &self.node_b {
            b.node.map(|f| f.value_b4)
        } else {
            self.node_c.as_ref().and_then(|c| c.node).map(|f| f.value_b4)
        };
        if let Some(v) = value_b4 {
            if v != 0.0 {
                if let Some(b) = &mut self.node_b {
                    b.flag1d = 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn script_target_with_inner() {
        let s = ScriptTargetSource { inner: Some(ScriptTargetInner { value34: 3.0, values: [1.0, 2.0, 3.0, 4.0], position30: 5.0 }) };
        let mut out = ScriptTargetOutput::default();
        s.write_output(&mut out, &[9.0; 4], &mut |_| {});
        assert_eq!((out.out24, out.out10, out.out1c, out.out20), (3.0, 1.0, 4.0, 5.0));
    }
    #[test] fn script_target_fallback() {
        let s = ScriptTargetSource { inner: None };
        let mut out = ScriptTargetOutput::default();
        s.write_output(&mut out, &[9.0, 8.0, 7.0, 6.0], &mut |_| {});
        assert_eq!((out.out24, out.out14, out.out20), (0.0, 8.0, 0.0));
    }
    #[test] fn sub_data_reads_advance() {
        let mut d = SubData { field18: 42, ..Default::default() };
        let mut st = ReadStreamState::default();
        let order = std::cell::RefCell::new(Vec::new());
        load_sub_data(&mut d, &mut st, &mut || order.borrow_mut().push(0), &mut |v| order.borrow_mut().push(v as i32), &mut |_, len| len);
        assert_eq!(*order.borrow(), [0, 42]);
        assert_eq!(st.position, 5);
    }
    #[test] fn constraint_load_order() {
        let log = std::cell::RefCell::new(Vec::new());
        load_constraint_data(0, &mut || log.borrow_mut().push(0), &mut |a| log.borrow_mut().push(if a { 1 } else { 2 }), &mut |a| log.borrow_mut().push(if a { 3 } else { 4 }), &mut |i| log.borrow_mut().push(10 + i as i32));
        assert_eq!(*log.borrow(), [0, 1, 2, 3, 4, 10, 11, 12, 13, 14]);
        let log2 = std::cell::RefCell::new(Vec::new());
        save_constraint_data(1, &mut || {}, &mut |_| log2.borrow_mut().push(99), &mut |len, tag| log2.borrow_mut().push((len * 100 + tag) as i32));
        assert_eq!(*log2.borrow(), [4800, 4801, 402, 403, 404, 405, 406]);
    }
    #[test] fn body_save_sequence() {
        let b = SaveBody { shape: Some(1), ..Default::default() };
        let mut log = Vec::new();
        save_body(&b, &mut || {}, &mut |len, tag| log.push((len, tag)), &mut |_| {});
        assert_eq!(log, [(64, 0), (64, 1), (4, 2), (4, 3), (4, 4), (4, 5), (4, 6), (4, 7), (1, 8)]);
    }
    #[test] fn flag_probe_sets_only_when_nonzero() {
        let mut p = FlagProbe { node_b: Some(NodeB { node: Some(FlagNode { value_b4: 2.0 }), flag1d: 0 }), node_c: None };
        p.probe(1, &mut |_| {});
        assert_eq!(p.node_b.as_ref().unwrap().flag1d, 1);
        let mut q = FlagProbe { node_b: None, node_c: Some(NodeC { node: Some(FlagNode { value_b4: 0.0 }) }) };
        q.probe(1, &mut |_| {});
        assert!(q.node_b.is_none());
    }
}
