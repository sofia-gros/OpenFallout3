//! サイズ変更可能な三角形形状の下書き：生成、境界の同期、可視時処理、
//! 複製、ワールド境界の更新。
//!
//! 境界は中心3成分＋半径1成分の4値で保持し、コピーの順序（w を先に読んで
//! から x,y,z,w の順に書く）を再現する。

/// 境界（中心 xyz＋半径 w）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bound {
    /// 中心 x。
    pub x: f32,
    /// 中心 y。
    pub y: f32,
    /// 中心 z。
    pub z: f32,
    /// 半径。
    pub w: f32,
}

/// サイズ変更可能な形状の状態。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResizableTriShape {
    /// ローカル境界（オフセット 0xC8 の4値）。
    pub local_bound: Bound,
    /// ワールド境界（未確保なら None）。
    pub world_bound: Option<Bound>,
    /// 追加フィールド（オフセット 0xC4）。
    pub field_c4: u32,
    /// 基底コンストラクタへ渡した引数。
    pub base_arg: u32,
}

impl ResizableTriShape {
    /// 生成する。基底を引数付きで構築し、追加フィールドを 0 にする。
    pub fn new(base_arg: u32) -> Self {
        Self {
            local_bound: Bound::default(),
            world_bound: None,
            field_c4: 0,
            base_arg,
        }
    }

    /// 境界をワールド境界へ同期する。w を先に読み、x,y,z,w の順に書いてから
    /// 可視時処理シームを呼ぶ。
    pub fn sync_bound_and_update(&mut self, on_visible: impl FnOnce()) {
        let w = self.local_bound.w;
        let dest = self.world_bound.get_or_insert_default();
        dest.x = self.local_bound.x;
        dest.y = self.local_bound.y;
        dest.z = self.local_bound.z;
        dest.w = w;
        on_visible();
    }

    /// 描画前処理。境界を同期してから基底の描画シームを呼ぶ。
    pub fn pre_render(&mut self, render_base: impl FnOnce()) {
        let w = self.local_bound.w;
        let dest = self.world_bound.get_or_insert_default();
        dest.x = self.local_bound.x;
        dest.y = self.local_bound.y;
        dest.z = self.local_bound.z;
        dest.w = w;
        render_base();
    }

    /// 複製する。生成→基底複写シーム→追加フィールドのコピー、の順。
    pub fn create_clone(&self, copy_base: impl FnOnce(&mut Self)) -> Self {
        let mut cloned = Self::new(self.base_arg);
        copy_base(&mut cloned);
        cloned.field_c4 = self.field_c4;
        cloned
    }

    /// ワールド境界を更新する。未確保なら確保して既定値（中心は原点、
    /// 半径 0）を入れ、最後にローカル境界とワールド変換で境界更新シームを
    /// 呼ぶ。
    pub fn update_world_bound(&mut self, update: impl FnOnce(&Bound, &mut Bound)) {
        if self.world_bound.is_none() {
            self.world_bound = Some(Bound {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 0.0,
            });
        }
        let local = self.local_bound;
        let world = self.world_bound.as_mut().expect("ensured above");
        update(&local, world);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctor_zeroes_field() {
        let s = ResizableTriShape::new(7);
        assert_eq!(s.field_c4, 0);
        assert_eq!(s.base_arg, 7);
    }

    #[test]
    fn sync_copies_bound() {
        let mut s = ResizableTriShape::new(0);
        s.local_bound = Bound {
            x: 1.0,
            y: 2.0,
            z: 3.0,
            w: 4.0,
        };
        let mut called = false;
        s.sync_bound_and_update(|| called = true);
        assert!(called);
        assert_eq!(s.world_bound, Some(s.local_bound));
    }

    #[test]
    fn clone_copies_c4_after_base() {
        let mut s = ResizableTriShape::new(0);
        s.field_c4 = 42;
        let cloned = s.create_clone(|_| {});
        assert_eq!(cloned.field_c4, 42);
    }

    #[test]
    fn world_bound_allocated_then_updated() {
        let mut s = ResizableTriShape::new(0);
        s.local_bound = Bound {
            x: 1.0,
            y: 0.0,
            z: 0.0,
            w: 2.0,
        };
        s.update_world_bound(|local, world| {
            world.x = local.x + 10.0;
            world.w = local.w;
        });
        assert_eq!(
            s.world_bound,
            Some(Bound {
                x: 11.0,
                y: 0.0,
                z: 0.0,
                w: 2.0
            })
        );
    }
}
