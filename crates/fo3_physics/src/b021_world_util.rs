//! B021 ドラフト: ワールドコールバックユーティリティ。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// TLS キートークン（台帳 G302:10）。
pub const TLS_KEY_TOKEN: usize = 0x0116_92e0;
/// 開始スタンプトークン（台帳 G302:10）。
pub const BEGIN_STAMP_TOKEN: usize = 0x00e3_4b90;
/// 終了スタンプトークン（台帳 G302:10）。
pub const END_STAMP_TOKEN: usize = 0x00e3_2798;

/// 計時つき実行のシーム（台帳 G302:10）。
pub struct TimedRunSeams {
    /// 実行可否の確認
    pub check_enabled: fn(usize) -> i32,
    /// TLS 取得関数のトークン
    pub tls_getter_token: usize,
    /// TLS 値の取得
    pub tls_value: fn(usize, usize) -> i32,
    /// スタンプ記録
    pub stamp: fn(usize, usize),
    /// 本体実行
    pub run_body: fn(usize),
    /// 時刻取得
    pub current_time: fn() -> u64,
}

/// 計時つき実行（台帳 G302:10）— 部分着地。
/// 確認が 0 のときだけ進み、TLS が有効ならスタンプで本体を挟み、
/// 無効なら本体の後に時刻を記録する。本体と TLS はシームに残す。
pub fn timed_run(seams: &TimedRunSeams, self_token: usize, time_slot: &mut u64) {
    if (seams.check_enabled)(self_token) == 0 {
        let tls = seams.tls_getter_token;
        if (seams.tls_value)(tls, TLS_KEY_TOKEN) != 0 {
            (seams.stamp)(tls, BEGIN_STAMP_TOKEN);
            (seams.run_body)(self_token);
            (seams.stamp)(tls, END_STAMP_TOKEN);
        } else {
            (seams.run_body)(self_token);
            *time_slot = (seams.current_time)();
        }
    }
}

/// 空エントリの圧縮（台帳 G302:11）。
/// 後ろから走査し、0 のエントリを取り除いて左へ詰める。
pub fn compact_null_entries(data: &mut Vec<usize>) {
    for index in (0..data.len()).rev() {
        if data[index] == 0 {
            data.remove(index);
        }
    }
}

/// コールバック出力（台帳 G302:12）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CallbackOut {
    /// オフセット 0x0c の値
    pub field_at_0x0c: i32,
}

/// コールバックのシーム（台帳 G302:12）。
pub trait WorldCallback {
    /// コールバック本体。
    fn callback(&mut self, out: &mut CallbackOut);
}

/// プロファイル記録（台帳 G302:12）。名前トークンと時刻印の組。
#[derive(Debug, Default)]
pub struct ProfileLog {
    /// 記録列
    pub records: Vec<(usize, u32)>,
    /// 収容上限
    pub capacity: usize,
}

impl ProfileLog {
    /// 空きがあれば記録する。
    pub fn record(&mut self, name_token: usize, stamp: u32) {
        if self.records.len() < self.capacity {
            self.records.push((name_token, stamp));
        }
    }
}

/// コールバック開始記録トークン（台帳 G302:12）。
pub const CALLBACK_BEGIN_TOKEN: usize = 0x00e7_d880;
/// コールバック終了記録トークン（台帳 G302:12）。
pub const CALLBACK_END_TOKEN: usize = 0x00e3_2798;

/// コールバック一斉呼び出し（台帳 G302:12）— 部分着地。
/// 出力の 0x0c を 0 にし、後ろから順に、実在するコールバックを
/// プロファイル記録で挟んで呼び、その都度空エントリ圧縮を行う。
/// プロファイルバッファの TLS 解決はシーム側に残す。
pub fn dispatch_callbacks(
    callbacks: &mut Vec<Option<&mut dyn WorldCallback>>,
    profile: &mut ProfileLog,
    stamp_of: &dyn Fn() -> u32,
    out: &mut CallbackOut,
) {
    out.field_at_0x0c = 0;
    if callbacks.is_empty() {
        return;
    }
    let mut i = callbacks.len() as i32 - 1;
    while i >= 0 {
        if callbacks[i as usize].is_some() {
            profile.record(CALLBACK_BEGIN_TOKEN, stamp_of());
            let callback = callbacks[i as usize].as_deref_mut().unwrap();
            callback.callback(out);
            profile.record(CALLBACK_END_TOKEN, stamp_of());
            compact_callback_slots(callbacks);
        }
        i -= 1;
    }
}

/// コールバック列の空き圧縮（台帳 G302:11 の適用）。
fn compact_callback_slots(callbacks: &mut Vec<Option<&mut dyn WorldCallback>>) {
    let mut tokens: Vec<usize> = callbacks
        .iter()
        .map(|c| if c.is_some() { 1 } else { 0 })
        .collect();
    compact_null_entries(&mut tokens);
    callbacks.retain(|c| c.is_some());
}

/// 接触リスナのシーム（台帳 G302:13）。
pub trait ContactListener {
    /// 接触コールバック。
    fn contact_callback(&mut self, first: usize, second: usize);
}

/// 計時スロット（台帳 G302:13）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerSlot {
    /// 接触コールバック用
    ContactCallback,
    /// 終了用
    End,
}

/// 接触コールバックの一斉呼び出し（台帳 G302:13）。
/// 後ろから順に、実在するリスナを計時で挟んで呼び、
/// その都度リスナ列の空き圧縮を行う。
pub fn dispatch_contact_callbacks(
    listeners: &mut Vec<Option<&mut dyn ContactListener>>,
    timer_begin: fn(TimerSlot, &mut u32),
    first: usize,
    second: usize,
) {
    if listeners.is_empty() {
        return;
    }
    let mut ticks = 0u32;
    let mut i = listeners.len() as i32 - 1;
    while i >= 0 {
        if listeners[i as usize].is_some() {
            timer_begin(TimerSlot::ContactCallback, &mut ticks);
            let listener = listeners[i as usize].as_deref_mut().unwrap();
            listener.contact_callback(first, second);
            timer_begin(TimerSlot::End, &mut ticks);
            listeners.retain(|l| l.is_some());
        }
        i -= 1;
    }
}

/// 参照メタデータ（台帳 G302:47）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceMetadata {
    /// フラグ
    pub flags: u32,
}

/// 参照スロット（台帳 G302:47）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceSlot {
    /// 参照トークン（0 は空）
    pub token: usize,
    /// メタデータ
    pub metadata: Option<ReferenceMetadata>,
}

/// ワールド処理のシーム（台帳 G302:47）。
pub trait ReferenceWorld {
    /// 参照列の処理を行う。
    fn process_references(&mut self, references: &[ReferenceSlot], count: usize);
}

/// 参照の全消去（台帳 G302:47）。
/// 件数が正なら 200 で頭打ちにし、ワールドがあれば処理を委ねて
/// から、各参照のメタデータフラグの 32 を落として参照解放シーム
/// を呼び、最後に列を 0 で埋めて件数を 0 にする。
pub fn clear_references(
    references: &mut [ReferenceSlot],
    count: &mut usize,
    world: Option<&mut dyn ReferenceWorld>,
    release: fn(usize),
) {
    if *count > 0 {
        if *count >= 200 {
            *count = 200;
        }
        if let Some(world) = world {
            world.process_references(references, *count);
            let n = *count;
            for slot in references.iter_mut().take(n) {
                if slot.token != 0 {
                    if let Some(metadata) = &mut slot.metadata {
                        metadata.flags &= !32;
                    }
                }
                release(slot.token);
            }
            for slot in references.iter_mut().take(n) {
                slot.token = 0;
            }
            *count = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_removes_zeros() {
        let mut data = vec![1usize, 0, 2, 0, 3];
        compact_null_entries(&mut data);
        assert_eq!(data, vec![1, 2, 3]);
    }

    #[test]
    fn clear_references_caps_and_zeroes() {
        let mut refs: Vec<ReferenceSlot> = (0..250)
            .map(|i| ReferenceSlot {
                token: i + 1,
                metadata: Some(ReferenceMetadata { flags: 0xff }),
            })
            .collect();
        let mut count = 250usize;
        clear_references(&mut refs, &mut count, None, |_t| {});
        // ワールドがない場合は原典も処理を進めない
        assert_eq!(count, 200);
        struct W;
        impl ReferenceWorld for W {
            fn process_references(&mut self, _r: &[ReferenceSlot], _c: usize) {}
        }
        let mut w = W;
        clear_references(&mut refs, &mut count, Some(&mut w), |_t| {});
        assert_eq!(count, 0);
        assert_eq!(refs[0].token, 0);
        assert_eq!(refs[0].metadata.unwrap().flags, 0xff & !32);
        assert_eq!(refs[199].token, 0);
        assert_eq!(refs[200].token, 201);
    }
}
