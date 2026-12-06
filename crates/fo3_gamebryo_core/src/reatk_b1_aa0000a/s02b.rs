//! s02b: 0x00ab8880〜0x00aa9a50 帯（6件）。
/// 0x00ab8880: 基底呼びの後、count 件を逆順にコンポーネントへ設定する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FillOwner {
    pub values: Vec<u32>,
    pub count: u16,
}

impl FillOwner {
    pub fn fill(
        &self,
        base: &mut dyn FnMut(),
        init: &mut dyn FnMut(u32),
        set: &mut dyn FnMut(u32, u32),
    ) {
        base();
        let mut remaining = self.count as u32;
        if remaining != 0 {
            init(remaining);
            loop {
                remaining -= 1;
                set(remaining, self.values[remaining as usize]);
                if remaining == 0 {
                    break;
                }
            }
        }
    }
}

/// 0x00ab95d0 のボックス群。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxGroup {
    pub count: u16,
    pub first: [[f32; 3]; 8],
    pub second: [[f32; 3]; 8],
}

impl Default for BoxGroup {
    fn default() -> Self {
        BoxGroup { count: 0, first: [[0.0; 3]; 8], second: [[0.0; 3]; 8] }
    }
}

/// 0x00ab95d0: デカール複製。基底複製→count 写し→群ごとに新規ボックスを作り点列を写す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DecalData {
    pub count: u16,
    pub groups: Vec<BoxGroup>,
}

impl DecalData {
    pub fn copy_to(
        &self,
        dest: &mut DecalData,
        base_copy: &mut dyn FnMut(&mut DecalData),
        create_box: &mut dyn FnMut() -> BoxGroup,
    ) {
        base_copy(dest);
        dest.count = self.count;
        let mut i = 0;
        while i < self.count {
            dest.groups[i as usize] = create_box();
            dest.groups[i as usize].count = self.groups[i as usize].count;
            let mut j = 0;
            while j < self.groups[i as usize].count {
                dest.groups[i as usize].first[j as usize] = self.groups[i as usize].first[j as usize];
                dest.groups[i as usize].second[j as usize] = self.groups[i as usize].second[j as usize];
                j += 1;
            }
            i += 1;
        }
    }
}

/// 0x00ab97d0: レコード列の書き出し。各書き込みの戻り値を offset へ累算する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RecordWriter {
    pub offset: i32,
}

impl RecordWriter {
    pub fn write_all(
        &mut self,
        count_field: u16,
        records: &[u16],
        init: &mut dyn FnMut(),
        write: &mut dyn FnMut(&str, u32) -> i32,
    ) {
        init();
        let mut sz = 2u32;
        let r = write("hdr", sz);
        self.offset += r;
        let mut i = 0;
        while i < count_field {
            let header = records[i as usize];
            sz = 2;
            let r = write("rec", sz);
            self.offset += r;
            sz = 4;
            let r = write("body4", header as u32 * 12);
            self.offset += r;
            sz = 4;
            let r = write("body64", header as u32 * 12);
            self.offset += r;
            let _ = sz;
            i += 1;
        }
    }
}

/// 0x00aa5000: ページ集合の構築。基底 (10,1,24) → フィールド初期化 → helper (6,7,8) → 先頭データ取得。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PagedSet {
    pub unk40: u32,
    pub unk44: u32,
    pub unk48: u32,
    pub unk50: u32,
    pub unk54: u32,
    pub unk58: u32,
    pub helper: u32,
    pub first_data: u32,
}

impl PagedSet {
    pub fn new(
        base: &mut dyn FnMut(u32, u32, u32),
        make_helper: &mut dyn FnMut(u32, u32, u32) -> u32,
        get_data: &mut dyn FnMut(u32) -> u32,
    ) -> PagedSet {
        base(10, 1, 24);
        let mut set = PagedSet {
            unk40: 6,
            unk44: 0,
            unk48: 0,
            unk50: 0,
            unk54: 0,
            unk58: 0,
            helper: 0,
            first_data: 0,
        };
        set.helper = make_helper(6, 7, 8);
        set.first_data = get_data(0);
        set
    }
}

/// 0x00aa54e0: リソース読み。ハンドル優先、なければ名前からパスを作り開く。どちらも無ければ 0。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceOwner {
    pub name: Option<String>,
    pub handle: Option<u32>,
}

impl ResourceOwner {
    pub fn load(
        &self,
        arg1: i32,
        arg2: i32,
        from_handle: &mut dyn FnMut(i32, u32, i32, i32) -> u32,
        build_path: &mut dyn FnMut(&str) -> String,
        open: &mut dyn FnMut(&str, i32) -> u32,
    ) -> u32 {
        let mut result = 0u32;
        if let Some(handle) = self.handle {
            result = from_handle(arg1, handle, -1, 0);
        } else if let Some(name) = &self.name {
            let path;
            if arg1 == 0 {
                path = build_path(name);
            } else {
                path = name.clone();
            }
            result = open(&path, arg2);
        }
        result
    }
}

/// 0x00aa9a50 のノード。生成直後: flag_ae=0, flag_af=0xff, flag_ad=0, flag_ac=1。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlagNode {
    pub table: u32,
    pub flag_ac: u8,
    pub flag_ad: u8,
    pub flag_ae: u8,
    pub flag_af: u8,
}

impl FlagNode {
    pub fn new_default(table_id: u32, base: &mut dyn FnMut()) -> FlagNode {
        base();
        FlagNode { table: table_id, flag_ac: 1, flag_ad: 0, flag_ae: 0, flag_af: 0xff }
    }

    /// 0x00aa9a50: 生成→初期化 seam→自フラグ (ae, af) を写し、ad を設定 seam へ渡す。
    pub fn create(
        &self,
        argument: u32,
        table_id: u32,
        init: &mut dyn FnMut(&mut FlagNode, u32),
        set_flag: &mut dyn FnMut(&mut FlagNode, u8),
    ) -> FlagNode {
        let mut node = FlagNode::new_default(table_id, &mut || {});
        init(&mut node, argument);
        node.flag_ae = self.flag_ae;
        node.flag_af = self.flag_af;
        set_flag(&mut node, self.flag_ad);
        node
    }
}
