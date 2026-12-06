//! 拘束セットの処理と、シーン走査による光色ブレンドの下書き群。
//!
//! 根拠: 台帳 G025 行 3〜5 の計算トレース、および正典ファイル
//! f3blk_00900000_o2.cpp の同アドレス本体。未モデル化の仮想呼び出し
//! (種別判定・解放・更新・色取得など) は名前つきシームとして分離し、
//! 本モジュールの計算 (条件評価の順序・反復・代入順序) だけを写す。

/// 4 成分ベクトル (色の蓄積先)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

// ---------------------------------------------------------------------
// VA 00900320: フラグが立っていればワールドに対してセットを処理する。
// IsSet は (flags >> 2) & 1。Process はワールドが存在する場合のみ走り、
// 走査の最後に flags のビット 2 を落とす。
// 連結リストは「先頭からの列」としてモデル化する: カーソルは列の添字、
// 解放時の先頭除去は列の先頭要素の除去として表す (カーソルが先頭より
// 後ろにある場合は添字が 1 つ詰まる)。
// ---------------------------------------------------------------------

/// 拘束対象オブジェクトへのシーム (種別一致判定・要解放判定・解放・更新)。
pub trait ConstraintTarget {
    /// 正典の種別記述子と一致するか (一致しなければ対象外)。
    fn cast_matches(&self) -> bool;
    /// 解放すべき状態か。
    fn should_release(&self) -> bool;
    /// 解放する (仮想スロット 40)。
    fn release(&mut self);
    /// ワールドで更新する (仮想スロット 39)。ワールドは不透明なので識別子で渡す。
    fn update(&mut self, world: u64);
}

/// 拘束セット: フラグ DWORD と先頭からの対象列。
pub struct ConstraintSet {
    pub flags: u32,
    pub items: Vec<Box<dyn ConstraintTarget>>,
    /// 先頭除去シームの呼び出し回数 (解放のたびに 1 回)。
    pub remove_head_calls: u32,
}

impl ConstraintSet {
    /// IsSet: (flags >> 2) & 1 が真か。
    pub fn is_set(&self) -> bool {
        ((self.flags >> 2) & 1) != 0
    }

    /// Process 本体: ワールド (識別子、0 は不在) と update フラグを受ける。
    /// - item が無い位置に来たら break する。
    /// - 種別一致かつ要解放なら Release し先頭除去シームを呼び、
    ///   カーソルは進めない (除去後の先頭を読み直す)。
    /// - 種別一致かつ update なら、先にカーソルを進めてから Update する
    ///   (順序は正典どおり: 代入が呼び出しより先)。
    /// - 種別一致でどちらでもなければカーソルだけ進める。
    /// - 種別不一致の場合、正典はカーソルを進めず同じノードを再読する
    ///   (到達不能な前提の形) ため、下書きでは走査を打ち切る。
    pub fn process(&mut self, world: u64, update: bool) {
        if world != 0 {
            let mut cursor: usize = 0;
            loop {
                if cursor >= self.items.len() {
                    break;
                }
                if !self.items[cursor].cast_matches() {
                    break;
                }
                if self.items[cursor].should_release() {
                    self.items[cursor].release();
                    self.remove_head_calls += 1;
                    self.items.remove(0);
                    if cursor > 0 {
                        cursor -= 1;
                    }
                    continue;
                }
                if update {
                    let idx = cursor;
                    cursor += 1;
                    self.items[idx].update(world);
                    continue;
                }
                cursor += 1;
            }
            self.flags &= !4;
        }
    }
}

/// VA 00900320 本体: IsSet なら GetWorld 結果で Process する。
/// get_world はシーム (保持者不在なら 0)。
pub fn va_00900320_process_owner(set: &mut ConstraintSet, update: bool, get_world: impl Fn() -> u64) {
    if set.is_set() {
        let world = get_world();
        set.process(world, update);
    }
}

// ---------------------------------------------------------------------
// VA 00900570: ノード木を再帰走査し、光源の色を重み付きでブレンドする。
// VA 009006b0: ゼロ初期化した蓄積で 00900570 を呼び、結果を書き出す。
// ---------------------------------------------------------------------

/// 光源の内側オブジェクトへのシーム値。
#[derive(Clone, Copy, Debug, Default)]
pub struct LightInner {
    /// 重み (強さ) を返すシームの値。
    pub weight: f32,
    /// 色取得シームの値。
    pub color: Vec4f,
}

/// 走査対象オブジェクトのモデル。
pub struct AvObject {
    /// ノードとしての子配列 (None はノードでない)。
    pub children: Option<Vec<AvObject>>,
    /// +0x1c の関連オブジェクトが光源種別か (RTTI 連鎖判定の結果シーム)。
    pub attached_is_light: bool,
    /// 関連オブジェクトの内側 (不在なら None)。
    pub attached_inner: Option<LightInner>,
}

/// Interp: col = col * (1 - t) + cc * t を成分ごとに順に行う。
pub fn interp_color(col: &mut Vec4f, cc: &Vec4f, t: f32) {
    let f = t;
    let u = 1.0f32 - f;
    col.x = col.x * u + cc.x * f;
    col.y = col.y * u + cc.y * f;
    col.z = col.z * u + cc.z * f;
    col.w = col.w * u + cc.w * f;
}

/// VA 00900570 本体。
pub fn va_00900570_accumulate(obj: Option<&AvObject>, col: &mut Vec4f, w: &mut f32) {
    let obj = match obj {
        None => return,
        Some(o) => o,
    };
    if let Some(children) = &obj.children {
        for child in children.iter() {
            va_00900570_accumulate(Some(child), col, w);
        }
    }
    if !obj.attached_is_light {
        return;
    }
    let inner = match &obj.attached_inner {
        None => return,
        Some(i) => i,
    };
    let t = inner.weight;
    let cc = inner.color;
    let sum = *w + t;
    *w = sum;
    interp_color(col, &cc, t / sum);
}

/// VA 009006b0 本体: 蓄積をゼロから始め、結果を out へ書き出す。
pub fn va_009006b0_sample(obj: Option<&AvObject>, out_v: &mut Vec4f, out_f: &mut f32) {
    let mut v = Vec4f { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
    let mut f: f32 = 0.0;
    va_00900570_accumulate(obj, &mut v, &mut f);
    *out_v = v;
    *out_f = f;
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    use std::rc::Rc;
    struct Rec {
        matches: bool,
        release_flag: bool,
        log: Rc<RefCell<Vec<&'static str>>>,
    }
    impl Rec {
        fn new(matches: bool, release_flag: bool) -> (Rec, Rc<RefCell<Vec<&'static str>>>) {
            let log = Rc::new(RefCell::new(Vec::new()));
            (Rec { matches, release_flag, log: log.clone() }, log)
        }
    }
    impl ConstraintTarget for Rec {
        fn cast_matches(&self) -> bool {
            self.matches
        }
        fn should_release(&self) -> bool {
            self.release_flag
        }
        fn release(&mut self) {
            self.log.borrow_mut().push("release");
        }
        fn update(&mut self, _world: u64) {
            self.log.borrow_mut().push("update");
        }
    }

    #[test]
    fn is_set_reads_bit2() {
        let mk = |flags: u32| ConstraintSet { flags, items: Vec::new(), remove_head_calls: 0 };
        assert!(mk(0b100).is_set());
        assert!(!mk(0b011).is_set());
        assert!(mk(0b1100).is_set());
    }

    #[test]
    fn process_updates_and_clears_bit2() {
        let (rec, log) = Rec::new(true, false);
        let mut set = ConstraintSet { flags: 4, items: vec![Box::new(rec)], remove_head_calls: 0 };
        set.process(7, true);
        assert_eq!(set.flags, 0);
        assert_eq!(set.items.len(), 1);
        assert_eq!(*log.borrow(), vec!["update"]);
    }

    #[test]
    fn process_release_removes_head() {
        let (r1, log1) = Rec::new(true, true);
        let (r2, _log2) = Rec::new(true, false);
        let mut set = ConstraintSet {
            flags: 4,
            items: vec![Box::new(r1), Box::new(r2)],
            remove_head_calls: 0,
        };
        let _ = &log1;
        set.process(7, false);
        assert_eq!(set.remove_head_calls, 1);
        assert_eq!(set.items.len(), 1);
        assert_eq!(set.flags, 0);
    }

    #[test]
    fn process_no_world_keeps_flag() {
        let mut set = ConstraintSet { flags: 4, items: Vec::new(), remove_head_calls: 0 };
        set.process(0, true);
        assert_eq!(set.flags, 4);
    }

    #[test]
    fn interp_endpoints() {
        let mut col = Vec4f { x: 1.0, y: 2.0, z: 3.0, w: 4.0 };
        let cc = Vec4f { x: 5.0, y: 6.0, z: 7.0, w: 8.0 };
        interp_color(&mut col, &cc, 0.0);
        assert_eq!(col, Vec4f { x: 1.0, y: 2.0, z: 3.0, w: 4.0 });
        interp_color(&mut col, &cc, 1.0);
        assert_eq!(col, cc);
        interp_color(&mut col, &Vec4f { x: 1.0, y: 1.0, z: 1.0, w: 1.0 }, 0.5);
        assert_eq!(col, Vec4f { x: 3.0, y: 3.5, z: 4.0, w: 4.5 });
    }

    #[test]
    fn accumulate_single_light() {
        let obj = AvObject {
            children: None,
            attached_is_light: true,
            attached_inner: Some(LightInner {
                weight: 2.0,
                color: Vec4f { x: 1.0, y: 0.0, z: 0.0, w: 1.0 },
            }),
        };
        let mut v = Vec4f::default();
        let mut f = 0.0f32;
        va_009006b0_sample(Some(&obj), &mut v, &mut f);
        assert_eq!(f, 2.0);
        assert_eq!(v, Vec4f { x: 1.0, y: 0.0, z: 0.0, w: 1.0 });
    }

    #[test]
    fn accumulate_two_lights_weighted() {
        let leaf = |wgt: f32, c: Vec4f| AvObject {
            children: None,
            attached_is_light: true,
            attached_inner: Some(LightInner { weight: wgt, color: c }),
        };
        let root = AvObject {
            children: Some(vec![
                leaf(1.0, Vec4f { x: 1.0, y: 0.0, z: 0.0, w: 0.0 }),
                leaf(3.0, Vec4f { x: 0.0, y: 1.0, z: 0.0, w: 0.0 }),
            ]),
            attached_is_light: false,
            attached_inner: None,
        };
        let mut v = Vec4f::default();
        let mut f = 0.0f32;
        va_009006b0_sample(Some(&root), &mut v, &mut f);
        assert_eq!(f, 4.0);
        assert_eq!(v, Vec4f { x: 0.25, y: 0.75, z: 0.0, w: 0.0 });
    }

    #[test]
    fn accumulate_none_obj() {
        let mut v = Vec4f { x: 9.0, y: 9.0, z: 9.0, w: 9.0 };
        let mut f = 5.0f32;
        va_009006b0_sample(None, &mut v, &mut f);
        assert_eq!(v, Vec4f::default());
        assert_eq!(f, 0.0);
    }
}
