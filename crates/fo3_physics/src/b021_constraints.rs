//! B021 ドラフト: リミテッドヒンジ制約データと制約インスタンス。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 部分オブジェクトへの転送（台帳 G262:2）。
/// 自身 +0xcc の部分オブジェクトと引数、末尾フラグ 1 を呼び先へ渡す。
pub fn forward_to_subobject(
    call: fn(i32, usize, i32) -> usize,
    self_token: usize,
    arg: i32,
) -> usize {
    call(arg, self_token + 0xcc, 1)
}

/// アトムキャッシュのシーム（台帳 G262:3）。
pub struct AtomCacheSeams {
    /// 新規生成
    pub create: fn(i32) -> usize,
    /// 既存への再束縛
    pub rebind: fn(usize, i32) -> usize,
    /// 登録
    pub register: fn(usize, usize, i32),
    /// 破棄
    pub destroy: fn(usize),
}

/// アトムキャッシュ（台帳 G262:3）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AtomCache {
    /// 現在のアトムトークン（0 は空）
    pub current: usize,
    /// 現在のキー
    pub key: i32,
}

/// アトムの差し替え（台帳 G262:3）。
/// 保持中なら、キーが一致すれば再束縛し、違えば生成→登録→破棄の
/// 順で差し替える。空なら生成してキーを記録する。
pub fn replace_atom(cache: &mut AtomCache, seams: &AtomCacheSeams, a: i32, b: i32) {
    if cache.current != 0 {
        if b == cache.key {
            cache.current = (seams.rebind)(cache.current, a);
        } else {
            let r = (seams.create)(a);
            (seams.register)(r, cache.current, b);
            (seams.destroy)(cache.current);
            cache.current = r;
        }
    } else {
        let r = (seams.create)(a);
        cache.key = a;
        cache.current = r;
    }
}

/// アトム件数の書き出し（台帳 G262:4）。
/// [1] へ 8、[0] へ 80 の順に書く。
pub fn write_atom_counts(out: &mut [i32; 2]) {
    out[1] = 8;
    out[0] = 80;
}

/// 直交性ビューのシーム（台帳 G262:5）。
pub trait OrthonormalView {
    /// 許容誤差つき直交性判定。
    fn is_orthonormal(&self, tolerance: f32) -> bool;
}

/// ヒンジ姿勢の妥当性（台帳 G262:5）。
/// 両端の直交性と、任意の第3要素の妥当性を短絡順に判定する。
pub fn hinge_pose_is_valid(
    point_a: &dyn OrthonormalView,
    point_b: &dyn OrthonormalView,
    has_c: bool,
    c_valid: bool,
) -> bool {
    point_a.is_orthonormal(1e-3) && point_b.is_orthonormal(1e-3) && (!has_c || c_valid)
}

/// 連鎖ノード B（台帳 G262:7）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct ChainNodeB {
    /// オフセット 0x1c の 4 実数（存在しない場合は None）
    pub floats_at_0x1c: Option<[f32; 4]>,
}

/// 連鎖ノード A（台帳 G262:7）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct ChainNodeA {
    /// オフセット 0x28 の子ノード
    pub child_at_0x28: Option<ChainNodeB>,
}

/// 有効フラグの設定（台帳 G262:7）。
/// 自身 +0xa2 へ値を、+0xb6 へ反転を書き、対象連鎖が実在すれば
/// その先の 4 実数を 0 で初期化する。
pub fn set_enabled_flag(self_bytes: &mut [u8], target: Option<&mut ChainNodeA>, value: bool) {
    self_bytes[0xa2] = value as u8;
    self_bytes[0xb6] = !value as u8;
    if let Some(a) = target {
        if let Some(b) = &mut a.child_at_0x28 {
            if let Some(f) = &mut b.floats_at_0x1c {
                f[0] = 0.0;
                f[1] = 0.0;
                f[2] = 0.0;
                f[3] = 0.0;
            }
        }
    }
}

/// 文字列のメモリ解放シーム（台帳 G279:6）。
pub type FreeMemory = fn(usize);

/// 水フォームの文字列（台帳 G279:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WaterString {
    /// 文字列トークン（0 は空）
    pub text: usize,
    /// 長さ
    pub len: u16,
    /// 最大長
    pub max_len: u16,
}

impl WaterString {
    /// 文字列の設定（台帳 G279:6 の Set 相当）。
    /// 旧文字列があれば解放し、ポインタ・最大長・長さの順に 0 へ戻す。
    /// 本行の呼び出しは引数 (0, 0) のため代入は行われない。
    pub fn set_empty(&mut self, free: FreeMemory) {
        if self.text != 0 {
            free(self.text);
        }
        self.text = 0;
        self.max_len = 0;
        self.len = 0;
    }
}

/// 水シェーダ設定のシーム（台帳 G279:6）。
pub trait WaterSettings {
    /// 設定を初期状態へ戻す。
    fn reset(&mut self);
}

/// 水フォーム（台帳 G279:6）。
pub struct WaterForm<'a> {
    /// 不透明度
    pub opacity: u8,
    /// フラグ
    pub flags: u8,
    /// 素材 id 文字列
    pub material_id: WaterString,
    /// 水音トークン
    pub water_sound: usize,
    /// シェーダ設定
    pub settings: &'a mut dyn WaterSettings,
    /// 関連水フォーム 3 件
    pub water_forms: [usize; 3],
}

/// 水フォームの初期化（台帳 G279:6）。
/// 不透明度 0x4b、フラグ 0、水音なし、素材 id の空設定、設定の
/// リセット、関連フォーム 3 件の消去の順に行う。
pub fn reset_water_form(form: &mut WaterForm, free: FreeMemory) {
    form.opacity = 0x4b;
    form.flags = 0;
    form.water_sound = 0;
    form.material_id.set_empty(free);
    form.settings.reset();
    for slot in form.water_forms.iter_mut() {
        *slot = 0;
    }
}

/// 参照スロットの所有者（台帳 G279:8）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceSlots {
    /// オフセット 0x14 から並ぶ 2 つのスロット（0 は空）
    pub slots: [usize; 2],
}

/// スロットからの参照除去（台帳 G279:8）。
/// 2 つのスロットを順に見て、対象トークンと一致すれば
/// 参照解放シームを呼び、スロットを 0 へ戻す。
pub fn remove_reference_from_slots(
    owner: &mut ReferenceSlots,
    target: usize,
    remove_reference: fn(usize),
) {
    for i in 0..2 {
        let p = owner.slots[i];
        if p != 0 && p == target {
            remove_reference(p);
            owner.slots[i] = 0;
        }
    }
}

/// リンク持ちオブジェクト（台帳 G279:9）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LinkedObject {
    /// オフセット 0x08 のリンク（0 は無効）
    pub link_at_0x08: usize,
    /// 自身のトークン
    pub token: usize,
}

/// リンク経由の登録（台帳 G279:9）。
/// リンクが有効なときだけ、引数 +0x08 の値と自身と 1 を呼び先へ渡す。
pub fn register_via_link(
    object: &LinkedObject,
    call: fn(usize, usize, i32),
    arg_at_0x08: usize,
) {
    if object.link_at_0x08 != 0 {
        call(arg_at_0x08, object.token, 1);
    }
}

/// メモリ読み出しシーム（台帳 G279:10）。アドレスから値を読む。
pub type ReadMemory = fn(usize) -> usize;
/// 参照保持シーム（台帳 G279:10）。
pub type RetainReference = fn(usize);

/// アクタエントリの補完（台帳 G279:10）。
/// 空きスロットについて、もう一方との xor で相手を求め、
/// 相手 +0x08 の制約、制約 +0x24 の参照先をたどって埋め、
/// 参照保持シームを呼ぶ。
pub fn complete_actor_entries(
    entries: &mut [usize; 8],
    read: ReadMemory,
    retain: RetainReference,
) {
    for i in 0..2 {
        if entries[i] == 0 {
            let other = entries[1] ^ entries[0] ^ entries[i];
            if other != 0 {
                let constraint = read(other + 0x08);
                if constraint != 0 {
                    let referenced = read(constraint + 0x24);
                    entries[i] = referenced;
                    retain(referenced);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atom_counts() {
        let mut out = [0; 2];
        write_atom_counts(&mut out);
        assert_eq!(out, [80, 8]);
    }

    #[test]
    fn replace_atom_paths() {
        let seams = AtomCacheSeams {
            create: |a| (a * 10) as usize,
            rebind: |cur, _a| cur + 1,
            register: |_n, _o, _b| {},
            destroy: |_o| {},
        };
        let mut cache = AtomCache::default();
        replace_atom(&mut cache, &seams, 3, 7);
        assert_eq!(cache.current, 30);
        assert_eq!(cache.key, 3);
        // キー一致 (b == key ではない: key は a=3)。b=3 で再束縛経路
        replace_atom(&mut cache, &seams, 5, 3);
        assert_eq!(cache.current, 31);
    }

    #[test]
    fn enabled_flag_writes() {
        let mut bytes = [0u8; 0xc0];
        let mut target = ChainNodeA {
            child_at_0x28: Some(ChainNodeB { floats_at_0x1c: Some([1.0, 2.0, 3.0, 4.0]) }),
        };
        set_enabled_flag(&mut bytes, Some(&mut target), true);
        assert_eq!(bytes[0xa2], 1);
        assert_eq!(bytes[0xb6], 0);
        assert_eq!(
            target.child_at_0x28.unwrap().floats_at_0x1c.unwrap(),
            [0.0; 4]
        );
    }

    #[test]
    fn slots_removal() {
        let mut owner = ReferenceSlots { slots: [10, 20] };
        remove_reference_from_slots(&mut owner, 20, |_t| {});
        assert_eq!(owner.slots, [10, 0]);
    }

    #[test]
    fn actor_entry_completion() {
        let mut entries = [0usize, 40, 0, 0, 0, 0, 0, 0];
        // other = 40 ^ 0 ^ 0 = 40; read(40+8)=100; read(100+0x24)=777
        let read = |addr: usize| -> usize {
            match addr {
                48 => 100,
                136 => 777,
                _ => 0,
            }
        };
        complete_actor_entries(&mut entries, read, |_t| {});
        assert_eq!(entries[0], 777);
        assert_eq!(entries[1], 40);
    }
}
