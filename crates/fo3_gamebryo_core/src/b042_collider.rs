//! # 粒子系衝突子マネージャ
//!
//! 要素の更新、衝突子の複製・引き継ぎ・リンク・保存、
//! 位置修正子の生成、マネージャの破棄、種別名の取得、表示文字列を実装する。

/// 制御器が返す適用対象。
#[derive(Clone, Copy, Debug, Default)]
pub struct AppliedItem {
    /// 適用されたかどうか
    pub applied: bool,
}

/// 粒子要素データ。
#[derive(Clone, Debug, Default)]
pub struct ParticleData {
    /// 要素数
    pub element_count: u16,
    /// 各要素の値列（要素ごとに 6 値以上）
    pub items: Vec<[f32; 8]>,
}

/// 衝突子マネージャの更新状態。
#[derive(Clone, Debug, Default)]
pub struct ColliderManager {
    /// 制御器があるかどうか
    pub has_controller: bool,
    /// 共有元の値
    pub shared_owner_value: f32,
    /// 先頭衝突子への参照
    pub first_collider: Option<u64>,
    /// 保持参照
    pub held_ref: Option<u64>,
}

impl ColliderManager {
    /// 要素の更新: 制御器があり要素があれば、開始シームの後、各要素について
    /// 共有元の値で制御器に問い、得られれば適用し、得られなければ値をそのまま要素の 6 番目へ書く。
    pub fn update_items(
        &self,
        t: f32,
        data: &mut ParticleData,
        begin: &mut dyn FnMut(),
        get: &mut dyn FnMut(f32, &mut f32, usize) -> Option<AppliedItem>,
        apply: &mut dyn FnMut(f32, usize),
    ) {
        if self.has_controller && data.element_count > 0 {
            begin();
            for index in 0..data.element_count as usize {
                let a = self.shared_owner_value;
                let mut result = t;
                let found = get(a, &mut result, index);
                if found.is_some() {
                    apply(t, index);
                } else {
                    let value = a;
                    data.items[index][5] = value;
                }
            }
        }
    }

    /// 衝突子の複製: 基底の項目写しの後、元衝突子があれば複製して行き先へ参照差し替えする。
    pub fn clone_collider(
        &self,
        dest: &mut ColliderManager,
        base_copy: &mut dyn FnMut(&mut ColliderManager),
        clone_collider: &dyn Fn(u64) -> u64,
        dec: &mut dyn FnMut(u64),
        inc: &mut dyn FnMut(u64),
    ) {
        base_copy(dest);
        if let Some(src) = self.first_collider {
            let cloned = clone_collider(src);
            crate::b042_lod::replace_ref_counted(
                &mut dest.first_collider,
                Some(cloned),
                dec,
                inc,
            );
        }
    }

    /// 複製の引き継ぎ: 基底処理の後、先頭衝突子があればその引き継ぎを呼ぶ。
    pub fn process_clone(&self, base: &mut dyn FnMut(), process: &mut dyn FnMut(u64)) {
        base();
        if let Some(collider) = self.first_collider {
            process(collider);
        }
    }

    /// リンク: 基底リンクの後、読み込み済みオブジェクトを先頭衝突子へ参照差し替えする。
    pub fn link_collider(
        &mut self,
        base: &mut dyn FnMut(),
        loaded: Option<u64>,
        dec: &mut dyn FnMut(u64),
        inc: &mut dyn FnMut(u64),
    ) {
        base();
        crate::b042_lod::replace_ref_counted(&mut self.first_collider, loaded, dec, inc);
    }

    /// 保存: 基底保存の後、先頭衝突子を保存対象として渡す。
    pub fn save_collider(&self, base: &mut dyn FnMut(), save_ref: &mut dyn FnMut(Option<u64>)) {
        base();
        save_ref(self.first_collider);
    }

    /// 破棄: 保持参照を減らして（0 で破棄シーム）外し、基底破棄を呼び、
    /// 削除フラグがあれば解放対象として真を返す。
    pub fn release_collider(
        &mut self,
        flag: u32,
        dec_to_zero: &mut dyn FnMut(u64) -> bool,
        destroy: &mut dyn FnMut(u64),
        base_release: &mut dyn FnMut(),
    ) -> bool {
        if let Some(p) = self.held_ref {
            if dec_to_zero(p) {
                destroy(p);
            }
            self.held_ref = None;
        }
        base_release();
        flag & 1 != 0
    }
}

/// 位置修正子の生成（マネージャ生成版）。
/// 確保できれば初期化し、種別を位置修正子のものとして、追加値を 0 にする。
/// 生成した修正子へ衝突子複製を行うのは呼び出し側の続き処理とする。
pub fn create_position_modifier(allocated: bool) -> Option<ColliderManager> {
    if allocated {
        Some(ColliderManager::default())
    } else {
        None
    }
}

/// 位置修正子の生成（単体版）。確保できれば初期化して返し、できなければなし。
pub fn create_position_modifier_standalone(allocated: bool) -> Option<ColliderManager> {
    if allocated {
        Some(ColliderManager::default())
    } else {
        None
    }
}

/// 種別名文字列への参照を返す（シングルトン的な保持値を表す番号）。
pub fn collider_type_name_id() -> u64 {
    1
}

/// 表示文字列: 基底分の後、種別名を加え、先頭衝突子があればその表示文字列を加える。
pub fn collider_viewer_strings(
    strings: &mut Vec<String>,
    base: &dyn Fn(&mut Vec<String>),
    type_name: &str,
    first_collider_strings: Option<&dyn Fn(&mut Vec<String>)>,
    grow: &mut dyn FnMut(usize),
) {
    base(strings);
    let entry = type_name.to_string();
    let size = strings.len();
    grow(size);
    strings.push(entry);
    if let Some(f) = first_collider_strings {
        f(strings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_items_fallback() {
        let manager = ColliderManager {
            has_controller: true,
            shared_owner_value: 2.5,
            ..Default::default()
        };
        let mut data = ParticleData {
            element_count: 1,
            items: vec![[0.0; 8]],
        };
        let mut began = false;
        manager.update_items(
            1.0,
            &mut data,
            &mut || began = true,
            &mut |_, _, _| None,
            &mut |_, _| panic!("apply should not run"),
        );
        assert!(began);
        assert_eq!(data.items[0][5], 2.5);
    }

    #[test]
    fn release_flag() {
        let mut manager = ColliderManager {
            held_ref: Some(3),
            ..Default::default()
        };
        let released = manager.release_collider(
            1,
            &mut |_| true,
            &mut |_| {},
            &mut || {},
        );
        assert!(released);
        assert_eq!(manager.held_ref, None);
    }
}
