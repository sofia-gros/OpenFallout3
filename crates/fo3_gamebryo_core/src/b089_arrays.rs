//! 配列の読み込み・保存・リサイズ・一括解放の下書き群。

/// 要素読み込み対象の配列。
pub struct StreamLoadArray {
    /// 要素数。
    pub count: u32,
    /// 要素データ (各 4 バイト)。
    pub data: Vec<u32>,
}
impl StreamLoadArray {
    /// 基底読み込みシームが真を返した場合のみ、各要素についてスロット 8 シームを順に呼ぶ。基底の結果を返す。
    pub fn load(&self, base_load: &mut dyn FnMut() -> bool, slot8: &mut dyn FnMut(u32, u32)) -> bool {
        let result = base_load();
        if result {
            for i in 0..self.count {
                slot8(i, self.data[i as usize]);
            }
        }
        result
    }
}

/// 参照配列 (要素は参照識別子、空は None)。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReferenceArray {
    /// 要素列。
    pub data: Vec<Option<u32>>,
    /// 容量。
    pub capacity: u32,
    /// 使用数。
    pub used: u32,
    /// 生存数。
    pub live: u32,
}
impl ReferenceArray {
    /// 容量変更: 縮小時は範囲外要素を空にし生存数を減らす。使用数を切り詰め、
    /// 新しい領域へ使用分をコピーし残りを空で埋め、古い領域を解放する (モデルでは置換)。
    pub fn resize(&mut self, new_capacity: u32) {
        if new_capacity != self.capacity {
            if new_capacity < self.used {
                for i in new_capacity..self.used {
                    if self.data[i as usize].is_some() {
                        self.data[i as usize] = None;
                        self.live -= 1;
                    }
                }
                self.used = new_capacity;
            }
            let old = std::mem::take(&mut self.data);
            self.capacity = new_capacity;
            if new_capacity > 0 {
                let mut next = vec![None; new_capacity as usize];
                for i in 0..self.used {
                    next[i as usize] = old[i as usize];
                }
                self.data = next;
            } else {
                self.data = Vec::new();
            }
        }
    }
}

/// 制御オブジェクト (参照カウント付き)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CtrlObject {
    /// 参照カウント。
    pub ref_count: i32,
}
/// 制御ポインタ配列。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CtrlArray {
    /// 要素列。
    pub base: Vec<Option<CtrlObject>>,
    /// サイズ。
    pub size: u32,
    /// 要素サイズ記録。
    pub element_size: u32,
}
impl CtrlArray {
    /// 全要素について参照カウントを 1 減らし、0 になったら解放シームを呼び、要素を空にする。最後にサイズ 2 つを 0 にする。
    pub fn clear(&mut self, release: &mut dyn FnMut(u32)) {
        for i in 0..self.size {
            if let Some(ctrl) = &mut self.base[i as usize] {
                ctrl.ref_count -= 1;
                let reached_zero = ctrl.ref_count == 0;
                if reached_zero {
                    release(i);
                }
                self.base[i as usize] = None;
            }
        }
        self.size = 0;
        self.element_size = 0;
    }
}

/// オブジェクト配列の読み込み対象。
pub struct ObjectArrayLoad {
    /// オフセット 0x1c 相当の要素数。
    pub count: u32,
    /// オブジェクト識別子列。
    pub objects: Vec<Option<u32>>,
}
impl ObjectArrayLoad {
    /// 基底読み込みシームを呼び、その後に非空オブジェクトへスロット 21 シームを順に呼び、基底の結果を返す。
    pub fn load(&self, base_load: &mut dyn FnMut() -> bool, slot21: &mut dyn FnMut(u32)) -> bool {
        let result = base_load();
        for i in 0..self.count {
            if let Some(object) = self.objects[i as usize] {
                slot21(object);
            }
        }
        result
    }
}

/// リスト追加データの保存対象。
pub struct ListExtraSave {
    /// 要素数。
    pub count: u32,
    /// オブジェクト識別子列。
    pub objects: Vec<Option<u32>>,
}
impl ListExtraSave {
    /// 基底保存シーム、要素数保存シームの順に呼び、非空オブジェクトへリンク保存シームを順に呼ぶ。
    pub fn save(&self, base_save: &mut dyn FnMut(), save_count: &mut dyn FnMut(u32), save_link: &mut dyn FnMut(u32)) {
        base_save();
        let count = self.count;
        save_count(count);
        for i in 0..count {
            if let Some(object) = self.objects[i as usize] {
                save_link(object);
            }
        }
    }
}

/// 頂点要素配列の保存対象。
pub struct VertexArraySave {
    /// 要素数。
    pub count: u32,
    /// 要素識別子列。
    pub elements: Vec<u32>,
}
impl VertexArraySave {
    /// 要素数保存シームを呼び、各要素の保存シームを順に呼ぶ。
    pub fn save(&self, save_count: &mut dyn FnMut(u32), save_element: &mut dyn FnMut(u32)) {
        save_count(self.count);
        for i in 0..self.count {
            save_element(self.elements[i as usize]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn load_gated_by_base() {
        let a = StreamLoadArray { count: 2, data: vec![10, 20] };
        let mut seen = Vec::new();
        let r = a.load(&mut || true, &mut |i, v| seen.push((i, v)));
        assert!(r);
        assert_eq!(seen, [(0, 10), (1, 20)]);
        let mut seen2 = Vec::new();
        assert!(!a.load(&mut || false, &mut |i, v| seen2.push((i, v))));
        assert!(seen2.is_empty());
    }
    #[test] fn resize_shrink_releases_live() {
        let mut a = ReferenceArray { data: vec![Some(1), Some(2), None, Some(4)], capacity: 4, used: 4, live: 3 };
        a.resize(2);
        assert_eq!((a.capacity, a.used, a.live), (2, 2, 2));
        assert_eq!(a.data, [Some(1), Some(2)]);
        a.resize(0);
        assert_eq!((a.capacity, a.used, a.data.len()), (0, 2 - 2, 0));
    }
    #[test] fn resize_grow_copies_and_fills() {
        let mut a = ReferenceArray { data: vec![Some(7)], capacity: 1, used: 1, live: 1 };
        a.resize(3);
        assert_eq!(a.data, [Some(7), None, None]);
        assert_eq!(a.used, 1);
    }
    #[test] fn clear_decrements_and_releases() {
        let mut a = CtrlArray { base: vec![Some(CtrlObject { ref_count: 1 }), Some(CtrlObject { ref_count: 2 }), None], size: 3, element_size: 8 };
        let mut released = Vec::new();
        a.clear(&mut |i| released.push(i));
        assert_eq!(released, [0]);
        assert_eq!((a.size, a.element_size), (0, 0));
        assert!(a.base.iter().all(|e| e.is_none()));
    }
    #[test] fn object_load_and_list_save_order() {
        let l = ObjectArrayLoad { count: 3, objects: vec![Some(5), None, Some(6)] };
        let mut seen = Vec::new();
        assert!(l.load(&mut || true, &mut |o| seen.push(o)));
        assert_eq!(seen, [5, 6]);
        let s = ListExtraSave { count: 2, objects: vec![Some(3), None] };
        let log = std::cell::RefCell::new(Vec::new());
        s.save(&mut || log.borrow_mut().push(0), &mut |c| log.borrow_mut().push(100 + c as i32), &mut |o| log.borrow_mut().push(o as i32));
        assert_eq!(*log.borrow(), [0, 102, 3]);
        let v = VertexArraySave { count: 2, elements: vec![11, 12] };
        let log2 = std::cell::RefCell::new(Vec::new());
        v.save(&mut |c| log2.borrow_mut().push(c), &mut |e| log2.borrow_mut().push(e));
        assert_eq!(*log2.borrow(), [2, 11, 12]);
    }
}
