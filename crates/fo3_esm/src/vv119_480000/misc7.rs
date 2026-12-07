//! 水オブジェクトの構築とノード数の再帰集計。正典根拠:
//! vv-117/canon/0049a420.txt, 0048f350.txt。

/// 3 ポインタのリスト基部 (構築で全て 0)。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TripleList {
    /// 先頭。
    pub begin: u32,
    /// 最終。
    pub last: u32,
    /// 末尾。
    pub end: u32,
}

/// 水オブジェクト (0049a420 の対象型)。
pub struct WaterObjectState {
    /// ワード 00。
    pub unk00: i32,
    /// メンバー 1 (構築は外部)。
    pub member1: [i32; 4],
    /// メンバー 2 (構築は外部)。
    pub member2: [i32; 4],
    /// リスト 24。
    pub list24: TripleList,
    /// リスト 30。
    pub list30: TripleList,
    /// リスト 3c。
    pub list3c: TripleList,
    /// リスト 48。
    pub list48: TripleList,
    /// スマートポインタ 54。
    pub ptr54: Option<u32>,
    /// スマートポインタ 58。
    pub ptr58: Option<u32>,
    /// フラグ 5c。
    pub flag5c: bool,
    /// バイト 5d (本体では触らない)。
    pub unk5d: bool,
    /// バイト 5e (本体では触らない)。
    pub unk5e: bool,
    /// フラグ 5f。
    pub flag5f: bool,
    /// フラグ 60。
    pub flag60: bool,
    /// リスト 64。
    pub list64: TripleList,
    /// リスト 70。
    pub list70: TripleList,
    /// リスト 7c。
    pub list7c: TripleList,
    /// リスト 88。
    pub list88: TripleList,
    /// スマートポインタ 94。
    pub ptr94: Option<u32>,
    /// スマートポインタ 98。
    pub ptr98: Option<u32>,
    /// ワード 9c。
    pub unk9c: i32,
    /// ワード a0。
    pub unka0: i32,
    /// スマートポインタ a4。
    pub ptra4: Option<u32>,
    /// スマートポインタ a8。
    pub ptra8: Option<u32>,
}

/// 正典 0049a420: コンストラクタ。メンバーのリスト基部は構築で
/// ゼロ化され、スマートポインタは null で始まる。本体では
/// ptr94 / ptr98 / ptr58 へ 0 を代入し (既に null のため代入演算は
/// 何もしない)、flag60 / flag5f / flag5c を false にする。
/// unk5d / unk5e は本体で触らない (モデルでは false を置く)。
pub fn water_object_new() -> WaterObjectState {
    let mut o = WaterObjectState {
        unk00: 0,
        member1: [0; 4],
        member2: [0; 4],
        list24: TripleList::default(),
        list30: TripleList::default(),
        list3c: TripleList::default(),
        list48: TripleList::default(),
        ptr54: None,
        ptr58: None,
        flag5c: false,
        unk5d: false,
        unk5e: false,
        flag5f: false,
        flag60: false,
        list64: TripleList::default(),
        list70: TripleList::default(),
        list7c: TripleList::default(),
        list88: TripleList::default(),
        ptr94: None,
        ptr98: None,
        unk9c: 0,
        unka0: 0,
        ptra4: None,
        ptra8: None,
    };
    o.ptr94 = None;
    o.ptr98 = None;
    o.ptr58 = None;
    o.flag60 = false;
    o.flag5f = false;
    o.flag5c = false;
    o
}

/// 集計ノード。
pub struct CountNode {
    /// 追加データの判定値 (追加データが無い場合は None)。
    pub extra_flag: Option<i32>,
    /// 子オブジェクト列 (ノードでない子は node が None)。
    pub children: Vec<Option<Box<CountNode>>>,
}

/// 正典 0048f350: ノード数の再帰集計。ノードが無ければ 0。追加
/// データがあり、その判定 (仮想 vf38) が真なら 1 を数える。子を
/// 順に辿り、ノードである子について再帰集計を加える。戻り値は
/// unsigned char で、加算は 256 で回り込む。
pub fn count_nodes_with_extra(node: Option<&CountNode>) -> u8 {
    let mut count: u8 = 0;
    if let Some(node) = node {
        if let Some(flag) = node.extra_flag {
            if flag != 0 {
                count = 1;
            }
        }
        for child in node.children.iter() {
            if let Some(child_node) = child {
                count = count.wrapping_add(count_nodes_with_extra(Some(child_node)));
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_object_defaults() {
        let o = water_object_new();
        assert!(!o.flag5c && !o.flag5f && !o.flag60);
        assert!(o.ptr54.is_none() && o.ptr58.is_none() && o.ptr94.is_none());
        assert_eq!(o.list24, TripleList::default());
    }

    #[test]
    fn count_wraps_and_skips_non_nodes() {
        let leaf = CountNode { extra_flag: Some(1), children: vec![] };
        let root = CountNode {
            extra_flag: None,
            children: vec![Some(Box::new(leaf)), None],
        };
        assert_eq!(count_nodes_with_extra(Some(&root)), 1);
        assert_eq!(count_nodes_with_extra(None), 0);
    }
}
