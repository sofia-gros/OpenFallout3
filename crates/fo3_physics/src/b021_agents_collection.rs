//! B021 ドラフト: コレクション対コレクションエージェントの
//! テーブル初期化・ペア処理・スクリプト登録・ソート。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// コレクションエージェントのハンドラ識別子（台帳 G191:2）。
/// 実アドレスではなく、どのハンドラが入るかだけを表す名前つき値。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentHandler {
    /// テーブル初期化兼末尾返し
    InitAndReturnTail,
    /// ペア登録ハンドラ
    PairRegister,
    /// オブジェクトペア処理ハンドラ
    ObjectPair,
    /// 範囲処理ハンドラ
    RangeProcess,
    /// 前方転送ハンドラ
    ForwardCall,
    /// 変換転送ハンドラ
    TransformForward,
    /// 点 A ハンドラ
    PointA,
}

/// コレクション対コレクションエージェントのテーブル（台帳 G191:2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollectionAgentTable {
    /// 先頭のテーブル識別子
    pub vtable: AgentHandler,
    /// 登録ハンドラ
    pub pair_handler: AgentHandler,
    /// 不明値（0 初期化）
    pub unknown_value: i32,
    /// 点 B（0 初期化）
    pub point_b: i32,
    /// 第3値（0 初期化）
    pub third_value: i32,
    /// 第4値（0 初期化）
    pub fourth_value: i32,
    /// 末尾値（0 初期化）
    pub trailing_value: u16,
    /// オブジェクトペアハンドラ
    pub pair_process: AgentHandler,
    /// 範囲ハンドラ
    pub range_process: AgentHandler,
    /// 前方転送ハンドラ
    pub forward: AgentHandler,
    /// 変換転送ハンドラ
    pub transform: AgentHandler,
    /// 点 A ハンドラ
    pub point_a: AgentHandler,
    /// フラグ（1 が入る）
    pub flag: u8,
}

/// コレクションエージェントテーブルの初期化（台帳 G191:2）。
/// ハンドラと 0 と末尾フラグ 1 をトレース順に書き込む。
pub fn init_collection_agent_table(table: &mut CollectionAgentTable) {
    table.vtable = AgentHandler::InitAndReturnTail;
    table.pair_handler = AgentHandler::PairRegister;
    table.unknown_value = 0;
    table.point_b = 0;
    table.third_value = 0;
    table.fourth_value = 0;
    table.trailing_value = 0;
    table.pair_process = AgentHandler::ObjectPair;
    table.range_process = AgentHandler::RangeProcess;
    table.forward = AgentHandler::ForwardCall;
    table.transform = AgentHandler::TransformForward;
    table.point_a = AgentHandler::PointA;
    table.flag = 1;
}

/// オブジェクトペア処理へ渡すローカル構造（台帳 G191:4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectPairLocal {
    /// 第1オブジェクトのスロット
    pub first_slot: usize,
    /// 第2オブジェクトのスロット
    pub second_slot: usize,
    /// 第1オブジェクトの種別値
    pub first_kind: usize,
    /// 第2オブジェクトの種別値
    pub second_kind: usize,
    /// 引数5
    pub arg5: usize,
    /// 引数6
    pub arg6: usize,
    /// 引数7
    pub arg7: usize,
}

/// 種別値を返すオブジェクトビュー（台帳 G191:4）。
pub trait KindedObject {
    /// 種別値を取得する。
    fn kind_value(&self) -> usize;
}

/// オブジェクトペア処理（台帳 G191:4）。
/// 両スロットと引数5〜7を先に詰め、次に両オブジェクトの種別値を
/// 取得してから本体シームを呼ぶ。
pub fn process_object_pair(
    body: fn(usize, &ObjectPairLocal),
    owner: usize,
    first_slot: usize,
    first: &dyn KindedObject,
    second_slot: usize,
    second: &dyn KindedObject,
    arg5: usize,
    arg6: usize,
    arg7: usize,
) {
    let mut local = ObjectPairLocal {
        first_slot,
        second_slot,
        first_kind: 0,
        second_kind: 0,
        arg5,
        arg6,
        arg7,
    };
    local.first_kind = first.kind_value();
    local.second_kind = second.kind_value();
    body(owner, &local);
}

/// スクリプト登録用のエージェントデータ（台帳 G191:5）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ScriptAgentData {
    /// フラグ0
    pub flag0: u8,
    /// フラグ1
    pub flag1: u8,
    /// フラグ2
    pub flag2: u8,
    /// スロット f
    pub slot_f: usize,
    /// スロット g
    pub slot_g: usize,
    /// スロット h
    pub slot_h: usize,
    /// スロット i
    pub slot_i: usize,
    /// スロット j
    pub slot_j: usize,
}

/// エージェント登録スクリプトの受け先（台帳 G191:5）。
pub trait AgentScript {
    /// エントリを追加する。
    fn add_entry(&mut self, data: &ScriptAgentData, key_a: u32, key_b: u32);
    /// スクリプト末尾（オフセット 0x1e22）のフラグを立てる。
    fn set_tail_flag(&mut self);
}

/// コレクションエージェントのスクリプト登録（台帳 G191:5）。
/// データを 0 初期化してテーブル初期化相当を通し、(9,9) を登録、
/// フラグ1・2を立ててから (8,9) (9,8) (8,8) を登録し、
/// 最後にスクリプト末尾フラグを立てる。
pub fn register_collection_agent_script(script: &mut dyn AgentScript) {
    let mut data = ScriptAgentData::default();
    data.flag0 = 0;
    data.flag1 = 0;
    data.flag2 = 0;
    data.slot_f = 0;
    data.slot_g = 0;
    data.slot_h = 0;
    data.slot_i = 0;
    data.slot_j = 0;
    script.add_entry(&data, 9, 9);
    data.flag1 = 1;
    data.flag2 = 1;
    script.add_entry(&data, 8, 9);
    script.add_entry(&data, 9, 8);
    script.add_entry(&data, 8, 8);
    script.set_tail_flag();
}

/// ソートエントリ（台帳 G191:6）。比較はキー同士で行う。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SortEntry {
    /// キー値
    pub key: u32,
    /// 付随値
    pub payload: u32,
}

/// エントリ配列の区間クイックソート（台帳 G191:6）。
/// 中央要素のコピーをピボットに取り、交換しながら詰め、
/// 小さい側へ再帰し大きい側はループで続ける。
pub fn quick_sort_entries(
    array: &mut [SortEntry],
    mut low: i32,
    high: i32,
    less: fn(&SortEntry, &SortEntry) -> bool,
) {
    let right_bound = high;
    'restart: loop {
        let mut j = right_bound;
        let mut i = low;
        let pivot = array[((low + right_bound) >> 1) as usize];
        loop {
            while less(&array[i as usize], &pivot) {
                i += 1;
            }
            while less(&pivot, &array[j as usize]) {
                j -= 1;
            }
            if j >= i {
                if j != i {
                    array.swap(i as usize, j as usize);
                }
                j -= 1;
                i += 1;
            }
            if i > j {
                break;
            }
        }
        if low < j {
            quick_sort_entries(array, low, j, less);
        }
        if i < right_bound {
            low = i;
            continue 'restart;
        }
        break;
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn quick_sort_entries_sorts_by_key() {
        let mut a: Vec<SortEntry> = [3u32, 1, 2]
            .iter()
            .map(|&k| SortEntry { key: k, payload: k * 10 })
            .collect();
        quick_sort_entries(&mut a, 0, 2, |x, y| x.key < y.key);
        assert_eq!(a.iter().map(|e| e.key).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(a[0].payload, 10);
    }

    #[test]
    fn table_init_values() {
        let mut t = CollectionAgentTable {
            vtable: AgentHandler::ForwardCall,
            pair_handler: AgentHandler::ForwardCall,
            unknown_value: 9,
            point_b: 9,
            third_value: 9,
            fourth_value: 9,
            trailing_value: 9,
            pair_process: AgentHandler::ForwardCall,
            range_process: AgentHandler::ForwardCall,
            forward: AgentHandler::ForwardCall,
            transform: AgentHandler::ForwardCall,
            point_a: AgentHandler::ForwardCall,
            flag: 0,
        };
        init_collection_agent_table(&mut t);
        assert_eq!(t.unknown_value, 0);
        assert_eq!(t.trailing_value, 0);
        assert_eq!(t.flag, 1);
        assert_eq!(t.point_a, AgentHandler::PointA);
    }

    struct RecScript {
        entries: Vec<(u32, u32, u8, u8)>,
        tail: bool,
    }
    impl AgentScript for RecScript {
        fn add_entry(&mut self, data: &ScriptAgentData, a: u32, b: u32) {
            self.entries.push((a, b, data.flag1, data.flag2));
        }
        fn set_tail_flag(&mut self) {
            self.tail = true;
        }
    }

    #[test]
    fn script_registration_order() {
        let mut s = RecScript { entries: Vec::new(), tail: false };
        register_collection_agent_script(&mut s);
        assert_eq!(
            s.entries,
            vec![(9, 9, 0, 0), (8, 9, 1, 1), (9, 8, 1, 1), (8, 8, 1, 1)]
        );
        assert!(s.tail);
    }

}
