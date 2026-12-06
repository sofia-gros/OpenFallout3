//! メッシュ粒子データの複製・保存・子管理とスロット参照の解放。
//!
//! 根拠: 台帳要素トレース（メッシュ粒子データファイルの各行）。

/// 参照カウンタのモデル（0 になったら破棄イベントを出す）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefCounter {
    /// 参照数。
    pub count: i32,
}

impl RefCounter {
    /// 増やす。
    pub fn inc(&mut self) {
        self.count += 1;
    }
    /// 減らす。0 になったら true（破棄すべき）を返す。
    pub fn dec_to_zero(&mut self) -> bool {
        self.count -= 1;
        self.count == 0
    }
}

/// メッシュ粒子データのモデル。
#[derive(Clone, Debug, Default)]
pub struct MeshParticleData {
    /// 有効粒子数。
    pub active: u16,
    /// 粒子ごとの世代値（第 1 値）。
    pub generations: Vec<u16>,
    /// メッシュ節点への参照数。
    pub mesh_node_ref: RefCounter,
    /// 子スロット（トークン列）。
    pub children: Vec<u32>,
    /// 記録された子操作イベント。
    pub events: Vec<String>,
}

impl MeshParticleData {
    /// 範囲内の各粒子について対象呼び出し（シーム）を順に行い、
    /// その後、開始位置と上限の小さい方へ上限を戻す。
    pub fn process_range(&mut self, start: u16, upper: u16, limit_field: u16) -> u16 {
        let mut us = start;
        while us < upper {
            self.events.push(format!("process:{}", us));
            us += 1;
        }
        if start <= limit_field {
            start
        } else {
            limit_field
        }
    }

    /// フラグ bit0 を落とす走査: 開始位置から 個数ぶん、要素があれば
    /// そのフラグをクリアし、最後に基底呼び出し（シーム）イベントを置く。
    pub fn clear_flags_range(flags: &mut [u32], start: usize, count: usize, present: &[bool]) -> Vec<&'static str> {
        for us in start..start + count {
            if present[us] {
                flags[us] &= !1;
            }
        }
        vec!["base_call"]
    }

    /// 連結: 基底連結（シーム）の後、読込済み節点を受け取り、
    /// 旧節点と異なれば旧節点の参照を減らし（0 で破棄イベント）、
    /// 新節点の参照を増やす。
    pub fn link_mesh_node(&mut self, loaded: Option<u32>, old_token: Option<u32>) -> Vec<&'static str> {
        let mut events = vec!["link_base"];
        if old_token != loaded {
            if old_token.is_some() && self.mesh_node_ref.dec_to_zero() {
                events.push("destroy_old");
            }
            if loaded.is_some() {
                self.mesh_node_ref.inc();
            }
        }
        events
    }

    /// 粒子を外す: 世代値を先に読み、基底除去（シーム）の後、
    /// 末尾粒子なら末尾の子を外し、そうでなければ末尾の子を外して
    /// 対象位置の子を外し、末尾の子を対象位置へ置き、スロット参照解放
    /// （シーム）を行う順序をイベント列で返す。
    pub fn remove_mesh_particle(&mut self, index: u16) -> (u16, Vec<String>) {
        let generation = self.generations[index as usize];
        let last = self.active - 1;
        let mut events = vec![format!("base_remove:{}", index)];
        if index == last {
            events.push(format!("remove_child:{}", last));
        } else {
            events.push(format!("remove_child:{}", last));
            events.push(format!("remove_child:{}", index));
            events.push(format!("set_child:{}=last", index));
            events.push(format!("release_slot_ref:{}", generation));
        }
        (generation, events)
    }
}

/// 複製先へのメンバ複製: 基底複製（シーム）の後、発射体を複製（シーム結果）
/// して入れ、有効フラグをコピーする。
pub fn clone_modifier_to(
    emitter_clone: u32,
    active: bool,
    dest: &mut (Option<u32>, bool),
) -> Vec<&'static str> {
    dest.0 = Some(emitter_clone);
    dest.1 = active;
    vec!["copy_member_data", "clone_emitter", "copy_active"]
}

/// 複製生成: 0x98 バイト確保（シーム）→ 構築（シーム）→ 複製本体（シーム）。
/// 確保失敗時は構築なしで複製本体だけが走るトレース順をイベントで表す。
pub fn create_mesh_data_clone(alloc_ok: bool) -> Vec<&'static str> {
    if alloc_ok {
        vec!["alloc_0x98", "construct", "clone_to"]
    } else {
        vec!["clone_to"]
    }
}

/// 保存書出の記録モデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveRecord {
    /// 書かれたバイト列（項目ごと）。
    pub writes: Vec<Vec<u8>>,
}

/// メッシュ保存: 基底保存（シーム）の後、値 (4 バイト)、有効フラグ (1 バイト)、
/// 個数 (4 バイト)、各要素の ID（無ければ 0）を 4 バイトずつ書き、
/// 最後に粒子メッシュのリンク保存（シーム）を行う。
pub fn save_mesh(
    value: u32,
    active: bool,
    elements: &[Option<u32>],
    record: &mut SaveRecord,
) -> Vec<&'static str> {
    record.writes.push(value.to_le_bytes().to_vec());
    record.writes.push(vec![active as u8]);
    record.writes.push((elements.len() as u32).to_le_bytes().to_vec());
    for e in elements {
        record.writes.push(e.unwrap_or(0).to_le_bytes().to_vec());
    }
    vec!["save_base", "save_link_particles"]
}

/// 子配列のサイズ変更: 縮小時は末尾から削除し、拡大時は既存個数から
/// 新規子（初期化シーム済みトークン）を順に追加する。
pub fn resize_children(children: &mut Vec<u32>, count: usize, mut make_child: impl FnMut() -> u32) {
    if count < children.len() {
        while children.len() > count {
            children.pop();
        }
    } else if count > children.len() {
        let previous = children.len();
        for _ in previous..count {
            children.push(make_child());
        }
    }
}

/// プール配列への追加: プールの大きさを設定してから索引位置へ置く。
pub fn add_pool(pools: &mut Vec<(u32, usize)>, index: usize, pool: u32, pool_size: usize) -> Vec<String> {
    let events = vec![format!("set_size:{}", pool_size), format!("set_at:{}", index)];
    if pools.len() <= index {
        pools.resize(index + 1, (0, 0));
    }
    pools[index] = (pool, pool_size);
    events
}

/// スロット参照の解放（部分着地）: 索引が範囲外なら渡された参照を減らし
/// （0 で破棄）、範囲内でスロットに空きがあればスロットへ預ける（シーム）。
/// 戻り値は起きたイベント。
pub fn release_slot_ref(
    slots: &[(usize, usize)],
    index: usize,
    reference: &mut Option<RefCounter>,
) -> Vec<&'static str> {
    let mut events = vec![];
    if index >= slots.len() {
        if let Some(r) = reference {
            if r.dec_to_zero() {
                events.push("destroy_ref");
            }
        }
        return events;
    }
    let (used, capacity) = slots[index];
    if used < capacity {
        events.push("store_into_slot");
        *reference = None;
    } else if let Some(r) = reference {
        if r.dec_to_zero() {
            events.push("destroy_ref");
        }
    }
    events
}

/// 文字列配列への型名追加（基底追加シームの後）:
/// 容量が足りなければ 成長量 + 現在位置 まで広げてから末尾へ置く。
pub fn push_type_name(items: &mut Vec<String>, capacity: &mut usize, grow: usize, name: String) {
    let index = items.len();
    if index >= *capacity {
        *capacity = index + grow;
    }
    items.push(name);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_range_clamps_upper() {
        let mut d = MeshParticleData::default();
        let result = d.process_range(2, 5, 3);
        assert_eq!(d.events, vec!["process:2", "process:3", "process:4"]);
        assert_eq!(result, 2);
        let result2 = d.process_range(9, 10, 3);
        assert_eq!(result2, 3);
    }

    #[test]
    fn clear_flags_only_present() {
        let mut flags = vec![0b11u32, 0b11, 0b11];
        let present = vec![true, false, true];
        MeshParticleData::clear_flags_range(&mut flags, 0, 3, &present);
        assert_eq!(flags, vec![0b10, 0b11, 0b10]);
    }

    #[test]
    fn save_mesh_writes_in_order() {
        let mut rec = SaveRecord::default();
        save_mesh(0x11223344, true, &[Some(7), None], &mut rec);
        assert_eq!(rec.writes[0], vec![0x44, 0x33, 0x22, 0x11]);
        assert_eq!(rec.writes[1], vec![1]);
        assert_eq!(rec.writes[2], vec![2, 0, 0, 0]);
        assert_eq!(rec.writes[3], vec![7, 0, 0, 0]);
        assert_eq!(rec.writes[4], vec![0, 0, 0, 0]);
    }

    #[test]
    fn resize_children_both_ways() {
        let mut c = vec![1u32, 2, 3];
        resize_children(&mut c, 1, || 9);
        assert_eq!(c, vec![1]);
        let mut n = 10u32;
        resize_children(&mut c, 3, || { n += 1; n });
        assert_eq!(c, vec![1, 11, 12]);
    }

    #[test]
    fn remove_last_vs_middle() {
        let mut d = MeshParticleData { active: 3, generations: vec![5, 6, 7], ..Default::default() };
        let (g, ev) = d.remove_mesh_particle(2);
        assert_eq!(g, 7);
        assert_eq!(ev.len(), 2);
        let (g2, ev2) = d.remove_mesh_particle(0);
        assert_eq!(g2, 5);
        assert!(ev2.iter().any(|e| e == "release_slot_ref:5"));
    }

    #[test]
    fn release_slot_out_of_range_destroys() {
        let slots = vec![(0usize, 2usize)];
        let mut r = Some(RefCounter { count: 1 });
        let ev = release_slot_ref(&slots, 5, &mut r);
        assert_eq!(ev, vec!["destroy_ref"]);
        let mut r2 = Some(RefCounter { count: 1 });
        let ev2 = release_slot_ref(&slots, 0, &mut r2);
        assert_eq!(ev2, vec!["store_into_slot"]);
        assert!(r2.is_none());
    }

    #[test]
    fn add_pool_and_push_name() {
        let mut pools = vec![];
        add_pool(&mut pools, 1, 42, 8);
        assert_eq!(pools[1], (42, 8));
        let mut items = vec![];
        let mut cap = 0usize;
        push_type_name(&mut items, &mut cap, 3, "mesh".to_string());
        assert_eq!(cap, 3);
        assert_eq!(items, vec!["mesh".to_string()]);
    }
}
