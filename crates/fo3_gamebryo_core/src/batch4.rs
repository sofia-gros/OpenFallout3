//! バッチ4: ファイルオープン検証、時刻変換、フラグ対比較、コントロール保存、
//! 入力判定、波形制御、デバイス列挙コールバックなどの下書き。
use crate::batch2::type_flag;

// ---- FaceGen ファイルのオープンと署名検証 ----

/// ファイルの状態。
#[derive(Clone, Debug, Default)]
pub struct FgOpenFile {
    /// 名前。
    pub name: Vec<u8>,
    /// 署名。
    pub signature: Vec<u8>,
    /// 生ストリームがあるかどうか。
    pub has_raw: bool,
    /// 共有ホルダがあるかどうか。
    pub has_shared: bool,
}

/// オープン処理。モードは flag で 0x100、それ以外は 1。
/// ディレクトリ大域があればホルダを引く (引けた場合は取得で参照増、
/// 共有として再度参照増、ロックで生ストリームを得る。ホルダ保持オブジェクトは
/// 関数終了時に解放される)。引けなければ開くシームを使う。
/// 生ストリームがなければ報告 (4) して false。
/// 署名サイズ分の読み取り (シーム) に失敗したら false。
/// 読み取りバッファの [5] を署名の [5] で置換した文字列と署名が異なれば報告 (2)、
/// 閉じるシームを呼んで false。読み取った [5] が '0' より大きく署名と異なれば
/// 報告 (4)、閉じて false。最後に署名 [5] を読み取り値で更新し、名前を格納して
/// 生ストリームの有無を返す。
#[allow(clippy::too_many_arguments)]
pub fn fg_open_file(
    file: &mut FgOpenFile,
    filename: Vec<u8>,
    flag: bool,
    directory_lookup: Option<impl FnMut(&[u8]) -> Option<usize>>,
    mut holder_add_ref: impl FnMut(usize),
    mut holder_lock: impl FnMut(usize) -> bool,
    mut holder_release: impl FnMut(usize),
    mut open_stream: impl FnMut(&[u8], i32, u32, i32) -> bool,
    mut read: impl FnMut(&mut [u8], usize, usize) -> bool,
    mut report: impl FnMut(i32, &[u8]),
    mut close: impl FnMut(),
) -> bool {
    let mode: i32 = if flag { 0x100 } else { 1 };
    let mut holder: Option<usize> = None;
    match directory_lookup {
        Some(mut lookup) => {
            holder = lookup(&filename);
            if let Some(holder_id) = holder {
                holder_add_ref(holder_id);
            }
            if let Some(holder_id) = holder {
                file.has_shared = true;
                holder_add_ref(holder_id);
                file.has_raw = holder_lock(holder_id);
            } else {
                file.has_raw = open_stream(&filename, 0, 0x2800, mode);
            }
        }
        None => {
            file.has_raw = open_stream(&filename, 0, 0x2800, mode);
        }
    }
    let result = fg_open_file_body(file, filename, &mut read, &mut report, &mut close);
    if let Some(holder_id) = holder {
        holder_release(holder_id);
    }
    result
}


fn fg_open_file_body(
    file: &mut FgOpenFile,
    filename: Vec<u8>,
    read: &mut impl FnMut(&mut [u8], usize, usize) -> bool,
    report: &mut impl FnMut(i32, &[u8]),
    close: &mut impl FnMut(),
) -> bool {
    if !file.has_raw {
        report(4, &filename);
        return false;
    }
    let size = file.signature.len();
    let mut bytes = vec![0u8; size + 1];
    if !read(&mut bytes, size, 1) {
        return false;
    }
    let mut copied = bytes.clone();
    copied[5] = file.signature[5];
    let copied_text_len = copied.iter().position(|&b| b == 0).unwrap_or(copied.len());
    if file.signature.as_slice() != &copied[..copied_text_len] {
        report(2, &filename);
        close();
        return false;
    }
    if bytes[5] > b'0' {
        if file.signature[5] != bytes[5] {
            report(4, &filename);
            close();
            return false;
        }
    }
    file.signature[5] = bytes[5];
    file.name = filename;
    file.has_raw
}

// ---- 時刻変換の試行 ----

/// 時刻変換対象の状態。
#[derive(Clone, Debug, Default)]
pub struct TimeConvertState {
    /// 先頭 7 ワード (変換で消去される)。
    pub fields: [i32; 7],
    /// 変換先ポインタの有無。
    pub has_target: bool,
    /// カウンタ。
    pub counter: i32,
    /// フラグバイト。
    pub flag_byte: u8,
}

/// カウンタへ 0x32 を入れ、現在時刻シームで時刻を得て、先頭 7 ワードを 0 にし、
/// 時刻の年を 0x79e に変え、変換シーム (0, 1, 時刻, 対象, カウンタ, 先頭) を呼ぶ。
/// 結果が 0x800703e5 ならフラグバイトを 1 にして待機シーム (300) を呼ぶ。
pub fn try_time_convert(
    state: &mut TimeConvertState,
    mut get_time: impl FnMut(&mut [i32; 8]),
    mut convert: impl FnMut(i32, i32, &[i32; 8], bool, &mut i32, &mut [i32; 7]) -> i32,
    mut sleep: impl FnMut(u32),
) {
    state.counter = 0x32;
    let mut time = [0i32; 8];
    get_time(&mut time);
    state.fields = [0; 7];
    time[0] = 0x79e;
    if convert(0, 1, &time, state.has_target, &mut state.counter, &mut state.fields)
        == 0x800703e5u32 as i32
    {
        state.flag_byte = 1;
        sleep(300);
    }
}

// ---- フラグ対の比較 ----

/// フラグブロック対 (各 0x20 バイトのフラグ列) の比較。
/// mode 0: 第 1 のビット 7。mode 1: 第 2 がなく第 1 がある。
/// mode 2: 第 1 がなく第 2 がある。mode 3: 両者が異なる。それ以外は 0。
pub fn flag_pair_compare(pairs: &[[[u8; 0x20]; 2]; 4], index: i32, bit: i32, mode: i32) -> i32 {
    let first = &pairs[index as usize][0];
    let second = &pairs[index as usize][1];
    let mut result: i32 = 0;
    match mode {
        0 => {
            if first[bit as usize] & 0x80 != 0 {
                result = 1;
            }
        }
        1 => {
            if (second[bit as usize] & 0x80) == 0 && (first[bit as usize] & 0x80) != 0 {
                result = 1;
            }
        }
        2 => {
            if (first[bit as usize] & 0x80) == 0 && (second[bit as usize] & 0x80) != 0 {
                result = 1;
            }
        }
        3 => {
            if (first[bit as usize] & 0x80) != (second[bit as usize] & 0x80) {
                result = 1;
            }
        }
        _ => {}
    }
    result
}

// ---- コントロール設定の保存 ----

/// パスを組み立ててコントロール設定を保存する。
/// 順序: 基本パスを写す。パス源シームの現在文字が 0 でなく、フォルダ取得シームが
/// 失敗 (0) でなければ——実際は取得結果が 0 のときだけ連結する (原典の否定条件どおり:
/// `text && !get_folder(...)` の内側) ——区切り、フォルダ、"\\" を連結し、作成シームを呼ぶ。
/// その後サフィックスを連結し、28 件について値文字列 "%08X" 形式
/// (((keys[i] << 8 | keys[i+0x1c]) << 8) | keys[i+0x54]) を作り、書き込みシームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn save_controls(
    keys: &[u8],
    base_path: &[u8],
    separator: &[u8],
    suffix: &[u8],
    names: &[Vec<u8>; 28],
    mut path_source: impl FnMut() -> (Vec<u8>, usize),
    mut get_folder: impl FnMut(&mut Vec<u8>) -> i32,
    mut create_dir: impl FnMut(&[u8]),
    mut write_value: impl FnMut(&[u8], &[u8], &[u8], &[u8]),
) {
    let mut path = base_path.to_vec();
    let (text, index) = path_source();
    if text.get(index).copied().unwrap_or(0) != 0 {
        let mut folder: Vec<u8> = Vec::new();
        if get_folder(&mut folder) == 0 {
            path.extend_from_slice(separator);
            path.extend_from_slice(&folder);
            path.extend_from_slice(b"\\");
            create_dir(&path);
        }
    }
    path.extend_from_slice(suffix);
    for i in 0..28usize {
        let packed = ((keys[i] as u32) << 8 | keys[i + 0x1c] as u32) << 8 | keys[i + 0x54] as u32;
        let value = format!("{:08X}", packed).into_bytes();
        write_value(b"Controls", &names[i], &value, &path);
    }
}

// ---- 入力判定 (ゲームパッド / キーボード共通の大域) ----

/// 入力判定の大域。
#[derive(Clone, Copy, Debug, Default)]
pub struct InputCheckGlobals {
    /// 有効フラグ。
    pub enabled: bool,
    /// 軸 aa (符号付き)。
    pub axis_aa: i16,
    /// 軸 a8 (符号付き)。
    pub axis_a8: i16,
    /// バイト a6。
    pub byte_a6: u8,
    /// バイト b6。
    pub byte_b6: u8,
    /// バイト a7。
    pub byte_a7: u8,
    /// バイト b7。
    pub byte_b7: u8,
    /// フラグワード a4。
    pub flags_a4: u16,
    /// フラグワード b4。
    pub flags_b4: u16,
}

/// 入力判定。有効でなければ 0。
/// param1 が 0x13/0x14/0x16/0x17 のときは軸の閾値 (±0x1ea9) で判定し、
/// それ以外では種別フラグを求める。param1 が 0x10 / 0x11 のときは対応バイト対を
/// param2 (0: 現在のみ、1: 立ち上がり、2: 立ち下がり、3: 不一致) で判定し、
/// それ以外で未成立ならフラグワード対を同じ param2 規則で判定する。
pub fn input_check(globals: &InputCheckGlobals, param1: i32, param2: i32) -> i32 {
    if !globals.enabled {
        return 0;
    }
    let mut success = false;
    let mut flags: u32 = 0;
    match param1 {
        0x13 => {
            if globals.axis_aa > 0x1ea9 {
                success = true;
            }
        }
        0x14 => {
            if globals.axis_aa < -0x1ea9 {
                success = true;
            }
        }
        0x16 => {
            if globals.axis_a8 > 0x1ea9 {
                success = true;
            }
        }
        0x17 => {
            if globals.axis_a8 < -0x1ea9 {
                success = true;
            }
        }
        _ => {
            flags = type_flag(param1);
        }
    }
    if param1 == 0x10 {
        match param2 {
            0 => {
                if globals.byte_a6 > 0 {
                    success = true;
                }
            }
            1 => {
                if globals.byte_a6 > 0 && globals.byte_b6 == 0 {
                    success = true;
                }
            }
            2 => {
                if globals.byte_a6 == 0 && globals.byte_b6 > 0 {
                    success = true;
                }
            }
            3 => {
                if globals.byte_a6 != globals.byte_b6 {
                    success = true;
                }
            }
            _ => {}
        }
    } else if param1 == 0x11 {
        match param2 {
            0 => {
                if globals.byte_a7 > 0 {
                    success = true;
                }
            }
            1 => {
                if globals.byte_a7 > 0 && globals.byte_b7 == 0 {
                    success = true;
                }
            }
            2 => {
                if globals.byte_a7 == 0 && globals.byte_b7 > 0 {
                    success = true;
                }
            }
            3 => {
                if globals.byte_a7 != globals.byte_b7 {
                    success = true;
                }
            }
            _ => {}
        }
    } else if !success {
        let ac = globals.flags_a4 as u32 & flags;
        let bc = globals.flags_b4 as u32 & flags;
        match param2 {
            0 => {
                if ac != 0 {
                    success = true;
                }
            }
            1 => {
                if bc == 0 && ac != 0 {
                    success = true;
                }
            }
            2 => {
                if ac == 0 && bc != 0 {
                    success = true;
                }
            }
            3 => {
                if ac != bc {
                    success = true;
                }
            }
            _ => {}
        }
    }
    success as i32
}

// ---- コントロール単位の入力判定 ----

/// コントロール番号と状態から入力結果を返す。
/// control < 28: ゲームパッド有効ならバインド行 3 のキーで判定シームを呼び、
/// 無効なら行 0/1 のキー (0xff を除く) についてポーリングシームの結果を加える。
/// その後 control == 14 で結果が正かつフラグのビット 3 が立っていれば、
/// ビット 3 を反転して結果を 0 にし、state が 0 か 1 ならビット 3 を立てる。
/// control >= 28: ゲームパッド無効なら 28/29/30 をキー押下シームで判定し、
/// 有効なら 28 のときだけボタンの立ち上がり (現在マスクあり・前回なし) を判定する。
#[allow(clippy::too_many_arguments)]
pub fn control_input_check(
    binds: &[[u8; 28]; 4],
    gamepad_enabled: bool,
    flags: &mut u32,
    control: i32,
    state: i32,
    mut pad_check: impl FnMut(u8, i32) -> i32,
    mut poll_check: impl FnMut(i32, u32, i32) -> i32,
    mut key_pressed: impl FnMut(u32) -> i32,
    button_current: u32,
    button_previous: u32,
) -> i32 {
    if control < 28 {
        let mut result: i32 = 0;
        if gamepad_enabled {
            let key = binds[3][control as usize];
            result = pad_check(key, state);
        } else {
            for i in 0..2i32 {
                let key = binds[i as usize][control as usize] as u32;
                if (key as u8) != 0xff {
                    result += poll_check(i, key, state);
                }
            }
        }
        if control == 14 && result > 0 && (*flags & 8) != 0 {
            *flags ^= 8;
            result = 0;
            if state == 0 || state == 1 {
                *flags |= 8;
            }
        }
        return result;
    }
    if !gamepad_enabled {
        match control {
            28 => {
                if key_pressed(1) != 0 {
                    return 1;
                }
            }
            29 => return key_pressed(0x29),
            30 => return key_pressed(0xb7),
            _ => {}
        }
    } else {
        let mut result: i32 = 0;
        if control == 28 {
            let current = button_current & 0x10;
            let previous = button_previous & 0x10;
            result = if previous == 0 && current != 0 { 1 } else { 0 };
        }
        if result != 0 {
            return 1;
        }
    }
    0
}

// ---- 入力マネージャの終了 ----

/// 終了処理: フラグのビット 0 が立っていればデバイス終了シーム (0) を呼ぶ。
/// キーボードがあれば解放要求と解放を呼び、マウスも同様。
/// 本体は無条件に解放シームを呼ぶ。バッファがあれば解放シーム (ヒープ) を呼ぶ。
pub fn input_manager_close(
    flags: u32,
    has_keyboard: bool,
    has_mouse: bool,
    buffer: Option<usize>,
    mut close_devices: impl FnMut(i32),
    mut device_unacquire: impl FnMut(bool),
    mut device_release: impl FnMut(bool),
    mut self_release: impl FnMut(),
    mut free_buffer: impl FnMut(usize),
) {
    if flags & 1 != 0 {
        close_devices(0);
    }
    if has_keyboard {
        device_unacquire(true);
        device_release(true);
    }
    if has_mouse {
        device_unacquire(false);
        device_release(false);
    }
    self_release();
    if let Some(buffer) = buffer {
        free_buffer(buffer);
    }
}

// ---- 波形制御 ----

/// 波形設定。
#[derive(Clone, Copy, Debug, Default)]
pub struct WaveConfig {
    /// 振幅。
    pub amplitude: u32,
    /// モード。
    pub mode: i32,
    /// 周期。
    pub period: u32,
    /// 反転フラグ。
    pub inverted: u8,
}

/// 波形状態。
#[derive(Clone, Copy, Debug, Default)]
pub struct WaveState {
    /// 持続時間。
    pub duration: u32,
    /// 経過時間。
    pub elapsed: u32,
}

/// 波形コントローラ (2 チャネル分の設定と状態)。
#[derive(Clone, Debug, Default)]
pub struct WaveController {
    /// 第 1 設定。
    pub first_config: WaveConfig,
    /// 第 2 設定。
    pub second_config: WaveConfig,
    /// 第 1 状態。
    pub first: WaveState,
    /// 第 2 状態。
    pub second: WaveState,
}

impl WaveController {
    /// 1 ステップ進める。選択チャネルの duration が 0 なら何もしない。
    /// 経過が duration 以上になれば両状態を初期化し、出力両方を 0 にする。
    /// そうでなければ位相から値を計算し、選択チャネルの出力へ書く。
    /// モード 2 はモード 1 へフォールスルーする (原典どおり、値が上書きされる)。
    /// 周期 0 の場合の原典動作はゼロ除算で未定義のため、対象外として記録する。
    #[allow(unused_assignments)]
    pub fn step(&mut self, channel: i32, output: &mut [i16; 2], delta: u32) {
        let (state_index, config) = if channel == 0 {
            (0usize, self.first_config)
        } else {
            (1usize, self.second_config)
        };
        let duration = if state_index == 0 { self.first.duration } else { self.second.duration };
        if duration != 0 {
            if state_index == 0 {
                self.first.elapsed += delta;
            } else {
                self.second.elapsed += delta;
            }
            let elapsed = if state_index == 0 { self.first.elapsed } else { self.second.elapsed };
            if elapsed >= duration {
                self.second.duration = 0;
                self.second.elapsed = 0;
                self.first.duration = 0;
                self.first.elapsed = 0;
                output[0] = 0;
                output[1] = 0;
            } else {
                let half = config.period as f32 / 2.0;
                let phase = (elapsed % config.period) as f32;
                let mut value: u16 = 0;
                match config.mode {
                    3 => {
                        if channel == 0 || config.inverted == 0 {
                            if phase < half {
                                value = (config.amplitude as f32 * (phase / half)) as u16;
                            } else {
                                value = (config.amplitude as f32 * ((phase - half) / half)) as u16;
                            }
                        } else if phase < half {
                            value = (config.amplitude as f32 * (1.0 - phase / half)) as u16;
                        } else {
                            value =
                                (config.amplitude as f32 * (1.0 - (phase - half) / half)) as u16;
                        }
                    }
                    2 => {
                        if channel == 0 || config.inverted == 0 {
                            if (elapsed as f32) < half {
                                value = (config.amplitude as f32 * (phase / half)) as u16;
                            } else {
                                value =
                                    (config.amplitude as f32 * (1.0 - (phase - half) / half))
                                        as u16;
                            }
                        } else if (elapsed as f32) < half {
                            value = (config.amplitude as f32 * (1.0 - phase / half)) as u16;
                        } else {
                            value =
                                (config.amplitude as f32 * (phase - half / half)) as u16;
                        }
                        // モード 1 へフォールスルーする。
                        if channel == 0 || config.inverted == 0 {
                            if phase > half {
                                value = config.amplitude as i16 as u16;
                            } else {
                                value = 0;
                            }
                        } else if phase > half {
                            value = 0;
                        } else {
                            value = config.amplitude as i16 as u16;
                        }
                    }
                    1 => {
                        if channel == 0 || config.inverted == 0 {
                            if phase > half {
                                value = config.amplitude as i16 as u16;
                            } else {
                                value = 0;
                            }
                        } else if phase > half {
                            value = 0;
                        } else {
                            value = config.amplitude as i16 as u16;
                        }
                    }
                    _ => {
                        value = config.amplitude as i16 as u16;
                    }
                }
                if channel == 0 {
                    output[0] = value as i16;
                } else {
                    output[1] = value as i16;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_pair_modes() {
        let mut pairs = [[[0u8; 0x20]; 2]; 4];
        pairs[1][0][5] = 0x80;
        assert_eq!(flag_pair_compare(&pairs, 1, 5, 0), 1);
        assert_eq!(flag_pair_compare(&pairs, 1, 5, 1), 1);
        assert_eq!(flag_pair_compare(&pairs, 1, 5, 2), 0);
        assert_eq!(flag_pair_compare(&pairs, 1, 5, 3), 1);
        pairs[1][1][5] = 0x80;
        assert_eq!(flag_pair_compare(&pairs, 1, 5, 3), 0);
        assert_eq!(flag_pair_compare(&pairs, 1, 5, 9), 0);
    }

    #[test]
    fn input_check_paths() {
        let mut g = InputCheckGlobals { enabled: true, ..Default::default() };
        assert_eq!(input_check(&g, 5, 0), 0);
        g.flags_a4 = 0x4;
        assert_eq!(input_check(&g, 5, 0), 1);
        assert_eq!(input_check(&g, 5, 1), 1);
        g.flags_b4 = 0x4;
        assert_eq!(input_check(&g, 5, 1), 0);
        assert_eq!(input_check(&g, 5, 3), 0);
        g.axis_aa = 0x2000;
        assert_eq!(input_check(&g, 0x13, 0), 1);
        g.byte_a6 = 3;
        assert_eq!(input_check(&g, 0x10, 0), 1);
        let off = InputCheckGlobals::default();
        assert_eq!(input_check(&off, 0x13, 0), 0);
    }

    #[test]
    fn wave_step_expiry_and_square() {
        let mut controller = WaveController {
            first_config: WaveConfig { amplitude: 100, mode: 1, period: 10, inverted: 0 },
            first: WaveState { duration: 20, elapsed: 0 },
            ..Default::default()
        };
        let mut output = [7i16; 2];
        controller.step(0, &mut output, 3);
        // phase 3 <= half 5 → 値 0 が output[0] へ。
        assert_eq!(output, [0, 7]);
        controller.step(0, &mut output, 18);
        // 経過 21 >= 20 → 両状態初期化、出力は両方 0。
        assert_eq!(output, [0, 0]);
        assert_eq!(controller.first.duration, 0);
    }

    #[test]
    fn control14_toggle_rule() {
        let binds = [[0u8; 28]; 4];
        let mut flags = 8u32;
        let result = control_input_check(
            &binds,
            true,
            &mut flags,
            14,
            2,
            |_, _| 5,
            |_, _, _| 0,
            |_| 0,
            0,
            0,
        );
        assert_eq!(result, 0);
        assert_eq!(flags & 8, 0);
        let mut flags2 = 8u32;
        let _ = control_input_check(
            &binds,
            true,
            &mut flags2,
            14,
            1,
            |_, _| 5,
            |_, _, _| 0,
            |_| 0,
            0,
            0,
        );
        assert_eq!(flags2 & 8, 8);
    }
}

// ---- デバイス列挙コールバック ----

/// デバイス管理の状態 (最大 8 件)。
#[derive(Clone, Debug, Default)]
pub struct DeviceManagerState {
    /// 登録済み件数。
    pub count: u32,
    /// インスタンスの種別列。
    pub instance_types: [u8; 8],
    /// 能力サイズ列。
    pub caps_sizes: [u32; 8],
    /// 軸フラグ列。
    pub axes: [[u32; 2]; 8],
    /// デバイス列 (0 はなし)。
    pub devices: [i32; 8],
}

/// プロパティ範囲。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PropertyRange {
    /// サイズ。
    pub size: u32,
    /// ヘッダサイズ。
    pub header_size: u32,
    /// 対象。
    pub obj: u32,
    /// 方法。
    pub how: u32,
    /// 最小値。
    pub min: i32,
    /// 最大値。
    pub max: i32,
}

/// 列挙コールバック: 種別が 0x14 か 0x15 でなければ 1 を返して終わる。
/// 順序: インスタンスを現在の件数位置へ写す、デバイス作成シーム、協調レベル
/// シーム (6)、データ形式シーム、能力を消去してサイズ 0x2c を入れ取得シーム、
/// 軸フラグを 0 にし、オブジェクト列挙シーム (軸フラグを更新)、デバイスを格納、
/// 範囲 (サイズ 0x18、ヘッダ 0x10、方法 0、対象 0、-100..100) を設定シームへ渡し、
/// ゲインシーム (件数, 0.1) を呼び、件数を増やして件数 != 8 を返す。
#[allow(clippy::too_many_arguments)]
pub fn device_enum_callback(
    manager: &mut DeviceManagerState,
    device_type: u8,
    instance_guid: [i32; 4],
    mut create_device: impl FnMut([i32; 4]) -> i32,
    mut set_cooperative: impl FnMut(i32),
    mut set_data_format: impl FnMut(i32),
    mut get_capabilities: impl FnMut(i32, &mut u32),
    mut enum_objects: impl FnMut(&mut [u32; 2]),
    mut set_property: impl FnMut(i32, &PropertyRange),
    mut set_gain: impl FnMut(u32, f32),
) -> bool {
    if device_type != 0x14 && device_type != 0x15 {
        return true;
    }
    let index = manager.count as usize;
    manager.instance_types[index] = device_type;
    let device = create_device(instance_guid);
    set_cooperative(device);
    set_data_format(device);
    manager.caps_sizes[index] = 0;
    manager.caps_sizes[index] = 0x2c;
    get_capabilities(device, &mut manager.caps_sizes[index]);
    manager.axes[index] = [0, 0];
    enum_objects(&mut manager.axes[index]);
    manager.devices[index] = device;
    let stored = manager.devices[index];
    let range = PropertyRange { size: 0x18, header_size: 0x10, obj: 0, how: 0, min: -100, max: 100 };
    set_property(stored, &range);
    set_gain(manager.count, 0.1);
    manager.count += 1;
    manager.count != 8
}
