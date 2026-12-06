//! B023 ドラフト: 浮動小数コントローラ (二進読み書き・キー取得・
//! 複写処理・リンク・補間データ複写) の関数群。
//!
//! 各関数は原典の計算トレースをそのまま写す。未モデル化の
//! 被呼び出しは継ぎ目 (クロージャ引数) とする。

/// 参照カウント付きオブジェクト (差し替え対象)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkedObject {
    /// オブジェクトタグ。
    pub tag: u32,
    /// 参照カウント。
    pub ref_count: i32,
}

/// 参照の差し替え: 旧参照と新参照が異なれば、旧参照を解放
/// (0 で削除) してから差し替え、新参照のカウントを増やす。
pub fn replace_linked_ref(
    slot: &mut Option<LinkedObject>,
    new: Option<LinkedObject>,
    delete_log: &mut Vec<u32>,
) {
    let old = *slot;
    if old != new {
        if let Some(mut old_obj) = old {
            old_obj.ref_count -= 1;
            if old_obj.ref_count == 0 {
                delete_log.push(old_obj.tag);
            }
        }
        *slot = new;
        if let Some(new_obj) = slot {
            new_obj.ref_count += 1;
        }
    }
}

/// 浮動小数データの状態。
#[derive(Debug, Clone, PartialEq)]
pub struct FloatDataState {
    /// キー列 (タグ)。
    pub keys: Option<u32>,
    /// キー個数。
    pub num_keys: u32,
    /// 要求種別。
    pub request_type: u32,
    /// キー要素サイズ。
    pub key_size: u8,
}

/// 浮動小数コントローラの状態。
#[derive(Debug, Clone, PartialEq)]
pub struct FloatControllerState {
    /// 浮動小数データ。
    pub data: Option<FloatDataState>,
    /// 複写処理対象データ (オフセット 0x38 相当)。
    pub clone_data: Option<u32>,
    /// リンク済みオブジェクト (オフセット 0x38 相当)。
    pub linked: Option<LinkedObject>,
    /// 補間データ (差し替え対象)。
    pub interp: Option<LinkedObject>,
}

impl FloatControllerState {
    /// 二進読み込み: 基底読み込み→ストリーム状態の初期化の順。
    pub fn load_binary<BaseLoad, Reset>(
        log: &mut Vec<String>,
        mut base_load: BaseLoad,
        mut reset: Reset,
    ) where
        BaseLoad: FnMut(&mut Vec<String>),
        Reset: FnMut(&mut Vec<String>),
    {
        base_load(log);
        reset(log);
    }

    /// 保存: 基底保存→データへのリンク保存の順。
    pub fn save_binary<BaseSave, SaveLink>(
        log: &mut Vec<String>,
        mut base_save: BaseSave,
        mut save_link: SaveLink,
    ) where
        BaseSave: FnMut(&mut Vec<String>),
        SaveLink: FnMut(&mut Vec<String>),
    {
        base_save(log);
        save_link(log);
    }

    /// キー取得: データがあれば (個数, 種別, サイズ) を書き込みキー
    /// 列を返し、無ければ全て 0 にして無を返す。
    pub fn get_float_keys(&self, out: &mut (u32, u32, u8)) -> Option<u32> {
        if let Some(data) = &self.data {
            out.0 = data.num_keys;
            out.1 = data.request_type;
            out.2 = data.key_size;
            return data.keys;
        }
        out.0 = 0;
        out.1 = 0;
        out.2 = 0;
        None
    }

    /// 複写処理: 基底の複写処理→データがあればその複写処理の順。
    pub fn process_clone<BaseProcess, DataProcess>(
        &self,
        mut base_process: BaseProcess,
        mut data_process: DataProcess,
    ) where
        BaseProcess: FnMut(),
        DataProcess: FnMut(u32),
    {
        base_process();
        if let Some(data) = self.clone_data {
            data_process(data);
        }
    }

    /// リンク処理: 基底リンク→読み込み済みオブジェクトを取得し、
    /// 参照差し替え規則で保持する。
    pub fn link_object<GetLoaded>(&mut self, delete_log: &mut Vec<u32>, mut get_loaded: GetLoaded)
    where
        GetLoaded: FnMut() -> Option<LinkedObject>,
    {
        let loaded = get_loaded();
        replace_linked_ref(&mut self.linked, loaded, delete_log);
    }

    /// 補間データの複写: 基底複写→自分の補間データを複製し、
    /// 複写先の旧参照と差し替える。
    pub fn copy_interp_to<Clone>(
        &self,
        dest: &mut Self,
        delete_log: &mut Vec<u32>,
        mut clone: Clone,
    ) where
        Clone: FnMut(LinkedObject) -> Option<LinkedObject>,
    {
        if let Some(source) = self.interp {
            let cloned = clone(source);
            replace_linked_ref(&mut dest.interp, cloned, delete_log);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controller() -> FloatControllerState {
        FloatControllerState {
            data: Some(FloatDataState {
                keys: Some(42),
                num_keys: 3,
                request_type: 2,
                key_size: 8,
            }),
            clone_data: Some(9),
            linked: None,
            interp: Some(LinkedObject {
                tag: 1,
                ref_count: 1,
            }),
        }
    }

    #[test]
    fn float_load_save_and_keys() {
        let mut log = Vec::new();
        FloatControllerState::load_binary(
            &mut log,
            |l| l.push("base".into()),
            |l| l.push("reset".into()),
        );
        assert_eq!(log, vec!["base", "reset"]);
        let mut log = Vec::new();
        FloatControllerState::save_binary(
            &mut log,
            |l| l.push("base".into()),
            |l| l.push("link".into()),
        );
        assert_eq!(log, vec!["base", "link"]);
        let mut out = (0, 0, 0);
        assert_eq!(controller().get_float_keys(&mut out), Some(42));
        assert_eq!(out, (3, 2, 8));
        let empty = FloatControllerState {
            data: None,
            clone_data: None,
            linked: None,
            interp: None,
        };
        assert_eq!(empty.get_float_keys(&mut out), None);
        assert_eq!(out, (0, 0, 0));
    }

    #[test]
    fn float_clone_link_copy() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let state = controller();
        let order = Rc::new(RefCell::new(Vec::new()));
        let (o1, o2) = (order.clone(), order.clone());
        state.process_clone(
            move || o1.borrow_mut().push("base"),
            move |d| {
                assert_eq!(d, 9);
                o2.borrow_mut().push("data");
            },
        );
        assert_eq!(*order.borrow(), vec!["base", "data"]);
        let mut state2 = controller();
        let mut deleted = Vec::new();
        state2.link_object(&mut deleted, || {
            Some(LinkedObject {
                tag: 5,
                ref_count: 0,
            })
        });
        assert_eq!(
            state2.linked,
            Some(LinkedObject {
                tag: 5,
                ref_count: 1
            })
        );
        let mut dest = FloatControllerState {
            data: None,
            clone_data: None,
            linked: None,
            interp: Some(LinkedObject {
                tag: 2,
                ref_count: 1,
            }),
        };
        let mut deleted2 = Vec::new();
        state.copy_interp_to(&mut dest, &mut deleted2, |src| {
            Some(LinkedObject {
                tag: src.tag + 10,
                ref_count: 0,
            })
        });
        assert_eq!(deleted2, vec![2]);
        assert_eq!(
            dest.interp,
            Some(LinkedObject {
                tag: 11,
                ref_count: 1
            })
        );
    }
}
