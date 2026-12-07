//! 特性 ID レジストリ: 名前から実行時 ID への対応付け。
//!
//! 原典の仕組み: 名前→ID の対応表へ未登録の名前を登録すると、10000 から
//! 始まるカウンタの次の値が初回遭遇順に割り当てられる。読み取り専用の
//! 参照は、登録済みなら その ID を、未登録なら番兵値 0x80000000 を返し、
//! 参照自体は登録を行わない。
//!
//! マップメニューのコンストラクタは構築時点にこの参照を 2 回行い、結果を
//! 値として保持する (スナップショット)。構築後に名前が登録されても、
//! 保持済みの値には遡って影響しない。

use std::collections::HashMap;

/// 未登録の名前を参照したときに返る番兵値。
pub const TRAIT_ID_UNREGISTERED: u32 = 0x8000_0000;

/// 動的に割り当てられる特性 ID の最初の値 (カウンタ初期値)。
pub const TRAIT_ID_FIRST_DYNAMIC: u32 = 10000;

/// 名前→特性 ID のレジストリ。登録は初回遭遇順に ID を割り当てる。
pub struct TraitIdRegistry {
    ids: HashMap<String, u32>,
    next_id: u32,
}

impl Default for TraitIdRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl TraitIdRegistry {
    pub fn new() -> Self {
        TraitIdRegistry {
            ids: HashMap::new(),
            next_id: TRAIT_ID_FIRST_DYNAMIC,
        }
    }

    /// 名前を登録する。未登録なら カウンタの次の ID を割り当てて記録し、
    /// 登録済みなら 既存の ID をそのまま返す (カウンタは進まない)。
    pub fn register(&mut self, name: &str) -> u32 {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.ids.insert(name.to_string(), id);
        id
    }

    /// 読み取り専用の参照。登録済みなら その ID、未登録なら番兵値を返す。
    /// 参照しても名前は登録されない。
    pub fn lookup(&self, name: &str) -> u32 {
        self.ids
            .get(name)
            .copied()
            .unwrap_or(TRAIT_ID_UNREGISTERED)
    }

    /// マップメニュー構築時点のキー取得: "_selected" と "_Magnification" を
    /// この時点のレジストリ状態で参照し、値をコピーして保持する。
    pub fn snapshot_map_menu_keys(&self) -> MapMenuTraitKeys {
        MapMenuTraitKeys {
            selected: self.lookup("_selected"),
            magnification: self.lookup("_Magnification"),
        }
    }
}

/// マップメニュー構築時点に確定した特性キーの組 (値コピー)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapMenuTraitKeys {
    pub selected: u32,
    pub magnification: u32,
}
