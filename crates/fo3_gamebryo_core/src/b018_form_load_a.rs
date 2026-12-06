//! 破壊可能オブジェクト・モデル・フォーム値の読み込みの下書き。
//! ファイル読み取りと対象側メソッドはシーム trait で表し、
//! チャンク種別による分岐・バイトスワップ・代入順序を着地する。

/// 読み込みファイルのシーム。
pub trait LoadFile {
    /// 現在チャンク種別を読む。
    fn chunk_type(&mut self) -> u32;
    /// 現在チャンクサイズ。
    fn chunk_size(&self) -> u32;
    /// バイト列を読む（第 2 引数は上限/長さ指定）。
    fn read(&mut self, buf: &mut [u8], arg: u32);
    /// エンディアン変換が必要か。
    fn swapped(&self) -> bool;
    /// 次チャンクへ進めるか。
    fn advance(&mut self) -> bool;
    /// フォーム種別コードを読む（破壊データ用）。
    fn form_kind(&mut self) -> u32;
}

/// 破壊ステージのモデル。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DestructionStage {
    /// 体力。
    pub health: u32,
    /// インデックス。
    pub index: u32,
    /// フラグ。
    pub flags: u32,
    /// ダメージ種別 ID。
    pub damage: u32,
    /// 爆発 ID。
    pub explosion: u32,
    /// 破片 ID。
    pub debris: u32,
    /// 個数。
    pub count: u32,
}

/// 破壊データ本体のモデル。
#[derive(Debug, Clone, Default)]
pub struct DestructionData {
    /// 体力。
    pub health: u32,
    /// ステージ数。
    pub count: u32,
    /// フラグ。
    pub flags: u32,
    /// ステージ列。
    pub stages: Vec<DestructionStage>,
    /// モデル名シームの記録（ステージ番号, 名前バイト列）。
    pub model_names: Vec<(usize, Vec<u8>)>,
}

/// 破壊可能オブジェクトの読み込みイベント。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestructEvent {
    /// オブジェクト初期化シーム。
    InitObject,
    /// 警告シーム（フォーム ID 付き）。
    WarnOldData(u32),
    /// 破棄シーム。
    ResetObject,
    /// ステージ生成シーム（個数）。
    AllocStages(u32),
    /// ステージモデル初期化シーム（ステージ番号）。
    InitStageModel(usize),
    /// モデルデータ適用シーム（ステージ番号）。
    ApplyStageModelData(usize),
    /// モデル読み込みシーム（ステージ番号）。
    LoadStageModel(usize),
}

fn get_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([b[off], b[off + 1], b[off + 2], b[off + 3]])
}
fn put_u32(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// 破壊可能オブジェクトのチャンクを読み込む。
/// 対象かファイルが無ければ即戻る。種別読み→初期化シーム→種別分岐の順。
/// 旧形式 (種別 0x54534544) はヘッダ 8 バイト前提で、サイズ不一致なら警告して戻る。
/// 新形式 (種別 0x44545344) は 20 バイトのディスクステージを読み、範囲外なら戻り、
/// 範囲内ならステージへ転記し、サブチャンクループへ入る（部分着地: サブチャンクの
/// 実処理はイベントシーム）。
#[allow(clippy::too_many_arguments)]
pub fn load_destructible(
    has_obj: bool,
    file: Option<&mut dyn LoadFile>,
    data: &mut DestructionData,
    form_id: u32,
    events: &mut Vec<DestructEvent>,
) {
    let Some(file) = file.filter(|_| has_obj) else { return };
    let ty = file.chunk_type();
    events.push(DestructEvent::InitObject);
    match ty {
        0x5453_4544 => {
            if file.chunk_size() != 8 {
                events.push(DestructEvent::WarnOldData(form_id));
                events.push(DestructEvent::ResetObject);
                return;
            }
            let mut h = [0u8; 12];
            file.read(&mut h, 0);
            let mut health = get_u32(&h, 0);
            if file.swapped() {
                health = health.swap_bytes();
            }
            data.health = health;
            data.count = h[4] as u32;
            data.flags = h[5] as u32;
            if data.count != 0 {
                events.push(DestructEvent::AllocStages(data.count));
                data.stages = vec![DestructionStage::default(); data.count as usize];
            }
        }
        0x4454_5344 => {
            let mut d = [0u8; 20];
            file.read(&mut d, 20);
            // ディスクレイアウト: 先頭から health/index/flags の各 1 バイト相当を
            // 含む 20 バイト。転記対象フィールドは末尾の 4 つの u32 を含む。
            let stage_idx = d[0] as u32;
            let (mut damage, mut explosion, mut debris, mut count) = (
                get_u32(&d, 4),
                get_u32(&d, 8),
                get_u32(&d, 12),
                get_u32(&d, 16),
            );
            if file.swapped() {
                damage = damage.swap_bytes();
                explosion = explosion.swap_bytes();
                debris = debris.swap_bytes();
                count = count.swap_bytes();
            }
            if stage_idx >= data.count {
                return;
            }
            let idx = stage_idx as usize;
            let s = &mut data.stages[idx];
            s.damage = damage;
            s.explosion = explosion;
            s.debris = debris;
            s.count = count;
            // サブチャンクループ: 種別を読み直しながら処理する。
            loop {
                let sub = file.form_kind();
                match sub {
                    0x4654_5344 => return,
                    0x4c44_4d44 => {
                        events.push(DestructEvent::InitStageModel(idx));
                        let size = file.chunk_size() as usize;
                        let mut buf = vec![0u8; size];
                        file.read(&mut buf, 0);
                        data.model_names.push((idx, buf));
                    }
                    0x5344_4d44 => {
                        events.push(DestructEvent::InitStageModel(idx));
                        events.push(DestructEvent::ApplyStageModelData(idx));
                    }
                    0x5444_4d44 => {
                        events.push(DestructEvent::InitStageModel(idx));
                        events.push(DestructEvent::LoadStageModel(idx));
                    }
                    _ => {}
                }
                if !file.advance() {
                    break;
                }
            }
        }
        _ => {}
    }
}

/// フォーム共通データ部の読み込み結果シーム。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct FormDataEvents {
    /// 使用回数の設定値。
    pub uses: Option<u8>,
    /// 値の設定値。
    pub value: Option<i32>,
    /// 体力の設定値。
    pub health: Option<i32>,
    /// 重量の設定値ビット列。
    pub weight_bits: Option<u32>,
    /// 品質の設定値（f32 を u8 へ変換したもの）。
    pub quality: Option<u8>,
    /// ダメージの設定値。
    pub damage: Option<u16>,
    /// 属性シームが消費したバイト数。
    pub attr_consumed: usize,
    /// 装弾数の設定値バイト。
    pub clip_rounds: Option<u8>,
}

/// フォーム共通データ部を読む。チャンク全体をバッファへ読み、先頭から
/// 最小 (チャンクサイズ, 要求数) バイトを dest へ複写した後、存在する
/// サブフォームごとに位置を進めながら値を設定する（順序固定）。
/// 属性シームは常時呼ばれ消費バイト数を返す。装弾数は末尾で位置が残れば設定する。
#[allow(clippy::too_many_arguments)]
pub fn load_form_common_data(
    file: &mut dyn LoadFile,
    dest: &mut [u8],
    count: u16,
    present: [bool; 8],
    attr_consume: &mut dyn FnMut(&[u8]) -> usize,
    out: &mut FormDataEvents,
) {
    let chunk_size = file.chunk_size() as usize;
    let mut buffer = vec![0u8; chunk_size];
    file.read(&mut buffer, chunk_size as u32);
    let n = chunk_size.min(count as usize).min(dest.len());
    dest[..n].copy_from_slice(&buffer[..n]);
    let mut pos: usize = count as usize;
    let swapped = file.swapped();
    let read_i32 = |buffer: &[u8], pos: usize| -> i32 {
        let v = get_u32(buffer, pos) as i32;
        if swapped { v.swap_bytes() } else { v }
    };
    if present[0] && pos < chunk_size {
        out.uses = Some(buffer[pos]);
        pos += 1;
    }
    if present[1] && pos < chunk_size {
        out.value = Some(read_i32(&buffer, pos));
        pos += 4;
    }
    if present[2] && pos < chunk_size {
        out.health = Some(read_i32(&buffer, pos));
        pos += 4;
    }
    if present[3] && pos < chunk_size {
        let mut bits = get_u32(&buffer, pos);
        if swapped {
            bits = bits.swap_bytes();
        }
        out.weight_bits = Some(bits);
        pos += 4;
    }
    if present[4] && pos < chunk_size {
        let mut bits = get_u32(&buffer, pos);
        if swapped {
            bits = bits.swap_bytes();
        }
        out.quality = Some(f32::from_bits(bits) as u8);
        pos += 4;
    }
    if present[5] && pos < chunk_size {
        let mut v = u16::from_le_bytes([buffer[pos], buffer[pos + 1]]);
        if swapped {
            v = v.swap_bytes();
        }
        out.damage = Some(v);
        pos += 2;
    }
    if present[6] {
        let used = attr_consume(&buffer[pos.min(buffer.len())..]);
        out.attr_consumed = used;
        pos += used;
    }
    if present[7] && pos < chunk_size {
        out.clip_rounds = Some(buffer[pos]);
    }
    let _ = put_u32;
}

/// モデルチャンクの読み込み。ファイルとモデルの両方が無ければ何もしない。
/// 種別で分岐: 名前系はバッファを読みモデル名シームへ、値系は 1 バイト読み
/// フラグへ、テクスチャ系はモデル読み込みシームへ委譲する。
pub fn load_model_chunk(
    has_file_and_model: bool,
    file: &mut dyn LoadFile,
    events: &mut Vec<String>,
    model_flags: &mut u8,
) {
    if !has_file_and_model {
        return;
    }
    match file.chunk_type() {
        0x4c44_4f4d | 0x4d41_4e50 => {
            let size = file.chunk_size() as usize;
            let mut buf = vec![0u8; size];
            file.read(&mut buf, 0);
            events.push(format!("set_model:{}", buf.len()));
        }
        0x4444_4f4d | 0x4453_4f4d => {
            let mut v = [0u8; 1];
            file.read(&mut v, 1);
            *model_flags = v[0];
        }
        0x5444_4f4d => events.push("load_model_textures".into()),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeFile {
        ty: u32,
        size: u32,
        swapped: bool,
        data: Vec<u8>,
        kinds: Vec<u32>,
        ki: usize,
        advances: Vec<bool>,
        ai: usize,
    }
    impl LoadFile for FakeFile {
        fn chunk_type(&mut self) -> u32 { self.ty }
        fn chunk_size(&self) -> u32 { self.size }
        fn read(&mut self, buf: &mut [u8], _arg: u32) {
            let n = buf.len().min(self.data.len());
            buf[..n].copy_from_slice(&self.data[..n]);
        }
        fn swapped(&self) -> bool { self.swapped }
        fn advance(&mut self) -> bool {
            let r = self.advances.get(self.ai).copied().unwrap_or(false);
            self.ai += 1;
            r
        }
        fn form_kind(&mut self) -> u32 {
            let r = self.kinds.get(self.ki).copied().unwrap_or(0x4654_5344);
            self.ki += 1;
            r
        }
    }
    fn fake(ty: u32, size: u32, data: Vec<u8>) -> FakeFile {
        FakeFile { ty, size, swapped: false, data, kinds: vec![], ki: 0, advances: vec![], ai: 0 }
    }

    #[test]
    fn destructible_old_format_size_mismatch_warns() {
        let mut data = DestructionData::default();
        let mut ev = Vec::new();
        let mut f = fake(0x5453_4544, 4, vec![0; 12]);
        load_destructible(true, Some(&mut f), &mut data, 0x1234, &mut ev);
        assert!(ev.contains(&DestructEvent::WarnOldData(0x1234)));
    }

    #[test]
    fn destructible_old_format_reads_header() {
        let mut data = DestructionData::default();
        let mut ev = Vec::new();
        let mut raw = vec![0u8; 12];
        raw[0..4].copy_from_slice(&77u32.to_le_bytes());
        raw[4] = 2;
        raw[5] = 3;
        let mut f = fake(0x5453_4544, 8, raw);
        load_destructible(true, Some(&mut f), &mut data, 0, &mut ev);
        assert_eq!(data.health, 77);
        assert_eq!(data.count, 2);
        assert_eq!(data.stages.len(), 2);
    }

    #[test]
    fn form_common_data_order() {
        // チャンク 32 バイト: dest 先頭、その後 uses(1) value(4) の順に並べる。
        let mut raw = vec![0u8; 32];
        raw[16] = 5; // pos は count=16 から
        raw[17..21].copy_from_slice(&123i32.to_le_bytes());
        let mut f = fake(0, 32, raw);
        let mut dest = [0u8; 16];
        let mut out = FormDataEvents::default();
        load_form_common_data(&mut f, &mut dest, 16, [true, true, false, false, false, false, false, false], &mut |_| 0, &mut out);
        assert_eq!(out.uses, Some(5));
        assert_eq!(out.value, Some(123));
    }

}
