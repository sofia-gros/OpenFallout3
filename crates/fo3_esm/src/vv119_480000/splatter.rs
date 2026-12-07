//! 画面スプラッタ (血しぶき) の更新と生成。正典根拠:
//! vv-117/canon/004918f0.txt, 00492e70.txt。グローバル定数群は
//! 環境構造体として渡す。

/// スプラッタ 1 件のデータ。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SplatData {
    /// 経過時間。
    pub elapsed: f32,
    /// 持続時間。
    pub duration: f32,
    /// アルファ。
    pub alpha: f32,
    /// 個数 (全体カウンタから差し引く量)。
    pub count: u32,
}

/// プロパティ (値 + フラグ 5 個)。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SplatProperty {
    /// 値。
    pub value: f32,
    /// フラグ a。
    pub a: bool,
    /// フラグ b。
    pub b: bool,
    /// フラグ c。
    pub c: bool,
    /// フラグ d。
    pub d: bool,
    /// フラグ e。
    pub e: bool,
}

impl SplatProperty {
    /// 値だけを指定する構築 (a=true, 他は false)。更新側で使う形。
    pub fn with_value(v: f32) -> SplatProperty {
        SplatProperty { value: v, a: true, b: false, c: false, d: false, e: false }
    }
}

impl Default for SplatProperty {
    fn default() -> Self {
        SplatProperty { value: 0.0, a: false, b: false, c: false, d: false, e: false }
    }
}

/// スプラッタの子ノードのモデル。
pub struct SplatNode {
    /// データ (追加データ経由で参照される)。
    pub data: SplatData,
    /// 適用されたプロパティの記録。
    pub applied: Vec<SplatProperty>,
    /// 名前 (生成時に設定される)。
    pub name: Option<String>,
    /// 保持する所有者データ (生成時に付く)。
    pub owner: Option<SplatOwner>,
}

/// 生成時の所有者データ (4 要素の初期化元 + 登録用フィールド)。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SplatOwner {
    /// 第 1 要素 (0.0)。
    pub first: f32,
    /// 第 2 要素 (スケール)。
    pub second: f32,
    /// 第 3 要素 (1.0)。
    pub third: f32,
    /// 第 4 要素 (個数)。
    pub fourth: u32,
    /// 登録に使うフィールド (所有者のオフセット 0x14 の要素 = 第 3 要素
    /// 側で、値 1.0 を受ける側。正典ではそのアドレスが登録処理へ渡る)。
    pub register_field: f32,
}

/// スプラッタ全体の状態 (正典のグローバル群)。
pub struct SplatWorld {
    /// 有効フラグ。
    pub enabled: bool,
    /// ルートの子ノード列。
    pub children: Vec<Option<SplatNode>>,
    /// 現在の総数。
    pub current_count: u32,
    /// 最大数。
    pub max_count: u32,
    /// フレーム時間。
    pub frame_dt: f32,
    /// フェード開始割合。
    pub fade_start_fraction: f32,
    /// 末尾代入される値 1 (出力先グローバルのモデル)。
    pub out_value1: f32,
    /// 末尾代入される値 2 (出力先グローバルのモデル)。
    pub out_value2: f32,
    /// 末尾代入の元 1。
    pub const_value1: f32,
    /// 末尾代入の元 2。
    pub const_value2: f32,
    /// 進行度 x。
    pub progress: f32,
    /// 進行度の分母 (倍精度)。
    pub progress_divisor: f64,
    /// 進行度の上限判定値 (倍精度)。
    pub progress_cap: f64,
    /// ルートへ適用されたプロパティの記録。
    pub root_applied: Vec<SplatProperty>,
    /// 登録呼び出しの記録 (ノード添字, 登録フィールド = 所有者の
    /// オフセット 0x14 の要素の値 = 1.0)。
    pub registered: Vec<(usize, f32)>,
}

impl SplatWorld {
    fn detach_child_at(&mut self, index: usize) {
        if index < self.children.len() {
            self.children.remove(index);
        }
    }
}

/// 正典の Lerp (補間係数は倍精度)。
fn lerp(a: f32, b: f32, t: f64) -> f32 {
    ((a as f64) + ((b - a) as f64) * t) as f32
}

/// 正典 004918f0: 有効でなければ即戻る。各子について elapsed += dt し、
/// duration 以上なら総数から子の count を引いて子を取り外す。そうで
/// なければ、経過割合がフェード開始割合以上なら
/// alpha = 1 - Lerp(0, 1, (t - start) / (duration - start)) を設定し、
/// 子へ Property(elapsed) を適用する。最後に 2 つのグローバルへ定数を
/// 代入し、進行度 x が 1 未満なら x += dt / divisor (倍精度) を加え、
/// cap を超えたら 1 にする。
/// 注: 取り外しで子列が詰まるため、正典でも取り外した次の子は
/// 1 つ飛ばされる (ループは開始時点の件数で回る)。本実装も同じ
/// インデックス進行を再現し、範囲外の子は無しとして扱う。
pub fn splatter_update(w: &mut SplatWorld) {
    if !w.enabled {
        return;
    }
    let dt = w.frame_dt;
    let n = w.children.len();
    let mut i = 0usize;
    while i < n {
        let child_present = i < w.children.len() && w.children[i].is_some();
        if child_present {
            let (t, duration) = {
                let d = &mut w.children[i].as_mut().unwrap().data;
                let t = d.elapsed + dt;
                d.elapsed = t;
                (t, d.duration)
            };
            if t >= duration {
                let count = w.children[i].as_ref().unwrap().data.count;
                w.current_count = w.current_count.wrapping_sub(count);
                w.detach_child_at(i);
            } else {
                if t / duration >= w.fade_start_fraction {
                    let start = w.fade_start_fraction * duration;
                    let alpha = 1.0f32
                        - lerp(0.0, 1.0, ((t - start) / (duration - start)) as f64);
                    w.children[i].as_mut().unwrap().data.alpha = alpha;
                }
                let t_now = w.children[i].as_ref().unwrap().data.elapsed;
                w.children[i]
                    .as_mut()
                    .unwrap()
                    .applied
                    .push(SplatProperty::with_value(t_now));
            }
        }
        i += 1;
    }
    w.out_value1 = w.const_value1;
    w.out_value2 = w.const_value2;
    let mut x = w.progress;
    if x < 1.0 {
        x = ((x as f64) + (dt as f64) / w.progress_divisor) as f32;
        if (x as f64) > w.progress_cap {
            x = 1.0;
        }
        w.progress = x;
    }
}

/// ノード構築の外部ヘルパー (正典 00491ee0、本レーン対象外の行)。
pub trait SplatNodeBuilder {
    /// 個数分のクアッドノードを構築する。
    fn build(&mut self, count: u32) -> SplatNode;
}

/// 正典 00492e70: 有効なときだけ、count を (最大数 - 現在数) で
/// キャップし、count > 0 ならノードを構築して総数へ加え、所有者
/// データ {0.0, scale > 0 ? scale : 5.0, 1.0, count} を付けて
/// 'ScreenSplatterRoot' と名付け、ルートへ先頭可として取り付け、
/// 登録処理を呼び、ルートへ既定プロパティを適用する。
pub fn splatter_spawn(
    w: &mut SplatWorld,
    count: u32,
    scale: f32,
    builder: &mut dyn SplatNodeBuilder,
) {
    if w.enabled {
        let avail = w.max_count.wrapping_sub(w.current_count);
        let mut count = count;
        if count >= avail {
            count = avail;
        }
        if count > 0 {
            let mut node = builder.build(count);
            w.current_count = w.current_count.wrapping_add(count);
            let second = if scale > 0.0 { scale } else { 5.0 };
            let owner = SplatOwner {
                first: 0.0,
                second,
                third: 1.0,
                fourth: count,
                // 正典はオフセット 0x14 の要素 (値 1.0 の側) のアドレスを
                // 登録処理へ渡す。スケール (第 2 要素) ではない。
                register_field: 1.0,
            };
            let register_field = owner.register_field;
            node.owner = Some(owner);
            node.name = Some("ScreenSplatterRoot".to_string());
            w.children.push(Some(node));
            let index = w.children.len() - 1;
            w.registered.push((index, register_field));
            w.root_applied.push(SplatProperty::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> SplatWorld {
        SplatWorld {
            enabled: true,
            children: vec![],
            current_count: 0,
            max_count: 100,
            frame_dt: 0.5,
            fade_start_fraction: 0.5,
            out_value1: 0.0,
            out_value2: 0.0,
            const_value1: 7.0,
            const_value2: 8.0,
            progress: 0.0,
            progress_divisor: 2.0,
            progress_cap: 0.9,
            root_applied: vec![],
            registered: vec![],
        }
    }

    fn node(elapsed: f32, duration: f32, count: u32) -> SplatNode {
        SplatNode {
            data: SplatData { elapsed, duration, alpha: 1.0, count },
            applied: vec![],
            name: None,
            owner: None,
        }
    }

    #[test]
    fn update_fades_and_detaches() {
        let mut w = world();
        w.children = vec![Some(node(0.4, 1.0, 3)), Some(node(0.9, 1.0, 2))];
        w.current_count = 5;
        splatter_update(&mut w);
        // 1 件目: t=0.9、割合 0.9 >= 0.5 → alpha = 1 - (0.9-0.5)/(1.0-0.5) = 0.2
        // 2 件目: t=1.4 >= 1.0 で取り外され、総数は 5-2=3
        assert_eq!(w.children.len(), 1);
        assert_eq!(w.current_count, 3);
        let first = w.children[0].as_ref().unwrap();
        assert!((first.data.alpha - 0.2).abs() < 1e-6);
        assert_eq!(first.applied.len(), 1);
        assert_eq!(first.applied[0].value, 0.9);
        assert!(first.applied[0].a);
        // 末尾代入と進行度: 0 + 0.5/2 = 0.25 (cap 0.9 未満)
        assert_eq!(w.out_value1, 7.0);
        assert_eq!(w.progress, 0.25);
    }

    #[test]
    fn update_detach_subtracts_count() {
        let mut w = world();
        w.children = vec![Some(node(0.9, 1.0, 4))];
        w.current_count = 4;
        splatter_update(&mut w);
        assert_eq!(w.children.len(), 0);
        assert_eq!(w.current_count, 0);
    }

    struct Builder;
    impl SplatNodeBuilder for Builder {
        fn build(&mut self, count: u32) -> SplatNode {
            node(0.0, 1.0, count)
        }
    }

    #[test]
    fn spawn_caps_and_names() {
        let mut w = world();
        w.current_count = 90;
        splatter_spawn(&mut w, 50, 0.0, &mut Builder);
        assert_eq!(w.current_count, 100);
        let n = w.children[0].as_ref().unwrap();
        assert_eq!(n.name.as_deref(), Some("ScreenSplatterRoot"));
        assert_eq!(n.owner.unwrap().second, 5.0);
        assert_eq!(n.owner.unwrap().fourth, 10);
        // 登録フィールドはオフセット 0x14 の要素 (1.0) で、スケールではない
        assert_eq!(n.owner.unwrap().register_field, 1.0);
        assert_eq!(w.registered, vec![(0, 1.0)]);
        assert_eq!(w.root_applied.len(), 1);
        // 無効時は無反応
        let mut w2 = world();
        w2.enabled = false;
        splatter_spawn(&mut w2, 5, 1.0, &mut Builder);
        assert!(w2.children.is_empty());
    }
}
