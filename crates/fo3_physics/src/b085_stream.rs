//! デバッグ表示ストリームへの書込み列（ロック取得→ヘッダ→本体→成否確認→
//! ロック解放）の下書き。ストリーム実体は名前つきシーム。

/// 表示ストリームへの書込みシーム。実装側が実ストリームへ接続する。
pub trait DisplayStream {
    /// ロック取得（enter）。
    fn lock_enter(&mut self);
    /// ロック解放（leave）。
    fn lock_leave(&mut self);
    /// サイズ予約書込み（値 a）。
    fn write_size(&mut self, a: u32);
    /// 種別書込み（値 a）。
    fn write_kind(&mut self, a: u32);
    /// 32bit 値書込み（値 a、予備 b）。
    fn write_u32(&mut self, a: u32, b: u32);
    /// 符号付き値書込み。
    fn write_i32(&mut self, a: i32);
    /// 16bit 値書込み。
    fn write_u16(&mut self, a: u16);
    /// 浮動小数書込み。
    fn write_f32(&mut self, a: f32);
    /// バイト列書込み。
    fn write_bytes(&mut self, data: &[u8]);
    /// 3成分ベクトル書込み。
    fn write_vec3_like(&mut self, v: &[f32; 3]);
    /// 書込み成否の確認。確認用スロット（添字つき）を読み、非ゼロなら真。
    fn confirm(&mut self, slot: &mut u32) -> bool;
}

/// テスト・接続用の記録シーム。
#[derive(Default, Debug)]
pub struct RecordStream {
    /// 記録された呼び出し列。
    pub calls: Vec<String>,
    /// confirm が返す成否。
    pub confirm_ok: bool,
}
impl DisplayStream for RecordStream {
    fn lock_enter(&mut self) { self.calls.push("enter".into()); }
    fn lock_leave(&mut self) { self.calls.push("leave".into()); }
    fn write_size(&mut self, a: u32) { self.calls.push(format!("size:{a}")); }
    fn write_kind(&mut self, a: u32) { self.calls.push(format!("kind:{a}")); }
    fn write_u32(&mut self, a: u32, b: u32) { self.calls.push(format!("u32:{a},{b}")); }
    fn write_i32(&mut self, a: i32) { self.calls.push(format!("i32:{a}")); }
    fn write_u16(&mut self, a: u16) { self.calls.push(format!("u16:{a}")); }
    fn write_f32(&mut self, a: f32) { self.calls.push(format!("f32:{a}")); }
    fn write_bytes(&mut self, d: &[u8]) { self.calls.push(format!("bytes:{}", d.len())); }
    fn write_vec3_like(&mut self, _v: &[f32; 3]) { self.calls.push("vec3".into()); }
    fn confirm(&mut self, _slot: &mut u32) -> bool { self.calls.push("confirm".into()); self.confirm_ok }
}

/// 対向オブジェクト側の後始末状態（2つの作業添字を -1 に戻す対象）。
#[derive(Debug, Default)]
pub struct PeerState {
    /// 作業添字その1。
    pub work_index_a: i32,
    /// 作業添字その2。
    pub work_index_b: i32,
    /// クリティカルセクション離脱が呼ばれた回数。
    pub leave_count: u32,
}

/// 値3つを描画コマンド(0x29/種別2)として送り、成否の反転を返す処理。
/// トレース順: ロック→（あれば）書込み列→成否確認→後始末→ `!result`。
pub fn send_three_values(
    stream: Option<&mut dyn DisplayStream>,
    peer: &mut PeerState,
    value1: i32,
    value2: i32,
    value3: i32,
) -> bool {
    if let Some(s) = &stream {
        let _ = s;
    }
    let mut result = false;
    if let Some(s) = stream {
        s.lock_enter();
        s.write_size(0x29);
        s.write_kind(2);
        let mut slot = value1 as u32;
        s.write_u32(slot, 0);
        s.write_u32(value2 as u32, 0);
        s.write_i32(value3);
        if s.confirm(&mut slot) {
            result = true;
        }
    }
    peer.work_index_a = -1;
    peer.work_index_b = -1;
    peer.leave_count += 1;
    !result
}

/// 表示ハンドラ: 3ベクトル＋座標＋文字列を種別0xdで送る。戻りは成否の 0/1。
pub fn send_display_text(
    stream: Option<&mut dyn DisplayStream>,
    lock: &mut dyn DisplayStream,
    v1: &[f32; 3],
    v2: &[f32; 3],
    v3: &[f32; 3],
    x: f32,
    y: f32,
    z: f32,
    text: &[u8],
) -> i32 {
    lock.lock_enter();
    let mut ok = false;
    if let Some(s) = stream {
        let length = text.len() as u32;
        s.write_size(length + 0x33);
        s.write_kind(0xd);
        s.write_vec3_like(v1);
        s.write_vec3_like(v2);
        s.write_vec3_like(v3);
        s.write_f32(x);
        s.write_f32(y);
        s.write_f32(z);
        s.write_u16(length as u16);
        s.write_bytes(text);
        let mut slot = 0u32;
        ok = s.confirm(&mut slot);
    }
    lock.lock_leave();
    if ok { 0 } else { 1 }
}

/// セットアップ書込み: 種別7で a（ベクトル扱い）・b・c を送る。戻りは成否の 0/1。
pub fn send_setup(
    world: Option<&mut dyn DisplayStream>,
    lock: &mut dyn DisplayStream,
    a: &[f32; 3],
    b: u32,
    c: i32,
) -> i32 {
    lock.lock_enter();
    let mut ok = false;
    if let Some(s) = world {
        s.write_size(0x15);
        s.write_kind(7);
        s.write_vec3_like(a);
        s.write_size(b);
        s.write_i32(c);
        let mut slot = 0u32;
        ok = s.confirm(&mut slot);
    }
    lock.lock_leave();
    if ok { 0 } else { 1 }
}

/// 名前つきコマンド(種別0x11): 名前長を 0xffff で頭打ちにして送り、
/// 成否の反転を返す。トレース順: ロック→書込み列→確認→後始末→ `!ok`。
pub fn send_named_command(
    stream: Option<&mut dyn DisplayStream>,
    peer: &mut PeerState,
    name: &[u8],
    a3: i32,
    a4: i32,
    v: &[f32; 3],
) -> bool {
    let raw = name.len();
    let n = if raw < 0xffff { raw } else { 0xffff };
    let mut ok = false;
    if let Some(s) = stream {
        s.lock_enter();
        s.write_size(n as u32 + 0x17);
        s.write_kind(0x11);
        s.write_u16(n as u16);
        s.write_bytes(&name[..n]);
        s.write_i32(a3);
        s.write_i32(a4);
        s.write_f32(v[0]);
        s.write_f32(v[1]);
        s.write_f32(v[2]);
        let mut slot = 0u32;
        ok = s.confirm(&mut slot);
    }
    peer.work_index_a = -1;
    peer.work_index_b = -1;
    peer.leave_count += 1;
    !ok
}

/// アーカイブへのオブジェクト登録書込み。常に 17 を返す。
/// レジストリが有効で情報側が登録対象なら実オブジェクトに差し替える。
pub fn archive_register(
    stream: &mut dyn DisplayStream,
    object: u32,
    info: u32,
    registry: Option<&dyn Fn(u32) -> Option<u32>>,
    info_is_registerable: bool,
) -> i32 {
    stream.write_size(17);
    let mut actual = info;
    if let (Some(reg), true) = (registry, info_is_registerable) {
        if let Some(found) = reg(object) {
            actual = found;
        }
    }
    stream.write_kind(33);
    stream.write_u32(object, 0);
    stream.write_u32(actual, 0);
    17
}

/// ID で対を削除する保持者。削除前にストリームへ通知列を送る。
pub struct PairHolder {
    /// (キー, 値) の対配列。
    pub items: Vec<(u32, u32)>,
}

/// 対の削除: 通知列（9/0x22/id）を送り、一致キーを末尾要素で潰して縮める。
/// 常に 9 を返す。
pub fn holder_remove(holder: &mut PairHolder, stream: &mut dyn DisplayStream, id: i32) -> i32 {
    stream.write_size(9);
    stream.write_kind(0x22);
    stream.write_u32(id as u32, 0);
    let count = holder.items.len() as i32;
    if count > 0 {
        let mut i = 0i32;
        loop {
            if holder.items[i as usize].0 == id as u32 {
                let last = holder.items.len() - 1;
                holder.items[i as usize] = holder.items[last];
                holder.items.truncate(last);
                break;
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    9
}

/// フラグで登録／削除を振り分けるディスパッチ。
pub trait RegisterOwner {
    /// 登録側の処理。
    fn register(&mut self, a: u32, b: u32);
    /// 削除側の処理。
    fn unregister(&mut self, a: u32);
}

/// フラグ非ゼロなら登録、ゼロなら削除を呼ぶ。
pub fn dispatch_register(owner: &mut dyn RegisterOwner, a: u32, b: u32, flag: u8) {
    if flag != 0 {
        owner.register(a, b);
    } else {
        owner.unregister(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_values_success_returns_false() {
        let mut s = RecordStream { confirm_ok: true, ..Default::default() };
        let mut peer = PeerState::default();
        let r = send_three_values(Some(&mut s), &mut peer, 1, 2, 3);
        assert!(!r);
        assert_eq!(peer.work_index_a, -1);
        assert_eq!(peer.leave_count, 1);
        assert_eq!(s.calls[0], "enter");
        assert_eq!(s.calls[1], "size:41");
    }

    #[test]
    fn holder_remove_swaps_last() {
        let mut h = PairHolder { items: vec![(1, 10), (2, 20), (3, 30)] };
        let mut s = RecordStream::default();
        assert_eq!(holder_remove(&mut h, &mut s, 1), 9);
        assert_eq!(h.items, vec![(3, 30), (2, 20)]);
    }

    #[test]
    fn display_text_no_stream_returns_1() {
        let mut lock = RecordStream::default();
        let r = send_display_text(None, &mut lock, &[0.0; 3], &[0.0; 3], &[0.0; 3], 0.0, 0.0, 0.0, b"hi");
        assert_eq!(r, 1);
        assert_eq!(lock.calls, vec!["enter", "leave"]);
    }
}
