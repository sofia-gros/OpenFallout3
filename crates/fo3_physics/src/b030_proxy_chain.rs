//! キャラクタプロキシの情報複写・対象除去・逆順通知と、拘束チェーン支援の
//! 相対姿勢適用・キー所有判定・配列の挿入削除・委譲呼出しの下書き。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// プロキシ情報の複写先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharacterProxyInfo {
    /// 接触位置。
    pub contact_position: Vec4,
    /// 速度。
    pub velocity: Vec4,
    /// キャラクタファントム識別値。
    pub phantom: u64,
    /// 動摩擦。
    pub dynamic_friction: f32,
    /// 静摩擦。
    pub static_friction: f32,
    /// 接触保持許容。
    pub keep_contact_tolerance: f32,
    /// 開始位置。
    pub start: Vec4,
    /// 上方向追加静摩擦。
    pub extra_up_static_friction: f32,
    /// 下方向追加静摩擦。
    pub extra_down_static_friction: f32,
    /// 保持距離。
    pub keep_distance: f32,
    /// 接触角感度。
    pub contact_angle_sensitivity: f32,
    /// ユーザー平面ビット。
    pub user_planes: u32,
    /// ソルバ用最大キャラクタ速度。
    pub max_character_speed: f32,
    /// キャラクタ強度。
    pub character_strength: f32,
    /// キャラクタ質量。
    pub character_mass: f32,
    /// 最大斜面（余弦から角度へ変換した値）。
    pub maximum_slope: f32,
    /// 貫通回復速度。
    pub penetration_recovery_speed: f32,
    /// 最大キャスト反復。
    pub max_cast_iterations: i32,
    /// 支持確認時のマニフォールド更新有無。
    pub refresh_manifold: bool,
}

/// プロキシ本体の写し。最大斜面は余弦値で保持する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharacterProxyState {
    /// 現在位置。
    pub position: Vec4,
    /// 速度。
    pub velocity: Vec4,
    /// ファントム識別値。
    pub phantom: u64,
    /// 動摩擦。
    pub dynamic_friction: f32,
    /// 静摩擦。
    pub static_friction: f32,
    /// 接触保持許容。
    pub keep_contact_tolerance: f32,
    /// 開始位置。
    pub start: Vec4,
    /// 上方向追加静摩擦。
    pub extra_up_static_friction: f32,
    /// 下方向追加静摩擦。
    pub extra_down_static_friction: f32,
    /// 保持距離。
    pub keep_distance: f32,
    /// 接触角感度。
    pub contact_angle_sensitivity: f32,
    /// ユーザー平面ビット。
    pub user_planes: u32,
    /// ソルバ用最大速度。
    pub max_character_speed: f32,
    /// 強度。
    pub character_strength: f32,
    /// 質量。
    pub character_mass: f32,
    /// 最大斜面の余弦。
    pub maximum_slope_cos: f32,
    /// 貫通回復速度。
    pub penetration_recovery_speed: f32,
    /// 最大キャスト反復。
    pub max_cast_iterations: i32,
    /// マニフォールド更新有無。
    pub refresh_manifold: bool,
}

/// プロキシ情報を複写する。位置と速度と開始位置はベクトル複写、その他は
/// 値複写で、最大斜面だけ余弦の逆余弦を取る順序を再現する。
pub fn copy_character_proxy_info(state: &CharacterProxyState, info: &mut CharacterProxyInfo) {
    info.contact_position = state.position;
    info.velocity = state.velocity;
    info.phantom = state.phantom;
    info.dynamic_friction = state.dynamic_friction;
    info.static_friction = state.static_friction;
    info.keep_contact_tolerance = state.keep_contact_tolerance;
    info.start = state.start;
    info.extra_up_static_friction = state.extra_up_static_friction;
    info.extra_down_static_friction = state.extra_down_static_friction;
    info.keep_distance = state.keep_distance;
    info.contact_angle_sensitivity = state.contact_angle_sensitivity;
    info.user_planes = state.user_planes;
    info.max_character_speed = state.max_character_speed;
    info.character_strength = state.character_strength;
    info.character_mass = state.character_mass;
    info.maximum_slope = state.maximum_slope_cos.acos();
    info.penetration_recovery_speed = state.penetration_recovery_speed;
    info.max_cast_iterations = state.max_cast_iterations;
    info.refresh_manifold = state.refresh_manifold;
}

/// 最良候補の探索。距離シームで各要素との距離を求め、初期最良値より
/// 小さいもののうち最小の要素番号を返す。要素が無ければ -1。
pub fn find_best_index<F: FnMut(usize) -> f32>(count: i32, initial_best: f32, mut dist: F) -> i32 {
    let mut best = initial_best;
    let mut idx = -1i32;
    if count <= 0 {
        return -1;
    }
    let mut i = 0i32;
    loop {
        let d = dist(i as usize);
        if d < best {
            best = d;
            idx = i;
        }
        i += 1;
        if i >= count {
            break;
        }
    }
    idx
}

/// 逆順通知のシーム。
pub trait ReverseNotify {
    /// 2 引数で通知する。
    fn notify(&mut self, first: u64, second: u64);
}

/// リスナ列を末尾から先頭へ逆順に通知する。
pub fn notify_reverse(listeners: &mut [&mut dyn ReverseNotify], first: u64, second: u64) {
    for l in listeners.iter_mut().rev() {
        l.notify(first, second);
    }
}

/// 代理オブジェクト呼出しのシーム。
pub trait ProxyCall {
    /// 引数付きで呼ばれる。
    fn call_v08(&mut self, arg: u64);
}

/// 代理列を末尾から逆順に呼ぶ。件数は事前に 1 減らした値から開始する
/// 原典の走査を、逆順イテレーションで再現する。
pub fn call_proxies_reverse(proxies: &mut [&mut dyn ProxyCall], arg: u64) {
    for p in proxies.iter_mut().rev() {
        p.call_v08(arg);
    }
}

/// 除去対象要素。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProxyElement {
    /// 形状種別（1 のときキー導出が有効）。
    pub shape_kind: u32,
    /// キー導出用オフセット。
    pub key_offset: usize,
    /// 要素の識別値。
    pub id: u64,
}

/// 対象除去の本体。要素列から対象キーが一致する要素を末尾要素で詰めて
/// 除去し、ID 列からも同じ対象を探して詰める。
pub struct ProxyRoster {
    /// 要素列。
    pub elements: Vec<ProxyElement>,
    /// ID 列。
    pub ids: Vec<u64>,
}

impl ProxyRoster {
    /// 対象を除去する。形状種別 1 の要素だけがキー一致の対象になる。
    pub fn remove_target(&mut self, target: u64) {
        let mut i = self.elements.len() as i32 - 1;
        while i >= 0 {
            let p = self.elements[i as usize];
            let key = if p.shape_kind == 1 { p.id } else { 0 };
            if key == target && target != 0 {
                let last = self.elements.len() - 1;
                self.elements[i as usize] = self.elements[last];
                self.elements.truncate(last);
                // ID 列から対象を探す。
                let n = self.ids.len();
                let mut idx: i32 = -1;
                for (j, &v) in self.ids.iter().enumerate() {
                    if v == target {
                        idx = j as i32;
                        break;
                    }
                }
                if idx < 0 {
                    idx = n as i32 - 1;
                    if idx >= 0 {
                        let last_id = self.ids.len() - 1;
                        self.ids[idx as usize] = self.ids[last_id];
                        self.ids.truncate(last_id);
                    }
                } else {
                    let last_id = self.ids.len() - 1;
                    self.ids[idx as usize] = self.ids[last_id];
                    self.ids.truncate(last_id);
                }
            }
            i -= 1;
        }
    }
}

/// 配列の挿入削除。新しい要素数を求め、容量不足なら成長シームを呼び、
/// 移動範囲を後方へずらし、挿入要素を配置して要素数を更新する。
pub fn insert_and_delete<T: Copy>(
    data: &mut Vec<T>,
    capacity: usize,
    index: usize,
    num_del: usize,
    elements: &[T],
    grow: &mut dyn FnMut(usize),
) {
    let count = data.len();
    let new_size = count + elements.len() - num_del;
    if new_size > capacity {
        grow(new_size);
    }
    // 移動: data[index+num_del..] を index+elements.len() へずらす。
    let mut moved: Vec<T> = data[index + num_del..].to_vec();
    data.truncate(index);
    data.extend(elements.iter().copied());
    data.append(&mut moved);
    debug_assert_eq!(data.len(), new_size);
}

/// 挿入削除への委譲ラッパ。削除数をそのまま渡し結果件数を返す。
pub fn insert_and_delete_wrapped<T: Copy>(
    data: &mut Vec<T>,
    capacity: usize,
    index: u32,
    num_del: u32,
    elements: &[T],
    grow: &mut dyn FnMut(usize),
) -> i32 {
    insert_and_delete(data, capacity, index as usize, num_del as usize, elements, grow);
    data.len() as i32
}

/// 削除専用ラッパ。挿入要素なし・挿入数 1 相当の引数並びで上位ラッパへ委譲する
/// 原典の呼出し形を、空挿入として再現する。
pub fn delete_wrapped<T: Copy>(
    data: &mut Vec<T>,
    capacity: usize,
    index: u32,
    num_del: u32,
    grow: &mut dyn FnMut(usize),
) -> i32 {
    insert_and_delete_wrapped(data, capacity, index, num_del, &[], grow)
}

/// フラグ付き呼出しのシーム。
pub trait FlagCall {
    /// 割当て元識別値とフラグ 0 で出力先を伴って呼ぶ。
    fn call_with_flag(&mut self, allocator: u64, flag: i32, out: u64);
}

/// 出力オブジェクトの後処理シーム。
pub trait OutFinalize {
    /// 後処理を行う。
    fn finalize(&mut self);
}

/// 割当て元を取得し、フラグ付き呼出しを行い、出力の後処理をする。
pub fn call_with_allocator(
    allocator_id: u64,
    call: &mut dyn FlagCall,
    out_id: u64,
    out: &mut dyn OutFinalize,
) {
    call.call_with_flag(allocator_id, 0, out_id);
    out.finalize();
}

/// 配列バッファの挿入用プール。空きが無ければ成長し、末尾へ追加する
/// 挿入手順の中核。
pub struct IntArrayPool {
    /// 値列。
    pub values: Vec<Option<i32>>,
    /// 論理サイズ。
    pub size: usize,
    /// 容量フラグ（下位 14 ビットが容量）。
    pub flags: u32,
}

impl IntArrayPool {
    /// 値を挿入する。空きスロットがあればそこへ、無ければ成長シーム後に
    /// 末尾へ追加する。
    pub fn insert_value(&mut self, value: i32, grow: &mut dyn FnMut(&mut IntArrayPool)) -> bool {
        for i in 0..self.size {
            if self.values[i].is_none() {
                if (i as i32) >= 0 {
                    self.values[i] = Some(value);
                    return true;
                }
                break;
            }
        }
        if self.size == (self.flags & 0x3fff) as usize {
            grow(self);
        }
        if self.values.len() <= self.size {
            self.values.push(Some(value));
        } else {
            self.values[self.size] = Some(value);
        }
        self.size += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_index_search() {
        let ds = [3.0f32, 1.0, 2.0];
        assert_eq!(find_best_index(3, 1.0e30, |i| ds[i]), 1);
        assert_eq!(find_best_index(0, 1.0e30, |_| 0.0), -1);
    }

    #[test]
    fn insert_and_delete_moves() {
        let mut v = vec![1, 2, 3, 4];
        insert_and_delete(&mut v, 16, 1, 1, &[9, 8], &mut |_| {});
        assert_eq!(v, vec![1, 9, 8, 3, 4]);
    }

    #[test]
    fn roster_remove() {
        let mut r = ProxyRoster {
            elements: vec![
                ProxyElement { shape_kind: 1, key_offset: 0, id: 7 },
                ProxyElement { shape_kind: 1, key_offset: 0, id: 8 },
            ],
            ids: vec![7, 8],
        };
        r.remove_target(7);
        assert_eq!(r.elements.len(), 1);
        assert_eq!(r.elements[0].id, 8);
        assert_eq!(r.ids, vec![8]);
    }

    #[test]
    fn slope_uses_acos() {
        let s = CharacterProxyState { maximum_slope_cos: 1.0, ..Default::default() };
        let mut info = CharacterProxyInfo::default();
        copy_character_proxy_info(&s, &mut info);
        assert_eq!(info.maximum_slope, 0.0);
    }
}
