//! MOPP 構築アセンブラの方向テーブル、歩行系の分岐骨格、
//! MOPP バイトコード解釈 (find-all) の下書き。

/// 方向エントリ。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct DirectionEntry {
    /// 方向ベクトル。
    pub vector: [f32; 3],
    /// 分割オフセット。
    pub split_offset: f32,
    /// 自分の添字。
    pub index: i32,
}

/// 13 方向の種テーブル（G032:308 の初期化部）。
/// ベクトルは正規化され、添字が振られる。オフセット列は原典の定数列そのまま。
pub fn seed_directions() -> [DirectionEntry; 13] {
    let raw: [([f32; 3], f32); 13] = [
        ([1.0, 0.0, 0.0], 0.0), ([0.0, 1.0, 0.0], 0.0), ([0.0, 0.0, 1.0], 0.0),
        ([0.0, 1.0, 1.0], 0.2), ([1.0, 0.0, 1.0], 0.2), ([1.0, 1.0, 0.0], 0.2),
        ([0.0, 1.0, -1.0], 0.25), ([1.0, 0.0, -1.0], 0.25), ([1.0, -1.0, 0.0], 0.25),
        ([1.0, 1.0, 1.0], 0.3), ([1.0, 1.0, -1.0], 0.32), ([1.0, -1.0, 1.0], 0.32),
        ([1.0, -1.0, -1.0], 0.34),
    ];
    let mut out = [DirectionEntry::default(); 13];
    for (i, (v, off)) in raw.iter().enumerate() {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        out[i] = DirectionEntry {
            vector: [v[0] / len, v[1] / len, v[2] / len],
            split_offset: *off,
            index: i as i32,
        };
    }
    out
}

/// 設定レコード（G032:307 のコピー対象）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AssemblerSettings {
    /// 位置 x。
    pub x: f32, /// 位置 y。
    pub y: f32, /// 位置 z。
    pub z: f32,
    /// 予備値 0。
    pub a0: f32, /// 予備値 1。
    pub a1: f32, /// 予備値 2。
    pub a2: f32, /// 予備値 3。
    pub a3: f32,
    /// 整数値（元オフセット 0x20 相当）。
    pub i20: i32,
    /// 真偽値（元オフセット 0x24 相当）。
    pub b24: bool,
}

/// 設定をアセンブラ側レコードへ成分順にコピーする（G032:307）。
pub fn copy_settings(dst: &mut AssemblerSettings, src: &AssemblerSettings) {
    dst.x = src.x; dst.y = src.y; dst.z = src.z;
    dst.a0 = src.a0; dst.a1 = src.a1; dst.a2 = src.a2; dst.a3 = src.a3;
    dst.i20 = src.i20; dst.b24 = src.b24;
}

/// 歩行ノードの要約。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkNode {
    /// 終端フラグ。
    pub terminal: bool,
    /// 子を持つフラグ。
    pub has_children: bool,
    /// 第一子を表す値（0 は無し）。
    pub child_a: i32,
    /// 第二子を表す値（0 は無し）。
    pub child_b: i32,
    /// グループ値（負なら未設定）。
    pub group_value: i32,
}

/// 歩行状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkState {
    /// 位置。
    pub pos: i32,
    /// 処理済みフラグ。
    pub flag: bool,
}

/// 歩行の再帰シーム。
pub trait WalkSeam {
    /// 子ノードを再帰歩行する。
    fn walk_child(&mut self, child: i32, state: &WalkState) -> i32;
    /// 終端ノードの評価シーム。
    fn evaluate_leaf(&mut self, node: &WalkNode, state: &WalkState) -> i32;
    /// 子持ちノードの仕上げシーム。負なら未処理。
    fn finish_branch(&mut self, node: &WalkNode, state: &WalkState, r1: i32, r2: i32) -> i32;
}

/// ノード歩行（G032:309 の分岐骨格）。
/// 終端なら 3。区間条件を満たす再試行ループはシーム側の反復に委ね、
/// ここでは子持ち／葉の分岐と戻り値の合成を写す。
pub fn walk_node<S: WalkSeam>(seam: &mut S, node: &WalkNode, state: &WalkState) -> i32 {
    if node.terminal { return 3; }
    if node.has_children {
        let mut r1 = -1i32;
        if node.child_a != 0 {
            r1 = seam.walk_child(node.child_a, state);
        }
        if node.child_b != 0 {
            let r2 = seam.walk_child(node.child_b, state);
            if r2 >= 0 {
                if r1 >= 0 { return seam.finish_branch(node, state, r1, r2); }
                return -1;
            }
        }
        return -1;
    }
    let _ = seam.evaluate_leaf(node, state);
    -1
}

/// 採番コンテキスト（G032:310）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NumberingContext {
    /// 番号付けが有効かどうか。
    pub enabled: bool,
    /// 出力列 (first, second)。
    pub output: Vec<(i32, i32)>,
}

/// 採番対象ノード。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NumberingNode {
    /// グループ値（負なら引数を引き継ぐ）。
    pub group_value: i32,
    /// 葉フラグ。
    pub is_leaf: bool,
    /// 記録スロット。
    pub recorded: i32,
    /// 結果スロット。
    pub result_index: i32,
    /// 次要素へのリンク値。
    pub link: i32,
    /// 右子。
    pub right: Option<Box<NumberingNode>>,
    /// 左子。
    pub left: Option<Box<NumberingNode>>,
}

/// ノード木へ連番を振る（G032:310）。
/// 葉では (group<<8)|index を出力し、リンクを進める。子は右→左の順。
/// グループ値が負でなければ引数の index を返し、負なら更新後の index を返す。
pub fn number_nodes(ctx: &mut NumberingContext, node: &mut NumberingNode, group: i32, index: i32) -> i32 {
    let incoming_index = index;
    let g = node.group_value;
    let mut group = group;
    let mut index = index;
    if g >= 0 { group = g; index = 0; }
    if ctx.enabled { node.recorded = index; }
    if node.is_leaf {
        if ctx.enabled {
            let second = (group << 8) | index;
            ctx.output.push((node.link, second));
            node.link = index;
            index += 1;
        }
    } else {
        if let Some(right) = node.right.as_mut() { index = number_nodes(ctx, right, group, index); }
        if let Some(left) = node.left.as_mut() { index = number_nodes(ctx, left, group, index); }
    }
    if ctx.enabled { node.recorded = 0; node.result_index = index; }
    if node.group_value < 0 { index } else { incoming_index }
}

/// MOPP 問い合わせ状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MoppQueryState {
    /// プリミティブオフセット。
    pub primitive_offset: u32,
    /// プロパティ列（4 本）。
    pub properties: [u32; 4],
}

fn read_big16(p: &[u8]) -> u32 { ((p[0] as u32) << 8) | p[1] as u32 }
fn read_big24(p: &[u8]) -> u32 { ((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32 }
fn read_big32(p: &[u8]) -> u32 { (read_big16(p) << 16) | read_big16(&p[2..]) }

/// MOPP バイトコードを解釈し、到達したプリミティブを全て集める（G032:373）。
/// 終端命令 (0x50..=0x53, 0x30..=0x4f) で 1 件記録して戻る。
/// 命令 0 で終了。未知命令は記録せず読み飛ばしとして次へ進まず終了する
/// （原典はログを出してループ継続だが、ここでは安全のため終了として明示する部分着地）。
pub fn mopp_find_all(current: &MoppQueryState, program: &[u8], results: &mut Vec<u32>) {
    let mut local = *current;
    let mut current_ref = current;
    let mut pc = 0usize;
    // ローカルコピーへ切り替えたかどうか（原典の current != &local 判定）。
    let mut using_local = false;
    loop {
        if pc >= program.len() { return; }
        let op = program[pc];
        let mut primitive: Option<u32> = None;
        match op {
            0x10..=0x1c => { pc += program[pc + 3] as usize + 4; }
            0x20..=0x22 => { pc += program[pc + 2] as usize + 3; }
            0x23..=0x25 => { pc += read_big16(&program[pc + 5..]) as usize + 7; }
            0x29..=0x2b => { pc += 7; }
            5 => { pc += program[pc + 1] as usize + 2; }
            6 => { pc += read_big16(&program[pc + 1..]) as usize + 3; }
            7 => { pc += read_big24(&program[pc + 1..]) as usize + 4; }
            1..=4 => { pc += 4; }
            9 => {
                if !using_local { local = *current_ref; using_local = true; }
                local.primitive_offset += program[pc + 1] as u32;
                pc += 2;
            }
            10 => {
                if !using_local { local = *current_ref; using_local = true; }
                local.primitive_offset += read_big16(&program[pc + 1..]);
                pc += 3;
            }
            11 => {
                if !using_local { local = *current_ref; using_local = true; }
                local.primitive_offset = read_big32(&program[pc + 1..]);
                pc += 5;
            }
            0x26..=0x28 => { pc += 3; }
            0x60..=0x63 => {
                let property = program[pc + 1] as u32;
                pc += 2;
                local.properties[(op - 96) as usize] = property;
                let value = local.properties[0];
                if !using_local { local = *current_ref; using_local = true; }
                local.properties[0] = value;
            }
            0x64..=0x67 => {
                // 語デコード: ビッグエンディアン 2 バイトをプロパティへ。
                local.properties[(op - 100) as usize] = read_big16(&program[pc + 1..]);
                pc += 3;
                let value = local.properties[0];
                if !using_local { local = *current_ref; using_local = true; }
                local.properties[0] = value;
            }
            0x68..=0x6b => {
                local.properties[(op - 104) as usize] = read_big32(&program[pc + 1..]);
                pc += 5;
                let value = local.properties[0];
                if !using_local { local = *current_ref; using_local = true; }
                local.properties[0] = value;
            }
            0 => return,
            0x50 => { primitive = Some(program[pc + 1] as u32); }
            0x51 => { primitive = Some(read_big16(&program[pc + 1..])); }
            0x52 => { primitive = Some(read_big24(&program[pc + 1..])); }
            0x53 => {
                let hi = read_big16(&program[pc + 1..]) << 16;
                let b3 = (program[pc + 3] as u32) << 8;
                let b4 = program[pc + 4] as u32 + hi;
                primitive = Some(b4 + b3);
            }
            0x30..=0x4f => { primitive = Some((op - 0x30) as u32); }
            _ => return,
        }
        if let Some(mut prim) = primitive {
            let base = if using_local { &local } else { current_ref };
            prim += base.primitive_offset;
            results.push(prim);
            return;
        }
        let _ = &mut current_ref;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directions_are_normalized() {
        let d = seed_directions();
        assert_eq!(d[0].vector, [1.0, 0.0, 0.0]);
        assert!((d[3].vector[1] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert_eq!(d[12].split_offset, 0.34);
        assert_eq!(d[12].index, 12);
    }
    #[test]
    fn mopp_terminal_and_offset() {
        let state = MoppQueryState::default();
        let mut results = vec![];
        // 命令 9 でオフセット +5、終端 0x35 でプリミティブ 5 → 合計 10。
        mopp_find_all(&state, &[9, 5, 0x35], &mut results);
        assert_eq!(results, vec![10]);
        let mut r2 = vec![];
        mopp_find_all(&state, &[0x51, 0x12, 0x34], &mut r2);
        assert_eq!(r2, vec![0x1234]);
        let mut r3 = vec![];
        mopp_find_all(&state, &[0x10, 0, 0, 2, 0x30], &mut r3);
        assert_eq!(r3, vec![]); // スキップで終端命令を飛び越える
        let mut r4 = vec![];
        mopp_find_all(&state, &[0x10, 0, 0, 0, 0x30], &mut r4);
        assert_eq!(r4, vec![0]);
    }
    #[test]
    fn numbering_leaf_pushes_output() {
        let mut ctx = NumberingContext { enabled: true, output: vec![] };
        let mut node = NumberingNode { group_value: -1, is_leaf: true, link: 42, ..Default::default() };
        let ret = number_nodes(&mut ctx, &mut node, 3, 7);
        assert_eq!(ctx.output, vec![(42, (3 << 8) | 7)]);
        assert_eq!(node.link, 7);
        assert_eq!(ret, 8);
    }
}
