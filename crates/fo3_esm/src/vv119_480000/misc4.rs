//! 保存・読み込み・解決まわりの小関数。正典根拠:
//! vv-117/canon/0049cd00.txt, 0049cc40.txt, 0049e1c0.txt, 0049c9f0.txt。

/// 保存バッファ (型付き書き込み)。
pub trait SaveBuffer {
    /// データを型付きで書く。
    fn write(&mut self, data: &[u8], ty: i32);
}

/// アニメーション保存対象。
pub struct AnimSaveState {
    /// 状態バイト (0x44)。
    pub state44: u8,
    /// ワード 34。
    pub unk34: u32,
    /// ワード 38。
    pub unk38: u32,
    /// ワード 54。
    pub unk54: u32,
    /// 時刻 (0x48)。
    pub time48: f32,
}

/// 正典 0049cd00: 保存。temp = time48 + value を 4 バイト書き、
/// state44 を 1 バイト書き、unk34 / unk38 / unk54 を各 4 バイト
/// 書く (全て型 0)。
pub fn anim_save(state: &AnimSaveState, buffer: &mut dyn SaveBuffer, value: f32) {
    let temp = state.time48 + value;
    buffer.write(&temp.to_le_bytes(), 0);
    buffer.write(&[state.state44], 0);
    buffer.write(&state.unk34.to_le_bytes(), 0);
    buffer.write(&state.unk38.to_le_bytes(), 0);
    buffer.write(&state.unk54.to_le_bytes(), 0);
}

/// 読み込みストリーム (バージョンバイト付き)。
pub trait LoadStream2 {
    /// f32 を読む。
    fn read_f32(&mut self) -> f32;
    /// i32 を読む。
    fn read_i32(&mut self) -> i32;
    /// ストリーム +0x80 のバージョンバイト。
    fn version_byte(&self) -> u8;
}

/// 適用処理 (外部ヘルパー)。
pub trait ApplyFn {
    /// 値を適用する。
    fn apply(&mut self, value: f32, flag: i32);
}

/// アニメーション読み込み対象。
pub struct AnimLoadState {
    /// ワード 34。
    pub unk34: f32,
    /// ワード 38。
    pub unk38: f32,
    /// ワード 44 (モード)。
    pub unk44: i32,
    /// ワード 48 (差分)。
    pub unk48: f32,
    /// ワード 4C。
    pub unk4c: f32,
    /// ワード 50。
    pub unk50: f32,
    /// ワード 54。
    pub unk54: f32,
}

/// 正典 0049cc40: 読み込み。v を読み、unk44 を読み、ストリームの
/// バージョンバイトが 0x71 未満なら v をもう一度読む (後の値が残る)。
/// unk48 = v - p とし、unk34 / unk38 / unk54 を読む。unk4C と unk50
/// へ -FLT_MAX を入れ、mode = unk44 - 1 が符号なしで 2 以下なら
/// p = unk48 + p として適用処理 (p, 1) を呼ぶ。
pub fn anim_load(state: &mut AnimLoadState, stream: &mut dyn LoadStream2, p: f32, apply: &mut dyn ApplyFn) {
    let mut v = stream.read_f32();
    state.unk44 = stream.read_i32();
    if stream.version_byte() < 0x71 {
        v = stream.read_f32();
    }
    state.unk48 = v - p;
    state.unk34 = stream.read_f32();
    state.unk38 = stream.read_f32();
    state.unk54 = stream.read_f32();
    let mut mode = state.unk44;
    state.unk4c = -f32::MAX;
    mode -= 1;
    state.unk50 = -f32::MAX;
    if (mode as u32) <= 2 {
        let p2 = state.unk48 + p;
        apply.apply(p2, 1);
    }
}

/// ワールドスペース解決の外部処理。
pub trait WorldResolver {
    /// ファイル添字を得る (引数 -1)。
    fn file_index(&mut self, arg: i32) -> i32;
    /// ID を再マッピングする。
    fn remap_id(&mut self, id: u32, file: i32) -> u32;
    /// ID からワールドスペースを引く (型が合わなければ None)。
    fn lookup_world(&mut self, id: u32) -> Option<u32>;
    /// ワールドスペースへフラグを設定する。
    fn world_set_flag(&mut self, world: u32, value: i32);
    /// 基底フラグを設定する。
    fn set_base_flag(&mut self, value: i32);
}

/// ワールドスペース保持オブジェクト。
pub struct WorldHolder {
    /// フラグ (bit3 / bit6 判定)。
    pub flags: u32,
    /// ワールドスペース識別子。
    pub world: u32,
}

/// 正典 0049e1c0: ワールドスペース解決。bit3 が立っていれば何も
/// しない。そうでなければ現在の world を ID として再マッピングし、
/// 引き直して型が合えば差し替え、bit6 が立ちハンドラフラグが
/// 無ければそのワールドへ 1 を設定する。最後に基底フラグへ 1 を
/// 設定する (引き直しの成否によらない)。
pub fn resolve_worldspace(
    holder: &mut WorldHolder,
    handler_flag: bool,
    resolver: &mut dyn WorldResolver,
) {
    if (holder.flags >> 3) & 1 == 0 {
        let id = holder.world;
        let file = resolver.file_index(-1);
        let id = resolver.remap_id(id, file);
        if let Some(world_ref) = resolver.lookup_world(id) {
            holder.world = world_ref;
            if ((holder.flags >> 6) & 1) == 1 && !handler_flag {
                resolver.world_set_flag(world_ref, 1);
            }
        }
        resolver.set_base_flag(1);
    }
}

/// 大きなオブジェクト (45 ワード)。
pub struct BigObject {
    /// ワード列。
    pub words: [i32; 45],
}

/// 正典 0049c9f0: オブジェクト生成ファクトリ。引数は使わず、新規
/// オブジェクトを返す (コンストラクタ本体は正典ブロック外のため、
/// モデルではゼロ初期化)。
pub fn create_big_object(_unused: i32) -> BigObject {
    BigObject { words: [0; 45] }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Buf {
        writes: Vec<(Vec<u8>, i32)>,
    }
    impl SaveBuffer for Buf {
        fn write(&mut self, data: &[u8], ty: i32) {
            self.writes.push((data.to_vec(), ty));
        }
    }

    #[test]
    fn anim_save_order() {
        let st = AnimSaveState { state44: 3, unk34: 10, unk38: 20, unk54: 30, time48: 1.5 };
        let mut b = Buf { writes: vec![] };
        anim_save(&st, &mut b, 0.5);
        assert_eq!(b.writes.len(), 5);
        assert_eq!(b.writes[0].0, 2.0f32.to_le_bytes().to_vec());
        assert_eq!(b.writes[1].0, vec![3]);
        assert_eq!(b.writes[2].0, 10u32.to_le_bytes().to_vec());
        assert_eq!(b.writes[4].0, 30u32.to_le_bytes().to_vec());
    }

    struct Stream {
        vals: Vec<f32>,
        idx: usize,
        mode: i32,
        version: u8,
    }
    impl LoadStream2 for Stream {
        fn read_f32(&mut self) -> f32 {
            let v = self.vals[self.idx];
            self.idx += 1;
            v
        }
        fn read_i32(&mut self) -> i32 {
            self.mode
        }
        fn version_byte(&self) -> u8 {
            self.version
        }
    }
    struct Apply {
        calls: Vec<(f32, i32)>,
    }
    impl ApplyFn for Apply {
        fn apply(&mut self, value: f32, flag: i32) {
            self.calls.push((value, flag));
        }
    }

    #[test]
    fn anim_load_version_reread_and_mode() {
        let mut st = AnimLoadState {
            unk34: 0.0,
            unk38: 0.0,
            unk44: 0,
            unk48: 0.0,
            unk4c: 0.0,
            unk50: 0.0,
            unk54: 0.0,
        };
        // version < 0x71: v は 2 回目 (10.0) が残る。unk48 = 10 - 3 = 7。
        let mut s = Stream { vals: vec![1.0, 10.0, 100.0, 200.0, 300.0], idx: 0, mode: 2, version: 0x70 };
        let mut a = Apply { calls: vec![] };
        anim_load(&mut st, &mut s, 3.0, &mut a);
        assert_eq!(st.unk48, 7.0);
        assert_eq!(st.unk34, 100.0);
        assert_eq!(st.unk4c, -f32::MAX);
        // mode 2 → 2-1=1 <= 2 で適用: p = 7 + 3 = 10
        assert_eq!(a.calls, vec![(10.0, 1)]);
    }

    struct Resolver {
        base_flags: Vec<i32>,
        world_flags: Vec<(u32, i32)>,
    }
    impl WorldResolver for Resolver {
        fn file_index(&mut self, _arg: i32) -> i32 {
            0
        }
        fn remap_id(&mut self, id: u32, _file: i32) -> u32 {
            id + 1
        }
        fn lookup_world(&mut self, id: u32) -> Option<u32> {
            Some(id)
        }
        fn world_set_flag(&mut self, world: u32, value: i32) {
            self.world_flags.push((world, value));
        }
        fn set_base_flag(&mut self, value: i32) {
            self.base_flags.push(value);
        }
    }

    #[test]
    fn resolve_paths() {
        let mut h = WorldHolder { flags: 1 << 6, world: 10 };
        let mut r = Resolver { base_flags: vec![], world_flags: vec![] };
        resolve_worldspace(&mut h, false, &mut r);
        assert_eq!(h.world, 11);
        assert_eq!(r.world_flags, vec![(11, 1)]);
        assert_eq!(r.base_flags, vec![1]);
        // bit3 が立っていれば無反応
        let mut h2 = WorldHolder { flags: 1 << 3, world: 10 };
        resolve_worldspace(&mut h2, false, &mut r);
        assert_eq!(h2.world, 10);
        assert_eq!(r.base_flags.len(), 1);
    }

    #[test]
    fn big_object_zeroed() {
        let o = create_big_object(0);
        assert!(o.words.iter().all(|w| *w == 0));
    }
}
