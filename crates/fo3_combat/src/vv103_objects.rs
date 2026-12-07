//! VV-103 下書き: 個別オブジェクトの構築・複製・切替群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。確保・仮想呼出・ストリーム読込は名前つき
//! シームとして分離し、本体の分岐順序と代入順序を再現する。

/// 3成分の要素 (0x00597960 の要素型、12 バイト)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MorphElem {
    /// x
    pub x: f32,
    /// y
    pub y: f32,
    /// z
    pub z: f32,
}

/// 原典 0x00597960 の構築子: モーフ追加データの構築。
/// ベース構築 (キー = グローバル所有者) はシーム側。
/// actor とそのコントローラがあれば、コントローラへ照会 (引数 1)
/// してデータを取り (シーム)、データポインタがあれば
/// capacity = count = コントローラの要素数とし、追加要素があれば
/// capacity にその数を加える。要素を stride 間隔でコピーし、
/// 追加要素があれば末尾へ memcpy してからコントローラを閉じる。
/// データが無ければ items なし・count/capacity とも 0。
pub struct MorphBuild {
    /// 取り込んだ要素
    pub items: Vec<MorphElem>,
    /// 要素数
    pub count: usize,
    /// 容量
    pub capacity: usize,
}

/// 原典 0x00597960 本体 (上記コメント参照)。
/// source は (要素列, stride 本数) を返すシーム。
pub fn build_morph_data(
    controller_count: Option<usize>,
    extra: &[MorphElem],
    source: &mut dyn FnMut() -> Option<Vec<MorphElem>>,
    close_controller: &mut dyn FnMut(),
) -> MorphBuild {
    let mut result = MorphBuild { items: Vec::new(), count: 0, capacity: 0 };
    if let Some(count) = controller_count {
        if let Some(elements) = source() {
            let mut capacity = count;
            if !extra.is_empty() {
                capacity = count + extra.len();
            }
            let mut items: Vec<MorphElem> = elements.into_iter().take(count).collect();
            if !extra.is_empty() {
                items.extend_from_slice(extra);
            }
            result.items = items;
            result.count = count;
            result.capacity = capacity;
            close_controller();
            return result;
        }
    }
    result
}

/// 36 バイトの塊 (9 つの i32)。
pub type Blob36 = [i32; 9];

/// 原典 0x00599280 の所有者。
pub struct BlobOwner {
    /// 第1の塊 (+0x34)
    pub first: Blob36,
    /// 第2の塊 (+0xb0)
    pub second: Blob36,
    /// フラグ群の第4バイト (+0xd7)
    pub flag_d7: u8,
}

/// 原典 0x00599280: 第2の塊へ src をコピーし、flag_d7 = 1 とし、
/// 仮想スロット 66 を一時塊で呼んで、その戻りを第1の塊へコピーする。
/// 仮想呼出の結果をそのまま使う (捏造しない)。
pub fn copy_blob_with_virtual(
    owner: &mut BlobOwner,
    src: &Blob36,
    virtual66: &mut dyn FnMut(&mut Blob36) -> Blob36,
) {
    owner.second = *src;
    owner.flag_d7 = 1;
    let mut temp = Blob36::default();
    owner.first = virtual66(&mut temp);
}

/// 原典 0x00599a30 の状態 (9 つの i32)。
pub type StateBlock = [i32; 9];

/// 原典 0x00599a30 の所有者 (コピー元)。
pub struct CopySource {
    /// 参照保持物があるか
    pub has_ref: bool,
    /// 状態塊
    pub state: StateBlock,
    /// バイト群 d4..d7
    pub bytes_d4: [u8; 4],
    /// float 値 (+0xdc)
    pub value_dc: f32,
    /// バイト群 e0,e1
    pub bytes_e0: [u8; 2],
}

/// 原典 0x00599a30 の複製先。
pub struct CopyDest {
    /// 参照保持物があるか
    pub has_ref: bool,
    /// 状態塊
    pub state: StateBlock,
    /// バイト群 d4..d7
    pub bytes_d4: [u8; 4],
    /// float 値 (+0xdc)。+0xd8 は原典ではコピーされない
    pub value_dc: f32,
    /// バイト群 e0,e1
    pub bytes_e0: [u8; 2],
}

/// 原典 0x00599a30: out があれば、まず基礎コピー関数 (シーム) を
/// 呼び、その後 ref・state・d4..d7・dc・e0・e1 の順にコピーする。
/// +0xd8 のフィールドはコピー対象に含まれない。
pub fn copy_owner_state(
    src: &CopySource,
    dest: Option<&mut CopyDest>,
    base_copy: &mut dyn FnMut(),
) {
    if let Some(dest) = dest {
        base_copy();
        dest.has_ref = src.has_ref;
        dest.state = src.state;
        dest.bytes_d4 = src.bytes_d4;
        dest.value_dc = src.value_dc;
        dest.bytes_e0 = src.bytes_e0;
    }
}

/// 原典 0x0059a2d0: 新規オブジェクトを生成し、状態コピー関数
/// (0x00599a30 相当、引数は (対象, value の int 化)) を呼び、
/// 通知を呼んでから返す。通知は生成したオブジェクトではなく
/// 生成元オブジェクト (this) への仮想呼出であり、生成物は
/// コピー先としてのみ使われる。notify_source は生成元側のシーム。
/// value は原典では void* として渡され、コピー側では int として
/// 使われる。ここでは識別子として一貫させる。
pub fn create_and_notify<T>(
    create: &mut dyn FnMut() -> T,
    copy_state: &mut dyn FnMut(&mut T, i32),
    notify_source: &mut dyn FnMut(i32),
    value: i32,
) -> T {
    let mut object = create();
    copy_state(&mut object, value);
    notify_source(value);
    object
}

/// 原典 0x0059c550: ファクトリ。0x1c バイトのオブジェクトを生成し
/// (ベース構築で初期値 f18=0xec, f1a=0)、その後
/// f18 = (f18 & 0xf3fe) | 0x1200、f1a = 0x54 と書き換えて返す。
/// vtable の差し替えは構築シーム側の責務。
pub struct FactoryObject {
    /// 16bit フィールド (+0x18)
    pub field18: u16,
    /// バイトフィールド (+0x1a)
    pub field1a: u8,
}

/// 原典 0x0059c550 本体 (上記コメント参照)。
pub fn apply_factory_fields(object: &mut FactoryObject) {
    object.field18 = (object.field18 & 0xf3fe) | 0x1200;
    object.field1a = 0x54;
}

/// 原典 0x0059fbc0: 切替。フラグ取得 (仮想スロット 66) の結果が
/// 無ければ false。enabled でなければ flags |= 1、
/// enabled なら flags &= !1 とし、true を返す。
pub fn toggle_flag_bit(flags: Option<&mut u32>, enabled: bool) -> bool {
    let flags = match flags {
        None => return false,
        Some(f) => f,
    };
    if !enabled {
        *flags |= 1;
    } else {
        *flags &= !1u32;
    }
    true
}

/// 原典 0x0059bfa0: 既定テクスチャの取得。
/// コンテキストタグ 30 は基盤層。所有者のテクスチャが無ければ、
/// 管理者があれば (名前グローバル, テクスチャ, 1, 0) で読み込み、
/// 無ければテクスチャを空にし、どちらでも全体グローバルへ反映する。
/// それでも無ければ 16x16 のピクセルデータを作り全ピクセルを
/// (0xff,0xff,0xff) で埋め (行 stride 48 バイト)、改訂番号を増やし、
/// 名前 (グローバル文字列) でテクスチャを生成して反映する。
/// 戻りは所有者のテクスチャそのもの。
pub struct DefaultTextureState {
    /// 所有者のテクスチャ
    pub texture: Option<u32>,
    /// 全体グローバルへの反映値
    pub global_texture: Option<u32>,
}

/// 原典 0x0059bfa0 本体 (上記コメント参照)。
/// load/create はシーム。ピクセル埋めは実データで再現する。
pub fn get_default_texture(
    state: &mut DefaultTextureState,
    has_manager: bool,
    load: &mut dyn FnMut() -> Option<u32>,
    create_from_pixels: &mut dyn FnMut(&[u8]) -> Option<u32>,
) -> Option<u32> {
    if state.texture.is_none() {
        if has_manager {
            state.texture = load();
        } else {
            state.texture = None;
        }
        state.global_texture = state.texture;
    }
    if state.texture.is_none() {
        let mut pixels = vec![0u8; 16 * 48];
        for y in 0..16 {
            for x in 0..16 {
                let offset = y * 48 + x * 3;
                pixels[offset] = 0xff;
                pixels[offset + 1] = 0xff;
                pixels[offset + 2] = 0xff;
            }
        }
        state.texture = create_from_pixels(&pixels);
        state.global_texture = state.texture;
    }
    state.texture
}

/// 原典 0x0059f650: 木コリジョン形状の設定。
/// データ源が無い、または state==2 なら何もしない。
/// 準備関数 2つ (シーム) を順に呼び、条件関数が true なら
/// 第3の準備関数を呼ぶ。既存形状があれば参照を減らして空にする。
/// モデル名から拡張子相当 (末尾4文字、長さ>4 のとき) を除き、
/// 接頭辞・接尾辞 (文字列グローバル、シーム) を付けてパスを作る。
/// 存在し、ストリームが開け、ルートが 1つなら、型変換して得た
/// コリジョンの形状を設定する。形状が無く radius>64.0 なら
/// (radius, height * 係数) で形状を作って設定する。
/// 係数は double グローバル (シーム入力)。
pub struct TreeCollisionState {
    /// 状態値 (2 で停止)
    pub state: i32,
    /// 現在の形状
    pub shape: Option<u32>,
    /// 半径
    pub radius: f32,
    /// 高さ (正典では radius と並ぶ float 宣言)
    pub height: f32,
}

/// 原典 0x0059f650 本体 (上記コメント参照)。
#[allow(clippy::too_many_arguments)]
pub fn setup_tree_collision(
    state: &mut TreeCollisionState,
    has_source_data: bool,
    model_name: &str,
    path_prefix: &str,
    path_suffix: &str,
    height_coeff: f64,
    prepare: &mut dyn FnMut(&mut Vec<&'static str>, bool),
    source_flag: bool,
    locate_and_load: &mut dyn FnMut(&str) -> Option<u32>,
    make_shape: &mut dyn FnMut(f32, f32) -> u32,
    events: &mut Vec<&'static str>,
) {
    if !has_source_data || state.state == 2 {
        return;
    }
    prepare(events, source_flag);
    // 既存形状があれば、読み込みより前に参照を減らして空にする
    if state.shape.is_some() {
        events.push("release-old-shape");
        state.shape = None;
    }
    let mut source_path = String::from(model_name);
    if source_path.len() > 4 {
        let cut = source_path.len() - 4;
        source_path.truncate(cut);
    }
    let mut path = String::from(path_prefix);
    path.push_str(&source_path);
    path.push_str(path_suffix);
    if let Some(shape) = locate_and_load(&path) {
        state.shape = Some(shape);
    }
    if state.shape.is_none() && state.radius > 64.0 {
        // 正典: (float)(height * 係数)。height は float、係数は
        // double なので double で乗算してから float へ戻す
        let made = make_shape(state.radius, (state.height as f64 * height_coeff) as f32);
        state.shape = Some(made);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_copy_order() {
        let mut owner = BlobOwner { first: [0; 9], second: [0; 9], flag_d7: 0 };
        let src = [7; 9];
        let mut virt = |temp: &mut Blob36| {
            temp[0] = 3;
            [9; 9]
        };
        copy_blob_with_virtual(&mut owner, &src, &mut virt);
        assert_eq!(owner.second, [7; 9]);
        assert_eq!(owner.flag_d7, 1);
        assert_eq!(owner.first, [9; 9]);
    }

    #[test]
    fn factory_fields() {
        let mut object = FactoryObject { field18: 0xec, field1a: 0 };
        apply_factory_fields(&mut object);
        assert_eq!(object.field18, 0x12ec);
        assert_eq!(object.field1a, 0x54);
    }

    #[test]
    fn toggle_bits() {
        let mut flags = 0u32;
        assert!(toggle_flag_bit(Some(&mut flags), false));
        assert_eq!(flags, 1);
        assert!(toggle_flag_bit(Some(&mut flags), true));
        assert_eq!(flags, 0);
        assert!(!toggle_flag_bit(None, true));
    }

    #[test]
    fn default_texture_white_pixels() {
        let mut state = DefaultTextureState { texture: None, global_texture: None };
        let mut load = || None;
        let mut seen_len = 0usize;
        let mut create = |pixels: &[u8]| {
            seen_len = pixels.len();
            assert!(pixels.iter().take(48).all(|b| *b == 0xff));
            Some(11)
        };
        assert_eq!(get_default_texture(&mut state, true, &mut load, &mut create), Some(11));
        assert_eq!(seen_len, 16 * 48);
        assert_eq!(state.global_texture, Some(11));
    }

    #[test]
    fn tree_collision_fallback_shape() {
        let mut state = TreeCollisionState { state: 0, shape: None, radius: 100.0, height: 10.0 };
        let mut prep = |events: &mut Vec<&'static str>, flag: bool| {
            events.push("prep-a");
            events.push("prep-b");
            if flag {
                events.push("prep-c");
            }
        };
        let mut locate = |_: &str| None;
        let mut make = |r: f32, h: f32| {
            assert_eq!(r, 100.0);
            assert_eq!(h, 5.0);
            77
        };
        let mut events = Vec::new();
        setup_tree_collision(&mut state, true, "tree.nif", "pre:", ".hkt", 0.5, &mut prep, true, &mut locate, &mut make, &mut events);
        assert_eq!(state.shape, Some(77));
        assert_eq!(events, vec!["prep-a", "prep-b", "prep-c"]);
        let mut state2 = TreeCollisionState { state: 2, shape: None, radius: 100.0, height: 10.0 };
        setup_tree_collision(&mut state2, true, "tree.nif", "pre:", ".hkt", 0.5, &mut prep, true, &mut locate, &mut make, &mut events);
        assert_eq!(state2.shape, None);
    }
}
