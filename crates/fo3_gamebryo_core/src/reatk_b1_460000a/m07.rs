//! m07: 0x00476780, 0x0047e4f0, 0x0047fee0 の下書き。
//! 未同定の呼び出し先は named seam（トレイト／クロージャ）として差し込む。

// ---------- 0x00476780 ----------

/// 平面（法線と定数）。
#[derive(Clone, Copy)]
pub struct Plane {
    /// 法線。
    pub normal: [f32; 3],
    /// 定数。
    pub constant: f32,
}

impl Plane {
    /// 点との距離（内積 - 定数）。
    pub fn distance(&self, p: [f32; 3]) -> f32 {
        self.normal[0] * p[0] + self.normal[1] * p[1] + self.normal[2] * p[2] - self.constant
    }
}

/// バウンディング球。
#[derive(Clone, Copy)]
pub struct BoundSphere {
    /// 中心。
    pub center: [f32; 3],
    /// 半径。
    pub radius: f32,
}

/// 0x00476780 の静的キャッシュ（平面・前回カメラ・前回フレーム）。
pub struct FrustumCache {
    /// 前回カメラ。
    pub last_cam: Option<usize>,
    /// 前回フレーム（初期値は原典どおり全ビット1）。
    pub last_frame: u32,
    /// 6平面。
    pub planes: [Plane; 6],
}

impl FrustumCache {
    /// 初期状態のキャッシュ。
    pub fn new() -> Self {
        Self {
            last_cam: None,
            last_frame: u32::MAX,
            planes: [Plane {
                normal: [0.0; 3],
                constant: 0.0,
            }; 6],
        }
    }
}

impl Default for FrustumCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 0x00476780: カメラが無ければ false。カメラかフレームが変われば平面を
/// 再構築 seam で更新する。6平面すべてで距離 > -半径 なら true。
pub fn bound_visible(
    cache: &mut FrustumCache,
    bound: &BoundSphere,
    cam: Option<usize>,
    frame: u32,
    rebuild: &mut dyn FnMut(&mut [Plane; 6], usize),
) -> bool {
    let cam = match cam {
        Some(c) => c,
        None => return false,
    };
    if cache.last_cam != Some(cam) || cache.last_frame != frame {
        rebuild(&mut cache.planes, cam);
        cache.last_frame = frame;
        cache.last_cam = Some(cam);
    }
    let neg_radius = -bound.radius;
    let mut i = 0usize;
    loop {
        let plane = cache.planes[i];
        let d = plane.distance(bound.center);
        if d <= neg_radius {
            return false;
        }
        i += 1;
        if i >= 6 {
            break;
        }
    }
    true
}

// ---------- 0x0047e4f0 ----------

/// 0x0047e4f0 のカウンタ seam。
pub trait Counter {
    /// キーに対する件数。
    fn count_for(&mut self, key: i32) -> i32;
}

/// カウンタの供給元 seam。
pub trait Source {
    /// カウンタ（無い場合は None）。
    fn counter(&mut self) -> Option<&mut dyn Counter>;
}

/// 0x0047e4f0 のアイテム。
pub struct CountItem {
    /// 照合キー。
    pub key: i32,
    /// 追加件数。
    pub extra: i32,
}

/// 0x0047e4f0 のノード。
pub struct CountNode {
    /// アイテム添字。
    pub item: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// 0x0047e4f0: 供給元が有れば件数を取得し、負なら絶対値を取る。
/// キー一致ノードが有れば、件数 0 かつ追加 0 のとき 1 を返し、
/// それ以外は追加を加算する。
pub fn count_with_extra<S: Source>(
    source: &mut S,
    nodes: &[CountNode],
    items: &[CountItem],
    head: Option<usize>,
    key: i32,
) -> i32 {
    let mut count = match source.counter() {
        Some(c) => c.count_for(key),
        None => 0,
    };
    if count < 0 {
        count = -count;
    }
    let mut node = head;
    let mut found: Option<usize> = None;
    while let Some(n) = node {
        let stop = match nodes[n].item {
            Some(it) => items[it].key == key,
            None => false,
        };
        if stop {
            found = Some(n);
            break;
        }
        node = nodes[n].next;
    }
    if let Some(n) = found {
        if let Some(it) = nodes[n].item {
            let item = &items[it];
            if count == 0 && item.extra == 0 {
                return 1;
            }
            count += item.extra;
        }
    }
    count
}

// ---------- 0x0047fee0 ----------

/// 0x0047fee0 の要素 seam 群。
pub trait ExtraElemOps {
    /// 対象判定呼び出し。
    fn check(&mut self, mode: i32) -> bool;
    /// 値の取得。
    fn value(&mut self) -> i16;
    /// 種別の取得。
    fn kind(&mut self) -> i32;
    /// クリア呼び出し。
    fn clear(&mut self);
    /// 削除（原典の delete）。
    fn dispose(&mut self);
}

/// 0x0047fee0 のノード。
pub struct ExtraNode {
    /// 要素添字。
    pub data: Option<usize>,
    /// 次ノード。
    pub next: Option<usize>,
}

/// リストから要素を持つノードを外す（原典の除去呼び出しに相当）。
fn unlink_data(nodes: &mut [ExtraNode], head: &mut Option<usize>, data: usize) {
    let mut prev: Option<usize> = None;
    let mut cur = *head;
    while let Some(i) = cur {
        if nodes[i].data == Some(data) {
            let nxt = nodes[i].next;
            match prev {
                Some(p) => nodes[p].next = nxt,
                None => *head = nxt,
            }
            return;
        }
        prev = cur;
        cur = nodes[i].next;
    }
}

/// 0x0047fee0: データが有る間辿り、check が偽で値が正の要素を数える。
/// 種別 1 かつ値が 1 超の要素に当たると、次へ進んでからクリア・除去・削除し、
/// 先頭から再走査して件数を 0 に戻す。
pub fn count_extra<E: ExtraElemOps>(
    nodes: &mut Vec<ExtraNode>,
    head: &mut Option<usize>,
    elems: &mut [E],
) -> i32 {
    let mut node = *head;
    let mut count = 0;
    while let Some(n) = node {
        let item = match nodes[n].data {
            Some(d) => d,
            None => break,
        };
        if !elems[item].check(0) && elems[item].value() > 0 {
            count += 1;
        }
        node = nodes[n].next;
        if elems[item].kind() == 1 && elems[item].value() > 1 {
            elems[item].clear();
            unlink_data(nodes, head, item);
            elems[item].dispose();
            node = *head;
            count = 0;
        }
    }
    count
}
