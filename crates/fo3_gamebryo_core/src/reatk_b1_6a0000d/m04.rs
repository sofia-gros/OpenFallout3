//! その4: 後片付け・移動・子値設定・ボルト生成。

#[derive(Clone, Debug)]
pub struct EntInfo {
    pub len_raw: u32,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct CleanupInput {
    pub big: bool,
    pub big_flag: bool,
    pub x_count: i32,
    pub has_part: bool,
    pub target: Option<EntInfo>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CleanupOut {
    pub flag: bool,
    pub unk08: Option<i32>,
    pub part_cleared: bool,
}

/// 0x006adab0: 外側オブジェクトが得られれば内部リスト件数>0 で flag を立てて
/// クリアし、保持部品を処理して解放しポインタを 0 にする（この代入は外側が
/// ある場合のみ）。対象があれば状態を 7 にして付け替え、flag が立っていれば
/// 先頭要素の文字列長（0xFFFF は実文字列長、それ以外は下位16bit）が>0 のとき読む。
/// 最後に対象の2つの後処理を呼ぶ。
pub fn inner_cleanup(inp: CleanupInput, event: &mut dyn FnMut(&str)) -> CleanupOut {
    let mut out = CleanupOut::default();
    let outer = inp.big && inp.big_flag;
    if outer {
        if inp.x_count > 0 {
            out.flag = true;
            event("clear_list");
        }
        if inp.has_part {
            event("part_process");
            event("free_part");
        }
        out.part_cleared = true;
        event("clear_part_ptr");
    }
    if let Some(ent) = &inp.target {
        out.unk08 = Some(7);
        event("reattach");
        if out.flag {
            let len = if (ent.len_raw as u16) == 0xFFFF {
                ent.text.len() as u32
            } else {
                (ent.len_raw as u16) as u32
            };
            if len > 0 {
                event("load_text");
            }
        }
        event("post_a");
        event("post_b");
    }
    out
}

#[derive(Clone, Copy, Debug)]
pub struct MoverInput {
    pub flags: i32,
    pub holder: bool,
    pub part: bool,
    pub total: f32,
    pub start: f32,
    pub silent: bool,
    pub clip: bool,
    pub pos: (f32, f32, f32),
    pub arg: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoverOut {
    pub new_flags: Option<i32>,
    pub state: i32,
    pub ratio: f32,
}

/// 0x006b0d90: フラグに 0x4000 を立てて holder 経由で反映する。
/// ratio=(total-start)/total、状態=1。無音でなく ratio>0 なら軌跡イベント、
/// clip があり無音でなければ位置付き音声を出す。
pub fn mover_trigger(inp: MoverInput, event: &mut dyn FnMut(&str)) -> MoverOut {
    event("read_flags");
    let new_flags = inp.flags | 0x4000;
    let mut applied = None;
    if inp.holder {
        if inp.part {
            applied = Some(new_flags);
            event("set_part_flags");
        }
        event("holder_update");
    }
    let ratio = (inp.total - inp.start) / inp.total;
    let state = 1;
    if !inp.silent && ratio > 0.0 {
        event("track");
    }
    if inp.clip && !inp.silent {
        event("sound");
        event("sound_pos");
        event("sound_play");
    }
    MoverOut { new_flags: applied, state, ratio }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefKind {
    None,
    Player,
    Other,
}

#[derive(Clone, Debug)]
pub struct ShaderDtorInput {
    pub has_id: bool,
    pub root: bool,
    pub reference: RefKind,
    pub ref_node: bool,
    pub sp_node: bool,
    pub node_array: Vec<u32>,
    pub procs: Vec<bool>,
    pub shader: bool,
    pub form_id: u32,
    pub particle: String,
    pub fill_len: usize,
    pub addons: Vec<Option<String>>,
}

/// 0x006b5dd0: ID が無ければ参照を 0 にする。ルートがあれば参照種別に応じて
/// ノード分離（プレイヤーは2方向とも試す）。保持ノードがあれば配列全件を分離し、
/// proc 群は所有者があるものだけ分離する。配列を空にしノードを解放する。
/// シェーダがあれば、参照があり formID が 0x852fe/0x84a51 のとき音声処理し、
/// "Textures\<particle>" を解放、fill の長さ>0 なら同様に解放し、
/// addons リストを末尾番兵（次が無く要素が無い）までたどって読み込む。
pub fn destroy_shader_effect(inp: ShaderDtorInput, event: &mut dyn FnMut(&str)) {
    if !inp.has_id {
        event("clear_ref");
    }
    if inp.root {
        match inp.reference {
            RefKind::Player => {
                event("detach:first");
                event("detach:second");
            }
            RefKind::Other => {
                if inp.ref_node {
                    event("detach:ref");
                }
            }
            RefKind::None => {}
        }
    }
    if inp.sp_node {
        for _ in &inp.node_array {
            event("detach_node");
        }
    }
    if !inp.procs.is_empty() {
        for &has_owner in &inp.procs {
            if has_owner {
                event("detach_proc");
            }
        }
    }
    event("clear_array");
    if inp.sp_node {
        event("reset_node");
    }
    event("clear_nodes");
    if inp.shader {
        if inp.reference != RefKind::None && (inp.form_id == 0x852fe || inp.form_id == 0x84a51) {
            event("audio");
        }
        event(&format!("release:Textures\\{}", inp.particle));
        if inp.fill_len > 0 {
            event("release:fill");
        }
        let n = inp.addons.len();
        for (i, item) in inp.addons.iter().enumerate() {
            let has_next = i + 1 < n;
            if !has_next && item.is_none() {
                break;
            }
            if item.is_some() {
                event("load_addon");
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct InnerView {
    pub sub: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
pub struct ChildView {
    pub inner: Option<InnerView>,
}

/// 0x006a8fd0: 子があれば内部→サブとたどって値を書き、子のメソッドは
/// 内部の有無に関係なく呼ぶ。戻り値は (書き換え後のサブ値, メソッドを呼んだか)。
pub fn set_child_value(
    child: Option<ChildView>,
    value: i32,
    event: &mut dyn FnMut(&str),
) -> (Option<i32>, bool) {
    let mut result = None;
    let mut called = false;
    if let Some(c) = child {
        if let Some(inner) = c.inner {
            if let Some(_sub) = inner.sub {
                result = Some(value);
                event("set_sub");
            }
        }
        called = true;
        event("call_method");
    }
    (result, called)
}

#[derive(Clone, Debug, Default)]
pub struct BoltParams {
    pub branch_num: i32,
    pub branch_radius: f32,
    pub radius_start: f32,
    pub small_width: f32,
    pub grow_width: f32,
    pub core_color: (f32, f32, f32),
    pub glow_color: (f32, f32, f32),
    pub segment_length: f32,
    pub segments: i32,
    pub segment_variance: f32,
    pub sub_variance: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct BoltArg {
    pub key: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct BoltInput {
    pub arg: Option<BoltArg>,
    pub self_key: i32,
    pub self_ref: u32,
    pub owner_ref: u32,
    pub emitter: bool,
    pub vec: (f32, f32, f32),
    pub self_node: Option<u32>,
    pub owner_node: Option<u32>,
    pub owner_spine: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoltEntry {
    pub pos: (f32, f32, f32),
    pub source: Option<u32>,
    pub target: u32,
}

/// 0x006ac2e0: arg があり (キーが違う か 参照が owner と一致) なら早期 return。
/// ノードを作って親へ attach し、エミッタがあれば大域パラメータを固定順で設定する。
/// 位置はコントローラベクトル * 6.999040126800537。owner 側 3D が無ければ
/// entry を作らず return（生成済みノード/エミッタは残る）。entry を先頭へ繋ぐ。
pub fn create_bolt_entry(
    inp: BoltInput,
    params: &BoltParams,
    event: &mut dyn FnMut(&str),
) -> Option<BoltEntry> {
    if let Some(arg) = inp.arg {
        if arg.key != inp.self_key || inp.self_ref == inp.owner_ref {
            return None;
        }
    }
    event("create_node");
    event("attach_node");
    if inp.emitter {
        event("set_params");
        let _ = params;
        event("emitter_finalize");
    }
    let pos = (
        inp.vec.0 * 6.999040126800537,
        inp.vec.1 * 6.999040126800537,
        inp.vec.2 * 6.999040126800537,
    );
    let owner3d = inp.owner_node?;
    let target = inp.owner_spine.unwrap_or(owner3d);
    event("create_entry");
    event("update_entry");
    Some(BoltEntry { pos, source: inp.self_node, target })
}
