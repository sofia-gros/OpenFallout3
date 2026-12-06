//! 第七群: 一括読み込み、付着判定、ビューア文字列の構築。
//! 未同定の呼び先は全て seam として受け取る。値は発明しない。

/// 一括読み込みの要素 (0x00ab0bc0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchLocal {
    pub index: u16,
    pub flags: u8,
    pub extra: u8,
}

impl Default for BatchLocal {
    /// 構築時: index は 0、flags は 255。
    fn default() -> Self {
        BatchLocal { index: 0, flags: 255, extra: 0 }
    }
}

/// 一括読み込みの受け側配列。
#[derive(Clone, Debug, Default)]
pub struct BatchMember {
    pub capacity: u32,
    pub size: u32,
    pub grow: u32,
    pub items: Vec<BatchLocal>,
}

/// 0x00ab0bc0: 基底読み取り seam を呼び、引数の対象から取得 seam
/// (件数先, 幅 4, ストライド変数 4, 1) で件数を得て、戻り分を対象の
/// 使用量へ加える。件数があれば受け側の予約 seam を呼び、件数分だけ
/// 要素を読み取り seam で作って末尾位置へ挿入 seam で入れる。挿入位置が
/// 容量以上なら、その前に拡張 seam (grow + 位置) を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn load_batch(
    target_used: &mut u32,
    member: &mut BatchMember,
    base_load: &mut dyn FnMut(),
    acquire: &mut dyn FnMut(&mut u32, u32, &mut u32, u32) -> i32,
    reserve: &mut dyn FnMut(&mut BatchMember, u32),
    grow_to: &mut dyn FnMut(&mut BatchMember, u32),
    read_local: &mut dyn FnMut(&mut BatchLocal),
    insert: &mut dyn FnMut(&mut BatchMember, u32, BatchLocal),
) {
    base_load();
    let mut count: u32 = 0;
    let mut stride: u32 = 4;
    let result = acquire(&mut count, 4, &mut stride, 1);
    *target_used = target_used.wrapping_add(result as u32);
    if count != 0 {
        reserve(member, count);
        let mut local = BatchLocal::default();
        for _ in 0..count {
            read_local(&mut local);
            let index = member.size;
            if index >= member.capacity {
                grow_to(member, member.grow + index);
            }
            insert(member, index, local);
        }
    }
}

/// 付着先ホスト (0x00aad410)。
#[derive(Clone, Copy, Debug, Default)]
pub struct AttachHost {
    pub fade_index: i32,
    pub has_extra: bool,
    /// 制御オブジェクトがあるか。
    pub ctrl_present: bool,
    /// 制御オブジェクトが空か (制御がある場合のみ意味を持つ)。
    pub ctrl_empty: bool,
}

/// 0x00aad410: フェード指標が 2 でも 1 でもない場合に振り分ける。
/// 対象フラグ 0x1000 があれば、0x100000 が無いときだけ付着する。
/// 無ければ、制御が無い・空・指標 3 のいずれかなら、フラグ 0x800 か
/// 追加物無しのときに付着し、そうでなければ代替 seam を呼ぶ。
/// 次の分岐 (フラグ 0x800、または制御無し・空かつ追加物無し) でも
/// 付着する。どれでもなければ制御の状態を控え、判定 seam が真なら
/// 付着し、状態復元 seam を呼ぶ。指標が 1 なら無条件に付着し、
/// 指標 2 なら何もしない。
#[allow(clippy::too_many_arguments)]
pub fn attach_decide(
    host: &AttachHost,
    object: u32,
    object_flags: u32,
    attach: &mut dyn FnMut(u32),
    fallback: &mut dyn FnMut(u32),
    ctrl_state: &mut dyn FnMut() -> i32,
    ctrl_test: &mut dyn FnMut(u32) -> bool,
    ctrl_restore: &mut dyn FnMut(i32),
) {
    if host.fade_index != 2 && host.fade_index != 1 {
        if object_flags & 0x1000 != 0 {
            if object_flags & 0x100000 == 0 {
                attach(object);
            }
        } else if !host.ctrl_present || host.ctrl_empty || host.fade_index == 3 {
            if object_flags & 0x800 != 0 || !host.has_extra {
                attach(object);
            } else {
                fallback(object);
            }
        } else if object_flags & 0x800 != 0
            || ((!host.ctrl_present || host.ctrl_empty) && !host.has_extra)
        {
            attach(object);
        } else {
            let state = ctrl_state();
            if ctrl_test(object) {
                attach(object);
            }
            ctrl_restore(state);
        }
    } else if host.fade_index == 1 {
        attach(object);
    }
}

/// 文字列テーブル (0x00ab8b90)。
#[derive(Clone, Debug, Default)]
pub struct ViewerStrings {
    /// 文字列識別子のバッファ (0 は無し)。
    pub buffer: Vec<u32>,
    pub capacity: u16,
    pub first_free: u16,
    pub count: u16,
    pub grow_by: u16,
}

impl ViewerStrings {
    fn set_at(&mut self, index: u16, value: u32) {
        if index >= self.first_free {
            self.first_free = index + 1;
            if value != 0 {
                self.count += 1;
            }
        } else if value != 0 {
            if self.buffer[index as usize] == 0 {
                self.count += 1;
            }
        } else if self.buffer[index as usize] != 0 {
            self.count -= 1;
        }
        if (index as usize) >= self.buffer.len() {
            self.buffer.resize(index as usize + 1, 0);
        }
        self.buffer[index as usize] = value;
    }

    /// 追加: 空き位置が容量以上なら拡張 seam を呼び、設定処理で置く。
    pub fn add(&mut self, value: u32, grow: &mut dyn FnMut(&mut ViewerStrings, u16)) {
        let index = self.first_free;
        if index >= self.capacity {
            grow(self, index + self.grow_by);
        }
        self.set_at(index, value);
    }

    /// 行内追加: 追加と同じ拡張検査の後、同じ設定処理を直接行う。
    pub fn add_inline(&mut self, value: u32, grow: &mut dyn FnMut(&mut ViewerStrings, u16)) {
        let index = self.first_free;
        if index >= self.capacity {
            grow(self, index + self.grow_by);
        }
        self.set_at(index, value);
    }
}

/// 0x00ab8b90: 基底構築 seam を呼び、大域ラベルの文字列を追加し、
/// "ArrayType" と種別値の文字列を追加する。エントリは末尾から逆順に
/// 見て、あるものについて "E" とその値 (フィールド 0x08) の文字列を
/// 行内追加する。
#[allow(clippy::too_many_arguments)]
pub fn build_viewer_strings(
    strings: &mut ViewerStrings,
    array_type: u32,
    entries: &[Option<i32>],
    global_label: u32,
    base_build: &mut dyn FnMut(&mut ViewerStrings),
    make_label: &mut dyn FnMut(u32) -> u32,
    make_typed: &mut dyn FnMut(&str, u32) -> u32,
    make_elem: &mut dyn FnMut(&str, i32) -> u32,
    grow: &mut dyn FnMut(&mut ViewerStrings, u16),
) {
    base_build(strings);
    let label = make_label(global_label);
    strings.add(label, grow);
    let typed = make_typed("ArrayType", array_type);
    strings.add(typed, grow);
    let mut i = entries.len();
    while i != 0 {
        i -= 1;
        if let Some(value) = entries[i] {
            let s = make_elem("E", value);
            strings.add_inline(s, grow);
        }
    }
}
