//! 凸形状リストエージェントの子形状解決と転送ラッパ群。

/// オブジェクトを指す識別子。
pub type ObjectId = usize;

/// 向き付き箱の構成要素。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrientedBox {
    /// 中心
    pub centre: [f32; 3],
    /// 広がり
    pub extent: [f32; 3],
    /// 軸行列
    pub axes: [[f32; 3]; 3],
}

impl OrientedBox {
    /// 中心・広がり・軸から向き付き箱を組み立てる。
    pub fn construct(&mut self, centre: [f32; 3], extent: [f32; 3], axes: [[f32; 3]; 3]) {
        self.centre = centre;
        self.extent = extent;
        self.axes = axes;
    }
}

/// 対象の呼び出し口へ整数をそのまま渡す。
pub fn invoke_target(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// 無引数の仮想呼び出し口を実行する。
pub fn invoke_virtual_no_arg(target: &mut dyn FnMut()) {
    target();
}

/// 整数引数つきの仮想呼び出し口を実行する。
pub fn invoke_virtual_with_int(target: &mut dyn FnMut(i32), arg: i32) {
    target(arg);
}

/// フラグバイトが 0x20 を含む場合は何もせず、含まない場合は登録処理を行う。
/// 登録では種別名の通知、登録シームの呼び出し、後処理の順に実行する。
pub fn register_agent_if_not_flagged(
    flag_byte: u8,
    object_plus_10: ObjectId,
    context: ObjectId,
    notify_name: &mut dyn FnMut(&str),
    register: &mut dyn FnMut(ObjectId, ObjectId),
    finish: &mut dyn FnMut(),
) {
    if flag_byte & 0x20 != 0 {
        return;
    }
    notify_name("hkConvexListAgent3");
    register(object_plus_10, context);
    finish();
}

/// フラグが立っていない場合だけ内部状態へ文脈を渡す。
pub fn call_inner_if_not_flagged(flag_byte: u8, target: &mut dyn FnMut(ObjectId), context: ObjectId) {
    if flag_byte & 0x20 == 0 {
        target(context);
    }
}

/// スタック引数束。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackCallArgs {
    /// 対象のフラグバイト
    pub flag_byte: u8,
    /// 対象オブジェクト
    pub object_plus_10: ObjectId,
    /// 第1実数
    pub first: f32,
    /// 第2実数
    pub second: f32,
    /// 第3整数
    pub third: i32,
}

/// フラグが立っていない場合だけ引数束を内部状態へ渡す。
pub fn call_inner_with_stack_args(args: &StackCallArgs, target: &mut dyn FnMut(ObjectId, f32, f32, i32)) {
    if args.flag_byte & 0x20 == 0 {
        target(args.object_plus_10, args.first, args.second, args.third);
    }
}

/// 入力記録を作ってから対象のフラグへ 0x20 を立て、他のビットは 0xbf で残す対象ビットのみ消す。
pub fn set_flag_after_dispatch_record(
    make_record: &mut dyn FnMut(i32, i32, ObjectId),
    arg1: i32,
    arg2: i32,
    object: ObjectId,
    flag_byte: &mut u8,
) {
    make_record(arg1, arg2, object);
    *flag_byte = (*flag_byte & 0xbf) | 0x20;
}

/// ディスパッチャへの登録記録。関数表と 2 つの種別番号の組。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AgentEntry {
    /// 第1種別
    pub first_type: i32,
    /// 第2種別
    pub second_type: i32,
}

/// 関数表を初期化シームで作り、(1, 0x15) と (0x15, 0x15) の 2 件を登録する。
pub fn register_agent3_entries(register: &mut dyn FnMut(AgentEntry)) {
    register(AgentEntry { first_type: 1, second_type: 0x15 });
    register(AgentEntry { first_type: 0x15, second_type: 0x15 });
}

/// 値ブロックの変化通知まわりの入出力。
pub struct ValueChangeBlock {
    /// 時刻フィールド
    pub time: f32,
    /// 識別子フィールド
    pub id: u32,
    /// 先頭ワード（タグ書き込み先）
    pub first_word: u32,
    /// 値ブロック
    pub value_box: OrientedBox,
    /// 出力先（0 で無し）
    pub output: ObjectId,
    /// 通知へ渡す追加データの識別子
    pub extra_id: ObjectId,
}

/// 時刻が変わった場合だけ通知と値ブロックの再構築を行い、タグを書き、
/// 出力先があれば 0x1008 バイトのコピーシームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn container_on_value_change(
    source: &mut ValueChangeBlock,
    destination_time: f32,
    destination_box: &mut OrientedBox,
    destination_id: ObjectId,
    tag: u32,
    notify: &mut dyn FnMut(u32, ObjectId),
    copy_out: &mut dyn FnMut(ObjectId, ObjectId, usize),
) {
    if source.time != destination_time {
        notify(source.id, source.extra_id);
        destination_box.construct(source.value_box.centre, source.value_box.extent, source.value_box.axes);
    }
    source.first_word = tag;
    let output = source.output;
    if output != 0 {
        copy_out(output, destination_id, 0x1008);
    }
}

/// 衝突ボディの要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CdBodySummary {
    /// 形状種別
    pub shape_type: i32,
    /// 運動状態の識別子
    pub motion: ObjectId,
    /// 形状の識別子
    pub shape: ObjectId,
    /// 形状キー
    pub key: i32,
    /// 親ボディがあるか
    pub has_parent: bool,
}

/// GSK キャッシュの要約。
#[derive(Clone, Debug, PartialEq)]
pub struct GskCacheSummary {
    /// 頂点キー列
    pub vertices: Vec<i32>,
    /// A 側の次元
    pub dimension_a: usize,
    /// B 側の次元
    pub dimension_b: usize,
}

/// 子形状の解決結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedBody {
    /// 使うボディ
    pub body: CdBodySummary,
    /// ラッパを使ったか
    pub wrapped: bool,
}

/// 1 体分の子形状解決。種別が 0x15 の場合だけキー列の一致を検査し、
/// キーで引いた子形状へ差し替える。不一致なら None（呼び出し側が異常を返す）。
pub fn resolve_child_body(
    body: &CdBodySummary,
    cache: &GskCacheSummary,
    start: usize,
    count: usize,
    get_shape_for_key: &dyn Fn(i32) -> ObjectId,
) -> Option<ResolvedBody> {
    if body.shape_type != 0x15 {
        return Some(ResolvedBody { body: *body, wrapped: false });
    }
    let key = cache.vertices[start] >> 8;
    for i in 1..count {
        if (cache.vertices[start + i] >> 8) != key {
            return None;
        }
    }
    let shape = get_shape_for_key(key);
    Some(ResolvedBody {
        body: CdBodySummary { shape_type: body.shape_type, motion: body.motion, shape, key, has_parent: true },
        wrapped: true,
    })
}

/// 凸リストの子同士の処理。キーが揃わない場合は異常フラグを立てて -1 を返す。
#[allow(clippy::too_many_arguments)]
pub fn process_convex_list_children(
    invalid_cache: &mut i32,
    body_a: &CdBodySummary,
    body_b: &CdBodySummary,
    cache: &GskCacheSummary,
    get_shape_for_key: &dyn Fn(i32) -> ObjectId,
    process: &mut dyn FnMut(&CdBodySummary, &CdBodySummary) -> u16,
) -> i32 {
    let resolved_a = match resolve_child_body(body_a, cache, 0, cache.dimension_a, get_shape_for_key) {
        Some(r) => r.body,
        None => {
            *invalid_cache = 1;
            return -1;
        }
    };
    let resolved_b = match resolve_child_body(body_b, cache, cache.dimension_a, cache.dimension_b, get_shape_for_key) {
        Some(r) => r.body,
        None => {
            *invalid_cache = 1;
            return -1;
        }
    };
    process(&resolved_a, &resolved_b) as i32
}

/// 凸リストの線形キャスト。キーが揃わない場合は異常フラグを立てて 1 を返す。
#[allow(clippy::too_many_arguments)]
pub fn process_convex_list_linear_cast(
    invalid_cache: &mut i32,
    body_a: &CdBodySummary,
    body_b: &CdBodySummary,
    cache: &GskCacheSummary,
    get_shape_for_key: &dyn Fn(i32) -> ObjectId,
    process: &mut dyn FnMut(&CdBodySummary, &CdBodySummary) -> i32,
) -> i32 {
    let resolved_a = match resolve_child_body(body_a, cache, 0, cache.dimension_a, get_shape_for_key) {
        Some(r) => r.body,
        None => {
            *invalid_cache = 1;
            return 1;
        }
    };
    let resolved_b = match resolve_child_body(body_b, cache, cache.dimension_a, cache.dimension_b, get_shape_for_key) {
        Some(r) => r.body,
        None => {
            *invalid_cache = 1;
            return 1;
        }
    };
    process(&resolved_a, &resolved_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(shape_type: i32) -> CdBodySummary {
        CdBodySummary { shape_type, motion: 1, shape: 2, key: 0, has_parent: false }
    }

    #[test]
    fn resolve_non_collection_passthrough() {
        let cache = GskCacheSummary { vertices: vec![0x100], dimension_a: 1, dimension_b: 0 };
        let r = resolve_child_body(&body(3), &cache, 0, 1, &|_| 99).unwrap();
        assert!(!r.wrapped);
    }

    #[test]
    fn resolve_collection_key_mismatch() {
        let cache = GskCacheSummary { vertices: vec![0x100, 0x200], dimension_a: 2, dimension_b: 0 };
        assert!(resolve_child_body(&body(0x15), &cache, 0, 2, &|_| 99).is_none());
    }

    #[test]
    fn flag_set_after_record() {
        let mut flag = 0xffu8;
        let mut called = false;
        set_flag_after_dispatch_record(&mut |_, _, _| called = true, 1, 2, 3, &mut flag);
        assert!(called);
        assert_eq!(flag, 0xbf | 0x20);
    }
}
