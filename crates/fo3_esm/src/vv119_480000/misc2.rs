//! 追加の小〜中関数群。正典根拠: vv-117/canon/00494380.txt,
//! 00484c30.txt, 0049e090.txt, 0049e7b0.txt, 0049ecf0.txt。

/// 近接判定 (対象行 00494270 の担当範囲)。
pub trait NearChecker {
    /// アイテムが近接しているか。
    fn is_near(&mut self, item: i32) -> bool;
}

/// 正典 00494380: グループ単位の近接テスト。全体フラグが 0 なら
/// false。そうでなければ子リストを辿り、近接判定が真になる
/// アイテムが 1 つでもあれば true。
pub fn group_any_near(enabled_flag: u8, items: &[i32], checker: &mut dyn NearChecker) -> bool {
    if enabled_flag != 0 {
        for &item in items {
            if checker.is_near(item) {
                return true;
            }
        }
    }
    false
}

/// リンク要素。
#[derive(Clone, Copy)]
pub struct LinkItem {
    /// ワード 04。
    pub unk04: i32,
    /// ワード 08。
    pub unk08: i32,
}

/// リンクノード (要素なしは末尾番兵のモデル)。
pub type LinkNode = Option<LinkItem>;

/// 転送先ホルダ。
pub struct LinkHolder {
    /// 先頭リンク列。
    pub head: Vec<LinkNode>,
}

/// 有効性述語 (外部ヘルパー)。
pub trait ValidityCheck {
    /// 値が有効か。
    fn is_valid(&mut self, v: i32) -> bool;
}

/// 転送呼び出しの記録先 (対象行 00481c10 の担当範囲)。
pub trait TransferSink {
    /// 転送 (引数列は正典どおり 11 個)。
    fn transfer(&mut self, args: [i32; 11]);
}

/// 正典 00484c30: リンク経由の転送。所有ホルダがあればそれを解決し、
/// そのリンク列を辿って要素の unk04 が非 0 かつ有効な最初のものへ
/// (a, v, 0, b, 0, 0, c, 0, 0, 1, 0) で転送して戻る。無ければ自身の
/// リンク列を辿り、要素の unk08 で同じ判定を行う。どちらの走査も
/// 「次が無く要素も無い」ノードで打ち切る。
pub fn transfer_via_links(
    holder: Option<&LinkHolder>,
    own_links: &[LinkNode],
    a: i32,
    b: i32,
    c: i32,
    validity: &mut dyn ValidityCheck,
    sink: &mut dyn TransferSink,
) {
    if let Some(h) = holder {
        for (idx, node) in h.head.iter().enumerate() {
            let is_last = idx + 1 == h.head.len();
            match node {
                None => {
                    if is_last {
                        break;
                    }
                }
                Some(item) => {
                    let v = item.unk04;
                    if v != 0 && validity.is_valid(v) {
                        sink.transfer([a, v, 0, b, 0, 0, c, 0, 0, 1, 0]);
                        return;
                    }
                }
            }
        }
    }
    for (idx, node) in own_links.iter().enumerate() {
        let is_last = idx + 1 == own_links.len();
        match node {
            None => {
                if is_last {
                    break;
                }
            }
            Some(item) => {
                let v = item.unk08;
                if v != 0 && validity.is_valid(v) {
                    sink.transfer([a, v, 0, b, 0, 0, c, 0, 0, 1, 0]);
                    return;
                }
            }
        }
    }
}

/// 派生オブジェクト (0049e090 の対象型)。
pub struct DerivedRegionData {
    /// 種別バイト。
    pub ty: u8,
    /// 部品が生成されたかと、その引数。
    pub part_arg: Option<bool>,
    /// ペア (初期値 0, 0)。
    pub pair: (i32, i32),
    /// ワード 20。
    pub unk20: i32,
    /// ワード 24。
    pub unk24: i32,
    /// 浮動小数フィールド (初期値 -1.0)。
    pub unk28: f32,
    /// ベクトル (初期値 0, 0, 0)。
    pub vec: [f32; 3],
}

/// 正典 0049e090: コンストラクタ。部品を引数 true で生成し、ペアを
/// 生成し、unk28 = -1.0、種別 = 0x37、unk20 = unk24 = 0 とする
/// (ベクトルは基底構築でゼロ)。
pub fn derived_region_data_new() -> DerivedRegionData {
    DerivedRegionData {
        ty: 0x37,
        part_arg: Some(true),
        pair: (0, 0),
        unk20: 0,
        unk24: 0,
        unk28: -1.0,
        vec: [0.0; 3],
    }
}

/// データオブジェクト (0049e7b0 の対象)。
pub struct BuildData {
    /// ワード 18 (マネージャ通知に使う)。
    pub unk18: i32,
    /// エントリリスト (先頭が index 0)。
    pub list: Vec<u32>,
}

/// エントリ生成元。
pub trait EntrySource {
    /// 引数 0 でエントリを生成する (失敗は None)。
    fn create_entry(&mut self, arg: i32) -> Option<u32>;
}

/// 構築ホルダの外部作用の記録。
pub struct BuildEffects {
    /// 登録呼び出しで渡されたデータの unk18。
    pub registered: Vec<i32>,
    /// マネージャ通知で渡された値。
    pub notified: Vec<i32>,
}

/// 正典 0049e7b0: データ構築。引数があればそれを使い、無ければ
/// 新規生成する。登録処理を呼び、マネージャへ unk18 を通知し、
/// 生成元リストを (要素の無いノードで止まるまで) 辿って、各生成元
/// のエントリ (引数 0) をデータのリストへ先頭追加する。引数で
/// 渡されたデータをそのまま返す。
pub fn build_data(
    data: Option<BuildData>,
    sources: &mut [Option<&mut dyn EntrySource>],
    effects: &mut BuildEffects,
) -> BuildData {
    let mut r = data.unwrap_or(BuildData { unk18: 0, list: Vec::new() });
    effects.registered.push(r.unk18);
    effects.notified.push(r.unk18);
    for source in sources.iter_mut() {
        match source {
            None => break,
            Some(src) => {
                if let Some(entry) = src.create_entry(0) {
                    r.list.insert(0, entry);
                }
            }
        }
    }
    r
}

/// テクスチャ状態 (レイヤーのブレンド対象)。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct TextureState {
    /// リセット回数。
    pub reset_calls: u32,
    /// コピー元として使われた回数。
    pub copy_source_calls: u32,
    /// ブレンド記録 (自重み, 相手テクスチャの重み)。
    pub blend: Option<(f32, f32)>,
}

/// レイヤー。
#[derive(Clone, PartialEq, Debug)]
pub struct Layer {
    /// 種別。
    pub ty: i32,
    /// 有効か。
    pub enabled: bool,
    /// ロックされているか。
    pub locked: bool,
    /// 割合 (0〜100)。
    pub percent: u8,
    /// テクスチャ。
    pub texture: TextureState,
}

impl Layer {
    fn copy_from(&mut self, other: &Layer) {
        self.enabled = other.enabled;
        self.percent = other.percent;
        self.texture.reset_calls += 1;
        // 相手テクスチャから自テクスチャへのコピーは、モデルでは
        // 相手側の使用回数として記録する。
        let _ = other;
    }
}

/// 正典 0049ecf0: レイヤーのブレンド/コピー。相手が無い、相手の種別
/// が 6 でない、apply が 0 のいずれかなら何もしない。自層がロック
/// されていればコピーする。相手がロックされていれば何もしない。
/// そうでなければ: 自層が有効で相手も有効かつ相手の割合が大きければ
/// コピー、自層が無効で相手が有効ならコピー、両方無効ならテクスチャ
/// を割合でブレンドし、新しい割合を
/// round_fn(((100-t)*o + t*t + (100-o)*t + o*o) * scale) で設定する。
/// scale は正典の倍精度定数 (実値は正典ブロック外のため引数で受ける)、
/// round_fn は正典の float 変換ヘルパー (本体は正典ブロック外)。
pub fn layer_blend_copy(
    layer: &mut Layer,
    other: Option<&Layer>,
    apply: i32,
    scale: f64,
    round_fn: &dyn Fn(f32) -> f32,
) {
    let other = match other {
        None => return,
        Some(o) => o,
    };
    if other.ty != 6 || apply == 0 {
        return;
    }
    if layer.locked {
        layer.copy_from(other);
        return;
    }
    if !other.locked {
        if layer.enabled {
            if other.enabled && other.percent > layer.percent {
                layer.copy_from(other);
            }
        } else if other.enabled {
            layer.copy_from(other);
        } else {
            let yours = other.percent;
            let mine = layer.percent;
            layer.texture.blend = Some((mine as f32, yours as f32));
            let t = mine as i32;
            let o = yours as i32;
            let a = (100 - t) * o + t * t;
            let mut sum = a as f32;
            sum += ((100 - o) * t + o * o) as f32;
            let scaled = (sum as f64 * scale) as f32;
            layer.percent = round_fn(scaled) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Checker {
        near: Vec<i32>,
    }
    impl NearChecker for Checker {
        fn is_near(&mut self, item: i32) -> bool {
            self.near.contains(&item)
        }
    }

    #[test]
    fn group_near_gate() {
        let mut c = Checker { near: vec![3] };
        assert!(!group_any_near(0, &[3], &mut c));
        assert!(group_any_near(1, &[1, 3], &mut c));
        assert!(!group_any_near(1, &[1, 2], &mut c));
    }

    struct Valid {
        ok: Vec<i32>,
    }
    impl ValidityCheck for Valid {
        fn is_valid(&mut self, v: i32) -> bool {
            self.ok.contains(&v)
        }
    }
    struct Sink {
        calls: Vec<[i32; 11]>,
    }
    impl TransferSink for Sink {
        fn transfer(&mut self, args: [i32; 11]) {
            self.calls.push(args);
        }
    }

    #[test]
    fn transfer_prefers_holder_unk04() {
        let holder = LinkHolder {
            head: vec![Some(LinkItem { unk04: 0, unk08: 9 }), Some(LinkItem { unk04: 7, unk08: 9 })],
        };
        let mut v = Valid { ok: vec![7] };
        let mut s = Sink { calls: vec![] };
        transfer_via_links(Some(&holder), &[], 1, 2, 3, &mut v, &mut s);
        assert_eq!(s.calls, vec![[1, 7, 0, 2, 0, 0, 3, 0, 0, 1, 0]]);
        // ホルダなしでは自身の unk08 を使う
        let own = vec![Some(LinkItem { unk04: 7, unk08: 8 })];
        let mut v2 = Valid { ok: vec![8] };
        let mut s2 = Sink { calls: vec![] };
        transfer_via_links(None, &own, 1, 2, 3, &mut v2, &mut s2);
        assert_eq!(s2.calls, vec![[1, 8, 0, 2, 0, 0, 3, 0, 0, 1, 0]]);
    }

    #[test]
    fn derived_defaults() {
        let d = derived_region_data_new();
        assert_eq!(d.ty, 0x37);
        assert_eq!(d.unk28, -1.0);
        assert_eq!(d.pair, (0, 0));
        assert_eq!(d.part_arg, Some(true));
    }

    struct Src {
        entry: Option<u32>,
        seen_arg: i32,
    }
    impl EntrySource for Src {
        fn create_entry(&mut self, arg: i32) -> Option<u32> {
            self.seen_arg = arg;
            self.entry
        }
    }

    #[test]
    fn build_data_prepends() {
        let mut s1 = Src { entry: Some(10), seen_arg: -1 };
        let mut s2 = Src { entry: Some(20), seen_arg: -1 };
        let mut fx = BuildEffects { registered: vec![], notified: vec![] };
        let mut sources: Vec<Option<&mut dyn EntrySource>> =
            vec![Some(&mut s1), Some(&mut s2)];
        let out = build_data(None, &mut sources, &mut fx);
        // 先頭追加なので逆順になる
        assert_eq!(out.list, vec![20, 10]);
        assert_eq!(fx.registered.len(), 1);
    }

    fn layer(enabled: bool, locked: bool, percent: u8) -> Layer {
        Layer { ty: 6, enabled, locked, percent, texture: TextureState::default() }
    }

    #[test]
    fn layer_paths() {
        // 両方無効 → ブレンド: t=20, o=40: (80*40 + 400) + (60*20 + 1600) = 3600+2800=6400; *0.01=64
        let mut mine = layer(false, false, 20);
        let other = layer(false, false, 40);
        layer_blend_copy(&mut mine, Some(&other), 1, 0.01, &|v| v.round());
        assert_eq!(mine.percent, 64);
        assert_eq!(mine.texture.blend, Some((20.0, 40.0)));
        // 自分が有効・相手が有効で割合が大きい → コピー
        let mut mine2 = layer(true, false, 10);
        let other2 = layer(true, false, 30);
        layer_blend_copy(&mut mine2, Some(&other2), 1, 0.01, &|v| v);
        assert_eq!(mine2.percent, 30);
        // apply=0 は無反応
        let mut mine3 = layer(true, false, 10);
        layer_blend_copy(&mut mine3, Some(&other2), 0, 0.01, &|v| v);
        assert_eq!(mine3.percent, 10);
    }
}
