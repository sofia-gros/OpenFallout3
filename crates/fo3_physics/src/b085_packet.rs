//! 計測パケットの組立て（容量ガード→マスク判定→6バイトヘッダ＋文字列）。

/// スロット番号解決シーム（外部テーブル参照）。
pub trait SlotResolver {
    /// ID からスロット番号（16bit）を引く。
    fn slot15(&self, id: i32) -> u16;
}

/// パケット出力先バッファのシーム。
pub trait PacketSink {
    /// `total` バイト分の書込み領域を確保し、その領域を渡す。
    fn reserve(&mut self, total: usize) -> &mut [u8];
    /// フラッシュ（送信確定）。
    fn flush(&mut self);
}

/// テスト用の記録シンク。
#[derive(Default, Debug)]
pub struct VecSink {
    /// 確保された領域の内容（コピー）。
    pub written: Vec<u8>,
    /// フラッシュ回数。
    pub flushes: u32,
}
impl PacketSink for VecSink {
    fn reserve(&mut self, total: usize) -> &mut [u8] {
        self.written = vec![0u8; total + 6];
        &mut self.written
    }
    fn flush(&mut self) { self.flushes += 1; }
}

/// 容量ガード: マスク済み容量が `used + 0x46` 以下なら何もしない。
fn capacity_blocked(capacity_and_flags: u32, used: i32) -> bool {
    let masked = (capacity_and_flags & 0x3fff_ffff) as i32;
    masked <= used + 0x46
}

/// イベントパケット（種別 0x43）を組み立てる。
/// トレース順: 容量ガード→マスク判定→(a4,a5) 両ゼロで中断→
/// 文字列長(+1)と偶数パディング→確保→ヘッダ書込み→文字列コピー→パッド書込み。
#[allow(clippy::too_many_arguments)]
pub fn build_event_packet(
    capacity_and_flags: u32,
    used: i32,
    filter_mask: u32,
    sink: &mut dyn PacketSink,
    resolver: &dyn SlotResolver,
    text: Option<&[u8]>,
    mask_arg: u32,
    a4: u32,
    a5: i32,
) {
    if capacity_blocked(capacity_and_flags, used) {
        return;
    }
    if filter_mask & mask_arg == 0 {
        return;
    }
    let mut len: i32 = 0;
    if a4 == 0 && a5 == 0 {
        return;
    }
    let mut pad: i32 = 0;
    if let Some(t) = text {
        len = t.len() as i32 + 1;
        pad = len % 2;
    }
    let total = (pad + len) as usize;
    let p = sink.reserve(total);
    p[0] = 0x43;
    p[1] = (len + pad) as u8;
    p[2..4].copy_from_slice(&(a4 as u16).to_le_bytes());
    let v: u16 = if a5 == 0 { 0 } else { resolver.slot15(a5) };
    p[4..6].copy_from_slice(&v.to_le_bytes());
    if len <= 0 {
        return;
    }
    let t = text.unwrap();
    p[6..6 + len as usize - 1].copy_from_slice(t);
    p[6 + len as usize - 1] = 0;
    if pad != 0 {
        p[len as usize + 6] = 0;
    }
}

/// タイマ登録パケット（種別 0x50）。タイマが既登録なら何もしない。
/// 末尾でタイマのアタッチとフラッシュを行う（シーム経由フラグで記録）。
pub struct TimerInfo {
    /// タイマ ID（下位 15bit が有効）。
    pub id: u32,
    /// 既登録かどうか。
    pub already_registered: bool,
    /// 登録処理が呼ばれたか。
    pub register_called: bool,
    /// アタッチが呼ばれたか。
    pub attach_called: bool,
}

/// タイマパケットを組み立てる。戻りはアタッチまで到達したか。
#[allow(clippy::too_many_arguments)]
pub fn build_timer_packet(
    capacity_and_flags: u32,
    used: i32,
    filter_mask: u32,
    sink: &mut dyn PacketSink,
    resolver: &dyn SlotResolver,
    name: Option<&[u8]>,
    mask_arg: u32,
    timer: &mut TimerInfo,
) -> bool {
    if capacity_blocked(capacity_and_flags, used) {
        return false;
    }
    if timer.already_registered {
        return false;
    }
    timer.register_called = true;
    let mut id = (timer.id & 0x7fff) as i32;
    if filter_mask & mask_arg == 0 {
        id = 0;
    }
    let mut len: i32 = 0;
    let mut pad: i32 = 0;
    if let Some(t) = name {
        len = t.len() as i32 + 1;
        pad = len % 2;
    }
    let total = (pad + len) as usize;
    let p = sink.reserve(total);
    p[0] = 0x50;
    p[1] = (len as u8).wrapping_add(pad as u8);
    p[2..4].copy_from_slice(&(id as u16).to_le_bytes());
    let v: u16 = if id == 0 { 0 } else { resolver.slot15(id) };
    p[4..6].copy_from_slice(&v.to_le_bytes());
    if len > 0 {
        let t = name.unwrap();
        p[6..6 + len as usize - 1].copy_from_slice(t);
        p[6 + len as usize - 1] = 0;
        if pad != 0 {
            p[len as usize + 6] = 0;
        }
    }
    timer.attach_called = true;
    sink.flush();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Resolver;
    impl SlotResolver for Resolver {
        fn slot15(&self, id: i32) -> u16 { (id * 2) as u16 }
    }

    #[test]
    fn event_packet_layout() {
        let mut sink = VecSink::default();
        build_event_packet(1000, 0, 0xff, &mut sink, &Resolver, Some(b"ab"), 1, 7, 3);
        // len=3, pad=1, total=4 → 領域は 10 バイト
        assert_eq!(sink.written.len(), 10);
        assert_eq!(sink.written[0], 0x43);
        assert_eq!(sink.written[1], 4);
        assert_eq!(u16::from_le_bytes([sink.written[2], sink.written[3]]), 7);
        assert_eq!(u16::from_le_bytes([sink.written[4], sink.written[5]]), 6);
        assert_eq!(&sink.written[6..8], b"ab");
        assert_eq!(sink.written[8], 0);
        assert_eq!(sink.written[9], 0);
    }

    #[test]
    fn event_packet_blocked_by_capacity() {
        let mut sink = VecSink::default();
        build_event_packet(0x46, 0, 0xff, &mut sink, &Resolver, Some(b"ab"), 1, 7, 3);
        assert!(sink.written.is_empty());
    }

    #[test]
    fn timer_packet_mask_zeroes_id() {
        let mut sink = VecSink::default();
        let mut timer = TimerInfo { id: 0x1234, already_registered: false, register_called: false, attach_called: false };
        let done = build_timer_packet(1000, 0, 0, &mut sink, &Resolver, Some(b"x"), 1, &mut timer);
        assert!(done);
        assert_eq!(u16::from_le_bytes([sink.written[2], sink.written[3]]), 0);
        assert_eq!(sink.flushes, 1);
        assert!(timer.attach_called);
    }
}
