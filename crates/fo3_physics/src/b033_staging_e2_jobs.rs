//! B033 ドラフト (部分着地): ジョブ追加とレイバッチ処理。
//!
//! 中核 = ジョブレコードの組み立てとオフセット前進、レイ/
//! コレクタの初期化と結果の書き戻し。分割処理・バンドル構築・
//! ディスパッチ実体は名前付きシームとして明示する。
//! プロファイルマークは計測専用のため省略する。

/// ジョブレコード。
#[derive(Clone, Copy, Debug, Default)]
pub struct JobRecord {
    /// 種別 (自動経路では 7)
    pub type_: u8,
    /// フィールド 01 (自動経路では 3)
    pub field_01: u8,
    /// フィールド 02 (自動経路では 1)
    pub field_02: u8,
    /// サイズ (自動経路では 0x70)
    pub size: i16,
    /// フィールド 06 (自動経路では -1)
    pub field_06: i16,
    /// フィールド 10
    pub field_10: i32,
    /// フィールド 14
    pub field_14: i32,
    /// フィールド 18
    pub field_18: i32,
    /// データポインタ相当 (トークン)
    pub data: u64,
    /// フィールド 24 (担当番号)
    pub field_24: i32,
    /// フィールド 28 (要素数)
    pub field_28: u32,
    /// フィールド 2c (引数 a)
    pub field_2c: i32,
    /// フィールド 30 (引数 b)
    pub field_30: i32,
    /// フィールド 34 (引数 n)
    pub field_34: i32,
    /// フィールド 38 (引数 f1)
    pub field_38: f32,
    /// フィールド 3c (引数 f2)
    pub field_3c: f32,
    /// フィールド 40 (パラメータ)
    pub field_40: i32,
    /// フィールド 44 (オフセット 1)
    pub field_44: i32,
    /// フィールド 4c (オフセット 2)
    pub field_4c: i32,
    /// フィールド 54 (元フィールド 1c)
    pub field_54: i32,
    /// フィールド 58 (元フィールド 14)
    pub field_58: i32,
    /// フィールド 5c (元ポインタ)
    pub field_5c: u64,
    /// フィールド 60 (元フィールド 34)
    pub field_60: i32,
    /// フィールド 64 (元フィールド 38)
    pub field_64: i32,
    /// フィールド 68 (元フィールド 3c)
    pub field_68: i32,
    /// フィールド 6c (元フィールド 40)
    pub field_6c: i32,
}

/// ジョブ元のパラメータ。
#[derive(Clone, Copy, Debug, Default)]
pub struct JobSource {
    /// フィールド 24 (オフセット 1 の初期値)
    pub off1_init: i32,
    /// フィールド 2c (オフセット 2 の初期値)
    pub off2_init: i32,
    /// フィールド 1c
    pub field_1c: i32,
    /// フィールド 14
    pub field_14: i32,
    /// フィールド 10 (ポインタトークン)
    pub ptr10: u64,
    /// フィールド 34
    pub field_34: i32,
    /// フィールド 38
    pub field_38: i32,
    /// フィールド 3c
    pub field_3c: i32,
    /// フィールド 40
    pub field_40: i32,
}

/// ジョブ追加のシーム群。
pub struct JobSeams<'a> {
    /// ジョブをキューへ追加する
    pub add_job: &'a mut dyn FnMut(&JobRecord),
    /// ウェイタ開始 (引数 = 0xb)
    pub waiter_start: &'a mut dyn FnMut(i32),
    /// ウェイタ待機
    pub waiter_wait: &'a mut dyn FnMut(),
    /// 元ポインタの後処理
    pub source_finish: &'a mut dyn FnMut(u64),
    /// 非自動経路の分割 (8 グループの (データ, 要素数) を返す)
    pub split: &'a mut dyn FnMut(i32, i32, i32) -> Vec<(u64, u32)>,
}

/// ジョブを 8 本追加する。自動経路では固定ヘッダのジョブを
/// そのまま 8 本作り、オフセットを (n<<6, n<<8) ずつ進める。
/// 非自動経路では分割シームの結果から要素数 0 のグループを
/// 除いてジョブを作る。最後にウェイタを開始/待機し、元の
/// 後処理を呼ぶ (自動経路のみ原典で確認)。
#[allow(clippy::too_many_arguments)]
pub fn add_split_jobs(
    a: i32,
    b: i32,
    n: i32,
    f1: f32,
    f2: f32,
    source: &JobSource,
    param: i32,
    auto: bool,
    seams: &mut JobSeams,
) {
    let mut off1 = source.off1_init;
    let mut off2 = source.off2_init;
    if auto {
        for i in 0..8 {
            let mut job = JobRecord::default();
            job.type_ = 7;
            job.field_01 = 3;
            job.size = 0x70;
            job.field_06 = -1;
            job.field_02 = 1;
            job.field_24 = i;
            job.field_2c = a;
            job.field_30 = b;
            job.field_34 = n;
            job.field_38 = f1;
            job.field_3c = f2;
            job.field_40 = param;
            job.field_44 = off1;
            job.field_4c = off2;
            job.field_54 = source.field_1c;
            job.field_58 = source.field_14;
            job.field_5c = source.ptr10;
            job.field_60 = source.field_34;
            job.field_64 = source.field_38;
            job.field_68 = source.field_3c;
            job.field_6c = source.field_40;
            (seams.add_job)(&job);
            off1 += n << 6;
            off2 += n << 8;
        }
        (seams.waiter_start)(0xb);
        (seams.waiter_wait)();
        (seams.source_finish)(source.ptr10);
        return;
    }
    let groups = (seams.split)(a, b, n);
    for &(data, size) in groups.iter().take(8) {
        if size == 0 {
            continue;
        }
        let mut job = JobRecord::default();
        job.data = data;
        job.field_28 = size;
        job.field_2c = a;
        job.field_30 = b;
        job.field_34 = n;
        job.field_38 = f1;
        job.field_3c = f2;
        job.field_40 = param;
        job.field_44 = off1;
        job.field_4c = off2;
        job.field_54 = source.field_1c;
        job.field_58 = source.field_14;
        job.field_5c = source.ptr10;
        job.field_60 = source.field_34;
        job.field_64 = source.field_38;
        job.field_68 = source.field_3c;
        job.field_6c = source.field_40;
        (seams.add_job)(&job);
        off1 += n << 6;
        off2 += n << 8;
    }
    (seams.waiter_start)(0xb);
    (seams.waiter_wait)();
}

/// レイ 1 本。
#[derive(Clone, Copy, Debug, Default)]
pub struct BatchRay {
    /// 始点
    pub from: [f32; 4],
    /// 終点
    pub to: [f32; 4],
    /// ユーザフィルタ
    pub user_filter: u32,
    /// フラグ
    pub flag: u32,
    /// フィールド one (1)
    pub one: i32,
    /// ヒット結果 (ディスパッチが書き込む)
    pub hit: u32,
}

/// レイバッチ入力。
#[derive(Clone, Debug)]
pub struct RayBatchInput {
    /// レイ 4 本
    pub rays: [BatchRay; 4],
    /// フィルタ 4 つ
    pub filters: [u32; 4],
    /// 共通フラグ
    pub flag: u32,
    /// バッチ種別 (ディスパッチ表の添字)
    pub batch_type: usize,
    /// ヒット結果の書き戻し先
    pub hits: [u32; 4],
}

/// レイバッチ処理 (部分着地)。所有者が無ければ何もしない。
/// バンドル構築シームを呼び、レイ/コレクタを初期化して
/// ディスパッチシームへ渡し、ヒット結果と割合列を書き戻す。
/// コレクタの vtable 後始末は書記処理としてシーム側に委ねる。
pub fn process_ray_batch(
    owner_present: bool,
    input: &mut RayBatchInput,
    mode: i32,
    fractions: &mut [f32; 4],
    build_bundle: &mut dyn FnMut(&[BatchRay; 4]),
    dispatch: &mut dyn FnMut(usize, &mut [BatchRay; 4], &mut [f32; 4], i32),
) {
    if !owner_present {
        return;
    }
    build_bundle(&input.rays);
    let mut rays = input.rays;
    let mut values = *fractions;
    for i in 0..4 {
        rays[i].user_filter = input.filters[i];
        rays[i].flag = input.flag;
        rays[i].one = 1;
        rays[i].hit = 0;
        values[i] = fractions[i];
    }
    dispatch(input.batch_type, &mut rays, &mut values, mode);
    for i in 0..4 {
        input.hits[i] = rays[i].hit;
    }
    *fractions = values;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_jobs_offsets() {
        let source = JobSource {
            off1_init: 100,
            off2_init: 200,
            field_1c: 1,
            field_14: 2,
            ptr10: 3,
            field_34: 4,
            field_38: 5,
            field_3c: 6,
            field_40: 7,
        };
        let mut jobs: Vec<JobRecord> = Vec::new();
        let mut started = 0;
        let mut seams = JobSeams {
            add_job: &mut |job| jobs.push(*job),
            waiter_start: &mut |arg| started = arg,
            waiter_wait: &mut || {},
            source_finish: &mut |_| {},
            split: &mut |_, _, _| vec![],
        };
        add_split_jobs(10, 20, 2, 0.5, 0.25, &source, 30, true, &mut seams);
        assert_eq!(jobs.len(), 8);
        assert_eq!(jobs[0].type_, 7);
        assert_eq!(jobs[0].size, 0x70);
        assert_eq!(jobs[0].field_44, 100);
        // off1 step = 2 << 6 = 128
        assert_eq!(jobs[1].field_44, 228);
        // off2 step = 2 << 8 = 512
        assert_eq!(jobs[1].field_4c, 712);
        assert_eq!(started, 0xb);
    }

    #[test]
    fn ray_batch_roundtrip() {
        let mut input = RayBatchInput {
            rays: [BatchRay::default(); 4],
            filters: [1, 2, 3, 4],
            flag: 8,
            batch_type: 0,
            hits: [0; 4],
        };
        let mut fractions = [0.1, 0.2, 0.3, 0.4];
        process_ray_batch(
            true,
            &mut input,
            0,
            &mut fractions,
            &mut |_| {},
            &mut |_, rays, values, _| {
                rays[2].hit = 55;
                values[2] = 0.99;
            },
        );
        assert_eq!(input.hits[2], 55);
        assert_eq!(fractions[2], 0.99);
        assert_eq!(input.rays[0].user_filter, 0);
    }
}
