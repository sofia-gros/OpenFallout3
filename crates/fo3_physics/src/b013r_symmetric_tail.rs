//! 対称エージェントのベクトル保持体の転送処理（B013 残り分）。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 転送先のシーム。
pub trait VecDispatchSink {
    /// 組み立てたパケットを送る。
    fn dispatch_packet(&mut self, packet: &VecPacket);
    /// 送出後の状態値。
    fn state_value(&self) -> i32;
}

/// 送出パケット（並進部・方向部・補助部）。
#[derive(Debug, Clone, PartialEq)]
pub struct VecPacket {
    /// 先頭ベクトル。
    pub head: Vec4,
    /// 中間ベクトル。
    pub middle: Vec4,
    /// 補助スカラー対。
    pub aux: (f32, f32),
}

/// ベクトル保持体。
pub struct VecHolder<'a> {
    /// 自身のベクトル。
    pub own_vector: Vec4,
    /// 転送先。
    pub sink: &'a mut dyn VecDispatchSink,
    /// 同期される状態値。
    pub state: i32,
}

impl VecHolder<'_> {
    /// 引数から パケットを組み立てて送り、転送先の状態を取り込む。
    ///
    /// 順序: 補助対は引数の第 6・第 5 成分、拡散ベクトルは引数方向の
    /// 第 3 成分を全成分へ、先頭は「引数先頭＋自身ベクトル×拡散」、
    /// 中間は引数方向の否定、その後に送出と状態取り込み。
    pub fn forward_packet(&mut self, arg_head: Vec4, arg_dir: Vec4, aux_a: f32, aux_b: f32) {
        let packet = VecPacket {
            head: [
                arg_head[0] + self.own_vector[0] * arg_dir[2],
                arg_head[1] + self.own_vector[1] * arg_dir[2],
                arg_head[2] + self.own_vector[2] * arg_dir[2],
                arg_head[3] + self.own_vector[3] * arg_dir[2],
            ],
            middle: [-arg_dir[0], -arg_dir[1], -arg_dir[2], arg_dir[3]],
            aux: (aux_b, aux_a),
        };
        self.sink.dispatch_packet(&packet);
        self.state = self.sink.state_value();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct Sink {
        got: RefCell<Option<VecPacket>>,
    }
    impl VecDispatchSink for Sink {
        fn dispatch_packet(&mut self, p: &VecPacket) {
            *self.got.borrow_mut() = Some(p.clone());
        }
        fn state_value(&self) -> i32 {
            77
        }
    }

    #[test]
    fn packet_assembly() {
        let mut sink = Sink { got: RefCell::new(None) };
        let state;
        {
            let mut holder = VecHolder { own_vector: [1.0, 2.0, 3.0, 4.0], sink: &mut sink, state: 0 };
            holder.forward_packet([10.0, 20.0, 30.0, 40.0], [5.0, 6.0, 2.0, 0.0], 1.5, 2.5);
            state = holder.state;
        }
        let p = sink.got.borrow().clone().unwrap();
        assert_eq!(p.head, [12.0, 24.0, 36.0, 48.0]);
        assert_eq!(p.middle, [-5.0, -6.0, -2.0, 0.0]);
        assert_eq!(p.aux, (2.5, 1.5));
        assert_eq!(state, 77);
    }
}
