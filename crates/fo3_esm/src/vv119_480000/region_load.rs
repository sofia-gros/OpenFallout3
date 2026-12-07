//! リージョンのレコード読み込みと振り分け。正典根拠:
//! vv-117/canon/0049e490.txt, 0049eb40.txt, 0049ffc0.txt。
//! チャンクタグは LE デコードで確認した: 0x44494445='EDID',
//! 0x444e424f='OBND', 0x4d414e57='WNAM', 0x494c5052='RPLI',
//! 0x444c5052='RPLD', 0x424f4452='RDOB', 0x44534452='RDSD',
//! 0x444d4452='RDMD', 0x504d4452='RDMP', 0x4e4c4452='RDLN',
//! 0x4a4f4452='RDOJ', 0x4e4f4349='ICON', 0x544f4452='RDOT',
//! 0x53474452='RDGS', 0x54414452='RDAT', 0x54574452='RDWT'。

/// レコード読み込みファイルのモデル。
pub trait RecordFile {
    /// レコード種別を読む。
    fn record_type(&mut self) -> u8;
    /// 次のチャンク ID を読む (0 で終了)。
    fn chunk_id(&mut self) -> u32;
    /// 現在チャンクのサイズ。
    fn chunk_size(&self) -> u32;
    /// buf を満たすよう読む。
    fn read_bytes(&mut self, buf: &mut [u8]);
    /// フォーム ID を 1 個読む。
    fn read_form_id(&mut self) -> u32;
    /// 次チャンクへ進めるか (false でループ終了)。
    fn advance(&mut self) -> bool;
}

/// ポイントリスト 1 件のモデル。
pub struct PointList {
    /// 距離 (RPLI で設定)。
    pub distance: u32,
    /// RPLD で読み込まれたか。
    pub loaded: bool,
    /// 検証 (引数 true) の結果列。呼び出し毎に記録される。
    pub check_results: Vec<bool>,
    /// 検証の戻り値 (モデル: 保持フラグ)。
    pub valid: bool,
}

/// リージョン読み込み状態のモデル。
pub struct RegionLoadState {
    /// エディタ ID。
    pub editor_id: Vec<u8>,
    /// OBND 読み取り回数。
    pub obnd_reads: u32,
    /// ワールドスペース (フォーム ID、0 は無し)。
    pub world: u32,
    /// ワールドへフラグ設定が行われた回数。
    pub world_flag_sets: u32,
    /// フラグ (bit6 判定用)。
    pub flags: u32,
    /// データハンドラ側フラグ (5AC)。
    pub handler_flag: bool,
    /// ポイントリスト列。
    pub point_lists: Vec<PointList>,
    /// マネージャへ委譲されたチャンクの記録。
    pub mgr_loads: Vec<u32>,
    /// 基底読み込みの呼び出し記録。
    pub base_load_calls: u32,
    /// 基底フラグ設定の記録。
    pub base_flag_calls: Vec<bool>,
}

/// 正典 0049e490: リージョン読み込み。レコード種別が 55 (0x37) で
/// なければ false。基底読み込みと基底フラグ (false) を呼んでから
/// チャンクループ: EDID は 512 バイト読みしてエディタ ID に設定、
/// OBND は専用読み取り、WNAM はフォーム ID を読んでワールド割当
/// (bit6 が立ちハンドラフラグが無いときワールドへ true を設定)、
/// RPLI はポイントリストを生成して距離を設定し末尾へ追加、RPLD は
/// 現在のポイントリストがあれば読み込み、RDOB/RDSD/RDMD/RDMP/RDLN/
/// RDOJ/ICON/RDOT/RDGS/RDAT/RDWT はマネージャの Load へ委譲する。
/// 各チャンク後に次へ進めなければループを抜ける。最後にポイント
/// リストを先頭から検証し、検証が偽のものは Remove + delete して
/// 先頭からやり直す。全て終われば true。
pub fn region_load(state: &mut RegionLoadState, file: &mut dyn RecordFile) -> bool {
    let ty = file.record_type();
    let mut point_list: Option<usize> = None;
    if ty != 55 {
        return false;
    }
    state.base_load_calls += 1;
    state.base_flag_calls.push(false);
    loop {
        let chunk = file.chunk_id();
        if chunk == 0 {
            break;
        }
        match chunk {
            0x44494445 => {
                let mut buf = vec![0u8; 512];
                file.read_bytes(&mut buf);
                state.editor_id = buf;
            }
            0x444e424f => {
                state.obnd_reads += 1;
            }
            0x4d414e57 => {
                let world_id = file.read_form_id();
                state.world = world_id;
                if world_id != 0 && ((state.flags >> 6) & 1) == 1 && !state.handler_flag {
                    state.world_flag_sets += 1;
                }
            }
            0x494c5052 => {
                let distance = file.read_form_id();
                state.point_lists.push(PointList {
                    distance,
                    loaded: false,
                    check_results: Vec::new(),
                    valid: true,
                });
                point_list = Some(state.point_lists.len() - 1);
            }
            0x444c5052 => {
                if let Some(idx) = point_list {
                    state.point_lists[idx].loaded = true;
                }
            }
            0x424f4452 | 0x44534452 | 0x444d4452 | 0x504d4452 | 0x4e4c4452 | 0x4a4f4452
            | 0x4e4f4349 | 0x544f4452 | 0x53474452 | 0x54414452 | 0x54574452 => {
                state.mgr_loads.push(chunk);
            }
            _ => {}
        }
        if !file.advance() {
            break;
        }
    }
    // 偽のポイントリストの除去 (先頭から再走査する正典の形)。
    let mut idx = 0usize;
    while idx < state.point_lists.len() {
        let ok = state.point_lists[idx].valid;
        state.point_lists[idx].check_results.push(ok);
        if !ok {
            state.point_lists.remove(idx);
            idx = 0;
        } else {
            idx += 1;
        }
    }
    true
}

/// チャンクファイルのモデル (草データ系)。
pub trait ChunkFile {
    /// 次のチャンク ID を読む。
    fn chunk_id(&mut self) -> u32;
    /// ファイルサイズ (+0x25c)。
    fn file_size(&self) -> u32;
    /// スワップ済みファイルか (+0x299)。
    fn swapped(&self) -> bool;
    /// ファイル名 (+0x20)。
    fn file_name(&self) -> String;
    /// buf を満たすよう読む。
    fn read_bytes(&mut self, buf: &mut [u8]);
}

/// 草データ (8 バイト)。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GrassData {
    /// ワード 0。
    pub unk00: u32,
    /// ワード 1。
    pub unk04: u32,
}

impl GrassData {
    /// スワップ適用 (外部ヘルパーのモデル: 両ワードのバイトスワップ)。
    pub fn swap(&mut self) {
        self.unk00 = self.unk00.swap_bytes();
        self.unk04 = self.unk04.swap_bytes();
    }
    /// バイト列から読む。
    pub fn from_bytes(b: &[u8]) -> GrassData {
        GrassData {
            unk00: u32::from_le_bytes(b[0..4].try_into().unwrap()),
            unk04: u32::from_le_bytes(b[4..8].try_into().unwrap()),
        }
    }
}

/// 草オブジェクトの生成器 (生成と有効判定は外部の仮想関数)。
pub trait GrassFactory {
    /// 草データから草を生成し、有効判定 (仮想 v04) の結果を返す。
    fn create_grass(&mut self, data: &GrassData) -> bool;
}

/// 正典 0049eb40: 独立した草データローダ。ファイルが無いか先頭チャンク
/// が 'RDGS' でなければ false。count = FileSize >> 3 とし、size & 7 なら
/// 'MODELS: Invalid Region Grass Object Data in file "%s".' を報告して
/// false。count があればデータを一括読みし、スワップファイルなら要素
/// 毎にスワップを適用、草を生成して有効なら登録し、無効なら破棄する。
/// 最後に true。報告は errors へ書く。
pub fn region_grass_load(
    file: Option<&mut dyn ChunkFile>,
    factory: &mut dyn GrassFactory,
    registered: &mut Vec<GrassData>,
    errors: &mut Vec<String>,
) -> bool {
    let file = match file {
        None => return false,
        Some(f) => f,
    };
    if file.chunk_id() != 0x53474452 {
        return false;
    }
    let size = file.file_size();
    let count = size >> 3;
    if size & 7 != 0 {
        errors.push(format!(
            "MODELS: Invalid Region Grass Object Data in file \"{}\".",
            file.file_name()
        ));
        return false;
    }
    if count != 0 {
        let mut bytes = vec![0u8; size as usize];
        file.read_bytes(&mut bytes);
        for i in 0..count as usize {
            let mut d = GrassData::from_bytes(&bytes[i * 8..i * 8 + 8]);
            if file.swapped() {
                d.swap();
            }
            if factory.create_grass(&d) {
                registered.push(d);
            }
        }
    }
    true
}

/// 振り分け先ローダの有無。
#[derive(Clone, Copy, Default)]
pub struct LoaderSet {
    /// サウンドローダ。
    pub sound: bool,
    /// 土地ローダ。
    pub land: bool,
    /// マップローダ。
    pub map: bool,
    /// 天候ローダ。
    pub weather: bool,
    /// 草ローダ。
    pub grass: bool,
}

/// 振り分けイベントの記録。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DispatchEvent {
    /// サウンドローダの Load。
    SoundLoad,
    /// 土地ローダの Load。
    LandLoad,
    /// マップローダの Load。
    MapLoad,
    /// 天候ローダの Load (所有者付き)。
    WeatherLoad,
    /// 草ローダの Load。
    GrassLoad,
}

/// データオブジェクト生成器 (型番号から生成、失敗は None)。
pub trait DataFactory {
    /// 型番号でデータオブジェクトを生成する (識別子を返す)。
    fn create(&mut self, ty: i32) -> Option<u32>;
}

/// 振り分け状態 (現在のデータオブジェクトと所有者参照)。
pub struct DispatchState {
    /// 現在のデータオブジェクト (グローバルのモデル)。
    pub current: Option<u32>,
    /// 所有者への参照が設定されたか。
    pub owner_ref_set: bool,
    /// ローダ有無。
    pub loaders: LoaderSet,
    /// イベント記録。
    pub events: Vec<DispatchEvent>,
    /// 生成オブジェクトへ適用されたペアの記録。
    pub applied_pairs: Vec<[i32; 2]>,
    /// 所有者のリスト (先頭追加)。
    pub owner_list: Vec<u32>,
}

/// 正典 0049ffc0: リージョンデータ振り分け。file か owner が無ければ
/// false。所有者参照を設定し、チャンクで振り分ける: RDMD/RDSD は
/// 共有でサウンドローダ、RDLN/ICON は共有で土地ローダ、RDMP は
/// マップローダ、RDWT は天候ローダ (所有者付き)、RDGS は草ローダ。
/// RDAT は 8 バイトペアを読み (スワップファイルならペアの第 1 ワード
/// のみをスワップする。第 2 ワードはそのまま)、
/// ペア先頭の型で生成し、生成できればペアを適用して所有者リストへ
/// 先頭追加する。戻り値は true。
pub fn region_data_dispatch(
    state: &mut DispatchState,
    file: Option<&mut dyn ChunkFile>,
    owner_present: bool,
    factory: &mut dyn DataFactory,
) -> bool {
    let file = match file {
        None => return false,
        Some(f) => f,
    };
    if !owner_present {
        return false;
    }
    state.owner_ref_set = true;
    match file.chunk_id() {
        0x444d4452 | 0x44534452 => {
            if state.loaders.sound {
                state.events.push(DispatchEvent::SoundLoad);
            }
        }
        0x4e4c4452 | 0x4e4f4349 => {
            if state.loaders.land {
                state.events.push(DispatchEvent::LandLoad);
            }
        }
        0x504d4452 => {
            if state.loaders.map {
                state.events.push(DispatchEvent::MapLoad);
            }
        }
        0x54574452 => {
            if state.loaders.weather {
                state.events.push(DispatchEvent::WeatherLoad);
            }
        }
        0x54414452 => {
            let mut bytes = [0u8; 8];
            file.read_bytes(&mut bytes);
            let mut pair = [
                i32::from_le_bytes(bytes[0..4].try_into().unwrap()),
                i32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            ];
            if file.swapped() {
                // 正典のペア用スワップヘルパーは第 1 ワードのみを
                // バイトスワップする (草データ用の両ワード版とは別物)。
                pair = [pair[0].swap_bytes(), pair[1]];
            }
            state.current = factory.create(pair[0]);
            if let Some(cur) = state.current {
                state.applied_pairs.push(pair);
                state.owner_list.insert(0, cur);
            }
        }
        0x53474452 => {
            if state.loaders.grass {
                state.events.push(DispatchEvent::GrassLoad);
            }
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeRecord {
        ty: u8,
        chunks: Vec<u32>,
        idx: usize,
        forms: Vec<u32>,
        fidx: usize,
        advance_ok: bool,
    }
    impl RecordFile for FakeRecord {
        fn record_type(&mut self) -> u8 {
            self.ty
        }
        fn chunk_id(&mut self) -> u32 {
            if self.idx < self.chunks.len() {
                let c = self.chunks[self.idx];
                self.idx += 1;
                c
            } else {
                0
            }
        }
        fn chunk_size(&self) -> u32 {
            512
        }
        fn read_bytes(&mut self, buf: &mut [u8]) {
            for b in buf.iter_mut() {
                *b = b'E';
            }
        }
        fn read_form_id(&mut self) -> u32 {
            let v = self.forms[self.fidx];
            self.fidx += 1;
            v
        }
        fn advance(&mut self) -> bool {
            self.advance_ok
        }
    }

    #[test]
    fn region_load_full_path() {
        let mut st = RegionLoadState {
            editor_id: vec![],
            obnd_reads: 0,
            world: 0,
            world_flag_sets: 0,
            flags: 1 << 6,
            handler_flag: false,
            point_lists: vec![],
            mgr_loads: vec![],
            base_load_calls: 0,
            base_flag_calls: vec![],
        };
        let mut f = FakeRecord {
            ty: 55,
            chunks: vec![0x44494445, 0x4d414e57, 0x494c5052, 0x444c5052, 0x424f4452],
            idx: 0,
            forms: vec![77, 100],
            fidx: 0,
            advance_ok: true,
        };
        assert!(region_load(&mut st, &mut f));
        assert_eq!(st.editor_id.len(), 512);
        assert_eq!(st.world, 77);
        assert_eq!(st.world_flag_sets, 1);
        assert_eq!(st.point_lists.len(), 1);
        assert_eq!(st.point_lists[0].distance, 100);
        assert!(st.point_lists[0].loaded);
        assert_eq!(st.mgr_loads, vec![0x424f4452]);
        // 種別ゲート
        let mut f2 = FakeRecord {
            ty: 54,
            chunks: vec![],
            idx: 0,
            forms: vec![],
            fidx: 0,
            advance_ok: true,
        };
        assert!(!region_load(&mut st, &mut f2));
    }

    #[test]
    fn region_load_removes_invalid_point_lists() {
        let mut st = RegionLoadState {
            editor_id: vec![],
            obnd_reads: 0,
            world: 0,
            world_flag_sets: 0,
            flags: 0,
            handler_flag: false,
            point_lists: vec![
                PointList { distance: 1, loaded: false, check_results: vec![], valid: false },
                PointList { distance: 2, loaded: false, check_results: vec![], valid: true },
            ],
            mgr_loads: vec![],
            base_load_calls: 0,
            base_flag_calls: vec![],
        };
        let mut f = FakeRecord {
            ty: 55,
            chunks: vec![],
            idx: 0,
            forms: vec![],
            fidx: 0,
            advance_ok: true,
        };
        assert!(region_load(&mut st, &mut f));
        assert_eq!(st.point_lists.len(), 1);
        assert_eq!(st.point_lists[0].distance, 2);
    }

    struct FakeChunk {
        id: u32,
        size: u32,
        swapped: bool,
        data: Vec<u8>,
        pos: usize,
    }
    impl ChunkFile for FakeChunk {
        fn chunk_id(&mut self) -> u32 {
            self.id
        }
        fn file_size(&self) -> u32 {
            self.size
        }
        fn swapped(&self) -> bool {
            self.swapped
        }
        fn file_name(&self) -> String {
            "test.nif".to_string()
        }
        fn read_bytes(&mut self, buf: &mut [u8]) {
            buf.copy_from_slice(&self.data[self.pos..self.pos + buf.len()]);
            self.pos += buf.len();
        }
    }

    struct Factory {
        valid: Vec<bool>,
        idx: usize,
    }
    impl GrassFactory for Factory {
        fn create_grass(&mut self, _data: &GrassData) -> bool {
            let v = self.valid[self.idx];
            self.idx += 1;
            v
        }
    }

    #[test]
    fn grass_load_registers_valid_only() {
        let mut data = Vec::new();
        for i in 0..2u32 {
            data.extend_from_slice(&i.to_le_bytes());
            data.extend_from_slice(&(i + 10).to_le_bytes());
        }
        let mut f = FakeChunk { id: 0x53474452, size: 16, swapped: false, data, pos: 0 };
        let mut fac = Factory { valid: vec![true, false], idx: 0 };
        let mut reg = Vec::new();
        let mut errs = Vec::new();
        assert!(region_grass_load(Some(&mut f), &mut fac, &mut reg, &mut errs));
        assert_eq!(reg.len(), 1);
        assert_eq!(reg[0].unk00, 0);
        // サイズ不正はエラー報告して false
        let mut f2 = FakeChunk { id: 0x53474452, size: 9, swapped: false, data: vec![], pos: 0 };
        let mut fac2 = Factory { valid: vec![], idx: 0 };
        assert!(!region_grass_load(Some(&mut f2), &mut fac2, &mut reg, &mut errs));
        assert_eq!(
            errs[0],
            "MODELS: Invalid Region Grass Object Data in file \"test.nif\"."
        );
    }

    struct DataFac;
    impl DataFactory for DataFac {
        fn create(&mut self, ty: i32) -> Option<u32> {
            if ty >= 0 {
                Some((ty as u32) + 100)
            } else {
                None
            }
        }
    }

    #[test]
    fn dispatch_rdat_creates_and_prepends() {
        let mut st = DispatchState {
            current: None,
            owner_ref_set: false,
            loaders: LoaderSet { sound: true, ..Default::default() },
            events: vec![],
            applied_pairs: vec![],
            owner_list: vec![999],
        };
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&5i32.to_le_bytes());
        bytes.extend_from_slice(&6i32.to_le_bytes());
        let mut f = FakeChunk { id: 0x54414452, size: 8, swapped: false, data: bytes, pos: 0 };
        assert!(region_data_dispatch(&mut st, Some(&mut f), true, &mut DataFac));
        assert!(st.owner_ref_set);
        assert_eq!(st.current, Some(105));
        assert_eq!(st.applied_pairs, vec![[5, 6]]);
        assert_eq!(st.owner_list, vec![105, 999]);
        // RDMD はサウンド共有
        let mut f2 = FakeChunk { id: 0x444d4452, size: 0, swapped: false, data: vec![], pos: 0 };
        assert!(region_data_dispatch(&mut st, Some(&mut f2), true, &mut DataFac));
        assert_eq!(st.events, vec![DispatchEvent::SoundLoad]);
        // owner 無しは false
        let mut f3 = FakeChunk { id: 0x444d4452, size: 0, swapped: false, data: vec![], pos: 0 };
        assert!(!region_data_dispatch(&mut st, Some(&mut f3), false, &mut DataFac));
    }

    #[test]
    fn dispatch_rdat_swapped_swaps_first_word_only() {
        let mut st = DispatchState {
            current: None,
            owner_ref_set: false,
            loaders: LoaderSet::default(),
            events: vec![],
            applied_pairs: vec![],
            owner_list: vec![],
        };
        // スワップ済みファイル: ペア (0x01000000, 0x06000000) を LE で置く。
        // 第 1 ワードだけが bswap され 1 になり、第 2 ワードは 0x06000000
        // のまま適用される (両ワード版なら第 2 ワードも 6 になる)。
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x01000000i32.to_le_bytes());
        bytes.extend_from_slice(&0x06000000i32.to_le_bytes());
        let mut f = FakeChunk { id: 0x54414452, size: 8, swapped: true, data: bytes, pos: 0 };
        assert!(region_data_dispatch(&mut st, Some(&mut f), true, &mut DataFac));
        assert_eq!(st.applied_pairs, vec![[1, 0x06000000]]);
    }
}
