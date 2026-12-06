//! B021 ドラフト: 旧式レポート接触マネージャ。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 接触状態データ（台帳 G256:2）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CollisionStateData {
    /// オフセット 0x04 の値
    pub field_at_0x04: i32,
    /// オフセット 0x0c のフラグ
    pub flag_c: bool,
    /// オフセット 0x0d のフラグ
    pub flag_d: bool,
    /// オフセット 0x0e のフラグ
    pub flag_e: bool,
    /// オフセット 0x0f のフラグ
    pub flag_f: bool,
}

/// 衝突ボディ（台帳 G256:2）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CollisionBody {
    /// オフセット 0x00 の値
    pub field_at_0x00: i32,
    /// オフセット 0x1f4 のリスナ有無ワード
    pub listener_word_at_0x1f4: u16,
}

/// 接触点（台帳 G256:2）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CollisionPoint {
    /// オフセット 0x1c の値
    pub field_at_0x1c: i32,
    /// オフセット 0x20 の結果値
    pub field_at_0x20: i32,
}

/// レポート接触オーナのシーム（台帳 G256:2）。
pub trait ReportContactSeams {
    /// 接触点を構築する。
    fn build_point(
        &mut self,
        word: u16,
        a2: i32,
        a3: i32,
        state: &CollisionStateData,
        a5: f32,
        a6: i32,
        a7: i32,
        body: &CollisionBody,
        out_state: &CollisionStateData,
    ) -> CollisionPoint;
    /// 接触点を処理キューへ入れる。
    fn enqueue_point(&mut self, queue_token: usize, point: &CollisionPoint);
    /// ボディ側リスナへ通知する。
    fn notify_body(&mut self, body: &CollisionBody, point: &CollisionPoint);
    /// 0x20 番仮想呼び出し。
    fn virtual20(&mut self, arg: i32, out_state: &CollisionStateData);
}

/// レポート接触オーナ（台帳 G256:2）。
#[derive(Debug, Clone, Copy)]
pub struct ReportContactOwner {
    /// オフセット 0x0c のキュートークン
    pub queue_at_0x0c: usize,
    /// オフセット 0x10 のボディ A
    pub body_a: CollisionBody,
    /// オフセット 0x14 のボディ B
    pub body_b: CollisionBody,
}

/// 接触の報告（台帳 G256:2）。
/// 出力状態のフラグを C, E, D, F の順に初期化し、接触点を構築して
/// キューへ入れ、リスナを持つボディへ順に通知する。結果値が 1 なら
/// 仮想呼び出しへ回し、そうでなければボディ先頭へ結果を写して返す。
#[allow(clippy::too_many_arguments)]
pub fn report_contact(
    owner: &ReportContactOwner,
    seams: &mut dyn ReportContactSeams,
    word: u16,
    a2: i32,
    a3: i32,
    state: &CollisionStateData,
    a5: f32,
    a6: i32,
    a7: i32,
    body: &mut CollisionBody,
    out_state: &mut CollisionStateData,
) -> i32 {
    out_state.flag_c = false;
    out_state.flag_e = false;
    out_state.flag_d = false;
    out_state.flag_f = true;
    let point = seams.build_point(word, a2, a3, state, a5, a6, a7, body, out_state);
    seams.enqueue_point(owner.queue_at_0x0c, &point);
    if owner.body_a.listener_word_at_0x1f4 != 0 {
        seams.notify_body(&owner.body_a, &point);
    }
    if owner.body_b.listener_word_at_0x1f4 != 0 {
        seams.notify_body(&owner.body_b, &point);
    }
    if 1 == point.field_at_0x20 {
        seams.virtual20(state.field_at_0x04, out_state);
        return point.field_at_0x20;
    }
    body.field_at_0x00 = point.field_at_0x1c;
    point.field_at_0x20
}

/// 接触通知のエンティティ（台帳 G256:3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactEntity {
    /// エンティティトークン
    pub token: usize,
    /// オフセット 0x1f4 のリスナ有無ワード
    pub listener_word_at_0x1f4: u16,
}

/// 接触レコード（台帳 G256:3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContactRecord {
    /// フラグ
    pub flags: u16,
    /// オフセット 0x04（0 初期化）
    pub field_at_0x04: i32,
    /// エンティティ A
    pub entity_a: usize,
    /// エンティティ B
    pub entity_b: usize,
    /// オーナトークン
    pub owner: usize,
    /// 状態値
    pub state: u32,
}

/// 接触通知のシーム（台帳 G256:3）。
pub trait NotifyContactSeams {
    /// ワールドへ接触を登録する。
    fn register_contact(&mut self, world: usize, contact: &ContactRecord);
    /// エンティティ側リスナへ通知する。
    fn notify_entity(&mut self, entity: &ContactEntity, contact: &ContactRecord);
}

/// 接触の通知（台帳 G256:3）。
/// レコードを組み立ててワールドへ登録し、リスナを持つ
/// エンティティへ A, B の順に通知する。
pub fn notify_contact(
    seams: &mut dyn NotifyContactSeams,
    world: usize,
    owner_token: usize,
    entity_a: &ContactEntity,
    entity_b: &ContactEntity,
    flags: u16,
    state: u32,
) {
    let contact = ContactRecord {
        flags,
        field_at_0x04: 0,
        entity_a: entity_a.token,
        entity_b: entity_b.token,
        owner: owner_token,
        state,
    };
    seams.register_contact(world, &contact);
    if entity_a.listener_word_at_0x1f4 != 0 {
        seams.notify_entity(entity_a, &contact);
    }
    if entity_b.listener_word_at_0x1f4 != 0 {
        seams.notify_entity(entity_b, &contact);
    }
}

/// 単独オブジェクトのテーブル トークン（台帳 G256:4）。
pub const STANDALONE_TABLE_TOKEN: usize = 0x010c_c8bc;

/// 単独オブジェクト（台帳 G256:4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StandaloneObject {
    /// フラグ（1 が入る）
    pub flag: i32,
    /// テーブルトークン
    pub vtable: usize,
    /// データトークン
    pub data: usize,
}

/// 単独オブジェクトの構築（台帳 G256:4）。
/// フラグ 1、テーブル、データの順に書く。
pub fn build_standalone_object(data: usize) -> StandaloneObject {
    StandaloneObject {
        flag: 1,
        vtable: STANDALONE_TABLE_TOKEN,
        data,
    }
}

/// 調整済みソースのビュー（台帳 G256:5）。
pub trait AdjustedSource {
    /// 調整済みデータのトークンを得る。
    fn adjusted_data(&self) -> usize;
}

/// 要素レコード（台帳 G256:5）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ElementRecord {
    /// 確保バイト数
    pub allocated_bytes: usize,
    /// オーナ値で初期化される第1フィールド
    pub owner_value: i32,
    /// 第1データ
    pub first_data: usize,
    /// 第2データ
    pub second_data: usize,
}

impl ElementRecord {
    /// 要素の初期化（台帳 G256:5 の後段呼び出し相当）。
    pub fn initialize(&mut self, owner_value: i32, first_data: usize, second_data: usize) {
        self.owner_value = owner_value;
        self.first_data = first_data;
        self.second_data = second_data;
    }
}

/// 要素ヒープのシーム（台帳 G256:5）。
pub trait ElementHeap {
    /// 要素を 1 件確保し、その記録への参照を返す。
    fn allocate(&mut self, size: usize, kind: u32) -> &mut ElementRecord;
}

/// 要素ファクトリ（台帳 G256:5）。
#[derive(Debug, Clone, Copy)]
pub struct ElementFactory {
    /// オフセット 0x0c のオーナ値
    pub owner_value_at_0x0c: i32,
}

/// 要素の生成（台帳 G256:5）。
/// 両ソースの調整済みデータを先に取り、ヒープから 0x1c バイトを
/// 種別 0x22 で確保し、確保バイト数を書いてから初期化する。
pub fn create_element(
    factory: &ElementFactory,
    heap: &mut dyn ElementHeap,
    first: &dyn AdjustedSource,
    second: &dyn AdjustedSource,
) {
    let first_data = first.adjusted_data();
    let second_data = second.adjusted_data();
    let element = heap.allocate(0x1c, 0x22);
    element.allocated_bytes = 0x1c;
    element.initialize(factory.owner_value_at_0x0c, first_data, second_data);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Seams {
        built: i32,
        v20: bool,
    }
    impl ReportContactSeams for Seams {
        fn build_point(
            &mut self,
            _w: u16,
            _a: i32,
            _b: i32,
            _s: &CollisionStateData,
            _f: f32,
            _g: i32,
            _h: i32,
            _body: &CollisionBody,
            _o: &CollisionStateData,
        ) -> CollisionPoint {
            CollisionPoint { field_at_0x1c: 55, field_at_0x20: self.built }
        }
        fn enqueue_point(&mut self, _q: usize, _p: &CollisionPoint) {}
        fn notify_body(&mut self, _b: &CollisionBody, _p: &CollisionPoint) {}
        fn virtual20(&mut self, _a: i32, _o: &CollisionStateData) {
            self.v20 = true;
        }
    }

    #[test]
    fn report_contact_flag_init_and_copyback() {
        let owner = ReportContactOwner {
            queue_at_0x0c: 1,
            body_a: CollisionBody::default(),
            body_b: CollisionBody::default(),
        };
        let mut seams = Seams { built: 7, v20: false };
        let state = CollisionStateData::default();
        let mut body = CollisionBody::default();
        let mut out = CollisionStateData::default();
        let r = report_contact(
            &owner, &mut seams, 0, 0, 0, &state, 0.0, 0, 0, &mut body, &mut out,
        );
        assert_eq!(r, 7);
        assert!(out.flag_f && !out.flag_c && !out.flag_d && !out.flag_e);
        assert_eq!(body.field_at_0x00, 55);
        assert!(!seams.v20);
    }

    #[test]
    fn report_contact_result_one_goes_virtual() {
        let owner = ReportContactOwner {
            queue_at_0x0c: 1,
            body_a: CollisionBody::default(),
            body_b: CollisionBody::default(),
        };
        let mut seams = Seams { built: 1, v20: false };
        let state = CollisionStateData::default();
        let mut body = CollisionBody::default();
        let mut out = CollisionStateData::default();
        let r = report_contact(
            &owner, &mut seams, 0, 0, 0, &state, 0.0, 0, 0, &mut body, &mut out,
        );
        assert_eq!(r, 1);
        assert!(seams.v20);
        assert_eq!(body.field_at_0x00, 0);
    }

    #[test]
    fn standalone_object_values() {
        let o = build_standalone_object(0x1234);
        assert_eq!(o.flag, 1);
        assert_eq!(o.vtable, STANDALONE_TABLE_TOKEN);
        assert_eq!(o.data, 0x1234);
    }

}
