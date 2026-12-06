//! ライト色設定とパスエントリ構築の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

use super::b022_shader_d::Rgba;

/// ライト行列の読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct LightMatrix {
    /// 環境色。
    pub ambient: [f32; 3],
    /// もう一方の色（kA の第 4 成分に使う）。
    pub other: [f32; 3],
    /// 倍率。
    pub scale: f32,
    /// 本体色。
    pub color: [f32; 3],
}

/// ライトプロパティの読み取りモデル。
#[derive(Debug, Clone, Copy)]
pub struct LightProp {
    /// 行列。
    pub matrix: LightMatrix,
    /// 乗算係数。
    pub mult: f32,
    /// アルファ。
    pub alpha: f32,
}

/// ライト色設定シームの記録。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LightColorOp {
    /// 既定色を設定する。
    SetDefault {
        /// 対象ライト番号。
        index: u32,
        /// 既定色。
        color: Rgba,
    },
    /// 色ペアを設定する。
    SetPair {
        /// 対象ライト番号。
        index: u32,
        /// 第 1 色（環境色＋other.r）。
        a: Rgba,
        /// 第 2 色（本体色のスケール結果＋alpha）。
        b: Rgba,
    },
}

/// ライト色を設定する。
///
/// 番号 20 以上は即終了。プロパティが無ければ既定色を設定して終了。
/// 強度が 1.0 未満なら第 2 色は既定色、そうでなければ行列倍率を
/// （必要ならクランプシーム経由で）強度と乗算係数でスケールして
/// 本体色へ掛ける。第 2 色のアルファはプロパティのアルファ。
pub fn set_light_color<ClampUnit, Sink>(
    index: u32,
    prop: Option<&LightProp>,
    intensity: f32,
    default_color: Rgba,
    skip_clamp: bool,
    clamp_unit: ClampUnit,
    sink: &mut Sink,
) where
    ClampUnit: Fn(f32, f32) -> f32,
    Sink: FnMut(LightColorOp),
{
    if index >= 20 {
        return;
    }
    let Some(prop) = prop else {
        sink(LightColorOp::SetDefault {
            index,
            color: default_color,
        });
        return;
    };
    let m = &prop.matrix;
    let ka: Rgba = [m.ambient[0], m.ambient[1], m.ambient[2], m.other[0]];
    let mut kb: Rgba;
    if intensity < 1.0 {
        kb = default_color;
    } else {
        let mut scale = m.scale;
        if !skip_clamp {
            scale = clamp_unit(1.0, scale);
        }
        scale = scale * intensity;
        scale = scale * prop.mult;
        kb = [m.color[0] * scale, m.color[1] * scale, m.color[2] * scale, 0.0];
    }
    kb[3] = prop.alpha;
    sink(LightColorOp::SetPair { index, a: ka, b: kb });
}

/// パスエントリ構築の入力ノード（反復順のモデル）。
#[derive(Debug, Clone, Copy)]
pub struct EntryNode {
    /// 既定ベクトルと一致するか（isDef）。
    pub is_defined: bool,
}

/// パスエントリ追加シームの記録。
#[derive(Debug, Clone, PartialEq)]
pub enum EntryOp {
    /// エントリを追加する。
    Add {
        /// 第 1 引数。
        a0: i32,
        /// エントリ識別子。
        id: i32,
        /// 第 3 引数。
        v2: i32,
        /// 第 4 引数。
        v3: i32,
        /// 第 5 引数。
        a1: i32,
        /// ノード p（添字、無ければ None）。
        p: Option<usize>,
        /// ノード q。
        q: Option<usize>,
        /// ノード r。
        r: Option<usize>,
    },
    /// 直前エントリの補助フィールドへ 9 を書く。
    MarkLast,
}

/// パスエントリを構築する。
///
/// ノード列を 3 回たどり、各回「最初に現れる未定義でないノード」を
/// p, q, r とする（q と r は前回の位置から 1 つ進めてから探す）。
/// スロット数（シーム）を 7 で頭打ちにした n から識別子を作る:
/// p が無い場合は n*8+0x1f7、ある場合は n*8+0x1fb。調整フラグで +1、
/// フラグ 0x100000 で +2。モード 1 では追加シームを呼び、そうで
/// なければ件数だけ数える。最後に、モード 1 かつ全体バイトが非 0
/// かつフラグ 0x4000 が無い場合、識別子 0x230 の追加エントリを
/// 出して印を付ける（それ以外は件数を増やす）。出力フラグは常に 0。
#[allow(clippy::too_many_arguments)]
pub fn build_pass_entries<SlotCount, Sink>(
    nodes: &[EntryNode],
    flags: u32,
    mode: u8,
    adjust: bool,
    a0: i32,
    a1: i32,
    global_byte_nonzero: bool,
    slot_count: SlotCount,
    count: &mut u32,
    out_flag: &mut u8,
    sink: &mut Sink,
) where
    SlotCount: Fn() -> u16,
    Sink: FnMut(EntryOp),
{
    // 反復子は「現在位置のノード」を保持する。seek は、必要なら
    // 1 つ進めてから、定義済みノードを読み飛ばして止まる。
    fn seek(current: &mut Option<usize>, nodes: &[EntryNode], advance_first: bool) -> Option<usize> {
        if advance_first {
            *current = current.and_then(|i| {
                if i + 1 < nodes.len() {
                    Some(i + 1)
                } else {
                    None
                }
            });
        }
        while let Some(i) = *current {
            if nodes[i].is_defined {
                *current = if i + 1 < nodes.len() {
                    Some(i + 1)
                } else {
                    None
                };
            } else {
                break;
            }
        }
        *current
    }
    let mut current = if nodes.is_empty() { None } else { Some(0) };
    // 1 回目は先頭から、2・3 回目は 1 つ進めてから探す。
    let p = seek(&mut current, nodes, false);
    let q = seek(&mut current, nodes, true);
    let r = seek(&mut current, nodes, true);
    let s = slot_count();
    let n: i32 = if s < 7 { s as i32 } else { 7 };
    let f = (flags & 0x100000) > 0;
    if p.is_none() {
        let mut id = n * 8 + 0x1f7;
        if adjust {
            id += 1;
        }
        if f {
            id += 2;
        }
        if mode == 1 {
            sink(EntryOp::Add {
                a0,
                id,
                v2: 1,
                v3: 1,
                a1,
                p: None,
                q: None,
                r: None,
            });
        } else {
            *count += 1;
        }
    } else {
        let mut id = n * 8 + 0x1fb;
        if adjust {
            id += 1;
        }
        if f {
            id += 2;
        }
        if mode == 1 {
            sink(EntryOp::Add {
                a0,
                id,
                v2: 1,
                v3: 4,
                a1,
                p,
                q,
                r,
            });
        } else {
            *count += 1;
        }
    }
    *out_flag = 0;
    if mode == 1 && global_byte_nonzero && !((flags & 0x4000) > 0) {
        sink(EntryOp::Add {
            a0,
            id: 0x230,
            v2: 0,
            v3: 1,
            a1,
            p: None,
            q: None,
            r: None,
        });
        sink(EntryOp::MarkLast);
    } else {
        *count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_color_default_and_scaled() {
        let mut ops = Vec::new();
        set_light_color(20, None, 1.0, [1.0, 1.0, 1.0, 1.0], true, |_, v| v, &mut |op| ops.push(op));
        assert!(ops.is_empty());
        set_light_color(2, None, 1.0, [1.0, 2.0, 3.0, 4.0], true, |_, v| v, &mut |op| ops.push(op));
        assert_eq!(
            ops,
            vec![LightColorOp::SetDefault {
                index: 2,
                color: [1.0, 2.0, 3.0, 4.0]
            }]
        );
        let prop = LightProp {
            matrix: LightMatrix {
                ambient: [0.1, 0.2, 0.3],
                other: [0.4, 0.0, 0.0],
                scale: 2.0,
                color: [1.0, 0.5, 0.25],
            },
            mult: 3.0,
            alpha: 0.9,
        };
        let mut ops2 = Vec::new();
        set_light_color(1, Some(&prop), 0.5, [7.0, 7.0, 7.0, 7.0], true, |_, v| v, &mut |op| ops2.push(op));
        // 強度 0.5 < 1.0 なので第 2 色は既定色、ただし alpha は 0.9。
        assert_eq!(
            ops2,
            vec![LightColorOp::SetPair {
                index: 1,
                a: [0.1, 0.2, 0.3, 0.4],
                b: [7.0, 7.0, 7.0, 0.9],
            }]
        );
    }

    #[test]
    fn entry_ids_follow_node_presence() {
        let nodes = [EntryNode { is_defined: true }, EntryNode { is_defined: false }];
        let mut count = 0u32;
        let mut flag = 9u8;
        let mut ops = Vec::new();
        build_pass_entries(&nodes, 0, 1, false, 5, 6, false, || 3, &mut count, &mut flag, &mut |op| ops.push(op));
        // p は添字 1（未定義でない最初のノード）、id = 3*8+0x1fb = 0x213。
        assert_eq!(flag, 0);
        match &ops[0] {
            EntryOp::Add { id, p, .. } => {
                assert_eq!(*id, 0x213);
                assert_eq!(*p, Some(1));
            }
            _ => panic!("add expected"),
        }
        // モード 1 かつ全体バイト 0 なので末尾で件数が増える。
        assert_eq!(count, 1);
    }
}
