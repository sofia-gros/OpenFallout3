//! a04b: ファイル読み込み・名前変換・地面高さ・リスト整列・屋外更新・キャッシュつき地面データの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a04b.rs
#[cfg(test)]
#[path = "a04b_tests.rs"]
mod tests;

// ================= 0x0042cee0 =================
/// ファイル一括読み込み（0x0042cee0）: リスト順に、名前がある要素
/// について接頭辞があれば連結し、索引があれば索引値つきの登録
/// （シーム）、無ければ通常登録（シーム）を行う。索引番号は名前の
/// 無い要素でも進む。索引範囲外の値は 0。
pub fn load_files(
    files: &[Option<&str>],
    indexed: Option<&[u32]>,
    arg3: u32,
    _options: u32,
    prefix: Option<&str>,
    call_indexed: &mut dyn FnMut(&str, u32),
    call_plain: &mut dyn FnMut(&str),
) {
    let mut index = 0usize;
    for file in files {
        if let Some(name) = file {
            let full;
            let filename: &str = match prefix {
                Some(p) => {
                    full = format!("{p}{name}");
                    &full
                }
                None => name,
            };
            match indexed {
                Some(table) => {
                    let value = if index < table.len() { table[index] } else { 0 };
                    call_indexed(filename, value);
                }
                None => call_plain(filename),
            }
        }
        index += 1;
    }
}

// ================= 0x00432230 =================
/// 名前変換つき検索（0x00432230）: 名前の各文字を変換（シーム）して
/// バッファを作り、文脈を取得（シーム）し、その検索（シーム）の
/// 結果を後処理（シーム）へ渡す。
pub fn name_transform(
    name: &str,
    arg: u32,
    transform: &mut dyn FnMut(char) -> char,
    get_ctx: &mut dyn FnMut() -> u32,
    lookup: &mut dyn FnMut(u32, &str, u32) -> u32,
    finish: &mut dyn FnMut(u32, u32),
) {
    let buf: String = name.chars().map(|c| transform(c)).collect();
    let ctx = get_ctx();
    let result = lookup(ctx, &buf, arg);
    finish(ctx, result);
}

// ================= 0x00435870 =================
/// 地面高さ（0x00435870）: 出力へ既定高さ（引数）を先に書き、セルが
/// あり型が 2..=6 なら地面へ問い合わせる（シーム）。型 2,3,4 の
/// 分岐内の到達不能な false には触れない。
pub fn land_height(
    position: [f32; 3],
    out: &mut f32,
    default_z: f32,
    get_cell: &mut dyn FnMut(i32, i32) -> Option<u8>,
    query: &mut dyn FnMut(&[f32; 3], &mut f32) -> bool,
) -> bool {
    let mut ix = position[0] as i32;
    let mut iy = position[1] as i32;
    if ix % 4096 == 0 && position[0] < ix as f32 {
        ix -= 1;
    }
    if iy % 4096 == 0 && position[1] < iy as f32 {
        iy -= 1;
    }
    *out = default_z;
    if let Some(t) = get_cell(ix >> 12, iy >> 12) {
        match t {
            2 | 3 | 4 | 5 | 6 => return query(&position, out),
            _ => return false,
        }
    }
    false
}

// ================= 0x0043e980 =================
/// 名前リストのバブル整列（原典 SortList のトレース）: データのある
/// ノード数を数え、その回数だけ隣接比較を繰り返し、比較（シーム）
/// が正なら隣同士のデータを入れ替える。名前が無い要素は空文字。
fn sort_list(list: &mut [Option<String>], cmp: &mut dyn FnMut(&str, &str) -> i32) {
    let count = list.iter().filter(|e| e.is_some()).count() as i32;
    for _ in 0..count - 1 {
        let mut n = 0usize;
        while n < list.len() && list[n].is_some() {
            if n + 1 < list.len() && list[n + 1].is_some() {
                let a = list[n].as_deref().unwrap_or("");
                let b = list[n + 1].as_deref().unwrap_or("");
                if cmp(a, b) > 0 {
                    list.swap(n, n + 1);
                }
            }
            n += 1;
        }
    }
}

/// 2 リスト整列（0x0043e980）: 第 2 リスト、第 1 リストの順に整列する。
pub fn sort_two_lists(
    list_second: &mut [Option<String>],
    list_first: &mut [Option<String>],
    cmp: &mut dyn FnMut(&str, &str) -> i32,
) {
    sort_list(list_second, cmp);
    sort_list(list_first, cmp);
}

// ================= 0x00431160 =================
/// TLS 真偽呼び出し（0x00431160）: 文脈を取得（無ければ生成）し、
/// (arg1, arg2 ハンドル) で呼ぶ（シーム）。戻りの後に arg2 の参照を
/// 減らし（シーム）、0 なら破棄（シーム）する。
#[allow(clippy::too_many_arguments)]
pub fn tls_bool_call(
    get: &mut dyn FnMut() -> u32,
    create: &mut dyn FnMut() -> u32,
    call: &mut dyn FnMut(u32, i32, u32) -> bool,
    arg1: i32,
    arg2: u32,
    dec: &mut dyn FnMut(u32) -> bool,
    destroy: &mut dyn FnMut(u32),
) -> bool {
    let mut ctx = get();
    if ctx == 0 {
        ctx = create();
    }
    let result = call(ctx, arg1, arg2);
    if arg2 != 0 && dec(arg2) {
        destroy(arg2);
    }
    result
}

// ================= 0x004332e0 =================
/// 屋外セル更新（0x004332e0）: 全セルを走査し、型が 6（シーム判定）
/// のセルへ印（シーム）を付ける。最後に大域呼び出し（シーム）を
/// (true, true) で行う。
pub fn outdoor_refresh(
    dimension: u32,
    lookup: &mut dyn FnMut(u32, u32) -> u32,
    cell_type: &mut dyn FnMut(u32) -> u8,
    mark: &mut dyn FnMut(u32),
    finish: &mut dyn FnMut(),
) {
    for x in 0..dimension {
        for y in 0..dimension {
            let cell = lookup(x, y);
            if cell != 0 && cell_type(cell) == 6 {
                mark(cell);
            }
        }
    }
    finish();
}

// ================= 0x00433980 =================
/// セルアクション（0x00433980）: 対象物が無ければ 0。キャッシュ
/// セルがあればそれへ実行（シーム）し、無ければ全セルを走査して
/// 実行が真になったら結果を真にする。結果をバイトで返す。
pub fn cell_action(
    object: Option<u32>,
    cached: Option<u32>,
    dimension: u32,
    lookup: &mut dyn FnMut(u32, u32) -> u32,
    action: &mut dyn FnMut(u32, u32) -> bool,
) -> u8 {
    let mut result = false;
    if let Some(obj) = object {
        if let Some(cell) = cached {
            result = action(cell, obj);
        } else {
            for x in 0..dimension {
                for y in 0..dimension {
                    let cell = lookup(x, y);
                    if cell != 0 && action(cell, obj) {
                        result = true;
                    }
                }
            }
        }
    }
    result as u8
}

// ================= 0x00435c00 =================
/// 地面データのキャッシュ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LandCache {
    /// キャッシュ済みデータ id。
    pub data: u32,
    /// キャッシュのブロック X。
    pub block_x: i32,
    /// キャッシュのブロック Y。
    pub block_y: i32,
}

/// キャッシュつき地面データ（0x00435c00）: ブロック座標を求め、
/// 原典の比較式（blockX を二重に比較し blockY は比較しない）の
/// ままでキャッシュ判定する。ミスならセルから取得（シーム）し、
/// データがあればキャッシュへ保存する。
pub fn cached_land_data(
    position: [f32; 3],
    cache: &mut LandCache,
    get_cell: &mut dyn FnMut(i32, i32) -> Option<u8>,
    query: &mut dyn FnMut(&[f32; 3]) -> u32,
) -> u32 {
    let mut cx = position[0] as i32;
    let mut cy = position[1] as i32;
    if cx % 4096 == 0 && (position[0] as f64) < cx as f64 {
        cx -= 1;
    }
    if cy % 4096 == 0 && (position[1] as f64) < cy as f64 {
        cy -= 1;
    }
    let block_x = cx - cx % 128;
    let block_y = cy - cy % 128;
    if block_x == cache.block_x && block_x == cache.block_x {
        return cache.data;
    }
    let mut data = 0u32;
    if get_cell(cx >> 12, cy >> 12).is_some() {
        data = query(&position);
        if data != 0 {
            cache.data = data;
            cache.block_x = block_x;
            cache.block_y = block_y;
        }
    }
    data
}
