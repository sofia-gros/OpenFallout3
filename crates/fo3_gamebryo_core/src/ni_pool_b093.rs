//! プール返却、全域テスト呼び出し、文字列フィールド設定、
//! 状態 4 ディスパッチ、方向光の複写のモデル。
//!
//! プールへの返却: ノードのバイト 8 を 0 にし、ロックシームを取り、
//! 次ポインタと第 2 ワードを 0 にして先頭ポインタをノードへ
//! つなぎ、カウンタを減らす。カウンタが 0 になったら比較交換
//! シームで解放する。
//!
//! 全域テスト呼び出し: 2 つの全域オブジェクトがあれば
//! それぞれ Test(1) を呼ぶ (シーム)。
//!
//! 文字列フィールド設定: 複写フラグが立っていれば文字列を
//! 複写シームで複製して持ち、そうでなければ参照のまま持つ。
//! 値ワードは常に対象へ書く。
//!
//! 状態 4 のディスパッチ: 保持者があり、その状態が 4 なら
//! 仮想呼び出しシームでディスパッチする。
//!
//! 方向光の複写: 基底複写シームの後、+0xf0 / +0xf4 / +0xf8 の
//! 3 浮動小数を複写する。

/// プール (先頭ポインタとカウンタ)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodePool {
    /// 先頭ノード番号 (0 はなし)。
    pub head: u32,
    /// カウンタ。
    pub counter: i32,
}

/// プールへ返却されるノード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PoolNode {
    /// ワード 0 (次ポインタ)。
    pub word0: u32,
    /// ワード 1。
    pub word1: u32,
    /// バイト 8。
    pub byte8: u8,
}

/// ノードをプールへ返却する。ロック取得と比較交換はシーム。
pub fn return_node_to_pool(
    pool: &mut NodePool,
    node: &mut PoolNode,
    node_id: u32,
    lock: &mut dyn FnMut(i32),
    cas_unlock: &mut dyn FnMut(),
) {
    node.byte8 = 0;
    lock(0);
    node.word1 = 0;
    node.word0 = pool.head;
    pool.counter -= 1;
    pool.head = node_id;
    if pool.counter == 0 {
        cas_unlock();
    }
}

/// 全域オブジェクト 2 つへの Test(1) 呼び出し。
pub fn call_global_tests(
    first: &mut Option<&mut dyn FnMut(i32)>,
    second: &mut Option<&mut dyn FnMut(i32)>,
) {
    if let Some(test) = first {
        test(1);
    }
    if let Some(test) = second {
        test(1);
    }
}

/// 文字列フィールドの所有先。
#[derive(Clone, Debug, PartialEq)]
pub enum StringField {
    /// 複写された文字列。
    Copied(String),
    /// 参照のままの文字列。
    Borrowed(String),
}

/// 文字列フィールド設定の対象。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StringFieldTarget {
    /// +0x04 の文字列フィールド。
    pub text: Option<StringField>,
    /// +0x08 の値。
    pub value: u16,
}

/// フラグに応じて文字列を複写 / 参照で持ち、値を書く。
pub fn set_string_field(
    target: &mut StringFieldTarget,
    src: &str,
    value: u16,
    copy_enabled: bool,
    duplicate: &dyn Fn(&str) -> String,
) {
    if copy_enabled {
        target.text = Some(StringField::Copied(duplicate(src)));
    } else {
        target.text = Some(StringField::Borrowed(src.to_string()));
    }
    target.value = value;
}

/// 状態保持者への状態 4 ディスパッチ。
pub fn dispatch_if_state_four(
    holder_state: Option<i32>,
    dispatch: &mut dyn FnMut(),
) {
    if let Some(state) = holder_state {
        if state == 4 {
            dispatch();
        }
    }
}

/// 方向光の複写: 基底複写の後 3 浮動小数を複写する。
pub fn copy_directional_light(
    src: &[f32; 3],
    dst: &mut [f32; 3],
    base_copy: &mut dyn FnMut(&mut [f32; 3]),
) {
    base_copy(dst);
    *dst = *src;
}


#[cfg(test)]
mod tests {
    use super::*;
#[test]
    fn pool_return() {
        let mut pool = NodePool { head: 55, counter: 1 };
        let mut node = PoolNode { word0: 9, word1: 9, byte8: 9 };
        let mut cas_calls = 0;
        return_node_to_pool(&mut pool, &mut node, 77, &mut |_| {}, &mut || cas_calls += 1);
        assert_eq!(node.byte8, 0);
        assert_eq!(node.word1, 0);
        assert_eq!(node.word0, 55);
        assert_eq!(pool.head, 77);
        assert_eq!(pool.counter, 0);
        assert_eq!(cas_calls, 1);
    }

#[test]
    fn global_tests() {
        let mut calls = Vec::new();
        let mut first = |v: i32| calls.push(v);
        let mut first_opt: Option<&mut dyn FnMut(i32)> = Some(&mut first);
        let mut second_opt: Option<&mut dyn FnMut(i32)> = None;
        call_global_tests(&mut first_opt, &mut second_opt);
        assert_eq!(calls, vec![1]);
    }

#[test]
    fn string_field_modes() {
        let mut target = StringFieldTarget::default();
        set_string_field(&mut target, "abc", 12, true, &|s| s.to_uppercase());
        assert_eq!(target.text, Some(StringField::Copied("ABC".into())));
        assert_eq!(target.value, 12);
        set_string_field(&mut target, "abc", 3, false, &|s| s.to_string());
        assert_eq!(target.text, Some(StringField::Borrowed("abc".into())));
        assert_eq!(target.value, 3);
    }

#[test]
    fn dispatch_state_four() {
        let mut calls = 0;
        dispatch_if_state_four(Some(4), &mut || calls += 1);
        dispatch_if_state_four(Some(3), &mut || calls += 1);
        dispatch_if_state_four(None, &mut || calls += 1);
        assert_eq!(calls, 1);
    }

#[test]
    fn light_copy() {
        let mut dst = [0.0f32; 3];
        copy_directional_light(&[1.0, 2.0, 3.0], &mut dst, &mut |_| {});
        assert_eq!(dst, [1.0, 2.0, 3.0]);
    }

}
