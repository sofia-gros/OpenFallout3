//! d07: 名前によるセル検索の下書き。
//! 根拠: 原典本体 0x0043c730 の計算トレース。

/// ヘッダレコードモデル。
#[derive(Clone, Copy)]
pub struct HeaderRec {
    pub ty: u32,
    pub f08: u32,
    pub f0c: u32,
}

/// 検索対象ファイルのシームトレイト。
pub trait SearchFile {
    /// フォームリスト保持判定。
    fn form_list_check(&mut self) -> bool;
    /// ファイルを開く判定。
    fn open(&mut self) -> bool;
    /// 次ヘッダ（None は終端）。
    fn header(&mut self) -> Option<HeaderRec>;
    /// レコード読み飛ばし。成功で true。
    fn skip_record(&mut self) -> bool;
    /// グループ読み飛ばし。成功で true。
    fn skip_group(&mut self) -> bool;
    /// マスターファイル引き（ファイル id）。
    fn master_for(&mut self, idx: u32) -> Option<u32>;
    /// 自ファイルのインデックス引き（マスターが無い場合）。
    fn own_index(&mut self) -> u32;
    /// サブレコード種別読み。
    fn read_subtype(&mut self) -> u32;
    /// バイト列読み。
    fn read_bytes(&mut self, n: usize) -> Vec<u8>;
    /// バイトスワップフラグ。
    fn byte_swap_flag(&self) -> bool;
    /// サブレコード読み飛ばし。
    fn skip_sub(&mut self) -> bool;
    /// ファイルを閉じる。
    fn close(&mut self);
    /// 残量フィールド (+0x25c)。
    fn remaining(&self) -> u32;
}

/// 0x0043c730 のシーム。
pub struct SearchSeams {
    /// グループ種別コードシーム。
    pub grup_type: u32,
    /// セル種別コードシーム。
    pub cell_type: u32,
    /// レコード種別コードシーム。
    pub record_type: u32,
    /// セルリスト要素 id 列。
    pub cell_items: Vec<u32>,
    /// セル要素の名前照合シーム。命中時は座標を返す。
    pub probe_cell: Box<dyn FnMut(u32, &str) -> Option<(i32, i32)>>,
    /// フォーム id 引きシーム。
    pub form_by_id: Box<dyn FnMut(u32) -> u32>,
    /// マスターのインデックス引きシーム。
    pub master_index: Box<dyn FnMut(u32) -> u32>,
    /// フォームのキャストシーム。
    pub cast_form: Box<dyn FnMut(u32) -> u32>,
    /// フォーム読み込みシーム。
    pub load_form: Box<dyn FnMut(u32)>,
    /// 名前一致判定シーム（バッファ, 名前）。
    pub name_eq: Box<dyn FnMut(&[u8], &str) -> bool>,
}

/// 0x0043c730: 名前に一致するセルを探し、座標出力と結果を返す。
/// 文脈タグは 0x16。
pub fn find_cell_by_name(
    events: &mut Vec<String>,
    seams: &mut SearchSeams,
    name: &str,
    files: &mut [Box<dyn SearchFile>],
) -> (u32, i32, i32) {
    events.push("ctx:0x16".to_string());
    let mut px: i32 = 0;
    let mut result: u32 = 0;
    let mut py: i32 = 0;
    if !name.is_empty() {
        for file in files.iter_mut() {
            if file.form_list_check() {
                for item in &seams.cell_items {
                    let item = *item;
                    if let Some((x, y)) = (seams.probe_cell)(item, name) {
                        px = x;
                        py = y;
                        result = item;
                        break;
                    }
                }
                return (result, px, py);
            }
        }
        for file in files.iter_mut() {
            if !file.open() {
                continue;
            }
            let mut found = false;
            let mut h = file.header();
            while let Some(hdr) = h {
                if found {
                    break;
                }
                let read = if hdr.ty == seams.grup_type {
                    if hdr.f0c == 0 && hdr.f08 == seams.cell_type {
                        found = true;
                        file.skip_record()
                    } else {
                        file.skip_group()
                    }
                } else {
                    file.skip_record()
                };
                h = if read { file.header() } else { None };
            }
            if found {
                found = false;
                let mut h = file.header();
                let mut bail = false;
                while let Some(hdr) = h {
                    if found || bail {
                        break;
                    }
                    let ty = hdr.ty;
                    let mut ok = false;
                    if ty == seams.cell_type {
                        let id = hdr.f0c;
                        let index = match file.master_for((id >> 24) + 1) {
                            Some(m) => (seams.master_index)(m),
                            None => file.own_index(),
                        };
                        let form_id = (index << 24) | (id & 0x00ff_ffff);
                        let f = (seams.form_by_id)(form_id);
                        result = (seams.cast_form)(f);
                        ok = file.skip_record();
                    } else if ty == seams.record_type {
                        let mut sub = file.read_subtype();
                        if sub == 0x4449_4445 {
                            let size = (file.remaining() + 1) as usize;
                            events.push(format!("alloc:{size}"));
                            let buf = file.read_bytes(size);
                            events.push(format!("zero:{size}"));
                            if (seams.name_eq)(&buf, name) {
                                found = true;
                                while sub != 0 {
                                    if sub == 0x434c_4358 {
                                        let raw = file.read_bytes(12);
                                        let mut xb = [0u8; 4];
                                        let mut yb = [0u8; 4];
                                        xb.copy_from_slice(&raw[0..4]);
                                        yb.copy_from_slice(&raw[4..8]);
                                        if file.byte_swap_flag() {
                                            xb.reverse();
                                            yb.reverse();
                                        }
                                        px = i32::from_le_bytes(xb);
                                        py = i32::from_le_bytes(yb);
                                        break;
                                    }
                                    if !file.skip_sub() {
                                        break;
                                    }
                                    sub = file.read_subtype();
                                }
                            }
                            events.push(format!("free:{size}"));
                        }
                        ok = file.skip_record();
                    } else if ty == seams.grup_type {
                        match hdr.f0c {
                            0 => {
                                if hdr.f08 != seams.cell_type {
                                    (seams.load_form)(hdr.f08);
                                    bail = true;
                                } else {
                                    ok = file.skip_record();
                                }
                            }
                            1 | 4 | 5 => {
                                ok = file.skip_record();
                            }
                            6 => {
                                ok = file.skip_group();
                            }
                            _ => {
                                bail = true;
                            }
                        }
                    } else {
                        break;
                    }
                    h = if ok { file.header() } else { None };
                }
            }
            file.close();
            if found {
                break;
            }
            result = 0;
        }
    }
    (result, px, py)
}

#[cfg(test)]
#[path = "d07_tests.rs"]
mod tests;
