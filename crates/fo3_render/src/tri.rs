//! # .tri FaceGen モデル (FRTRI003)
//!
//! Fallout 3 の頭部パーツ (頭・目・口・歯・舌・髭) が持つ FaceGen ネイティブ
//! モデルファイルのパーサと評価器。原典バイナリ (`Fallout3.exe` v1.7.0.3)
//! 内蔵の FaceGen TriLoader (`FUN_00be34c0`、f3_decomp でバイト一致確認済み)
//! の読み込み手順をそのまま写したもの:
//!
//! - ヘッダ: マジック `FRTRI003` (8B) + u32×10 {vertices, triangles, quads,
//!   labels, surfaceLabels, textures, flags, morphs, modifiers, extraVertices}
//!   + reserved[16]
//! - 頂点: (vertices + extraVertices) × Vec3 f32 (前半がコア頂点、残りは
//!   モディファイア毎の代替ポーズ頂点)。三角形: triangles × (u32×3)、
//!   四角形: quads × (u32×4)。ラベル: (u32 index, u32 len, name[len] ※NUL
//!   込み長)。サーフェイスラベル: (u32 index, Vec3, u32 len, name[len])
//! - flags&1 のときテクスチャ: textures==0 なら vertices × Vec2、それ以外は
//!   textures × Vec2 + textureTriangles + textureQuads
//! - モーフ: (name, f32 scale, vertices × 3×i16) — コア頂点のみのデルタ
//! - モディファイア: (name, u32 count, count × u32 コア頂点 index) —
//!   全モディファイアの count 合計が extraVertices と一致しなければ
//!   ローダは失敗する (原典の最終検査)
//!
//! ## モーフ/チャンネル名テーブル (原典 exe の .data テーブルで確定)
//! - 音素 @0xF65AA0: `GetPhonemeName(i)` — .lip の phoneme[16] の並び。
//!   exe 表記は `Eee` だが .tri 側のモーフ名は `Ee` (エイリアスとして扱う)。
//! - モディファイア @0xF65A58: `GetModifierName(i)` — .lip の generic[17]
//!   の並び。[14..16] = HeadPitch/Roll/Yaw は頭ボーン回転であり .tri の
//!   モーフ/モディファイアには存在しない (評価では自然に無効)。
//! - 表情 @0xF65A1C: `GetExpressionName(i)` — 感情システム用 (TRDT 感情)。
//!   .lip には含まれない。
//!
//! ## 評価セマンティクス (実データで幾何学的に検証済み)
//! - コア頂点 v: base[v] + Σ (重み × モーフデルタ[v])
//! - モディファイア m の代替頂点 e (コア頂点 c に対応): 評価後のコア位置
//!   out[c] + w_m × (格納位置[e] − 格納位置[c])。w_m = 0 でコアと一致し、
//!   w_m = 1 で格納された代替ポーズになる (瞬き: 蓋頂点が約 0.5 単位沈下)。

use std::io;

/// .lip 音素チャンネル (16) のモーフ名 (原典 exe @0xF65AA0 の並び)。
pub const PHONEME_MORPH_NAMES: [&str; 16] = [
    "Aah", "BigAah", "BMP", "ChJSh", "DST", "Eee", "Eh", "FV", "I", "K", "N", "Oh", "OohQ", "R", "Th",
    "W",
];

/// .lip 汎用チャンネル (17) = モディファイア名 (原典 exe @0xF65A58 の並び)。
pub const MODIFIER_CHANNEL_NAMES: [&str; 17] = [
    "BlinkLeft", "BlinkRight", "BrowDownLeft", "BrowDownRight", "BrowInLeft", "BrowInRight",
    "BrowUpLeft", "BrowUpRight", "LookDown", "LookLeft", "LookRight", "LookUp", "SquintLeft",
    "SquintRight", "HeadPitch", "HeadRoll", "HeadYaw",
];

/// 表情チャンネル (13) のモーフ名 (原典 exe @0xF65A1C の並び)。
pub const EXPRESSION_MORPH_NAMES: [&str; 13] = [
    "Anger", "Fear", "Happy", "Sad", "Surprise", "MoodNeutral", "MoodAfraid", "MoodAnnoyed",
    "MoodCocky", "MoodDrugged", "MoodPleasant", "MoodAngry", "MoodSad",
];

/// TRI モーフ (名前付き頂点デルタ、コア頂点のみ)。
#[derive(Clone, Debug, PartialEq)]
pub struct TriMorph {
    pub name: String,
    /// コア頂点毎のデルタ (f32 化済み = i16 × scale)。
    pub deltas: Vec<[f32; 3]>,
}

/// TRI モディファイア (代替ポーズ頂点グループ)。
#[derive(Clone, Debug, PartialEq)]
pub struct TriModifier {
    pub name: String,
    /// 代替頂点が対応するコア頂点 index 列。
    pub core_indices: Vec<u32>,
    /// `TriModel::vertices` 内でこのグループの代替頂点が始まる位置。
    pub extra_offset: usize,
}

/// パース済み FRTRI003 モデル。
#[derive(Clone, Debug, PartialEq)]
pub struct TriModel {
    /// 全頂点位置 (コア頂点 → モディファイア代替頂点の順)。
    pub vertices: Vec<[f32; 3]>,
    /// コア頂点数 (残りは代替頂点)。
    pub core_count: usize,
    /// コア頂点への三角形 (u32 index)。
    pub triangles: Vec<[u32; 3]>,
    pub quads: Vec<[u32; 4]>,
    pub labels: Vec<(u32, String)>,
    pub surface_labels: Vec<(u32, [f32; 3], String)>,
    /// UV (テクスチャ座標)。flags&1 のときのみ存在。
    pub uvs: Option<Vec<[f32; 2]>>,
    pub texture_triangles: Vec<[u32; 3]>,
    pub texture_quads: Vec<[u32; 4]>,
    pub morphs: Vec<TriMorph>,
    pub modifiers: Vec<TriModifier>,
}

impl TriModel {
    /// 全頂点数 (コア + 代替)。
    pub fn vertex_total(&self) -> usize {
        self.vertices.len()
    }

    /// 名前からモーフを引く (音素 `Eee` は .tri 側の `Ee` に解決する)。
    pub fn morph_index(&self, name: &str) -> Option<usize> {
        if let Some(i) = self.morphs.iter().position(|m| m.name == name) {
            return Some(i);
        }
        if name == "Eee" {
            return self.morphs.iter().position(|m| m.name == "Ee");
        }
        None
    }

    /// 名前からモディファイアグループを引く。
    pub fn modifier_index(&self, name: &str) -> Option<usize> {
        self.modifiers.iter().position(|m| m.name == name)
    }
}

/// 顔アニメーションの重み一式 (原典のチャンネル並び)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FaceMorphWeights {
    /// 音素 16 チャンネル (.lip phoneme)。
    pub phonemes: [f32; 16],
    /// モディファイア 17 チャンネル (.lip generic)。
    pub modifiers: [f32; 17],
    /// 表情 13 チャンネル (感情システム用、.lip には含まれない)。
    pub expressions: [f32; 13],
}

impl FaceMorphWeights {
    /// .lip フレームから重みを構築する (音素 + 汎用→モディファイア)。
    pub fn from_lip_frame(frame: &crate::lip::LipFrame) -> Self {
        Self {
            phonemes: frame.phonemes,
            modifiers: frame.generic,
            expressions: [0.0; 13],
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        let end = self.offset.checked_add(count).ok_or_else(|| invalid("tri: offset overflow"))?;
        let slice = self.bytes.get(self.offset..end).ok_or_else(|| invalid("tri: truncated file"))?;
        self.offset = end;
        Ok(slice)
    }

    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn i16(&mut self) -> io::Result<i16> {
        Ok(i16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn f32(&mut self) -> io::Result<f32> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    /// 原典ローダ形式の名前 (u32 長 ※NUL 込み、長さ 0 なら名前なし)。
    fn name(&mut self) -> io::Result<String> {
        let len = self.u32()? as usize;
        if len == 0 {
            return Ok(String::new());
        }
        let raw = self.take(len)?;
        if len > 1 {
            Ok(String::from_utf8_lossy(&raw[..len - 1]).into_owned())
        } else {
            Ok(String::new())
        }
    }
}

fn invalid(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}

/// FRTRI003 バイト列をパースする。原典ローダと同様、ファイル全体を
/// ちょうど消費し、モディファイア index 合計 == extraVertices を検査する。
pub fn parse_tri_model(bytes: &[u8]) -> io::Result<TriModel> {
    let mut r = Reader::new(bytes);
    if r.take(8)? != b"FRTRI003" {
        return Err(invalid("tri: bad magic (expected FRTRI003)"));
    }
    let n_vertices = r.u32()? as usize;
    let n_triangles = r.u32()? as usize;
    let n_quads = r.u32()? as usize;
    let n_labels = r.u32()? as usize;
    let n_surface_labels = r.u32()? as usize;
    let n_textures = r.u32()? as usize;
    let flags = r.u32()?;
    let n_morphs = r.u32()? as usize;
    let n_modifiers = r.u32()? as usize;
    let n_extra = r.u32()? as usize;
    r.take(16)?; // reserved

    // 巨大な割り当てを避けるため、残量からあり得る上限を検査する。
    let remaining = bytes.len().saturating_sub(r.offset);
    let too_big = n_vertices
        .checked_add(n_extra)
        .map(|t| t.saturating_mul(12) > remaining)
        .unwrap_or(true);
    if too_big {
        return Err(invalid("tri: vertex count exceeds file size"));
    }

    let total_vertices = n_vertices + n_extra;
    let mut vertices = Vec::with_capacity(total_vertices);
    for _ in 0..total_vertices {
        vertices.push([r.f32()?, r.f32()?, r.f32()?]);
    }
    let mut triangles = Vec::with_capacity(n_triangles);
    for _ in 0..n_triangles {
        triangles.push([r.u32()?, r.u32()?, r.u32()?]);
    }
    let mut quads = Vec::with_capacity(n_quads);
    for _ in 0..n_quads {
        quads.push([r.u32()?, r.u32()?, r.u32()?, r.u32()?]);
    }
    let mut labels = Vec::with_capacity(n_labels);
    for _ in 0..n_labels {
        let index = r.u32()?;
        let name = r.name()?;
        labels.push((index, name));
    }
    let mut surface_labels = Vec::with_capacity(n_surface_labels);
    for _ in 0..n_surface_labels {
        let index = r.u32()?;
        let position = [r.f32()?, r.f32()?, r.f32()?];
        let name = r.name()?;
        surface_labels.push((index, position, name));
    }

    let mut uvs = None;
    let mut texture_triangles = Vec::new();
    let mut texture_quads = Vec::new();
    if flags & 1 != 0 {
        if n_textures == 0 {
            let mut v = Vec::with_capacity(n_vertices);
            for _ in 0..n_vertices {
                v.push([r.f32()?, r.f32()?]);
            }
            uvs = Some(v);
        } else {
            let mut v = Vec::with_capacity(n_textures);
            for _ in 0..n_textures {
                v.push([r.f32()?, r.f32()?]);
            }
            uvs = Some(v);
            for _ in 0..n_triangles {
                texture_triangles.push([r.u32()?, r.u32()?, r.u32()?]);
            }
            for _ in 0..n_quads {
                texture_quads.push([r.u32()?, r.u32()?, r.u32()?, r.u32()?]);
            }
        }
    }

    let mut morphs = Vec::with_capacity(n_morphs);
    for _ in 0..n_morphs {
        let name = r.name()?;
        let scale = r.f32()?;
        if !scale.is_finite() {
            return Err(invalid("tri: non-finite morph scale"));
        }
        let mut deltas = Vec::with_capacity(n_vertices);
        for _ in 0..n_vertices {
            deltas.push([r.i16()? as f32 * scale, r.i16()? as f32 * scale, r.i16()? as f32 * scale]);
        }
        morphs.push(TriMorph { name, deltas });
    }

    let mut modifiers = Vec::with_capacity(n_modifiers);
    let mut total = n_vertices;
    for _ in 0..n_modifiers {
        let name = r.name()?;
        let count = r.u32()? as usize;
        let extra_offset = total;
        let mut core_indices = Vec::with_capacity(count);
        for _ in 0..count {
            core_indices.push(r.u32()?);
        }
        total += count;
        modifiers.push(TriModifier { name, core_indices, extra_offset });
    }
    // 原典ローダの最終検査: モディファイア index 合計 + コア頂点数
    // == vertices + extraVertices でなければ読み込み失敗。
    if total != n_vertices + n_extra {
        return Err(invalid("tri: modifier index total != vertices + extraVertices"));
    }
    if r.offset != bytes.len() {
        return Err(invalid("tri: trailing bytes after model"));
    }

    Ok(TriModel {
        vertices, core_count: n_vertices, triangles, quads, labels, surface_labels, uvs,
        texture_triangles, texture_quads, morphs, modifiers,
    })
}

/// 顔アニメーション重みを適用した頂点位置を評価する。
/// `render_base` はレンダーメッシュの現在のバインド位置 (コア+代替の順で
/// `TriModel::vertices` と同じ並び、全頂点分)。長さが合わない場合は複製を返す。
pub fn evaluate_tri_positions(
    model: &TriModel,
    render_base: &[[f32; 3]],
    weights: &FaceMorphWeights,
) -> Vec<[f32; 3]> {
    let total = model.vertex_total();
    if render_base.len() != total {
        return render_base.to_vec();
    }
    let core = model.core_count;
    let mut out = render_base.to_vec();

    // チャンネル → モーフ index の解決 (音素・表情はモーフ名で引く)。
    let mut morph_terms: Vec<(usize, f32)> = Vec::new();
    for (i, w) in weights.phonemes.iter().enumerate() {
        if *w != 0.0 {
            if let Some(mi) = model.morph_index(PHONEME_MORPH_NAMES[i]) {
                morph_terms.push((mi, *w));
            }
        }
    }
    for (i, w) in weights.expressions.iter().enumerate() {
        if *w != 0.0 {
            if let Some(mi) = model.morph_index(EXPRESSION_MORPH_NAMES[i]) {
                morph_terms.push((mi, *w));
            }
        }
    }
    // モディファイアチャンネルのうち、同名モーフが存在するもの
    // (BrowDown* 等) はモーフとして適用する。
    let mut group_terms: Vec<(usize, f32)> = Vec::new();
    for (i, w) in weights.modifiers.iter().enumerate() {
        if *w == 0.0 {
            continue;
        }
        let name = MODIFIER_CHANNEL_NAMES[i];
        if let Some(mi) = model.morph_index(name) {
            morph_terms.push((mi, *w));
        } else if let Some(gi) = model.modifier_index(name) {
            group_terms.push((gi, *w));
        }
    }

    // コア頂点: モーフデルタ加算。
    for (mi, w) in &morph_terms {
        let deltas = &model.morphs[*mi].deltas;
        for v in 0..core {
            for axis in 0..3 {
                out[v][axis] += deltas[v][axis] * w;
            }
        }
    }
    // 代替頂点: 対応コアの評価結果 + モディファイア重み × 格納オフセット。
    // まず全代替頂点をコア評価結果へ寄せ (重み 0 の基準)、グループ毎に
    // 重み分を加算する。
    for group in &model.modifiers {
        for (k, &c) in group.core_indices.iter().enumerate() {
            let e = group.extra_offset + k;
            let c = c as usize;
            if e < total && c < core {
                out[e] = out[c];
            }
        }
    }
    for (gi, w) in &group_terms {
        let group = &model.modifiers[*gi];
        for (k, &c) in group.core_indices.iter().enumerate() {
            let (e, c) = (group.extra_offset + k, c as usize);
            if e < total && c < core {
                for axis in 0..3 {
                    out[e][axis] += (model.vertices[e][axis] - model.vertices[c][axis]) * w;
                }
            }
        }
    }
    out
}
