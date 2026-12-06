//! 書き出し系とエントリ一覧構築の下書き（フォーム読み込みの分割モジュール）。
use super::b018_form_load_a::LoadFile;

/// ID リスト系オブジェクトの保存的書き出し。
/// 第 1 フィールドが 0 なら何もしない。2 つの ID 書き出しの後、
/// 3 番目は別シーム、最後に要素ごとのキー配列を書き出す（0 要素は 0）。
pub fn write_id_list(
    field04: u32,
    field05_count: u32,
    field0c: u32,
    items: &[Option<u32>],
    events: &mut Vec<(u32, Vec<u32>)>,
) {
    if field05_count == 0 {
        return;
    }
    events.push((0x464c_4449, vec![field04]));
    events.push((0x434c_4449, vec![field05_count]));
    events.push((0x544c_4449, vec![field0c]));
    let tmp: Vec<u32> = items.iter().map(|i| i.unwrap_or(0)).collect();
    events.push((0x414c_4449, tmp));
}

/// ファイルエントリ一覧の構築。先頭 4 バイトを個数として読み（ビッグエンディアン
/// 時は変換）、個数分のスロットを作り、所有者リストをたどりながら
/// 各スロットへ (件数バイト, 件数 * 0x18 バイト) を割り当てる。
pub fn build_file_entry_list(
    file: &mut dyn LoadFile,
    owner_items: &[u64],
    big_endian: bool,
) -> Vec<(u8, usize, u64)> {
    let size = file.chunk_size() as usize;
    let mut buffer = vec![0u8; size];
    file.read(&mut buffer, size as u32);
    let mut count = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
    if big_endian {
        count = count.swap_bytes();
    }
    let mut offset = 4usize;
    let mut slots = Vec::new();
    for i in 0..count as usize {
        let item = owner_items.get(i).copied().unwrap_or(0);
        let c = buffer[offset];
        offset += 1;
        slots.push((c, offset, item));
        offset += c as usize * 0x18;
    }
    slots
}


#[cfg(test)]
mod tests {
    use super::*;
    use super::super::b018_form_load_a::LoadFile;

    struct FakeFile { size: u32, data: Vec<u8> }
    impl LoadFile for FakeFile {
        fn chunk_type(&mut self) -> u32 { 0 }
        fn chunk_size(&self) -> u32 { self.size }
        fn read(&mut self, buf: &mut [u8], _arg: u32) {
            let n = buf.len().min(self.data.len());
            buf[..n].copy_from_slice(&self.data[..n]);
        }
        fn swapped(&self) -> bool { false }
        fn advance(&mut self) -> bool { false }
        fn form_kind(&mut self) -> u32 { 0 }
    }

    #[test]
    fn write_id_list_skips_when_zero() {
        let mut ev = Vec::new();
        write_id_list(1, 0, 2, &[], &mut ev);
        assert!(ev.is_empty());
        write_id_list(1, 2, 3, &[Some(9), None], &mut ev);
        assert_eq!(ev.len(), 4);
        assert_eq!(ev[3].1, vec![9, 0]);
    }

    #[test]
    fn entry_list_counts() {
        let mut raw = vec![0u8; 64];
        raw[0..4].copy_from_slice(&2u32.to_le_bytes());
        raw[4] = 1;
        raw[4 + 1 + 0x18] = 0;
        let mut f = FakeFile { size: 64, data: raw };
        let slots = build_file_entry_list(&mut f, &[10, 20], false);
        assert_eq!(slots.len(), 2);
        assert_eq!(slots[0].0, 1);
        assert_eq!(slots[0].2, 10);
    }
}
