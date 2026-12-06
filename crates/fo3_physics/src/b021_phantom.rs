//! B021 ドラフト: キャッシング形状ファントムとワールド保守。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 衝突可能体トークン（台帳 G291）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Collidable {
    /// トークン
    pub token: usize,
}

/// 衝突エージェントのシーム（台帳 G291:7）。
pub trait CollisionAgent {
    /// エージェント処理を行う。
    fn process_agent(
        &mut self,
        own: &Collidable,
        other: &Collidable,
        input: usize,
        output: &mut Vec<usize>,
    );
}

/// 衝突詳細（台帳 G291:7）。
pub struct CollisionDetail<'a> {
    /// エージェント
    pub agent: &'a mut dyn CollisionAgent,
    /// 相手の衝突可能体
    pub collidable: &'a Collidable,
}

/// 衝突エージェントのディスパッチ（台帳 G291:7）。
/// 入力がなければワールドの衝突入力を使い、詳細を後ろから順に
/// エージェントへ渡す。
pub fn dispatch_collision_agents(
    own: &Collidable,
    details: &mut [CollisionDetail],
    world_collision_input: usize,
    input: Option<usize>,
    output: &mut Vec<usize>,
) {
    let input = match input {
        Some(i) => i,
        None => world_collision_input,
    };
    for i in (0..details.len()).rev() {
        let detail = &mut details[i];
        detail.agent.process_agent(own, detail.collidable, input, output);
    }
}

/// 衝突可能体を含むか（台帳 G291:8）。
/// 詳細列を先頭から走査し、一致すれば真を返す。
pub fn contains_collidable(details: &[Collidable], target: &Collidable) -> bool {
    for detail in details {
        if detail == target {
            return true;
        }
    }
    false
}

/// リスナのシーム（台帳 G291:9）。
pub trait WorldListener {
    /// ビジタを受け取る。
    fn visit(&mut self, visitor: &Visitor);
}

/// ビジタ（台帳 G291:9）。参照数 1 で構築される。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Visitor {
    /// 参照数
    pub reference_count: i32,
    /// テーブルトークン
    pub vtable: usize,
}

/// ビジタのテーブルトークン（台帳 G291:9）。
pub const VISITOR_TABLE_TOKEN: usize = 0x00e7_d9c4;

/// 所有オブジェクト（台帳 G291:9）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnedObject {
    /// トークン
    pub token: usize,
    /// オフセット 0x00 の値
    pub field_at_0x00: i32,
}

/// リスナエントリ（台帳 G291:9）。
pub struct ListenerEntry<'a> {
    /// 対象オブジェクトのトークン
    pub object: usize,
    /// リスナ（なしの場合もある）
    pub listener: Option<&'a mut dyn WorldListener>,
}

/// 所有オブジェクトのリスナ除去（台帳 G291:9）。
/// 対象の先頭フィールドが 0 なら何もしない。エントリを後ろから
/// 探し、見つかれば通知（真）、ビジタ訪問、末尾要素との詰め替えを
/// 行い、見つからなければ通知（偽）で終わる。
pub fn remove_owned_listener(
    entries: &mut Vec<ListenerEntry>,
    owned: &OwnedObject,
    notify_all: fn(usize, bool),
) {
    let visitor = Visitor {
        reference_count: 1,
        vtable: VISITOR_TABLE_TOKEN,
    };
    if owned.field_at_0x00 == 0 {
        return;
    }
    for i in (0..entries.len()).rev() {
        if entries[i].object == owned.token {
            notify_all(owned.token, true);
            if let Some(listener) = &mut entries[i].listener {
                listener.visit(&visitor);
            }
            entries.swap_remove(i);
            return;
        }
    }
    notify_all(owned.token, false);
}

/// 問い合わせ情報（台帳 G291:10）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryInfo {
    /// 種別（1 が入る）
    pub kind: i32,
    /// 所有ワールドトークン
    pub owning_world: usize,
}

/// 問い合わせワールドトークン（台帳 G291:10）。
pub const QUERY_WORLD_TOKEN: usize = 0x00e7_d9c4;

/// ペアオブジェクトのシーム（台帳 G291:10）。
pub trait PairObject {
    /// 0x20 番仮想呼び出し。
    fn virtual20(&self, self_plus_0x10: usize, data: usize, buffer: &[i32; 20], query: &QueryInfo);
}

/// ペア（台帳 G291:10）。
pub struct DetailPair<'a> {
    /// オブジェクト
    pub object: &'a dyn PairObject,
    /// データトークン
    pub data: usize,
}

/// 衝突詳細の問い合わせ（台帳 G291:10）。
/// コンテナ +0x6c の元データから 0x50 バイトをバッファへ写し、
/// 問い合わせを組み立てて各ペアへ順に渡す。
pub fn query_collision_details(
    read_block: fn(usize) -> [i32; 20],
    source_token: usize,
    self_token: usize,
    pairs: &[DetailPair],
) {
    let buffer = read_block(source_token);
    let query = QueryInfo {
        kind: 1,
        owning_world: QUERY_WORLD_TOKEN,
    };
    for pair in pairs {
        pair.object
            .virtual20(self_token + 0x10, pair.data, &buffer, &query);
    }
}

/// 統計コレクタのシーム（台帳 G291:11）。
pub trait StatisticsCollector {
    /// 開始
    fn begin(&mut self, name_token: usize, kind: i32, self_token: usize);
    /// 基本分の加算（台帳 G291:11 の前段呼び出し相当）
    fn add_base(&mut self);
    /// メモリ使用量の申告
    fn memory(&mut self, name_token: usize, unit: i32, details_token: usize, used: i32, allocated: i32);
    /// 子の申告
    fn child(&mut self, name_token: usize, unit: i32, agent: usize);
    /// 終了
    fn end(&mut self);
}

/// 統計申告用の詳細（台帳 G291:11）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentDetail {
    /// エージェントトークン
    pub agent: usize,
}

/// 統計への追加（台帳 G291:11）。
/// 開始、基本加算、容量が負でなければ使用量申告
/// （使用・確保とも件数×8）、各詳細の子申告、終了の順に行う。
pub fn add_to_statistics_collector(
    collector: &mut dyn StatisticsCollector,
    self_token: usize,
    details_token: usize,
    capacity: i32,
    details: &[AgentDetail],
) {
    collector.begin(0x00e8_01c8, 2, self_token);
    collector.add_base();
    if (capacity as u32 & 0x8000_0000) == 0 {
        let mut allocated = capacity & 0x3fff_ffff;
        allocated += allocated;
        allocated += allocated;
        allocated += allocated;
        let mut used = details.len() as i32;
        used += used;
        used += used;
        used += used;
        collector.memory(0x00e8_01bc, 8, details_token, used, allocated);
    }
    for detail in details {
        collector.child(0x00e7_eb64, 8, detail.agent);
    }
    collector.end();
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_checks() {
        let a = Collidable { token: 1 };
        let b = Collidable { token: 2 };
        assert!(contains_collidable(&[a, b], &b));
        assert!(!contains_collidable(&[a], &b));
    }
}
