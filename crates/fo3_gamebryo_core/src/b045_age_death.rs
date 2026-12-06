//! 年齢・死亡修飾子とスポーン修飾子、文字列配列への項目追加。
//!
//! 根拠: 台帳要素トレース（年齢死亡修飾子ファイルの各行）。

/// 粒子 1 個の年齢情報。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticleAgeInfo {
    /// 現在の年齢。
    pub age: f32,
    /// 寿命。
    pub lifespan: f32,
    /// 最終更新時刻。
    pub last_update: f32,
}

/// 年齢更新の対象となる粒子集合（モデル）。
#[derive(Clone, Debug, Default)]
pub struct AgeParticleSystem {
    /// 粒子情報（末尾が最新）。
    pub info: Vec<ParticleAgeInfo>,
    /// 記録されたスポーン呼び出し (時刻, 子の時刻, 索引)。
    pub spawn_calls: Vec<(f32, f32, u16)>,
    /// 記録された個数設定呼び出し（新しい個数 = 索引）。
    pub count_calls: Vec<u16>,
}

impl AgeParticleSystem {
    /// 個数を設定する呼び出しを記録する（実集合の切り詰めは呼び出し側シーム）。
    pub fn set_particle_count(&mut self, index: u16) {
        self.count_calls.push(index);
    }
}

/// 年齢を更新する: 末尾から逆順に走査し、新年齢 = 時刻 − 最終更新 + 年齢。
/// スポーン有り経路では寿命超過時に子スポーン（子の時刻 = 寿命 + 時刻 − 新年齢）
/// を呼んでから個数を索引へ設定し、無い経路では個数設定だけを行う。
/// どちらの経路でも走査変数を 1 減らす（トレースの二重定義をそのまま写す）。
pub fn update_ages(
    time: f32,
    particles: &mut AgeParticleSystem,
    spawn_on_death: bool,
    has_spawn: bool,
) {
    if spawn_on_death && has_spawn {
        let mut info = particles.info.len() as u16;
        while info > 0 {
            let index = info - 1;
            let age = &mut particles.info[index as usize];
            let r = time - age.last_update + age.age;
            age.age = r;
            if age.lifespan < r {
                let child_time = age.lifespan + time - r;
                particles.spawn_calls.push((time, child_time, index));
                particles.set_particle_count(index);
            }
            info -= 1;
        }
    } else {
        let mut info = particles.info.len() as u16;
        while info > 0 {
            let index = info - 1;
            let age = &mut particles.info[index as usize];
            let r = time - age.last_update + age.age;
            age.age = r;
            if r > age.lifespan {
                particles.set_particle_count(index);
            }
            info -= 1;
        }
    }
}

/// 年齢死亡修飾子のモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgeDeathModifier {
    /// 「死亡時にスポーン」文字列を持つか。
    pub has_string: bool,
    /// スポーン修飾子への参照トークン（任意）。
    pub spawn_modifier: Option<u32>,
    /// リンク済みスポーン修飾子トークン（任意）。
    pub linked_spawn: Option<u32>,
}

impl AgeDeathModifier {
    /// オブジェクト連結（シーム: 読込済みスポーン修飾子トークンを受け取る）。
    pub fn link_object(&mut self, loaded_spawn: Option<u32>) {
        self.linked_spawn = loaded_spawn;
    }

    /// 二進読込: 基底読込（シーム）の後、1 バイトの旗を読み文字列有無にする。
    pub fn load_binary(&mut self, flag_byte: u8) {
        self.has_string = flag_byte != 0;
    }

    /// 複製の生成（0x20 バイト確保・基底構築はシーム）。
    /// 成功時は文字列有無 = false、スポーン修飾子 = なし で作り、
    /// その後に基底メンバ複製（シーム）と文字列有無のコピーを行う順序を
    /// イベント列として返す。
    pub fn create_clone(&self, alloc_ok: bool) -> (Option<Self>, Vec<&'static str>) {
        if !alloc_ok {
            return (None, vec!["copy_member_data"]);
        }
        let mut clone = AgeDeathModifier { has_string: false, spawn_modifier: None, linked_spawn: None };
        let mut events = vec!["construct_base", "set_vtable", "clear_has_string", "clear_spawn", "copy_member_data"];
        clone.has_string = self.has_string;
        events.push("copy_has_string");
        (Some(clone), events)
    }

    /// 複製処理: 基底処理（シーム）の後、複製表引き（シーム結果）で
    /// 自分のスポーン修飾子を相手先へ移す。見つかれば相手の値を、
    /// 見つからなければ元の値を入れる。
    pub fn process_clone_spawn(
        &self,
        dest: &mut AgeDeathModifier,
        clone_of_self: Option<u32>,
        clone_of_spawn: Option<u32>,
    ) {
        let _ = clone_of_self;
        if self.spawn_modifier.is_some() {
            dest.spawn_modifier = clone_of_spawn.or(self.spawn_modifier);
        }
    }

    /// 保存: 基底保存（シーム）の後、文字列有無を書き、リンク書出（シーム）する。
    /// 書出順序をイベント列として返す。
    pub fn save_order(&self) -> Vec<&'static str> {
        vec!["save_base", "write_spawn_flag", "write_spawn_link"]
    }

    /// 破棄: 後始末（シーム）の後、旗の bit0 が立っていれば解放する。
    /// 解放したかを返す。
    pub fn destroy(&self, flag: u32, events: &mut Vec<&'static str>) -> bool {
        events.push("cleanup");
        if flag & 1 != 0 {
            events.push("delete_0x20");
            return true;
        }
        false
    }
}

/// 文字列配列（容量・成長量つきモデル）。
#[derive(Clone, Debug, Default)]
pub struct StringArray {
    /// 要素。
    pub items: Vec<String>,
    /// 成長量。
    pub grow: usize,
}

impl StringArray {
    /// 末尾へ追加する: 容量が足りなければ 成長量 + 現在位置 まで広げてから置く。
    pub fn push_grow(&mut self, capacity: &mut usize, value: String) {
        let index = self.items.len();
        if index >= *capacity {
            *capacity = self.grow + index;
        }
        self.items.push(value);
    }
}

/// 表示文字列を 3 件追加する順序（基底追加シームの後）:
/// 型名文字列、"Spawn on Death"（文字列有無つき）、
/// "Spawn Modifier"（スポーン修飾子名、無ければ代替名トークン）。
pub fn age_death_viewer_entries(
    type_name: String,
    has_string: bool,
    spawn_name: Option<String>,
    fallback_name: &str,
) -> Vec<String> {
    let modifier_name = spawn_name.unwrap_or_else(|| fallback_name.to_string());
    vec![
        type_name,
        format!("Spawn on Death: {}", has_string),
        format!("Spawn Modifier: {}", modifier_name),
    ]
}

/// スポーン値を 0..=1 に丸める（下限未満は 0、上限超は 1）。
/// トレースは下限比較で 0 を、上限比較で 1 を代入する形。
pub fn clamp_spawn_value(value: f32) -> f32 {
    let mut v = value;
    if v < 0.0 {
        v = 0.0;
    }
    if v > 1.0 {
        v = 1.0;
    }
    v
}

/// 型情報トークンを返す（定数トークンのモデル）。
pub fn age_death_rtti_token() -> u32 {
    0x0120_2798
}

/// スポーン修飾子の生成（0x40 バイト確保・構築はシーム）。
/// 確保できなければ なし を返し、生成後に初期化（シーム）する順序は
/// 呼び出し側イベントで表す。引数つき版は確保元が異なるだけで流れは同じ。
pub fn create_spawn_modifier(alloc_ok: bool) -> Option<u32> {
    if alloc_ok {
        Some(0x40)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system() -> AgeParticleSystem {
        AgeParticleSystem {
            info: vec![
                ParticleAgeInfo { age: 1.0, lifespan: 10.0, last_update: 0.0 },
                ParticleAgeInfo { age: 9.0, lifespan: 10.0, last_update: 0.0 },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn update_without_spawn_sets_count_on_death() {
        let mut s = system();
        update_ages(2.0, &mut s, false, false);
        // 新年齢: 2-0+1=3（生存）、2-0+9=11（寿命 10 超過→個数設定は索引 1）。
        assert_eq!(s.info[0].age, 3.0);
        assert_eq!(s.info[1].age, 11.0);
        assert_eq!(s.count_calls, vec![1]);
        assert!(s.spawn_calls.is_empty());
    }

    #[test]
    fn update_with_spawn_calls_child_first() {
        let mut s = system();
        update_ages(2.0, &mut s, true, true);
        // 子の時刻 = 寿命 10 + 時刻 2 − 新年齢 11 = 1。
        assert_eq!(s.spawn_calls, vec![(2.0, 1.0, 1)]);
        assert_eq!(s.count_calls, vec![1]);
    }

    #[test]
    fn clamp_spawn() {
        assert_eq!(clamp_spawn_value(-0.5), 0.0);
        assert_eq!(clamp_spawn_value(0.5), 0.5);
        assert_eq!(clamp_spawn_value(1.5), 1.0);
    }

    #[test]
    fn load_flag_and_clone() {
        let mut m = AgeDeathModifier::default();
        m.load_binary(3);
        assert!(m.has_string);
        m.load_binary(0);
        assert!(!m.has_string);
        let src = AgeDeathModifier { has_string: true, spawn_modifier: Some(9), linked_spawn: None };
        let (clone, events) = src.create_clone(true);
        assert!(clone.unwrap().has_string);
        assert_eq!(events.last().copied(), Some("copy_has_string"));
        let (none, _) = src.create_clone(false);
        assert!(none.is_none());
    }

    #[test]
    fn string_array_grows() {
        let mut a = StringArray { items: vec![], grow: 4 };
        let mut cap = 0usize;
        a.push_grow(&mut cap, "x".to_string());
        assert_eq!(cap, 4);
        assert_eq!(a.items, vec!["x".to_string()]);
    }

    #[test]
    fn destroy_respects_flag() {
        let m = AgeDeathModifier::default();
        let mut ev = vec![];
        assert!(m.destroy(1, &mut ev));
        assert!(!m.destroy(0, &mut ev));
        assert_eq!(age_death_rtti_token(), 0x0120_2798);
        assert_eq!(create_spawn_modifier(true), Some(0x40));
        assert_eq!(create_spawn_modifier(false), None);
    }
}
