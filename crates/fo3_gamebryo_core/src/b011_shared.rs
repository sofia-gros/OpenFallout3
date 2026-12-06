//! B011 ドラフト: テクスチャ集合のフェード計算、FaceGen データ取得、
//! 項目マネージャの種別ディスパッチ。
//!
//! 根拠はステップ1監査台帳の要素トレース。グローバル閾値は原典では
//! 名前付きグローバル定数であり、値が要素記録に無いものは入力として受ける。

/// テクスチャ集合のスロット付け替え (台帳 G051:147)。
/// 対象が null なら保持対象を使う。6スロットを走査し、参照を減らして
/// 0 になれば解放し、スロットを空にする。その後、対象へ6スロットを
/// 順に渡し、先頭スロットが非null なら追加の通知を呼ぶ。
pub struct TextureSetSlots {
    /// 6スロット (None は null)
    pub slots: [Option<u32>; 6],
    /// 保持対象 (対象が null の場合に使う番号)
    pub retained_target: u32,
}

/// 付け替え処理。参照カウント表と解放・通知はクロージャで受ける。
#[allow(clippy::too_many_arguments)]
pub fn texture_set_rebind<RC: FnMut(u32) -> i32 + ?Sized, FR: FnMut(u32) + ?Sized, AP: FnMut(u32, usize, &mut Option<u32>) + ?Sized, NT: FnMut(u32) + ?Sized>(
    set: &mut TextureSetSlots,
    target: Option<u32>,
    ref_counts: &mut RC,
    free_object: &mut FR,
    apply_to_target: &mut AP,
    notify_first: &mut NT,
) {
    let target = target.or(Some(set.retained_target));
    for i in 0..6 {
        if let Some(obj) = set.slots[i] {
            if ref_counts(obj) == 0 {
                free_object(obj);
            }
            set.slots[i] = None;
        }
    }
    if let Some(t) = target {
        // 第2ループはスロット自体を対象へ渡す (対象側がスロットへ書き戻す場合がある)。
        for j in 0..6 {
            let mut slot = set.slots[j];
            apply_to_target(t, j, &mut slot);
            set.slots[j] = slot;
        }
        if set.slots[0].is_some() {
            notify_first(t);
        }
    }
}

/// フェード係数その1 (台帳 G051:148)。
/// フラグ bit0 が立ち、終了閾値が正の場合だけ時間で減衰する。
/// 開始未満は 1.0、終了以上は 0.0、その間は 1 - min(正規化時刻, 1)。
pub fn texture_fade_factor_a(flags: u32, time: f32, fade_start: f32, fade_end: f32) -> f32 {
    let active = (flags & 1) > 0 && fade_end > 0.0;
    let mut result = 1.0f32;
    if active {
        if time < fade_start {
            result = 1.0;
        } else if time >= fade_end {
            result = 0.0;
        } else {
            let t = (time - fade_start) / (fade_end - fade_start);
            result = 1.0 - t.min(1.0);
        }
    }
    result
}

/// フェード係数その2 (台帳 G051:149)。
/// フェードアウト (bit 0x20000) が優先され、その場合は素の正規化時刻を使う。
/// フェードイン (bit 0x80) の場合は上限関数を通した値を使う。
#[allow(clippy::too_many_arguments)]
pub fn texture_fade_factor_b<CL: FnMut(f32, f32) -> f32 + ?Sized>(
    flags: u32,
    time: f32,
    in_start: f32,
    in_end: f32,
    out_start: f32,
    out_end: f32,
    clamp_fn: &mut CL,
) -> f32 {
    let fade_in_active = (flags & 0x80) > 0 && in_end > 0.0;
    let fade_out = (flags & 0x20000) > 0 && out_end > 0.0;
    let mut result = 1.0f32;
    if fade_out {
        if time < out_start {
            result = 1.0;
        } else if time >= out_end {
            result = 0.0;
        } else {
            result = (time - out_start) / (out_end - out_start);
            result = 1.0 - result.min(1.0);
        }
    } else if fade_in_active {
        if time < in_start {
            result = 1.0;
        } else if time >= in_end {
            result = 0.0;
        } else {
            result = (time - in_start) / (in_end - in_start);
            result = 1.0 - clamp_fn(1.0, result);
        }
    }
    result
}

/// FaceGen モーフデータの取得 (台帳 G053:2)。
/// 修飾が無効なら何もしない。モデルにモーフがあればストリーム集合を取得し、
/// 取得できなければ既定データ (サイズ12) を、できればそのデータとサイズを返す。
pub struct FaceGenMorphRequest {
    /// 修飾が有効か
    pub modifier_active: bool,
    /// モデルが存在するか
    pub has_model: bool,
    /// モデルがモーフを持つか
    pub model_has_morphs: bool,
    /// 既定データ番号
    pub default_data: u32,
}

/// 取得結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGenMorphOutput {
    /// データ番号
    pub data: u32,
    /// サイズ
    pub size: u32,
    /// フラグ (常に 0)
    pub flag: u8,
}

/// 取得処理。`fetch_streams` はモーフストリーム取得で、成功時 (データ, サイズ) を返す。
pub fn facegen_get_morph_data<F: FnMut() -> Option<(u32, u32)> + ?Sized>(
    request: &FaceGenMorphRequest,
    fetch_streams: &mut F,
) -> Option<FaceGenMorphOutput> {
    if !request.modifier_active {
        return None;
    }
    let mut fetched: Option<(u32, u32)> = None;
    if request.has_model && request.model_has_morphs {
        fetched = fetch_streams();
    }
    let (data, size) = match fetched {
        None => (request.default_data, 12),
        Some(pair) => pair,
    };
    Some(FaceGenMorphOutput { data, size, flag: 0 })
}

/// FaceGen ストリーム集合からの取得 (台帳 G053:4)。
/// インデックスとレコード列の範囲検査を行い、ストリーム・頂点数・形式・
/// ストライド・用途を返し、バッファ範囲検査後にデータ位置を計算する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGenStreamRecord {
    /// ストリーム番号 (0 は無し)
    pub stream: u32,
    /// 形式
    pub format: i32,
    /// 配列容量 (ストライドとして返る)
    pub array_capacity: i32,
    /// 用途
    pub usage: i32,
    /// バッファ番号
    pub buffer_index: u32,
    /// バッファ内先行要素数 (データ位置の加算量)
    pub value_before_count: u32,
}

/// バッファ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGenBuffer {
    /// データ開始位置 (番号でモデル化)
    pub data_start: u32,
    /// サイズ
    pub size: u32,
}

/// 取得結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceGenStreamOutput {
    /// データ位置
    pub data_pos: u32,
    /// ストリーム番号
    pub stream: u32,
    /// 頂点数
    pub vertex_count: u16,
    /// 形式
    pub format: i32,
    /// ストライド
    pub stride: i32,
    /// 用途
    pub usage: i32,
}

/// ストリーム取得。失敗条件は原典の順序通り。
pub fn facegen_get_stream(
    records: &[FaceGenStreamRecord],
    buffers: &[Option<FaceGenBuffer>],
    vertex_count: u16,
    buffer_count: u16,
    index: u32,
) -> Option<FaceGenStreamOutput> {
    if index as usize >= records.len() {
        return None;
    }
    let record = records[index as usize];
    if record.stream == 0 {
        return None;
    }
    if record.buffer_index > buffer_count as u32 {
        return None;
    }
    let buffer = buffers[record.buffer_index as usize]?;
    if buffer.size < record.value_before_count {
        return None;
    }
    Some(FaceGenStreamOutput {
        data_pos: buffer.data_start + record.value_before_count,
        stream: record.stream,
        vertex_count,
        format: record.format,
        stride: record.array_capacity,
        usage: record.usage,
    })
}

/// 項目マネージャの種別ディスパッチ (台帳 G051:152)。
/// 項目が null なら何もしない。種別が負でなければ種別 42/17/9/19 の
/// 対応リストへ追加と転送を行い、それ以外は何もしない。
/// 種別が負なら保留列を検索し、見つかれば他列から除いて保留列からも除く。
pub fn manager_dispatch_item<F: FnMut(u32, u32) + ?Sized, S: FnMut(u32) -> Option<u32> + ?Sized, R: FnMut(u32, u32) + ?Sized>(
    item: Option<(u32, i32)>,
    add_and_forward: &mut F,
    search_pending: &mut S,
    remove_other_and_pending: &mut R,
) {
    let Some((item_id, item_type)) = item else {
        return;
    };
    if item_type > -1 {
        match item_type {
            42 => add_and_forward(0, item_id),
            17 => add_and_forward(1, item_id),
            9 => add_and_forward(2, item_id),
            19 => add_and_forward(3, item_id),
            _ => {}
        }
    } else if let Some(position) = search_pending(item_id) {
        remove_other_and_pending(item_id, position);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_a_midpoint_is_half() {
        // 独立リテラル: 開始1・終了3・時刻2 → 正規化 0.5 → 結果 0.5。
        assert_eq!(texture_fade_factor_a(1, 2.0, 1.0, 3.0), 0.5);
        assert_eq!(texture_fade_factor_a(1, 0.5, 1.0, 3.0), 1.0);
        assert_eq!(texture_fade_factor_a(1, 3.0, 1.0, 3.0), 0.0);
        assert_eq!(texture_fade_factor_a(0, 2.0, 1.0, 3.0), 1.0);
    }

    #[test]
    fn fade_b_out_takes_priority() {
        // 独立リテラル: フェードアウト開始0・終了2・時刻1 → 1 - 0.5 = 0.5。
        let v = texture_fade_factor_b(0x20000 | 0x80, 1.0, 0.0, 4.0, 0.0, 2.0, &mut |a: f32, b: f32| a.min(b));
        assert_eq!(v, 0.5);
    }

    #[test]
    fn facegen_default_data_when_no_streams() {
        let req = FaceGenMorphRequest {
            modifier_active: true,
            has_model: false,
            model_has_morphs: false,
            default_data: 77,
        };
        let out = facegen_get_morph_data(&req, &mut || None).unwrap();
        assert_eq!(out.data, 77);
        assert_eq!(out.size, 12);
        assert_eq!(out.flag, 0);
    }

    #[test]
    fn facegen_inactive_returns_none() {
        let req = FaceGenMorphRequest {
            modifier_active: false,
            has_model: true,
            model_has_morphs: true,
            default_data: 77,
        };
        assert!(facegen_get_morph_data(&req, &mut || Some((1, 2))).is_none());
    }

    #[test]
    fn facegen_stream_rejects_oversized_buffer_index() {
        let records = [FaceGenStreamRecord {
            stream: 5,
            format: 1,
            array_capacity: 12,
            usage: 0,
            buffer_index: 9,
            value_before_count: 0,
        }];
        assert!(facegen_get_stream(&records, &[None], 100, 2, 0).is_none());
    }

    #[test]
    fn manager_dispatch_routes_type_42_to_list0() {
        let mut log = Vec::new();
        manager_dispatch_item(
            Some((55, 42)),
            &mut |list: u32, id: u32| log.push((list, id)),
            &mut |_| None,
            &mut |_, _| {},
        );
        assert_eq!(log, [(0, 55)]);
    }

    #[test]
    fn manager_dispatch_negative_type_searches_pending() {
        let mut removed = Vec::new();
        manager_dispatch_item(
            Some((9, -3)),
            &mut |_, _| {},
            &mut |id: u32| if id == 9 { Some(4) } else { None },
            &mut |id: u32, pos: u32| removed.push((id, pos)),
        );
        assert_eq!(removed, [(9, 4)]);
    }
}
