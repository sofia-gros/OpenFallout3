//! 第五群: 等価比較、通知、所有者チェーン照会、粒子色補間。
//! 未同定の呼び先は全て seam として受け取る。値は発明しない。

/// リスト所有者 (0x00ab6f80)。
#[derive(Clone, Debug, Default)]
pub struct ListOwner {
    pub field_b8: u16,
    pub field_ba: u16,
    pub field_c4: i32,
    pub field_bc: u16,
    /// 連結リストの要素列 (走査順)。
    pub list: Vec<i32>,
    /// 子の識別子列 (0 は無し)。
    pub children: Vec<u32>,
}

/// 0x00ab6f80: 基底比較 seam が真でなければ false。スカラ 4 件
/// (0xb8, 0xba, 0xc4, 0xbc の順) が全て一致しなければ false。両リストを
/// 並行に辿り要素が 1 つでも違えば false。子の件数が違えば false。
/// 子は組ごとに有無が食い違えば false、両方あれば等価 seam で比べる。
/// 最後にリストの残りがどちらか一方でもあれば false、なければ true。
pub fn owners_equal(
    this: &ListOwner,
    other: &ListOwner,
    self_id: u32,
    other_id: u32,
    base_equal: &mut dyn FnMut(u32) -> bool,
    child_equal: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    if !base_equal(other_id) {
        let _ = self_id;
        return false;
    }
    if this.field_b8 != other.field_b8
        || this.field_ba != other.field_ba
        || this.field_c4 != other.field_c4
        || this.field_bc != other.field_bc
    {
        return false;
    }
    let mut ia = 0usize;
    let mut ib = 0usize;
    while ia < this.list.len() && ib < other.list.len() {
        let a = this.list[ia];
        ia += 1;
        let b = other.list[ib];
        ib += 1;
        if a != b {
            return false;
        }
    }
    if this.children.len() != other.children.len() {
        return false;
    }
    for i in 0..this.children.len() {
        let p1 = this.children[i];
        let p6 = other.children[i];
        if (p1 != 0 && p6 == 0) || (p1 == 0 && p6 != 0) {
            return false;
        }
        if p1 != 0 && !child_equal(p1, p6) {
            return false;
        }
    }
    if ia < this.list.len() || ib < other.list.len() {
        return false;
    }
    true
}

/// 通知先オブジェクト (0x00aae010 の引数)。
#[derive(Clone, Copy, Debug, Default)]
pub struct NotifyArg {
    /// 現在の対象識別子 (フィールド 0xc0)。
    pub thing: u32,
}

/// 通知所有者 (0x00aae010)。
#[derive(Clone, Debug, Default)]
pub struct NotifyOwner {
    pub flag: u16,
    /// 子要素の識別子列 (0 は無し)。
    pub children: Vec<u32>,
    /// 件数 (フィールド 0xa 相当)。
    pub child_count: u16,
    /// 入口オブジェクトの識別子。
    pub entry_object: u32,
}

/// 0x00aae010: フラグが 0 なら何もしない。引数の対象を入口オブジェクト
/// へ差し替え、入口があれば活性化 seam を呼ぶ。子を件数分だけ順に見て
/// あるものへ更新 seam (引数) を呼ぶ。最後に引数の対象を元へ戻す。
pub fn notify_owner(
    owner: &NotifyOwner,
    arg: &mut NotifyArg,
    activate: &mut dyn FnMut(u32),
    update: &mut dyn FnMut(u32, &mut NotifyArg),
) {
    if owner.flag != 0 {
        let saved = arg.thing;
        arg.thing = owner.entry_object;
        if owner.entry_object != 0 {
            activate(owner.entry_object);
        }
        for idx in 0..owner.child_count as usize {
            let elem = owner.children[idx];
            if elem != 0 {
                update(elem, arg);
            }
        }
        arg.thing = saved;
    }
}

/// 照会チェーン (0x00aa2040 / 0x00aa1fe0 共通の形)。
#[derive(Clone, Debug, Default)]
pub struct QueryChain {
    /// 所有者の対象識別子。
    pub owner_object: u32,
    /// グループ対象の識別子列 (走査順)。
    pub groups: Vec<u32>,
    /// フィールド 0xd8。0 の間はグループ走査をしない。
    pub field_d8: i32,
}

fn query_chain(
    chain: &QueryChain,
    arg: i32,
    query: &mut dyn FnMut(u32, i32) -> i32,
) -> i32 {
    let mut res = query(chain.owner_object, arg);
    if res != 1 && chain.field_d8 == 0 {
        // 原典はこの条件でグループ走査へ入らない。
    } else if res != 1 {
        let mut i = 0usize;
        while res != 1 && i < chain.groups.len() {
            let group = chain.groups[i];
            i += 1;
            let r2 = query(group, arg);
            if r2 != 0 {
                res = r2;
            }
        }
    }
    res
}

/// 0x00aa2040: 照会スロット A で所有者を調べ、1 でなければ
/// フィールド 0xd8 が非 0 の場合にグループを順に調べる。グループの
/// 結果が非 0 のときだけ結果を上書きし、1 になったら止まる。
pub fn query_chain_a(chain: &QueryChain, arg: i32, query: &mut dyn FnMut(u32, i32) -> i32) -> i32 {
    query_chain(chain, arg, query)
}

/// 0x00aa1fe0: 照会スロット B 版。中身はスロット A 版と同形。
pub fn query_chain_b(chain: &QueryChain, arg: i32, query: &mut dyn FnMut(u32, i32) -> i32) -> i32 {
    query_chain(chain, arg, query)
}

/// 色 (0x00ab6250)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// 粒子情報 (年齢比の元になる 2 値)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ParticleInfo {
    pub x_value: f32,
    pub y_value: f32,
}

/// 単純色修飾子 (0x00ab6250)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ColorModifier {
    pub color1: Color,
    pub color2: Color,
    pub color3: Color,
    pub fade_in_percent: f32,
    pub fade_out_percent: f32,
    pub color1_end: f32,
    pub color2_start: f32,
    pub color2_end: f32,
    pub color3_start: f32,
}

/// 0x00ab6250: 色配列が無ければ (空なら) 何もしない。各粒子について
/// 年齢比 = x / y を求め、区間に応じて色 1→2、色 2→3 の線形補間か
/// 区間色そのものを書き、アルファはフェードアウト区間では色 2→3、
/// フェードイン区間では色 1→2 の補間、それ以外は色 2 のアルファを
/// 書く。区間の幅が 0 の場合はその補間分岐へ入らない。
pub fn apply_color_modifier(m: &ColorModifier, colors: &mut [Color], infos: &[ParticleInfo]) {
    if colors.is_empty() {
        return;
    }
    let range4 = m.color2_start - m.color1_end;
    let range_val = m.color3_start - m.color2_end;
    for i in 0..infos.len() {
        let age = infos[i].x_value / infos[i].y_value;
        if range4 != 0.0 && age < m.color2_start {
            if age < m.color1_end {
                colors[i].r = m.color1.r;
                colors[i].g = m.color1.g;
                colors[i].b = m.color1.b;
            } else {
                let lerp = (age - m.color1_end) / range4;
                colors[i].r = m.color1.r + (m.color2.r - m.color1.r) * lerp;
                colors[i].g = m.color1.g + (m.color2.g - m.color1.g) * lerp;
                colors[i].b = m.color1.b + (m.color2.b - m.color1.b) * lerp;
            }
        } else if range_val != 0.0 && age > m.color2_end {
            if age > m.color3_start {
                colors[i].r = m.color3.r;
                colors[i].g = m.color3.g;
                colors[i].b = m.color3.b;
            } else {
                let lerp = (age - m.color2_end) / range_val;
                colors[i].r = m.color2.r + (m.color3.r - m.color2.r) * lerp;
                colors[i].g = m.color2.g + (m.color3.g - m.color2.g) * lerp;
                colors[i].b = m.color2.b + (m.color3.b - m.color2.b) * lerp;
            }
        } else {
            colors[i].r = m.color2.r;
            colors[i].g = m.color2.g;
            colors[i].b = m.color2.b;
        }
        if m.fade_out_percent != 0.0 && age > m.fade_out_percent {
            let lerp = (age - m.fade_out_percent) / (1.0 - m.fade_out_percent);
            colors[i].a = m.color2.a + (m.color3.a - m.color2.a) * lerp;
        } else if m.fade_in_percent != 0.0 && age < m.fade_in_percent {
            let lerp = age / m.fade_in_percent;
            colors[i].a = m.color1.a + (m.color2.a - m.color1.a) * lerp;
        } else {
            colors[i].a = m.color2.a;
        }
    }
}
