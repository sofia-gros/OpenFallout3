//! 起動・メインループ周辺の小さな行群。受信者への 3 連続呼び出し、
//! レンダラ初期化の成否判定、保持体の後片付け、クエリ待ち合わせ。
//!
//! 部分着地: メッセージボックス表示とプロセス終了、OS の待ち合わせ
//! そのものは名前つきシームとして残し、判定と順序を中核に着地させる。

/// 番号指定の受信メソッドを持つ対象のシーム。
pub trait IndexedReceiver {
    /// 番号で指定された処理を行う。
    fn receive(&mut self, index: i32);
}

/// 受信者へ 0, 1, 2 の順で 3 回連続して呼ぶ。
pub fn call_receiver_three(receiver: &mut dyn IndexedReceiver) {
    receiver.receive(0);
    receiver.receive(1);
    receiver.receive(2);
}

/// レンダラ初期化の失敗通知シーム。
pub trait RendererFailure {
    /// 失敗メッセージを表示する。
    fn show_failure(&mut self, message: &str);
    /// プロセスを終了する。
    fn exit_process(&mut self, code: u32);
}

/// レンダラ初期化を試みる。初期化判定（シーム）が偽なら、
/// 失敗文を組み立てて表示し、終了コード 0 でプロセスを終える。
pub fn init_renderer_or_fail(
    initialized: bool,
    error_text: &str,
    failure: &mut dyn RendererFailure,
) {
    if !initialized {
        let message = format!("Failed to initialize renderer.\n{}", error_text);
        failure.show_failure(&message);
        failure.exit_process(0);
    }
}

/// 保持体。所有オブジェクトと 2 つの不明フィールドを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holder {
    /// 先頭フィールド。
    pub field_00: i32,
    /// 所有オブジェクト（0 = なし）。
    pub object: usize,
    /// フィールド 8。
    pub field_08: i32,
    /// フィールド 0x0c。
    pub field_0c: i32,
}

impl Holder {
    /// 所有オブジェクトがあれば削除シームで破棄し、所有・8・0x0c の
    /// 順に 0 を書き込む。
    pub fn clear(&mut self, mut delete_object: impl FnMut(usize)) {
        if self.object != 0 {
            delete_object(self.object);
        }
        self.object = 0;
        self.field_08 = 0;
        self.field_0c = 0;
    }
}

/// クエリ待ち合わせ対象のシーム。
pub trait QueryWait {
    /// 無制限に待ち合わせる。
    fn wait(&mut self, handle: usize);
}

/// クエリ保持体。ハンドルと問い合わせ中フラグを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueryHolder {
    /// 待ち合わせハンドル（0 = なし）。
    pub handle: usize,
    /// 問い合わせ中かどうか。
    pub query_pending: bool,
}

impl QueryHolder {
    /// ハンドルがあれば、問い合わせ中を立てて待ち合わせ、ハンドルを
    /// 0 に戻してから問い合わせ中を下ろす。
    pub fn wait_for_query(&mut self, waiter: &mut dyn QueryWait) {
        if self.handle != 0 {
            self.query_pending = true;
            waiter.wait(self.handle);
            self.handle = 0;
            self.query_pending = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log {
        received: Vec<i32>,
        shown: Vec<String>,
        exits: Vec<u32>,
        waited: Vec<usize>,
    }
    impl IndexedReceiver for Log {
        fn receive(&mut self, index: i32) {
            self.received.push(index);
        }
    }
    impl RendererFailure for Log {
        fn show_failure(&mut self, message: &str) {
            self.shown.push(message.to_string());
        }
        fn exit_process(&mut self, code: u32) {
            self.exits.push(code);
        }
    }
    impl QueryWait for Log {
        fn wait(&mut self, handle: usize) {
            self.waited.push(handle);
        }
    }

    #[test]
    fn receiver_called_zero_one_two_in_order() {
        let mut log = Log::default();
        call_receiver_three(&mut log);
        assert_eq!(log.received, vec![0, 1, 2]);
    }

    #[test]
    fn renderer_failure_shows_message_then_exits_zero() {
        let mut log = Log::default();
        init_renderer_or_fail(false, "no device", &mut log);
        assert_eq!(
            log.shown,
            vec!["Failed to initialize renderer.\nno device".to_string()]
        );
        assert_eq!(log.exits, vec![0]);
        let mut ok = Log::default();
        init_renderer_or_fail(true, "no device", &mut ok);
        assert!(ok.shown.is_empty() && ok.exits.is_empty());
    }

    #[test]
    fn holder_clear_deletes_then_zeroes() {
        let mut holder = Holder {
            field_00: 1,
            object: 9,
            field_08: 2,
            field_0c: 3,
        };
        let mut deleted = Vec::new();
        holder.clear(|o| deleted.push(o));
        assert_eq!(deleted, vec![9]);
        assert_eq!((holder.object, holder.field_08, holder.field_0c), (0, 0, 0));
        assert_eq!(holder.field_00, 1);
    }

    #[test]
    fn query_wait_only_when_handle_present() {
        let mut log = Log::default();
        let mut q = QueryHolder {
            handle: 0,
            query_pending: false,
        };
        q.wait_for_query(&mut log);
        assert!(log.waited.is_empty());
        q.handle = 42;
        q.wait_for_query(&mut log);
        assert_eq!(log.waited, vec![42]);
        assert_eq!((q.handle, q.query_pending), (0, false));
    }
}
