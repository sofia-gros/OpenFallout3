//! B020: 6 次元行列演算とボックス同士の衝突
//! エージェント登録の下書き（Havok 系）。
//!
//! 計算順序は台帳要素トレース通り。未モデル化の相手先はシームで受ける。

// ---------------------------------------------------------------------------
// 6 次元行列
// ---------------------------------------------------------------------------

/// 6 次元行列のブロック（12 成分）。
pub type MatrixBlock = [f32; 12];

/// 転置しながらのブロックコピー。
///
/// 出力の [0][0] へ入力 [0][0]、[0][1] へ入力 [1][0]、[1][0] へ
/// 入力 [0][1]、[1][1] へ入力 [1][1] を、それぞれブロック単位で
/// そのまま移す（ブロック内転置はしない）。
pub fn matrix6_set_from_transposed(out: &mut [[MatrixBlock; 2]; 2], input: &[[MatrixBlock; 2]; 2]) {
    out[0][0] = input[0][0];
    out[0][1] = input[1][0];
    out[1][0] = input[0][1];
    out[1][1] = input[1][1];
}

/// 6 次元行列同士の積（ブロック 2×2 形式）。
///
/// 外側 2 回・内側 2 回のループで、各回カーネルシームを 2 度呼ぶ:
/// 1 度目は作業領域へ（左ブロックの先頭成分と右ブロック列）、
/// 2 度目は出力位置へ（左ブロックの後半と右ブロック列の後半）。
/// その後、作業領域の 12 成分を出力の 12 成分へ順に加える。
/// 出力カーソルは内側ループごとに 12、左カーソルは外側ループ
/// ごとに 24、右カーソルは内側ループごとに 12 進む。
/// カーネルシームは (出力 12 成分, 左成分列, 右成分列) を受け取る。
pub fn matrix6_multiply(
    dest: &mut [f32; 48],
    source: &[f32; 48],
    rhs: &[f32; 48],
    kernel: &dyn Fn(&mut [f32; 12], &[f32], &[f32]),
) {
    let mut source_offset = 0usize;
    let mut output_offset = 6usize;
    for _ in 0..2 {
        let mut right_offset = 0usize;
        for _ in 0..2 {
            let mut temporary = [0.0f32; 12];
            kernel(&mut temporary, &source[source_offset..], &rhs[right_offset..]);
            let first = output_offset - 6;
            let mut block = [0.0f32; 12];
            kernel(
                &mut block,
                &source[source_offset + 12..],
                &rhs[right_offset + 24..],
            );
            for k in 0..12 {
                dest[first + k] = block[k] + temporary[k];
            }
            right_offset += 12;
            output_offset += 12;
        }
        source_offset += 24;
    }
}

/// 6 成分ブロック群（4 成分×6）のモデル。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct VectorBlock6 {
    /// 成分群 0。
    pub f0: [f32; 4],
    /// 成分群 1。
    pub f1: [f32; 4],
    /// 成分群 2。
    pub f2: [f32; 4],
    /// 成分群 3。
    pub f3: [f32; 4],
    /// 成分群 4。
    pub f4: [f32; 4],
    /// 成分群 5。
    pub f5: [f32; 4],
}

/// ブロック群の加算。
///
/// 前半 3 群は通常加算、後半 3 群は 4 成分加算で、いずれも成分ごとの
/// 加算としてモデル化する（両者の差は検証段階で確定する事項として
/// ここでは同じ成分加算に写す）。
pub fn vector_block6_add(dst: &mut VectorBlock6, src: &VectorBlock6) {
    let groups: [(&mut [f32; 4], &[f32; 4]); 6] = [
        (&mut dst.f0, &src.f0),
        (&mut dst.f1, &src.f1),
        (&mut dst.f2, &src.f2),
        (&mut dst.f3, &src.f3),
        (&mut dst.f4, &src.f4),
        (&mut dst.f5, &src.f5),
    ];
    for (d, s) in groups {
        for k in 0..4 {
            d[k] += s[k];
        }
    }
}

/// 12 ベクトル（4 成分）の減算。
///
/// 先頭 3 本と次の 3 本をグループ減算、残り 6 本を個別減算する
/// 順序で、いずれも成分ごとの減算を行う。
pub fn vectors12_subtract(dst: &mut [[f32; 4]; 12], src: &[[f32; 4]; 12]) {
    for i in 0..12 {
        for k in 0..4 {
            dst[i][k] -= src[i][k];
        }
    }
}

/// 6 次元行列による 2 ベクトルの変換。
///
/// 各出力ベクトルは、入力ベクトルの成分を放送したものと行列行との
/// 積和である。第 1 出力には後半ブロックで計算した値が先に格納され、
/// その後前半ブロックの結果が加えられる。第 2 出力は後半ブロックの
/// 結果へ前半ブロックの結果を加えたものになる。成分の放送順序は
/// y（添字 1）、x（添字 0）、z（添字 2）の順に積を累積する。
pub fn matrix6_transform_vectors(
    matrix: &[[f32; 4]; 12],
    vectors: &[[f32; 4]; 2],
) -> [[f32; 4]; 2] {
    let combine = |v: &[f32; 4], rows: &[[f32; 4]; 12], base: usize| -> [f32; 4] {
        let mut acc = [0.0f32; 4];
        for k in 0..4 {
            acc[k] = v[1] * rows[base + 1][k];
            acc[k] += v[0] * rows[base][k];
            acc[k] += v[2] * rows[base + 2][k];
        }
        acc
    };
    let a = combine(&vectors[0], matrix, 0);
    let b = combine(&vectors[1], matrix, 3);
    let d = combine(&vectors[0], matrix, 6);
    let e = combine(&vectors[1], matrix, 9);
    let mut out = [[0.0f32; 4]; 2];
    for k in 0..4 {
        out[0][k] = b[k] + a[k];
        out[1][k] = e[k] + d[k];
    }
    out
}

// ---------------------------------------------------------------------------

// ボックス同士の衝突エージェント
// ---------------------------------------------------------------------------

/// エージェント関数群のモデル。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentFuncs {
    /// 生成関数の識別トークン。
    pub create: u32,
    /// 問い合わせ関数の識別トークン。
    pub query: u32,
    /// 取得関数の識別トークン。
    pub get: u32,
    /// 線形キャスト関数の識別トークン。
    pub linear_cast: u32,
    /// フラグ 1。
    pub flag_a: u8,
    /// フラグ 2。
    pub flag_b: u8,
    /// 反転フラグ。
    pub is_flipped: bool,
    /// 予測フラグ。
    pub is_predictive: bool,
}

/// ボックスエージェント関数群の組み立て。
///
/// 2 つのフラグを 0 にした後、関数群設定シームで 4 関数を入れ、
/// レジストリ登録シームへ (関数群, 2, 2) を渡す。関数トークンは
/// 引数で受ける。
pub fn register_box_box_agent(
    tokens: (u32, u32, u32, u32),
    register: &dyn Fn(AgentFuncs, u32, u32),
) -> AgentFuncs {
    let funcs = AgentFuncs {
        create: tokens.0,
        query: tokens.1,
        get: tokens.2,
        linear_cast: tokens.3,
        flag_a: 0,
        flag_b: 0,
        is_flipped: false,
        is_predictive: false,
    };
    register(funcs, 2, 2);
    funcs
}

/// 静的衝突エージェントの登録。
///
/// 関数群は静的用の 4 関数（引数で受ける）で、反転フラグは偽、
/// 予測フラグは真。ディスパッチャ登録シームへ (関数群, 1, 1)
/// を渡す。
pub fn register_static_collision_agent(
    tokens: (u32, u32, u32, u32),
    register: &dyn Fn(AgentFuncs, u32, u32),
) -> AgentFuncs {
    let funcs = AgentFuncs {
        create: tokens.0,
        query: tokens.1,
        get: tokens.2,
        linear_cast: tokens.3,
        flag_a: 0,
        flag_b: 0,
        is_flipped: false,
        is_predictive: true,
    };
    register(funcs, 1, 1);
    funcs
}

/// エントリ一括ディスパッチと自己破棄。
///
/// 各エントリの所有者オフセットと引数で対象シームを順に呼び、
/// 最後に破棄印を立てる。戻り値は呼び出し回数。
pub fn dispatch_entries_and_delete(
    entries: &[i32],
    target_call: &dyn Fn(i32, u32),
    arg: u32,
    deleted: &mut bool,
) -> usize {
    for entry in entries {
        target_call(*entry, arg);
    }
    *deleted = true;
    entries.len()
}

/// 生成されたボックスエージェントのモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpawnedBoxAgent {
    /// サイズフィールド（0x50）。
    pub size_field: u16,
    /// フラグフィールド（1）。
    pub flag_field: u16,
    /// 第 4 引数の識別トークン。
    pub arg_token: u32,
    /// 仮想関数テーブルの識別トークン。
    pub vtable_token: u32,
}

/// ボックスエージェントの生成（制限チェック付き）。
///
/// 生成元値が、第 1 オブジェクトの係数フィールド×係数定数
/// （引数で受ける）以上なら代替生成シームへ転送する。第 2
/// オブジェクトについても同じ判定を行う。両方を下回れば
/// 確保シーム（0x50, 0x1f）で生成し、フィールドを設定して
/// サブ構築シームを呼び、生成物を返す。
#[allow(clippy::too_many_arguments)]
pub fn create_box_agent_or_fallback(
    source_value: f32,
    first_factor: f32,
    second_factor: f32,
    factor_constant: f32,
    arg_token: u32,
    allocate: &dyn Fn(u32, u32) -> Option<SpawnedBoxAgent>,
    sub_construct: &dyn Fn(&mut SpawnedBoxAgent),
    fallback: &dyn Fn() -> Option<SpawnedBoxAgent>,
) -> Option<SpawnedBoxAgent> {
    let limit = first_factor * factor_constant;
    if source_value >= limit {
        return fallback();
    }
    let limit = second_factor * factor_constant;
    if source_value >= limit {
        return fallback();
    }
    let mut spawned = allocate(0x50, 0x1f)?;
    spawned.size_field = 0x50;
    spawned.flag_field = 1;
    spawned.arg_token = arg_token;
    spawned.vtable_token = 0x00e7f32c;
    sub_construct(&mut spawned);
    Some(spawned)
}
