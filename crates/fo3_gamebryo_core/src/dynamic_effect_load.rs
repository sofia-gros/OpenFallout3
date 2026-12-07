//! 動的効果 (ライト等) のストリーム読み込み。基底部分を読み、
//! ストリームのバージョンが 0x0a00010e 以上なら、影響ノードを
//! 読み取ってリストの先頭へ追加していく。

/// ストリーム読み取りの継ぎ目。原典のストリームオブジェクトが
/// 提供する操作: 基底部分の読み込み、バージョン、個数の読み取り、
/// オブジェクト参照の読み取り。
pub trait EffectStreamReader {
    /// 基底クラス部分の読み込み。
    fn load_base(&mut self);
    /// ストリームの NIF バージョン。
    fn nif_version(&self) -> u32;
    /// 符号なし整数1個の読み取り (影響ノード数)。
    fn read_count(&mut self) -> u32;
    /// オブジェクト参照1個の読み取り。無効な参照は None。
    fn read_node(&mut self) -> Option<usize>;
}

/// 影響ノードリストの要素。ノード識別子と前後リンク。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AffectedNodeItem {
    pub element: usize,
    pub prev: Option<usize>,
    pub next: Option<usize>,
}

/// 影響ノードの双方向リスト。要素はプール内に保持し、
/// リンクはプールのインデックスで表す。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AffectedNodeList {
    pub items: Vec<AffectedNodeItem>,
    pub head: Option<usize>,
    pub tail: Option<usize>,
    pub count: u32,
}

impl AffectedNodeList {
    /// 先頭への追加。原典の順序: 新要素の前リンクは無し、
    /// 次リンクは旧先頭。旧先頭があればその前リンクを新要素へ、
    /// 無ければ末尾が新要素になる。個数を増やし、先頭を更新する。
    pub fn prepend(&mut self, element: usize) {
        let item = AffectedNodeItem {
            element,
            prev: None,
            next: self.head,
        };
        self.items.push(item);
        let index = self.items.len() - 1;
        match self.head {
            Some(old_head) => self.items[old_head].prev = Some(index),
            None => self.tail = Some(index),
        }
        self.count += 1;
        self.head = Some(index);
    }

    /// 先頭から末尾へ辿った要素列 (検証用)。
    pub fn elements_in_order(&self) -> Vec<usize> {
        let mut order = Vec::new();
        let mut current = self.head;
        while let Some(index) = current {
            order.push(self.items[index].element);
            current = self.items[index].next;
        }
        order
    }
}

/// 動的効果の読み込み状態。影響ノードリストを持つ。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DynamicEffectState {
    pub affected_nodes: AffectedNodeList,
}

/// 動的効果をストリームから読む。まず基底部分を読み、
/// バージョンが 0x0a00010e 以上なら個数を読み、その回数だけ
/// ノード参照を読む。有効なノードは先頭へ追加される。
pub fn load_dynamic_effect(reader: &mut impl EffectStreamReader, state: &mut DynamicEffectState) {
    reader.load_base();
    if reader.nif_version() >= 0x0a00_010e {
        let mut count = reader.read_count();
        while count != 0 {
            count -= 1;
            if let Some(node) = reader.read_node() {
                state.affected_nodes.prepend(node);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeReader {
        version: u32,
        count: u32,
        nodes: Vec<Option<usize>>,
        base_loaded: bool,
    }

    impl EffectStreamReader for FakeReader {
        fn load_base(&mut self) {
            self.base_loaded = true;
        }
        fn nif_version(&self) -> u32 {
            self.version
        }
        fn read_count(&mut self) -> u32 {
            self.count
        }
        fn read_node(&mut self) -> Option<usize> {
            self.nodes.remove(0)
        }
    }

    #[test]
    fn old_version_reads_no_nodes() {
        let mut reader = FakeReader {
            version: 0x0a00_010d,
            count: 3,
            nodes: vec![Some(1), Some(2), Some(3)],
            base_loaded: false,
        };
        let mut state = DynamicEffectState::default();
        load_dynamic_effect(&mut reader, &mut state);
        assert!(reader.base_loaded);
        assert_eq!(state.affected_nodes.count, 0);
        assert_eq!(reader.nodes.len(), 3);
    }

    #[test]
    fn nodes_are_prepended_in_reverse_read_order() {
        let mut reader = FakeReader {
            version: 0x0a00_010e,
            count: 3,
            nodes: vec![Some(10), None, Some(30)],
            base_loaded: false,
        };
        let mut state = DynamicEffectState::default();
        load_dynamic_effect(&mut reader, &mut state);
        assert_eq!(state.affected_nodes.count, 2);
        assert_eq!(state.affected_nodes.elements_in_order(), vec![30, 10]);
        let head = state.affected_nodes.head.unwrap();
        let tail = state.affected_nodes.tail.unwrap();
        assert_eq!(state.affected_nodes.items[head].element, 30);
        assert_eq!(state.affected_nodes.items[tail].element, 10);
        assert_eq!(state.affected_nodes.items[head].next, Some(tail));
        assert_eq!(state.affected_nodes.items[tail].prev, Some(head));
    }
}
