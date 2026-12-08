//! その1: セーブ／ロード系キューの小関数群。
//! 未同定の呼び先は seam クロージャ、副作用はイベント列で表す。

/// イベント列（呼び出し順の記録）。
#[derive(Debug, Clone, PartialEq)]
pub enum Ev {
    Log(u8, u32, u32),          // 書式ID, 名前ID, フォームID
    ResponseInit(u32, i32, i32, i32), // formID, param値, formType, count
    SetSpeaker(u32),
    Deliver(u8, u32),           // 経路ID, response識別子
    EnqueueResponse(u32),
    ProcessRecord(u32),
    AttachAnim(u32, u32),
    AttachQueued(u32, u32),
    DeleteRecord,
}

/// 0x006e05a0: 仮想取得が成功し大域フラグが真なら、その値を int ポインタ相当の識別子として返す。
pub fn sub_object_cast(sub: Option<u32>, flag: bool) -> u32 {
    if let Some(v) = sub {
        if flag {
            return v;
        }
    }
    0
}

/// 0x006e0b40: 記録を作り、第一述語→第二述語→処理有無の順で分岐し、最後に必ず記録を破棄する。
/// ログ書式は未同定のため書式ID（0/1/2）で表す。
pub fn process_actor_record(
    actor_id: u32,
    actor_name: u32,
    first: &mut dyn FnMut() -> bool,
    second: &mut dyn FnMut() -> bool,
    has_extra: &mut dyn FnMut() -> bool,
    has_process: bool,
    create_record: &mut dyn FnMut(u32) -> u32,
    events: &mut Vec<Ev>,
) {
    let record = create_record(actor_id);
    let _ = has_process; // 原典は process メンバを無条件に使う（追加の分岐条件ではない）
    if first() {
        if second() {
            if has_extra() {
                events.push(Ev::ProcessRecord(record));
            } else {
                events.push(Ev::Log(0, actor_name, actor_id));
            }
        } else {
            events.push(Ev::Log(1, actor_name, actor_id));
        }
    } else {
        events.push(Ev::Log(2, actor_name, actor_id));
    }
    events.push(Ev::DeleteRecord);
}

/// 0x006e0c50 / 0x006e0d40 共通本体: 参照フラグが真なら応答を組み立てて届け、偽なら警告ログ。
/// route は届け先の差（0x006e0c50=0 / 0x006e0d40=1）。
pub fn save_animation(route: u8, is_ref: bool, form_id: u32, form_type: i32, name_id: u32, count: i32, events: &mut Vec<Ev>) {
    if is_ref {
        events.push(Ev::ResponseInit(form_id, 4, form_type, count));
        events.push(Ev::SetSpeaker(form_id));
        events.push(Ev::Deliver(route, form_id));
        events.push(Ev::EnqueueResponse(form_id));
    } else {
        events.push(Ev::Log(3, name_id, form_id));
    }
}

/// 0x006e0f50: プレイヤー本体なら差し替え、キュー記録を作り、参照／アクター判定で届け、最後に記録を破棄する。
pub fn load_queued(
    form: u32,
    player_form: u32,
    player_id: u32,
    is_reference: bool,
    is_actor: bool,
    get_anim: &mut dyn FnMut(u32, bool) -> Option<u32>,
    create_queued: &mut dyn FnMut(u32) -> Option<u32>,
    events: &mut Vec<Ev>,
) {
    let mut is_player = false;
    let mut f = form;
    if f == player_form {
        is_player = true;
        f = player_id;
    }
    let q = create_queued(f);
    if is_reference {
        if is_actor {
            let a = get_anim(f, is_player);
            match a {
                Some(av) => events.push(Ev::AttachAnim(av, q.unwrap_or(0))),
                None => events.push(Ev::Log(4, f, f)),
            }
        } else {
            events.push(Ev::AttachQueued(f, q.unwrap_or(0)));
        }
    } else {
        events.push(Ev::Log(5, f, f));
    }
    if q.is_some() {
        events.push(Ev::DeleteRecord);
    }
}

/// 0x006e1cd0: 大域シングルトンが無ければ生成 seam で作り、あるものを返す。
pub fn singleton_instance(existing: Option<u32>, create: impl FnOnce() -> u32) -> u32 {
    match existing {
        Some(v) => v,
        None => create(),
    }
}