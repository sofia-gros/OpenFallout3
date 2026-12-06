//! 50–99行帯その4: 保存／読込の列挙と件数埋め戻し。

/// 0x006a2240: magnitude(4), 各フラグ(各1), elapsed(4), duration(4), iFlags(4) を書き、
/// instance/target/item の参照と source を書く。ヒット列を走査し、
/// あるもの毎に型(1) と保存を行い、最後に件数を埋める。件数を返す。
pub fn save_hit_effect(hit_types: &[Option<i32>], mut ev: impl FnMut(&str)) -> i32 {
    ev("w:mag:4");
    ev("w:active:1");
    ev("w:flag:1");
    ev("w:playing:1");
    ev("w:pick:1");
    ev("w:state:1");
    ev("w:elapsed:4");
    ev("w:duration:4");
    ev("w:iflags:4");
    ev("ref:inst");
    ev("ref:target");
    ev("ref:item");
    ev("src");
    let mut count: i32 = 0;
    for hit in hit_types {
        if let Some(_t) = hit {
            ev(&format!("hit:{}", _t));
            count += 1;
        }
    }
    ev(&format!("patch:{}", count));
    count
}

/// 0x006ab560: 基底処理の後、unkA4(4), unk80(4) を書く。版>=0x30 で位置(12)、
/// 回転(16)、スケール値(4)（scale が無ければ 0）を書く。参照ID(4) を書き、
/// 件数予約(2) の後ノード毎にID（解決できなければ0）を書き、件数を埋める。
/// 版>=0x71 で unkCc(4) を書く。node_ids は各ノードの解決済みID。
pub fn save_owner_form(
    version: u8, reference_id: Option<u32>, node_ids: &[Option<u32>],
    mut ev: impl FnMut(&str),
) {
    ev("base");
    ev("w:a4:4");
    ev("w:80:4");
    if version >= 0x30 {
        ev("pos");
        ev("rot");
        ev("w:scale:4");
    }
    ev(&format!("wid:{}", reference_id.unwrap_or(0)));
    ev("count:0");
    let mut count: u32 = 0;
    for id in node_ids {
        ev(&format!("id:{}", id.unwrap_or(0)));
        count += 1;
    }
    ev(&format!("patch:{}", count));
    if version >= 0x71 {
        ev("w:cc:4");
    }
}

/// 0x006b0670: 基底処理の後、ma0(4), m80(4), ma4(4), mac(4), mb0(4) を書く。
/// mac==1 なら値（mc4 が無ければ 0）を書く。版>=0x71 で ma8(4) と件数予約を書き、
/// ノード毎に ID と真偽(1) を書いて件数を埋める。
/// nodes は (ID, 真偽) の列。
pub fn save_owner_form2(
    version: u8, mac: i32, mc4_value: Option<f32>, nodes: &[(Option<i32>, bool)],
    mut ev: impl FnMut(&str),
) {
    ev("base");
    ev("w:a0:4");
    ev("w:80:4");
    ev("w:a4:4");
    ev("w:ac:4");
    ev("w:b0:4");
    if mac == 1 {
        let f = mc4_value.unwrap_or(0.0);
        ev(&format!("w:val:{}", f));
    }
    if version >= 0x71 {
        ev("w:a8:4");
        ev("count:0");
        let mut count: i32 = 0;
        for (id, b) in nodes {
            ev(&format!("id:{}", id.unwrap_or(0)));
            ev(&format!("b:{}", if *b { 1 } else { 0 }));
            count += 1;
        }
        ev(&format!("patch:{}", count));
    }
}

/// 0x006a2040: ストリームが有効なら 'BLOK' タグ(4) とサイズ予約(2) を書く。
/// 件数予約(2) を書き、ノード列をセンチネルまで保存して件数を数え埋める。
/// デバッグ条件（大域名が真で owner がある）がそろえば記録する。
/// ストリームが有効なら最後にサイズを埋める。
pub fn save_node_block(
    stream_on: bool, debug_on: bool, has_owner: bool, nodes: &[Option<i32>],
    mut ev: impl FnMut(&str),
) {
    if stream_on {
        ev("tag");
        ev("size:rsv");
    }
    ev("count:rsv");
    let mut count: i32 = 0;
    for n in nodes {
        if let Some(id) = n {
            ev(&format!("save:{}", id));
            count += 1;
        }
    }
    ev(&format!("patch:count:{}", count));
    if debug_on && has_owner {
        ev("debug");
    }
    if stream_on {
        ev("patch:size");
    }
}

/// 0x006a1110: 版>=0x2a で仮想関数値(2) を書く。フォームID(4)、contains(1) を書き、
/// 最後に v18(arg) を呼ぶ。
pub fn save_saver_entry(
    version: u8, value: u16, form_id: u32, contains: bool, arg: i32,
    mut ev: impl FnMut(&str),
) {
    if version >= 0x2a {
        ev(&format!("w:val:{}", value));
    }
    ev(&format!("wid:{}", form_id));
    ev(&format!("w:contains:{}", if contains { 1 } else { 0 }));
    ev(&format!("v18:{}", arg));
}

/// 0x006b4920: first の ID(4)、second の ID(4) を書き、save(this, 0, first) を呼ぶ。
pub fn save_ref_pair(first_id: u32, second_id: u32, mut ev: impl FnMut(&str)) {
    ev(&format!("wid:{}", first_id));
    ev(&format!("wid:{}", second_id));
    ev("save:0");
}

/// 0x006b2520: 基底処理の後、source の奥のスロットが真なら第2スロット結果を登録する。
/// count(2) を読み、0 でなければ count+2 バイトを確保し、先頭に count を置いて
/// 本体(count バイト) を読み payload とする。count を返す。
pub fn load_payload(
    chain_ok: bool, slot_ok: bool, count: u16, mut ev: impl FnMut(&str),
) -> Option<u16> {
    ev("base");
    if chain_ok && slot_ok {
        ev("slot");
        ev("reg");
    }
    ev("r:count:2");
    if count != 0 {
        ev(&format!("alloc:{}", count + 2));
        ev(&format!("r:body:{}", count));
        return Some(count);
    }
    None
}

/// 0x006b26a0: ID を読み参照を解決する。参照が無い、または種別が 6 でなければ無効。
/// 長さ(1) を読み、その長さの文字列を読む。loaded を立て参照を設定し、
/// 有効なときだけ prepare と set_text を呼ぶ。有効かどうかを返す。
pub fn load_reference_text(
    has_ref: bool, kind: Option<i32>, text_len: u8, mut ev: impl FnMut(&str),
) -> bool {
    ev("rid");
    let mut valid = true;
    if !has_ref || kind != Some(6) {
        valid = false;
    }
    ev("r:len:1");
    ev(&format!("r:text:{}", text_len));
    ev("setref");
    if valid {
        ev("prepare");
        ev("settext");
    }
    valid
}

/// 0x006ba0b0: 基底処理の後、版>=0x2a で flag(2) を読む。版<0x2a では flag=1。
/// 版>=0x2a で flag==0 なら早期に戻る。selected が無ければ生成し、
/// selected があれば実行、無ければ skip(flag) を呼ぶ。
/// selected_state: 0=既にある, 1=生成成功, 2=生成しても無い。
pub fn load_menu_selection(
    version: u8, flag_read: u16, selected_state: u8, mut ev: impl FnMut(&str),
) {
    ev("base");
    let mut flag: u16 = 0;
    if version >= 0x2a {
        ev("r:flag:2");
        flag = flag_read;
    }
    if version < 0x2a {
        flag = 1;
    } else if flag == 0 {
        return;
    }
    match selected_state {
        0 => ev("run"),
        1 => {
            ev("create");
            ev("run");
        }
        _ => {
            ev("create");
            ev(&format!("skip:{}", flag));
        }
    }
}

/// 0x006b9f30: selector があるときだけ選択値を取得して selected に入れ、
/// mapper の値と選択値で適用する。
pub fn menu_select(
    has_selector: bool, mapper_value: i32, selected_value: i32, mut ev: impl FnMut(&str),
) {
    if has_selector {
        ev(&format!("apply:{}:{}", mapper_value, selected_value));
    }
}
