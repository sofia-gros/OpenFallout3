//! チャンクループ型レコード読み込みの下書き群。
//! ファイル操作はシーム trait で表し、種別チェック・タグ分岐・
//! 進行（次チャンクへ進めなければ終了）の順序を着地する。

/// チャンク読み込みシーム。
pub trait ChunkSource {
    /// レコード種別コード。
    fn record_type(&mut self) -> u32;
    /// 次のタグ（0 で終了）。
    fn next_tag(&mut self) -> u32;
    /// チャンクサイズ。
    fn chunk_size(&self) -> u32;
    /// テキストチャンクを読む（上限バイト数付き）。
    fn read_text(&mut self, limit: u32) -> Vec<u8>;
    /// バイト列を読む。
    fn read_bytes(&mut self, n: usize) -> Vec<u8>;
    /// フォーム ID を読む。
    fn read_form_id(&mut self) -> u32;
    /// エンディアン変換が必要か。
    fn swapped(&self) -> bool;
    /// 次チャンクへ進めるか（false でループ終了）。
    fn advance(&mut self) -> bool;
}

/// 選択子によるスケール値の選択。選択子の戻り 0..=4 で対応する大域値を返し、
/// それ以外は既定の大域値を返す。大域値そのものはシーム（引数）で与える。
pub fn select_scale_value(selector: i32, table: [f32; 5], default_value: f32) -> f32 {
    match selector {
        0..=4 => table[selector as usize],
        _ => default_value,
    }
}

/// 一度だけの登録。登録先が無ければ生成し、種別 0x1e・有効で構成し、
/// 名前を設定して登録シームへ渡す。既にあれば何もしない。
pub fn register_entry_once(existing: bool, events: &mut Vec<String>) -> bool {
    if existing {
        return false;
    }
    events.push("create_entry".into());
    events.push("configure:30:true".into());
    events.push("set_name".into());
    events.push("register".into());
    true
}

/// 汎用チャンクループ: タグを読み、ハンドラへ渡し、進めなければ終了する。
/// ハンドラが false を返したらその場で終了する。
pub fn run_chunk_loop(
    src: &mut dyn ChunkSource,
    handler: &mut dyn FnMut(u32, &mut dyn ChunkSource, &mut Vec<String>) -> bool,
    events: &mut Vec<String>,
) -> bool {
    let mut tag = src.next_tag();
    while tag != 0 {
        if !handler(tag, src, events) {
            return true;
        }
        if !src.advance() {
            break;
        }
        tag = src.next_tag();
    }
    true
}

/// フォームレコードの読み込み。種別が 0x24 でなければ偽。
/// 初期化シームの後、タグ分岐: 編集 ID / 共通データ / 境界 / モデル。
/// 共通データの直後、スワップ時は内容スワップシームを呼ぶ。
pub fn load_form_record(src: &mut dyn ChunkSource, events: &mut Vec<String>) -> bool {
    if src.record_type() != 0x24 {
        return false;
    }
    events.push("zero_contents".into());
    events.push("base_load".into());
    events.push("reset_arg0".into());
    run_chunk_loop(
        src,
        &mut |tag, s, ev| {
            match tag {
                0x4449_4445 => {
                    let t = s.read_text(0x200);
                    ev.push(format!("editor_id:{}", t.len()));
                }
                0x4154_4144 => {
                    ev.push("load_common_data:32".into());
                    if s.swapped() {
                        ev.push("swap_contents".into());
                    }
                }
                0x444e_424f => ev.push("load_bounds".into()),
                0x4c44_4f4d | 0x5444_4f4d => ev.push("load_model_at_0x30".into()),
                _ => {}
            }
            true
        },
        events,
    )
}

/// ツリーレコードの読み込み。種別が 37 でなければ偽。
/// 種子チャンクはサイズ検証（0 でなく 4 の倍数）の後、4 バイト値の列として読み、
/// エンディアン変換を適用し、正の値だけを種子集合シームへ追加する。
pub fn load_tree_record(
    src: &mut dyn ChunkSource,
    events: &mut Vec<String>,
    seeds: &mut Vec<u32>,
    shadow_radius: &mut i32,
) -> bool {
    if src.record_type() != 37 {
        return false;
    }
    events.push("base_load".into());
    run_chunk_loop(
        src,
        &mut |tag, s, ev| {
            match tag {
                0x4449_4445 => {
                    let t = s.read_text(512);
                    ev.push(format!("editor_id:{}", t.len()));
                }
                0x444e_424f => ev.push("load_bounds".into()),
                0x4c44_4f4d | 0x5444_4f4d => ev.push("load_model".into()),
                0x4e4f_4349 => ev.push("load_texture".into()),
                0x5453_4544 | 0x4454_5344 => ev.push("load_destructible".into()),
                0x4d41_4e53 => {
                    let size = s.chunk_size() as usize;
                    if size != 0 && size % 4 == 0 {
                        let raw = s.read_bytes(size);
                        ev.push("reset_seed_set".into());
                        for i in 0..size / 4 {
                            let mut v = u32::from_le_bytes([raw[i * 4], raw[i * 4 + 1], raw[i * 4 + 2], raw[i * 4 + 3]]);
                            if s.swapped() {
                                v = v.swap_bytes();
                            }
                            if v > 0 {
                                seeds.push(v);
                            }
                        }
                    }
                }
                0x4d41_4e43 => {
                    // データ部: サイズが構造体サイズと一致する場合のみ読む想定（シーム）。
                    ev.push("load_tree_data".into());
                    if *shadow_radius < 0 {
                        *shadow_radius = 128;
                    }
                }
                0x4d41_4e42 => {
                    ev.push("load_billboard:8".into());
                }
                _ => {}
            }
            true
        },
        events,
    )
}

/// カメラパスレコードの読み込み。種別不一致で偽。
/// 自分がルート配列の要素なら取り除く等の前処理シームの後、タグ分岐する。
pub fn load_camera_path(
    src: &mut dyn ChunkSource,
    type_ok: bool,
    is_root_element: bool,
    root_index: i32,
    events: &mut Vec<String>,
    shots: &mut Vec<u32>,
    parents: &mut (u32, u32),
) -> bool {
    if !type_ok {
        return false;
    }
    if is_root_element && root_index != -1 {
        events.push(format!("remove_from_root:{root_index}"));
        events.push("rebuild_root".into());
    }
    events.push("base_load".into());
    run_chunk_loop(
        src,
        &mut |tag, s, ev| {
            match tag {
                0x4449_4445 => {
                    let t = s.read_text(0x200);
                    ev.push(format!("editor_id:{}", t.len()));
                }
                0x444e_424f => ev.push("load_bounds".into()),
                0x4154_4144 => ev.push("load_common_data".into()),
                0x4349_4441 => ev.push("load_conditions".into()),
                0x534e_414d => {
                    let id = s.read_form_id();
                    shots.push(id);
                }
                0x414e_414d => {
                    let raw = s.read_bytes(8);
                    if raw.len() >= 8 {
                        let mut a = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
                        let mut b = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
                        if s.swapped() {
                            a = a.swap_bytes();
                            b = b.swap_bytes();
                        }
                        *parents = (a, b);
                    }
                    ev.push("register_path".into());
                }
                _ => {}
            }
            true
        },
        events,
    )
}

/// 所有者レコード A の読み込み（種別チェックなし）。
/// 名前リストチャンクは ID を読み値としてリストへ追加する。
pub fn load_owner_list_record(src: &mut dyn ChunkSource, events: &mut Vec<String>, list: &mut Vec<u32>) -> bool {
    events.push("base_load".into());
    events.push("reset_arg0".into());
    run_chunk_loop(
        src,
        &mut |tag, s, ev| {
            match tag {
                0x4d41_4e4c => {
                    let id = s.read_form_id();
                    list.push(id);
                }
                0x444e_424f => ev.push("vtable56_bounds".into()),
                0x4449_4445 => {
                    let t = s.read_text(512);
                    ev.push(format!("vtable77_editor:{}", t.len()));
                }
                _ => {}
            }
            true
        },
        events,
    )
}

/// 所有者レコード B の読み込み。種別が 5 でなければ偽。アイコン分岐を持つ。
pub fn load_owner_icon_record(src: &mut dyn ChunkSource, events: &mut Vec<String>) -> bool {
    if src.record_type() != 5 {
        return false;
    }
    events.push("base_load".into());
    run_chunk_loop(
        src,
        &mut |tag, s, ev| {
            match tag {
                0x4e4f_4349 => ev.push("load_icon".into()),
                0x444e_424f => ev.push("vtable56_bounds".into()),
                0x4449_4445 => {
                    let t = s.read_text(512);
                    ev.push(format!("vtable77_editor:{}", t.len()));
                }
                _ => {}
            }
            true
        },
        events,
    )
}

/// 音楽種別レコードの読み込み。タグは FNAM / OBND / EDID 相当の 3 種。
pub fn load_music_record(src: &mut dyn ChunkSource, events: &mut Vec<String>) -> bool {
    events.push("base_load".into());
    events.push("reset_arg0".into());
    run_chunk_loop(
        src,
        &mut |tag, s, ev| {
            match tag {
                0x464e_414d => {
                    let t = s.read_text(0);
                    ev.push(format!("set_file_name:{}", t.len()));
                }
                0x444e_424f => ev.push("load_bounds_e0".into()),
                0x4449_4445 => {
                    let t = s.read_text(0x200);
                    ev.push(format!("set_editor_134:{}", t.len()));
                }
                _ => {}
            }
            true
        },
        events,
    )
}

/// 行列シェルレコードの読み込み。種別が 6 でなければ 0 を返す。
/// ループはタグ読み直し型で、読み取りバイトが無ければ終了し、正常終了で 1。
pub fn load_matrix_record(src: &mut dyn ChunkSource, events: &mut Vec<String>, flag_field: &mut u8) -> u8 {
    if src.record_type() != 6 {
        return 0;
    }
    events.push("init_from_source".into());
    loop {
        let tag = src.next_tag();
        if tag == 0 {
            break;
        }
        match tag {
            0x4449_4445 => {
                let t = src.read_text(0x200);
                events.push(format!("v77_editor:{}", t.len()));
            }
            0x444e_424f => events.push("v56_bounds".into()),
            0x4d41_4e46 => {
                let b = src.read_bytes(1);
                if !b.is_empty() {
                    *flag_field = b[0];
                }
            }
            0x5654_4c46 => events.push("read_entry".into()),
            _ => {}
        }
        if !src.advance() {
            break;
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        ty: u32,
        tags: Vec<u32>,
        ti: usize,
        size: u32,
        swapped: bool,
        text: Vec<u8>,
        bytes: Vec<u8>,
        form: u32,
        adv: bool,
    }
    impl ChunkSource for Fake {
        fn record_type(&mut self) -> u32 { self.ty }
        fn next_tag(&mut self) -> u32 {
            let r = self.tags.get(self.ti).copied().unwrap_or(0);
            self.ti += 1;
            r
        }
        fn chunk_size(&self) -> u32 { self.size }
        fn read_text(&mut self, _l: u32) -> Vec<u8> { self.text.clone() }
        fn read_bytes(&mut self, n: usize) -> Vec<u8> { self.bytes[..n.min(self.bytes.len())].to_vec() }
        fn read_form_id(&mut self) -> u32 { self.form }
        fn swapped(&self) -> bool { self.swapped }
        fn advance(&mut self) -> bool { self.adv }
    }
    fn fake(ty: u32, tags: Vec<u32>) -> Fake {
        Fake { ty, tags, ti: 0, size: 0, swapped: false, text: b"abc".to_vec(), bytes: vec![0; 64], form: 42, adv: true }
    }

    #[test]
    fn scale_selector() {
        assert_eq!(select_scale_value(2, [1.0, 2.0, 3.0, 4.0, 5.0], 9.0), 3.0);
        assert_eq!(select_scale_value(7, [1.0, 2.0, 3.0, 4.0, 5.0], 9.0), 9.0);
        assert_eq!(select_scale_value(-1, [1.0; 5], 9.0), 9.0);
    }

    #[test]
    fn register_once_only_when_missing() {
        let mut ev = Vec::new();
        assert!(register_entry_once(false, &mut ev));
        assert_eq!(ev.len(), 4);
        assert!(!register_entry_once(true, &mut ev));
    }

    #[test]
    fn form_record_type_gate() {
        let mut ev = Vec::new();
        assert!(!load_form_record(&mut fake(0x23, vec![]), &mut ev));
        assert!(load_form_record(&mut fake(0x24, vec![0x4449_4445]), &mut ev));
        assert!(ev.iter().any(|e| e.starts_with("editor_id")));
    }

    #[test]
    fn tree_seeds_filter_positive() {
        let mut f = fake(37, vec![0x4d41_4e53]);
        f.size = 8;
        f.bytes[0..4].copy_from_slice(&5u32.to_le_bytes());
        f.bytes[4..8].copy_from_slice(&0u32.to_le_bytes());
        let mut ev = Vec::new();
        let mut seeds = Vec::new();
        let mut shadow = -3;
        assert!(load_tree_record(&mut f, &mut ev, &mut seeds, &mut shadow));
        assert_eq!(seeds, vec![5]);
    }

    #[test]
    fn matrix_record_gate() {
        let mut ev = Vec::new();
        let mut flag = 0u8;
        assert_eq!(load_matrix_record(&mut fake(5, vec![]), &mut ev, &mut flag), 0);
        assert_eq!(load_matrix_record(&mut fake(6, vec![0x4d41_4e46]), &mut ev, &mut flag), 1);
    }
}
