//! B054: エージェント機械の共通本体 (台帳 G031 00a2b910 / 00a2c5b0 の共有骨格)。
//! 読みセクタ列を前方コピーしながら新しいキー列とマージし、各エントリを
//! ストリームコマンドで配送する。1n 版と Nm 版の差は MachineVariant の
//! フック (形状抽出・生成可否・生成種別・前回入力の形状設定・接触点反転) に閉じる。
//! TIM 系コマンドの配送は b054_havok_agent_tim に置く。

use crate::b054_havok_agent::*;
use crate::b054_havok_agent_tim::dispatch_tim;

/// マージ比較に使うローカルキーの抽象。1n 版はキー B のみ、Nm 版はペア全体。
pub trait MachineKey: Copy {
    /// 新しいキー列の要素型 (1n: u32 単体、Nm: (u32, u32) ペア)。
    type NewKey: Copy;
    /// 新しいキー列の要素から作る。
    fn from_new_key(key: Self::NewKey) -> Self;
    /// 読みエントリのキーペアから作る。
    fn from_entry_pair(key_a: u32, key_b: u32) -> Self;
    /// 読みエントリのキーペアとの完全一致。
    fn equals(&self, key_a: u32, key_b: u32) -> bool;
    /// 読みエントリのキーペアより大きいか (マージの破棄側判定)。
    fn greater(&self, key_a: u32, key_b: u32) -> bool;
    /// 生成エントリへキーを書き込む。
    fn write_to(&self, entry: &mut [u8]);
    /// キー A。
    fn key_a(&self) -> u32;
    /// キー B。
    fn key_b(&self) -> u32;
}

/// 1n 版ローカルキー: 比較はキー B のみ。書き込みではキー A に無効値を入れる。
#[derive(Clone, Copy)]
pub struct Key1n {
    pub key_b: u32,
}

impl MachineKey for Key1n {
    type NewKey = u32;

    fn from_new_key(key: u32) -> Self {
        Self { key_b: key }
    }

    fn from_entry_pair(_key_a: u32, key_b: u32) -> Self {
        Self { key_b }
    }

    fn equals(&self, _key_a: u32, key_b: u32) -> bool {
        self.key_b == key_b
    }

    fn greater(&self, _key_a: u32, key_b: u32) -> bool {
        self.key_b > key_b
    }

    fn write_to(&self, entry: &mut [u8]) {
        write_entry_shape_keys(entry, INVALID_SHAPE_KEY, self.key_b);
    }

    fn key_a(&self) -> u32 {
        INVALID_SHAPE_KEY
    }

    fn key_b(&self) -> u32 {
        self.key_b
    }
}

/// Nm 版ローカルキー: 完全一致は両キー、より大きいは B 優先で次に A。
#[derive(Clone, Copy)]
pub struct KeyNm {
    pub key_a: u32,
    pub key_b: u32,
}

impl MachineKey for KeyNm {
    type NewKey = (u32, u32);

    fn from_new_key(key: (u32, u32)) -> Self {
        Self { key_a: key.0, key_b: key.1 }
    }

    fn from_entry_pair(key_a: u32, key_b: u32) -> Self {
        Self { key_a, key_b }
    }

    fn equals(&self, key_a: u32, key_b: u32) -> bool {
        self.key_b == key_b && self.key_a == key_a
    }

    fn greater(&self, key_a: u32, key_b: u32) -> bool {
        self.key_b > key_b || (self.key_b == key_b && self.key_a > key_a)
    }

    fn write_to(&self, entry: &mut [u8]) {
        write_entry_shape_keys(entry, self.key_a, self.key_b);
    }

    fn key_a(&self) -> u32 {
        self.key_a
    }

    fn key_b(&self) -> u32 {
        self.key_b
    }
}

/// 機械の実行状態: 処理入力 (ボディは子形状用複製へ差し替え済み)、
/// 前回入力キャッシュ (通常/反転) とその一時ボディ、Nm 版の抽出キーキャッシュ。
pub struct MachineContext {
    pub input: AgentProcessInput,
    pub prev_input: Option<Agent3InputView>,
    pub prev_flipped_input: Option<Agent3InputView>,
    pub prev_temp: AgentBodyTemp,
    pub prev_flipped_temp: AgentBodyTemp,
    pub extracted_keys: (u32, u32),
}

impl MachineContext {
    /// 入力から文脈を作る。抽出キーキャッシュは両キーとも無効値で始まる。
    pub fn new(input: AgentProcessInput) -> Self {
        Self {
            input,
            prev_input: None,
            prev_flipped_input: None,
            prev_temp: AgentBodyTemp::default(),
            prev_flipped_temp: AgentBodyTemp::default(),
            extracted_keys: (INVALID_SHAPE_KEY, INVALID_SHAPE_KEY),
        }
    }
}

/// 1n 版と Nm 版で異なる操作のフック群。
pub trait MachineVariant {
    type Key: MachineKey;
    /// 子形状の抽出 (1n: B のみ無条件、Nm: 両側をキーキャッシュ付きで)。
    fn extract_shapes(&mut self, disp: &mut dyn AgentDispatcher, pair: Self::Key, ctx: &mut MachineContext);
    /// 生成可否 (フィルタ判定)。
    fn create_enabled(&mut self, disp: &mut dyn AgentDispatcher, pair: Self::Key, ctx: &MachineContext) -> bool;
    /// 生成するエージェント種別の決定に使う形状種別の組。
    fn create_agent_type(&mut self, disp: &mut dyn AgentDispatcher, ctx: &MachineContext) -> u8;
    /// TIM 再計算時: 前回一時ボディへ現ボディの形状を設定する (通常版)。
    fn set_prev_shapes_tim(&mut self, pair: Self::Key, ctx: &mut MachineContext);
    /// TIM 再計算時: 前回一時ボディへ現ボディの形状を設定する (反転版)。
    fn set_prev_shapes_tim_flipped(&mut self, pair: Self::Key, ctx: &mut MachineContext);
    /// 反転処理で増えた接触点への反転印付け (版ごとに呼び名が違う)。
    fn flip_new_contacts(&mut self, output: &mut AgentProcessOutput, old_len: usize);
}

/// 16 バイト単位の前方コピー (正典 memCpy16NonEmpty の要素):
/// コピー量はエントリサイズを 16 バイトへ切り捨てた分だけ。
fn copy_forward(
    current: &mut AgentSector,
    current_off: usize,
    read: &AgentSector,
    read_off: usize,
    entry_size: usize,
) {
    let n = (entry_size >> 4) << 4;
    current.data[current_off..current_off + n]
        .copy_from_slice(&read.data[read_off..read_off + n]);
}

/// 新規エントリの生成 (マージの「新しいキーが小さい」側)。
/// フィルタが無効なら先頭 4 バイトを 0 にした NULL エントリ (サイズ 16) を置く。
/// 有効なら形状を抽出し、種別と対称性と分離法線関数の有無から
/// TIM 付き/通常の生成を行い、生成関数の戻りでサイズを確定する。
#[allow(clippy::too_many_arguments)]
fn create_entry<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    pair: V::Key,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
) {
    if !variant.create_enabled(disp, pair, ctx) {
        let entry = &mut sector.data[base..];
        entry[0..4].copy_from_slice(&0u32.to_le_bytes());
        pair.write_to(entry);
        set_entry_size(entry, PADDED_ENTRY_SIZE);
        return;
    }
    variant.extract_shapes(disp, pair, ctx);
    let agent_type = variant.create_agent_type(disp, ctx);
    {
        let entry = &mut sector.data[base..];
        pair.write_to(entry);
        entry[1] = agent_type;
        entry[2] = 0;
    }
    let flipped_input;
    let mut is_flipped = 0u8;
    let input_ref: &AgentProcessInput = if disp.symmetry(agent_type)
        == AgentSymmetry::NotSymmetricAndFlipped
    {
        is_flipped = 1;
        flipped_input = flip_process_input(&ctx.input);
        &flipped_input
    } else {
        &ctx.input
    };
    if disp.has_sep_normal_func(agent_type) {
        {
            let entry = &mut sector.data[base..];
            entry[0] = AgentStreamCommand::CallWithTim.to_byte() + is_flipped;
            set_entry_time_of_separating_normal(entry, -1.0);
            set_entry_separating_normal(entry, glam::Vec4::ZERO);
        }
        let size = disp.create(input_ref, &mut sector.data[base..]);
        set_entry_size(&mut sector.data[base..], size);
    } else {
        sector.data[base] = AgentStreamCommand::Call.to_byte() + is_flipped;
        let size = disp.create(input_ref, &mut sector.data[base..]);
        set_entry_size(&mut sector.data[base..], size);
    }
}

/// TIM 以外のコマンド配送。戻り値は配送後の書き込み位置。
#[allow(clippy::too_many_arguments)]
fn dispatch_simple<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    command: u8,
    pair: V::Key,
    ctx: &mut MachineContext,
    sector: &mut AgentSector,
    base: usize,
    output: &mut AgentProcessOutput,
) -> usize {
    match AgentStreamCommand::from_byte(command) {
        AgentStreamCommand::CallAgent => {
            variant.extract_shapes(disp, pair, ctx);
            let agent_id = u64::from_le_bytes(
                sector.data[base + PADDED_ENTRY_SIZE..base + PADDED_ENTRY_SIZE + 8]
                    .try_into()
                    .unwrap(),
            );
            disp.process_agent(agent_id, &ctx.input.body_a, &ctx.input.body_b, output);
            base + PADDED_ENTRY_SIZE + 16
        }
        AgentStreamCommand::Call => {
            variant.extract_shapes(disp, pair, ctx);
            let size = disp.process(&mut ctx.input, &mut sector.data[base..], None, output);
            set_entry_size(&mut sector.data[base..], size);
            base + size
        }
        AgentStreamCommand::CallFlipped => {
            variant.extract_shapes(disp, pair, ctx);
            let mut flipped = flip_process_input(&ctx.input);
            let old_toi = output.toi.time;
            let old_result_begin = output.contact_points.len();
            let size = disp.process(&mut flipped, &mut sector.data[base..], None, output);
            set_entry_size(&mut sector.data[base..], size);
            variant.flip_new_contacts(output, old_result_begin);
            if old_toi != output.toi.time {
                output.toi.flip();
            }
            base + size
        }
        AgentStreamCommand::Null | AgentStreamCommand::End => base + PADDED_ENTRY_SIZE,
        _ => base,
    }
}

/// 機械本体: 読みセクタ列を消費しながら書き込みセクタ列を組み立てる。
/// 戻り値は TIM 早期終了したエントリ数 (正典 numTim)。
/// new_keys が Some の間はマージを行い、尽きたらコピーフォワードへ落ちる
/// (終端センチネルの意味論は本体だけでは決定不能なため、状態ファイルに保留として記録)。
#[allow(clippy::too_many_arguments)]
pub fn run_sector_machine<V: MachineVariant>(
    variant: &mut V,
    disp: &mut dyn AgentDispatcher,
    track: &mut Vec<AgentSector>,
    new_keys: Option<&[<V::Key as MachineKey>::NewKey]>,
    ctx: &mut MachineContext,
    output: &mut AgentProcessOutput,
) -> i32 {
    // 正典は sectors[0] を無条件に読む (セクタが無い状態は正典では未定義)。
    if track.is_empty() {
        return 0;
    }
    let mut num_tim: i32 = 0;
    let mut read_sector = std::mem::take(&mut track[0]);
    let mut read_off = 0usize;
    let mut read_end = read_sector.bytes_allocated as usize;
    let mut current_sector = AgentSector::default();
    let mut current_off = 0usize;
    let mut current_sector_index = 0usize;
    let mut next_read_sector_index = 1usize;
    let mut key_cursor = 0usize;
    'main: loop {
        let pair: V::Key;
        let mut destroyed = false;
        let keys_active = new_keys.map(|keys| key_cursor < keys.len()).unwrap_or(false);
        if !keys_active {
            let size = entry_size(&read_sector.data[read_off..]) as usize;
            pair = V::Key::from_entry_pair(
                entry_shape_key_a(&read_sector.data[read_off..]),
                entry_shape_key_b(&read_sector.data[read_off..]),
            );
            copy_forward(&mut current_sector, current_off, &read_sector, read_off, size);
            read_off += size;
        } else {
            let keys = new_keys.unwrap();
            pair = V::Key::from_new_key(keys[key_cursor]);
            let read_a = entry_shape_key_a(&read_sector.data[read_off..]);
            let read_b = entry_shape_key_b(&read_sector.data[read_off..]);
            if pair.equals(read_a, read_b) {
                let size = entry_size(&read_sector.data[read_off..]) as usize;
                copy_forward(&mut current_sector, current_off, &read_sector, read_off, size);
                read_off += size;
                key_cursor += 1;
            } else if pair.greater(read_a, read_b) {
                let command = entry_stream_command(&read_sector.data[read_off..]);
                let size = entry_size(&read_sector.data[read_off..]) as usize;
                let agent_data_offset = destroy_agent_data_offset(command);
                disp.destroy(&read_sector.data[read_off..read_off + size], agent_data_offset);
                read_off += size;
                destroyed = true;
            } else {
                create_entry(variant, disp, pair, ctx, &mut current_sector, current_off);
                key_cursor += 1;
            }
        }
        if !destroyed {
            let command = entry_stream_command(&current_sector.data[current_off..]);
            match AgentStreamCommand::from_byte(command) {
                AgentStreamCommand::CallWithTim | AgentStreamCommand::CallWithTimFlipped => {
                    let (next, tim) = dispatch_tim(
                        variant,
                        disp,
                        command == AgentStreamCommand::CallWithTimFlipped.to_byte(),
                        pair,
                        ctx,
                        &mut current_sector,
                        current_off,
                        output,
                    );
                    current_off = next;
                    num_tim += tim;
                }
                _ => {
                    current_off = dispatch_simple(
                        variant,
                        disp,
                        command,
                        pair,
                        ctx,
                        &mut current_sector,
                        current_off,
                        output,
                    );
                }
            }
        }
        // checkReadSector: 読みセクタを使い切ったら破棄して次へ進む。
        if read_off == read_end {
            if next_read_sector_index < track.len() {
                read_sector = std::mem::take(&mut track[next_read_sector_index]);
                read_off = 0;
                read_end = read_sector.bytes_allocated as usize;
                next_read_sector_index += 1;
            } else {
                break 'main;
            }
        }
        // 次エントリが現セクタに収まらなければセクタを確定して新しいセクタへ移る。
        let next_agent_size = entry_size(&read_sector.data[read_off..]) as i32;
        let bytes_used = current_off as i32;
        if next_agent_size + bytes_used <= current_sector.capacity() - MAX_MEMORY_INCREASE {
            continue 'main;
        }
        current_sector.bytes_allocated = bytes_used as u32;
        if current_sector_index >= next_read_sector_index {
            track.insert(next_read_sector_index, AgentSector::default());
            next_read_sector_index += 1;
        }
        track[current_sector_index] = std::mem::take(&mut current_sector);
        current_sector_index += 1;
        current_off = 0;
    }
    current_sector.bytes_allocated = current_off as u32;
    if current_sector_index < track.len() {
        track[current_sector_index] = current_sector;
        track.truncate(current_sector_index + 1);
    } else {
        track.push(current_sector);
    }
    num_tim
}
