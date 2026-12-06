//! 凸リスト衝突エージェントの振り分け群。
//!
//! 状態フラグによって処理経路が切り替わるエージェント群について、
//! 条件評価とフィールド更新を実装し、実処理は名前付きシーム
//! （`ConvexListSeams`）へ委ねる形で記述する。

/// エージェント実処理へのシーム。未移植の実処理を差し込む口。
pub trait ConvexListSeams {
    /// リストへ項目を挿入する（経路 A）。項目と、その 4 バイト目の値を渡す。
    fn insert_list_a(&mut self, item: u32, payload: u32);
    /// リストへ項目を挿入する（経路 B）。
    fn insert_list_b(&mut self, item: u32);
    /// 点を取り除く。
    fn remove_point(&mut self, item: i32);
    /// 期待値つきの値設定。
    fn set_value_if_expected(&mut self, a: f32, b: f32, c: i32);
    /// 通常の値設定。
    fn set_value_plain(&mut self, a: f32, b: f32, c: i32);
    /// 一致する全項目を解放する。
    fn remove_all_matching(&mut self, item: i32);
    /// 潜在的接触として追加する。
    fn add_potential(&mut self, item: i32);
    /// 番号でスロットを消去する。
    fn clear_slot_by_id(&mut self, item: i32);
    /// 接触項目を全て解放する。
    fn release_all_entries(&mut self, input: u32);
    /// 指定状態で接触項目を解放する。
    fn release_entries(&mut self, state: u32, collidable: u32, arg: u32);
    /// 無効化を通知する。
    fn invalidate(&mut self, flag: i32);
    /// エージェントの仮想スロット 14 を呼び、結果を返す。
    fn agent_virtual14(&mut self, agent: u32) -> i32;
    /// ローカルレコードを使って振り分ける。
    fn dispatch_local(&mut self, record: &LocalDispatchRecord, result: i32);
}

/// 振り分け用ローカルレコード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalDispatchRecord {
    /// 引数 1。
    pub field00: i32,
    /// エージェントポインタ相当。
    pub field04: i32,
    /// 引数 3。
    pub field10: i32,
    /// オブジェクトのオフセット 8 の値。
    pub field14: u32,
    /// 引数 4。
    pub field18: i32,
}

/// 凸リストエージェントの状態。
#[derive(Clone, Debug, Default)]
pub struct ConvexListAgent {
    /// オフセット 8 の衝突可能体識別子。
    pub collidable_id: u32,
    /// オフセット 0x30 の接触リスト項目数。
    pub contact_count: i32,
    /// オフセット 0x3c の浮動小数点フィールド。
    pub field_3c: f32,
    /// オフセット 0x80 の状態値。
    pub state80: u32,
    /// オフセット 0x84 の経路切り替えフラグ。
    pub use_alternate_path: bool,
    /// オフセット 0x86 のバイト値。
    pub field_86: u8,
}

impl ConvexListAgent {
    /// フラグが偽のときだけ、リスト A へ挿入する。
    pub fn add_item_a(&self, seams: &mut dyn ConvexListSeams, item: u32, payload: u32) {
        if !self.use_alternate_path {
            seams.insert_list_a(item, payload);
        }
    }
    /// フラグが真なら点除去、偽ならリスト B へ挿入する。
    pub fn add_item_b(&self, seams: &mut dyn ConvexListSeams, item: i32) {
        if self.use_alternate_path {
            seams.remove_point(item);
        } else {
            seams.insert_list_b(item as u32);
        }
    }
    /// フラグで値設定の経路を選ぶ。
    pub fn set_value(&self, seams: &mut dyn ConvexListSeams, a: f32, b: f32, c: i32) {
        if self.use_alternate_path {
            seams.set_value_if_expected(a, b, c);
        } else {
            seams.set_value_plain(a, b, c);
        }
    }
    /// フラグが真のときだけ全一致解放を行う。
    pub fn remove_matching(&self, seams: &mut dyn ConvexListSeams, item: i32) {
        if self.use_alternate_path {
            seams.remove_all_matching(item);
        }
    }
    /// フラグが真のときだけ潜在的接触として追加する。
    pub fn add_potential(&self, seams: &mut dyn ConvexListSeams, item: i32) {
        if self.use_alternate_path {
            seams.add_potential(item);
        }
    }
    /// フラグが真のときだけスロットを消去する。
    pub fn clear_slot(&self, seams: &mut dyn ConvexListSeams, item: i32) {
        if self.use_alternate_path {
            seams.clear_slot_by_id(item);
        }
    }
    /// 無条件に解放し、項目数を 0 にしてフラグを真にする。
    pub fn flush_and_mark(&mut self, seams: &mut dyn ConvexListSeams, arg: i32) {
        seams.release_entries(self.state80, self.collidable_id, arg as u32);
        self.contact_count = 0;
        self.use_alternate_path = true;
    }
    /// 入力に対する処理。経路で解放方法を切り替え、最後に無効化する。
    pub fn process_input(&self, seams: &mut dyn ConvexListSeams, input: u32) {
        if self.use_alternate_path {
            seams.release_all_entries(input);
        } else {
            seams.release_entries(self.state80, self.collidable_id, input);
        }
        seams.invalidate(1);
    }
    /// フラグが偽のときだけローカルレコードを作って振り分ける。
    pub fn dispatch_with_agent(
        &self,
        seams: &mut dyn ConvexListSeams,
        arg1: i32,
        agent_ptr: i32,
        arg3: i32,
        arg4: i32,
    ) {
        if !self.use_alternate_path {
            let record = LocalDispatchRecord {
                field00: arg1,
                field04: agent_ptr,
                field10: arg3,
                field14: self.collidable_id,
                field18: arg4,
            };
            let result = seams.agent_virtual14(agent_ptr as u32);
            seams.dispatch_local(&record, result);
        }
    }
    /// 状態を初期化し直す。解放、全消去、フィールドの再設定を行う。
    pub fn reset_state(&mut self, seams: &mut dyn ConvexListSeams, observed: u32, arg: u32) {
        seams.release_all_entries(arg);
        let _ = observed;
        self.use_alternate_path = false;
        self.contact_count = 0;
        self.field_3c = 0.0;
        self.field_86 = 0x19;
    }
}

/// 対称エージェント。2 つのボディの順序を入れ替えて構築する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymmetricAgent {
    /// 先に置かれるボディ（構築引数の 2 番目）。
    pub body_first: u32,
    /// 後に置かれるボディ（構築引数の 1 番目）。
    pub body_second: u32,
    /// 衝突入力の識別子。
    pub input: u32,
    /// 接触マネージャの識別子（任意）。
    pub manager: Option<u32>,
}

impl SymmetricAgent {
    /// ボディ順序を入れ替えて構築する。
    pub fn new(body_a: u32, body_b: u32, input: u32, manager: Option<u32>) -> Self {
        Self {
            body_first: body_b,
            body_second: body_a,
            input,
            manager,
        }
    }
}

/// 生成されるエージェントの種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatedAgentKind {
    /// 対称エージェント。
    Symmetric,
    /// 通常エージェント。
    Plain,
    /// 予測つきエージェント。
    Predictive,
}

/// 凸リストエージェントの生成。フィルタ結果で種類を選ぶ。
/// マネージャが無い場合は通常エージェントをマネージャ無しで作る。
pub fn create_convex_list_agent(
    filter_result: Option<i32>,
    has_manager: bool,
    body_a: u32,
    body_b: u32,
    input: u32,
    manager: Option<u32>,
) -> Option<(CreatedAgentKind, SymmetricAgent)> {
    if has_manager {
        match filter_result {
            Some(0) => {
                return Some((
                    CreatedAgentKind::Symmetric,
                    SymmetricAgent::new(body_a, body_b, input, manager),
                ))
            }
            Some(1) => {
                return Some((
                    CreatedAgentKind::Plain,
                    SymmetricAgent {
                        body_first: body_a,
                        body_second: body_b,
                        input,
                        manager,
                    },
                ))
            }
            Some(2) => {
                return Some((
                    CreatedAgentKind::Predictive,
                    SymmetricAgent {
                        body_first: body_a,
                        body_second: body_b,
                        input,
                        manager,
                    },
                ))
            }
            _ => return None,
        }
    }
    Some((
        CreatedAgentKind::Plain,
        SymmetricAgent {
            body_first: body_a,
            body_second: body_b,
            input,
            manager: None,
        },
    ))
}

/// 5 引数の実体関数への末尾転送シームをそのまま呼ぶ。
pub fn forward_to_agent_factory(
    seam: &dyn Fn(u32, u32, u32, u32, u32) -> u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
) -> u32 {
    seam(a, b, c, d, e)
}

/// 子形状コレクタで集める処理への転送。引数の先頭 2 つを入れ替えて呼ぶ。
pub fn collect_with_swapped_bodies(
    seam: &mut dyn FnMut(u32, u32, u32, i32),
    first_named_b: u32,
    second_named_a: u32,
    c: u32,
    filter: i32,
) {
    seam(second_named_a, first_named_b, c, filter);
}

/// 2 ボディ処理の制御流れ（プロファイル記録は名前付きシーム）。
/// フラグ問い合わせが真なら直接処理、偽なら最近接問い合わせを行い、
/// 距離が最小距離より大きい場合は点を追加し、そうでなければ直接処理する。
pub trait PairProcessingSeams {
    /// プロファイル区間を開始する。
    fn profile_begin(&mut self, name: &str);
    /// 凸包を使うべきかのフラグ問い合わせ。
    fn flag_query(&mut self, a: u32, b: u32, input: u32) -> bool;
    /// 最近接問い合わせ。ヒットしたら (距離, 最小距離) を返す。
    fn closest_query(&mut self, a: u32, b: u32, input: u32) -> Option<(f32, f32)>;
    /// 点コレクタへ点を追加する。
    fn add_point(&mut self, a: u32, b: u32, input: u32, collector: u32);
    /// 凸リストとしての直接処理。
    fn process_direct(&mut self, a: u32, b: u32, input: u32, collector: u32);
}

/// 2 ボディ処理の中核制御流れ。
pub fn process_body_pair(
    seams: &mut dyn PairProcessingSeams,
    a: u32,
    b: u32,
    input: u32,
    collector: u32,
) {
    seams.profile_begin("pair");
    if seams.flag_query(a, b, input) {
        seams.profile_begin("direct");
        seams.process_direct(a, b, input, collector);
    } else if let Some((distance, min_distance)) = seams.closest_query(a, b, input) {
        if distance > min_distance {
            seams.add_point(a, b, input, collector);
        } else {
            seams.profile_begin("direct");
            seams.process_direct(a, b, input, collector);
        }
    }
    seams.profile_begin("end");
}

/// 凸包チェックつき処理の中核制御流れ。
/// 形状テストがヒットした場合だけ子形状処理を行う。
pub fn process_with_hull_check(
    profile: &mut dyn FnMut(&str),
    test: &mut dyn FnMut(u32, u32, u32) -> bool,
    process_children: &mut dyn FnMut(u32, u32, u32, u32),
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    profile("check_hull");
    if test(a, b, c) {
        profile("children");
        process_children(a, b, c, d);
    }
    profile("end");
}
