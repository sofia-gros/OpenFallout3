//! バッチ3: ハンドラ走査、ストリーム読み書き、エントリ構築など。

/// VA 00772c90 が走査するリストのシーム。
pub trait HandleList {
    fn head(&self) -> Option<usize>;
    fn item_of(&self, node: usize) -> Option<usize>;
    fn next_of(&self, node: usize) -> Option<usize>;
    fn handler_of(&self, item: usize) -> Option<usize>;
    fn handle(&mut self, handler: usize, item: usize, flag: i32);
}

/// VA 00772c90: リストの全要素へハンドラ（フラグ 1）を適用する。
/// 要素が無いノードに当たったら即座に戻る。処理中に次のノードが変わっていたら先頭から辿り直す。
pub fn handle_all_items(list_present: bool, list: &mut impl HandleList) {
    if !list_present {
        return;
    }
    let mut node = list.head();
    while let Some(n) = node {
        let item = match list.item_of(n) {
            None => return,
            Some(i) => i,
        };
        let next = list.next_of(n);
        if let Some(h) = list.handler_of(item) {
            list.handle(h, item, 1);
            if next != list.next_of(n) {
                node = list.head();
                continue;
            }
        }
        node = next;
    }
}

/// VA 00767570 の大域状態フラグ。
#[derive(Default)]
pub struct SequenceGlobals {
    pub flag_first: bool,
    pub flag_second: bool,
}

/// VA 00767570: アクターのシーケンスを止める。
/// 引き当てと有効判定を通れば、大域状態のフラグを落として立て、アクターのフラグがあれば
/// ノードとシーケンスを辿って再生位置 0 で止め、プロセスの 2 呼び出しを行う。
/// keep でなければ大域浮動小数へ定数を書き、最後に大域状態を必ず無しに戻す。
#[allow(clippy::too_many_arguments)]
pub fn stop_actor_sequence(
    id: u32,
    keep: bool,
    state: Option<&mut SequenceGlobals>,
    state_present: bool,
    global_float: &mut f32,
    const_float: f32,
    mut lookup_actor: impl FnMut(u32) -> Option<usize>,
    mut actor_valid: impl FnMut(usize) -> bool,
    mut actor_flag: impl FnMut(usize) -> bool,
    mut find_node: impl FnMut(usize) -> Option<usize>,
    mut node_sequence: impl FnMut(usize) -> Option<usize>,
    mut play_at: impl FnMut(f32, usize, usize),
    mut set_sequence_time: impl FnMut(usize, usize, f32),
    mut process_a: impl FnMut(i32),
    mut process_b: impl FnMut(i32),
    mut clear_state: impl FnMut(),
) {
    let actor = lookup_actor(id);
    if let Some(a) = actor {
        if actor_valid(a) {
            if state_present {
                if let Some(s) = state {
                    s.flag_second = false;
                    s.flag_first = true;
                }
                if actor_flag(a) {
                    if let Some(node) = find_node(a) {
                        if let Some(seq) = node_sequence(node) {
                            play_at(0.0, node, seq);
                            set_sequence_time(node, seq, 0.0);
                        }
                    }
                    process_a(0);
                    process_b(0);
                }
            }
            if !keep {
                *global_float = const_float;
            }
        }
    }
    clear_state();
}

/// VA 0077a330 の配列状態。
pub struct NotifyArrayState {
    pub items: Vec<usize>,
    pub present: bool,
    pub capacity: i32,
    pub count: i32,
    pub float_field: f32,
}

/// VA 0077a330: 解決先があれば全要素へ（要素, 1）を通知し、その後に配列を解放して
/// 容量と件数を 0 に戻し、浮動小数フィールドを 0 にする。
pub fn notify_all_and_clear_array(
    state: &mut NotifyArrayState,
    resolver_present: bool,
    mut notify: impl FnMut(usize, i32),
    mut free_array: impl FnMut(usize),
) {
    let mut i: u32 = 0;
    if resolver_present {
        while i < state.count as u32 {
            let item = state.items[i as usize];
            notify(item, 1);
            i += 1;
        }
    }
    if state.present {
        free_array(state.items.as_ptr() as usize);
        state.present = false;
        state.capacity = 0;
        state.count = 0;
        state.items = Vec::new();
    }
    state.float_field = 0.0;
}

/// VA 0076b030 の読み込み先状態。
#[derive(Default)]
pub struct StreamLoadState {
    /// 現在の単独要素 (キー, 値)。
    pub current_item: Option<(i8, f32)>,
    /// 押し退けられた要素の列（新しいものが先頭）。
    pub pushed_front: Vec<(i8, f32)>,
}

/// VA 0076b030: ストリームから件数 (2 バイト) を読み、その数だけ (キー 1 バイト, 値 4 バイト)
/// を読んで要素化する。種別情報の第 1 フラグが立てば種別付き追加、そうでなければ
/// 現在要素を鎖の先頭へ押し退けてから新しい要素を現在要素にする。
pub fn load_keyed_entries(
    state: &mut StreamLoadState,
    mut read_count: impl FnMut() -> u16,
    mut read_entry: impl FnMut() -> (i8, f32),
    mut lookup_info_flags: impl FnMut(i8) -> Option<u32>,
    mut add_typed: impl FnMut(i8, (i8, f32)),
) {
    let count = read_count();
    let mut i: u32 = 0;
    while i < count as u32 {
        let (key, value) = read_entry();
        let entry = (key, value);
        let k = entry.0;
        let info = lookup_info_flags(k);
        let typed = matches!(info, Some(flags) if flags & 1 != 0);
        if typed {
            add_typed(k, entry);
        } else {
            if let Some(old) = state.current_item.take() {
                state.pushed_front.insert(0, old);
            }
            state.current_item = Some(entry);
        }
        i += 1;
    }
}

/// VA 0076ad00 の保持者状態。
pub struct SlotHolderState {
    pub slots: Vec<usize>,
}

/// VA 0076ad00: オブジェクトか保持者があれば処理する。
/// 保持者があればまず索引位置の除去を行い、オブジェクトの浮動小数が非 0 か自身フラグが立てば、
/// 保持者を用意（無ければ生成）して索引表引き位置へオブジェクトを格納する。
pub fn set_slotted_object(
    self_flag: bool,
    holder: &mut Option<SlotHolderState>,
    index: i8,
    object: Option<(usize, f32)>,
    index_table: &[i32],
    mut remove_at: impl FnMut(i8),
    mut create_holder: impl FnMut() -> SlotHolderState,
) {
    if object.is_some() || holder.is_some() {
        if holder.is_some() {
            remove_at(index);
        }
        if let Some((token, f)) = object {
            if f != 0.0 || self_flag {
                if holder.is_none() {
                    *holder = Some(create_holder());
                }
                let n = index_table[index as usize];
                let h = holder.as_mut().unwrap();
                if h.slots.len() <= n as usize {
                    h.slots.resize(n as usize + 1, 0);
                }
                h.slots[n as usize] = token;
            }
        }
    }
}

/// VA 00766c00: 管理者から (a, c) でエントリを構築し、現在のノードがあれば
/// c の第 1 ビットで位置とノードを加え、最後に b を記録してエントリを返す。
/// ノード取得は条件判定と追加引数で別々に呼ばれる。
pub fn build_entry_with_node(
    a: i32,
    b: i32,
    c: i32,
    mut build: impl FnMut(i32, i32) -> usize,
    mut get_node: impl FnMut() -> Option<usize>,
    mut node_position: impl FnMut() -> (f32, f32, f32),
    mut add_position: impl FnMut(usize, (f32, f32, f32)),
    mut add_node: impl FnMut(usize, usize),
    mut record: impl FnMut(usize, i32),
) -> usize {
    let entry = build(a, c);
    if get_node().is_some() {
        if c & 2 != 0 {
            let v = node_position();
            add_position(entry, v);
            let node = get_node().unwrap_or(0);
            add_node(entry, node);
        }
    }
    record(entry, b);
    entry
}

/// VA 00775210 のキュー状態。
#[derive(Default)]
pub struct RecordQueueState {
    pub queued_records: Vec<(i32, usize)>,
    pub current_source: usize,
}

/// VA 00775210: 供給元が変わっていたら旧ペイロードを片付け、新しい供給元のリスト (引数 1) を
/// 辿って、データのあるノードごとに記録を作り、キーが非 0 ならキューへ、0 なら破棄する。
/// 最後にリストを片付けて破棄し、現在供給元を更新する。
pub fn refresh_records_from_source(
    state: &mut RecordQueueState,
    mut get_source: impl FnMut() -> usize,
    mut clear_payloads: impl FnMut(),
    mut source_list: impl FnMut(usize, i32) -> Vec<Option<usize>>,
    mut data_key: impl FnMut(usize) -> i32,
    mut clear_list: impl FnMut(),
    mut free_list: impl FnMut(),
) {
    let source = get_source();
    if state.current_source != source {
        clear_payloads();
        if source != 0 {
            let list = source_list(source, 1);
            for data in list.iter() {
                if let Some(d) = data {
                    let key = data_key(*d);
                    if key != 0 {
                        state.queued_records.push((key, *d));
                    }
                }
            }
            clear_list();
            free_list();
        }
        state.current_source = source;
    }
}

/// VA 00763dc0 が使う保存ストリームのモデル。
pub struct SaveStream {
    pub bytes: Vec<u8>,
    pub active: bool,
    pub current_form: Option<(u32, i32)>,
}

impl SaveStream {
    pub fn pos(&self) -> u32 {
        self.bytes.len() as u32
    }
    pub fn write_u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    pub fn write_u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    pub fn backpatch_u16(&mut self, at: u32, v: u16) {
        let b = v.to_le_bytes();
        self.bytes[at as usize] = b[0];
        self.bytes[at as usize + 1] = b[1];
    }
}

/// VA 00763dc0: 基底保存の後にブロック印とサイズ欄を書き、自身の値を書き、
/// フラグ 0x100000 があればサブ保存を行い、デバッグ大域が立てばログを出し、
/// 最後にブロックサイズを後から埋める。
#[allow(clippy::too_many_arguments)]
pub fn save_process_block(
    stream: &mut SaveStream,
    self_value: u32,
    flags: u32,
    b: i32,
    debug_enabled: bool,
    mut base_save: impl FnMut(u32, i32),
    mut sub_save: impl FnMut(),
    mut form_name: impl FnMut(u32) -> String,
    mut log: impl FnMut(String),
) {
    base_save(flags, b);
    let mut start_pos: u32 = 0;
    let block_size: u16 = 0;
    let before = stream.pos();
    if stream.active {
        stream.write_u32(0x424c_4f4b);
        start_pos = stream.pos();
        stream.write_u16(block_size);
    }
    stream.write_u32(self_value);
    if flags & 0x0010_0000 != 0 {
        sub_save();
    }
    if debug_enabled {
        let cur = stream.current_form;
        let pos = stream.pos();
        if let Some((form_id, form_flags)) = cur {
            let name = form_name(form_id);
            log(format!(
                "SaveGame(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                pos - before,
                form_id,
                name,
                form_flags,
                0x27a,
                "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\ai\\MiddleLowProcess.cpp"
            ));
        }
    }
    if stream.active {
        let size = (stream.pos() - start_pos) as u16;
        stream.backpatch_u16(start_pos, size);
    }
}

/// VA 0076de90: 基礎ベクトルに、中央オブジェクトの子ベクトルへ定数 6.999040126800537 を
/// 掛けたものを dt 倍して加える。dt が正でなければ基礎ベクトルをそのまま返す。
/// 中央取得は 2 回呼ばれる。子が無い場合は原典では未初期化値の使用（未定義動作）であり対象外。
pub fn integrate_vector(
    base: (f32, f32, f32),
    dt: f32,
    mut get_mid_child: impl FnMut() -> Option<Option<(f32, f32, f32)>>,
) -> (f32, f32, f32) {
    let mut out = base;
    if dt > 0.0 {
        if get_mid_child().is_none() {
            return out;
        }
        let mut tmp = (0.0f32, 0.0f32, 0.0f32);
        if let Some(Some(p)) = get_mid_child() {
            const K: f64 = 6.999040126800537;
            tmp = (
                (p.0 as f64 * K) as f32,
                (p.1 as f64 * K) as f32,
                (p.2 as f64 * K) as f32,
            );
        }
        let delta = (tmp.0 * dt, tmp.1 * dt, tmp.2 * dt);
        out = (out.0 + delta.0, out.1 + delta.1, out.2 + delta.2);
    }
    out
}

/// VA 00775390 の書式文字列群（大域文字列データのシーム）。
pub struct DescriptionStrings {
    pub format: String,
    pub prefix_enabled: String,
    pub prefix_disabled: String,
}

/// VA 00775390: 出力先とオブジェクトがあれば、有効判定で接頭辞を選び、
/// 2 つの値と内部フィールドで書式化して出力へ渡す。戻りは常に 0。
pub fn describe_object(
    object: Option<usize>,
    output_present: bool,
    strings: &DescriptionStrings,
    inner_field: u32,
    mut check_enabled: impl FnMut(usize, i32) -> bool,
    mut value_first: impl FnMut(usize) -> u32,
    mut value_second: impl FnMut(usize) -> u32,
    mut format_text: impl FnMut(&str, &str, u32, u32, u32) -> String,
    mut write_out: impl FnMut(String),
) -> i8 {
    if output_present && object.is_some() {
        let obj = object.unwrap();
        let enabled = check_enabled(obj, 0);
        let prefix = if enabled { &strings.prefix_enabled } else { &strings.prefix_disabled };
        let v1 = value_first(obj);
        let v2 = value_second(obj);
        let text = format_text(&strings.format, prefix, v1, v2, inner_field);
        write_out(text);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct ListImpl {
        nodes: Vec<(Option<usize>, Option<usize>, Option<usize>)>, // item, next, handler per node index+token
        log: Vec<usize>,
        mutate_on_handle: bool,
    }
    impl HandleList for ListImpl {
        fn head(&self) -> Option<usize> { Some(0) }
        fn item_of(&self, node: usize) -> Option<usize> { self.nodes[node].0 }
        fn next_of(&self, node: usize) -> Option<usize> { self.nodes[node].1 }
        fn handler_of(&self, item: usize) -> Option<usize> { self.nodes.iter().find(|_| true).map(|_| item) }
        fn handle(&mut self, _h: usize, item: usize, _f: i32) {
            self.log.push(item);
            if self.mutate_on_handle && item == 100 {
                self.nodes[0].1 = Some(2);
                self.mutate_on_handle = false;
            }
        }
    }

    #[test]
    fn handle_all_restarts_on_change() {
        let mut l = ListImpl {
            nodes: vec![(Some(100), Some(1), None), (Some(101), Some(2), None), (Some(102), None, None)],
            log: Vec::new(),
            mutate_on_handle: true,
        };
        handle_all_items(true, &mut l);
        // first pass: handle 100, next changed -> restart: handle 100 again, then 102
        assert_eq!(l.log, vec![100, 100, 102]);
    }

    #[test]
    fn stop_sequence_clears_state_always() {
        let cleared = RefCell::new(false);
        let mut gf = 1.0f32;
        let mut s = SequenceGlobals::default();
        stop_actor_sequence(
            5, false, Some(&mut s), true, &mut gf, 2.5,
            |_| Some(9), |_| true, |_| false,
            |_| None, |_| None, |_, _, _| {}, |_, _, _| {}, |_| {}, |_| {},
            || *cleared.borrow_mut() = true,
        );
        assert!(*cleared.borrow());
        assert_eq!(gf, 2.5);
        assert!(s.flag_first && !s.flag_second);
    }

    #[test]
    fn stream_load_pushes_front() {
        let mut st = StreamLoadState::default();
        let entries = RefCell::new(vec![(1i8, 10.0f32), (2, 20.0), (3, 30.0)]);
        load_keyed_entries(
            &mut st,
            || 3,
            || entries.borrow_mut().remove(0),
            |_| Some(0),
            |_, _| {},
        );
        assert_eq!(st.current_item, Some((3, 30.0)));
        assert_eq!(st.pushed_front, vec![(2, 20.0), (1, 10.0)]);
    }

    #[test]
    fn save_block_backpatch() {
        let mut stream = SaveStream { bytes: Vec::new(), active: true, current_form: None };
        save_process_block(&mut stream, 0xdead, 0, 0, false, |_, _| {}, || {}, |_| String::new(), |_| {});
        // header(4) + size(2) + value(4) = 10 bytes; size field = pos(10) - start(4) = 6
        assert_eq!(stream.bytes.len(), 10);
        assert_eq!(u16::from_le_bytes([stream.bytes[4], stream.bytes[5]]), 6);
        assert_eq!(u32::from_le_bytes([stream.bytes[0], stream.bytes[1], stream.bytes[2], stream.bytes[3]]), 0x424c_4f4b);
    }

    #[test]
    fn integrate_paths() {
        assert_eq!(integrate_vector((1.0, 2.0, 3.0), 0.0, || None), (1.0, 2.0, 3.0));
        assert_eq!(integrate_vector((1.0, 2.0, 3.0), 1.0, || None), (1.0, 2.0, 3.0));
        let v = integrate_vector((0.0, 0.0, 0.0), 1.0, || Some(Some((1.0, 0.0, 0.0))));
        assert!((v.0 - 6.99904).abs() < 0.001);
    }

    #[test]
    fn refresh_records() {
        let mut st = RecordQueueState::default();
        refresh_records_from_source(
            &mut st,
            || 7,
            || {},
            |_, _| vec![Some(11), None, Some(12)],
            |d| if d == 11 { 3 } else { 0 },
            || {},
            || {},
        );
        assert_eq!(st.queued_records, vec![(3, 11)]);
        assert_eq!(st.current_source, 7);
    }
}
