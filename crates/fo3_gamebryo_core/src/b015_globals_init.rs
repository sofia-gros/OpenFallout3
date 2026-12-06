//! 大域の遅延初期化行群。2 つのフラグセルとハンドルセルの組を
//! 決まった順序で初期化する行と、同一の既定色を 4 引数に渡す行。
//!
//! 部分着地: ハンドル生成と終了時登録、色の適用先呼び出しは
//! 名前つきシームとして残し、書き込み順序を中核として着地させる。

/// 遅延初期化される大域の組。フラグ 2 つとハンドル 1 つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LazyGlobals {
    /// フラグ A。
    pub flag_a: i32,
    /// フラグ B。
    pub flag_b: i32,
    /// ハンドル。
    pub handle: usize,
}

/// 遅延初期化のシーム群。
pub trait LazyInitSeams {
    /// ハンドルを生成する。引数は (0, 0, 1, 0) の組。
    fn create_handle(&mut self, a: i32, b: i32, c: i32, d: i32) -> usize;
    /// 終了時処理を登録する。
    fn register_exit(&mut self, callback_id: u32);
}

/// 遅延初期化（その 1）。flag_a = 0 → flag_b = 1 → ハンドル生成
/// (0, 0, 1, 0) → 終了時登録、の順に行う。
pub fn lazy_init_first(globals: &mut LazyGlobals, callback_id: u32, seams: &mut dyn LazyInitSeams) {
    globals.flag_a = 0;
    globals.flag_b = 1;
    globals.handle = seams.create_handle(0, 0, 1, 0);
    seams.register_exit(callback_id);
}

/// 遅延初期化（その 2）。同じ順序で、別の大域組と登録先に適用する。
pub fn lazy_init_second(globals: &mut LazyGlobals, callback_id: u32, seams: &mut dyn LazyInitSeams) {
    globals.flag_a = 0;
    globals.flag_b = 1;
    globals.handle = seams.create_handle(0, 0, 1, 0);
    seams.register_exit(callback_id);
}

/// 4 引数色適用のシーム。
pub trait QuadColorApply {
    /// 同じ色を 4 引数すべてに渡して適用する。
    fn apply(&mut self, color: u32, a: u32, b: u32, c: u32, d: u32);
}

/// 対象へ、既定色を 4 引数すべてに複製して適用する（その 1）。
pub fn apply_default_color_first(target: &mut dyn QuadColorApply, default_color: u32) {
    target.apply(default_color, default_color, default_color, default_color, default_color);
}

/// 対象へ、既定色を 4 引数すべてに複製して適用する（その 2）。
pub fn apply_default_color_second(target: &mut dyn QuadColorApply, default_color: u32) {
    target.apply(default_color, default_color, default_color, default_color, default_color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Seams {
        log: Vec<String>,
    }
    impl LazyInitSeams for Seams {
        fn create_handle(&mut self, a: i32, b: i32, c: i32, d: i32) -> usize {
            self.log.push(format!("create{a},{b},{c},{d}"));
            77
        }
        fn register_exit(&mut self, id: u32) {
            self.log.push(format!("exit{id}"));
        }
    }
    impl QuadColorApply for Seams {
        fn apply(&mut self, _color: u32, a: u32, b: u32, c: u32, d: u32) {
            self.log.push(format!("apply{a},{b},{c},{d}"));
        }
    }

    #[test]
    fn lazy_init_writes_flags_before_handle_and_registration() {
        let mut globals = LazyGlobals {
            flag_a: 9,
            flag_b: 9,
            handle: 0,
        };
        let mut seams = Seams::default();
        lazy_init_first(&mut globals, 5, &mut seams);
        assert_eq!(
            (globals.flag_a, globals.flag_b, globals.handle),
            (0, 1, 77)
        );
        assert_eq!(seams.log, vec!["create0,0,1,0", "exit5"]);
    }

    #[test]
    fn default_color_replicated_to_all_four_args() {
        let mut seams = Seams::default();
        apply_default_color_second(&mut seams, 0xABCD);
        assert_eq!(seams.log, vec!["apply43981,43981,43981,43981"]);
    }
}
