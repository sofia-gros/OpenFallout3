//! レイ照会つき参照配置の下書き（部分着地）。
//!
//! 引数抽出・3D 取得・レイ照会・形状チェーン走査・参照生成は名前つきシーム
//! （トレイト）で表し、照会の設定値、チェーン走査の制御、配置後の
//! フラグ操作と相互リンクの順序はトレースどおりに再現する。

/// 3成分ベクトル。
pub type Vec3 = [f32; 3];

/// レイ照会のヒット情報。
#[derive(Debug, Clone, PartialEq)]
pub struct RayHit {
    /// 最初に当たった形状ハンドル。
    pub shape: u64,
    /// 形状キー列（-1 が終端、最大8件）。
    pub keys: [i32; 8],
    /// ヒット法線（倍精度の元値）。
    pub hit_normal: [f64; 3],
    /// ヒット位置。
    pub hit_position: Vec3,
}

/// 配置処理が外部へ依頼する操作のシーム。
pub trait PlaceRefWorld {
    /// 種別引数の抽出。失敗したら偽。
    fn extract_type(&mut self, out: &mut u32) -> bool;
    /// 対象参照が存在し 3D が読み込み済みか。
    fn this_loaded(&mut self) -> bool;
    /// 対象の 3D を取得する（呼び出し自体が副作用）。
    fn get_3d(&mut self);
    /// 対象の位置。
    fn this_position(&mut self) -> Vec3;
    /// 対象の Z 角度。
    fn this_angle_z(&mut self) -> f32;
    /// 照会オブジェクトの初期化（種別値とフラグ値）。
    fn init_query(&mut self, kind: u32, flags: u32);
    /// 次のピック識別子。
    fn next_pick_id(&mut self) -> u32;
    /// レイ照会の実行。フィルタ・始点・終点を受け取りヒットを返す。
    fn run_ray_query(&mut self, filter: u32, start: Vec3, end: Vec3) -> Option<RayHit>;
    /// 形状の種別値。
    fn shape_type(&mut self, shape: u64) -> u32;
    /// 形状の衝突オブジェクト（0 = 無し）。
    fn collision_object(&mut self, shape: u64) -> u64;
    /// 衝突オブジェクトが指定フラグ（6）を持つか。
    fn is_surface_flag(&mut self, object: u64) -> bool;
    /// コンテナからキーで子形状を引く（スロット番号はキー列の位置）。
    fn child_shape(&mut self, shape: u64, key: i32, slot: usize) -> u64;
    /// 最終形状の表面判定（キーと 0x40 を渡す）。
    fn check_surface(&mut self, object: u64, key: i32, flag: u32) -> bool;
    /// 表面上の法線を求める（パス探索位置の解決）。
    fn surface_normal(&mut self) -> Vec3;
    /// 法線から作った回転を角度へ適用する。
    fn apply_normal_rotation(&mut self, normal: Vec3, angle: Vec3) -> Vec3;
    /// 照会結果から補正済み位置を取り出す。
    fn query_position(&mut self, hit: &RayHit) -> Vec3;
    /// 新規参照の生成。フォーム・位置・角度・親セル等を受け取る。
    fn create_reference(&mut self, form: u64, pos: Vec3, angle: Vec3) -> u64;
    /// 新規参照へ「整列していない」状態を設定する。
    fn set_not_aligned(&mut self, new_ref: u64, value: bool);
    /// 新規参照のフラグへビットを立てる。
    fn or_reference_flags(&mut self, new_ref: u64, bits: u32);
    /// 新規参照の真偽フラグ設定。
    fn set_reference_flag(&mut self, new_ref: u64, value: bool);
    /// リンクノード同士を相互に結ぶ（新規→対象、対象→新規の順）。
    fn link_pair(&mut self, new_ref: u64, this_ref: u64);
    /// 変更マークを付ける。
    fn mark_modified(&mut self, target: u64, bits: u32);
}

/// 参照配置の本体。抽出に失敗したら偽。
/// 対象が読み込み済みの場合だけ照会と配置を行い、常に真で終わる。
pub fn place_reference_at_surface(
    world: &mut impl PlaceRefWorld,
    this_ref: u64,
    form_default: u64,
    form_type2: u64,
) -> bool {
    let mut kind: u32 = 0;
    if !world.extract_type(&mut kind) {
        return false;
    }
    if world.this_loaded() {
        world.get_3d();
        let mut pos = world.this_position();
        let mut angle: Vec3 = [0.0, 0.0, world.this_angle_z()];
        let mut aligned = false;
        world.init_query(0x27, 0x8022802);
        let filter = 0x27 | (world.next_pick_id() << 16);
        let start: Vec3 = [pos[0], pos[1], pos[2] + 32.0];
        let end: Vec3 = [pos[0], pos[1], pos[2] - 256.0];
        if let Some(hit) = world.run_ray_query(filter, start, end) {
            let shape = hit.shape;
            let object = world.collision_object(shape);
            let mut surface = world.is_surface_flag(object);
            if !surface {
                let mut cur = shape;
                let mut last: u64 = 0;
                let mut key: i32 = -1;
                let mut i: usize = 0;
                while i < 8 && hit.keys[i] != -1 {
                    if world.shape_type(cur) == 11 {
                        i += 1;
                        if i >= 8 || hit.keys[i] == -1 {
                            break;
                        }
                    }
                    key = hit.keys[i];
                    last = cur;
                    cur = world.child_shape(cur, hit.keys[i], i);
                    i += 1;
                }
                let last_object = world.collision_object(last);
                if last_object != 0 {
                    surface = world.check_surface(last_object, key, 0x40);
                }
            }
            let normal: Vec3 = if surface {
                world.surface_normal()
            } else {
                [
                    (hit.hit_normal[0] * 6.999040126800537) as f32,
                    (hit.hit_normal[1] * 6.999040126800537) as f32,
                    (hit.hit_normal[2] * 6.999040126800537) as f32,
                ]
            };
            angle = world.apply_normal_rotation(normal, angle);
            aligned = true;
            pos = world.query_position(&hit);
        }
        let form = if kind == 2 { form_type2 } else { form_default };
        let new_ref = world.create_reference(form, pos, angle);
        world.set_not_aligned(new_ref, !aligned);
        world.or_reference_flags(new_ref, 0x8000000);
        world.set_reference_flag(new_ref, true);
        world.link_pair(new_ref, this_ref);
        world.mark_modified(new_ref, 0x80000000);
        world.mark_modified(this_ref, 0x80000000);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Default)]
    struct FakeWorld {
        log: Vec<String>,
        hit: Option<RayHit>,
        types: VecDeque<u32>,
    }

    impl PlaceRefWorld for FakeWorld {
        fn extract_type(&mut self, out: &mut u32) -> bool {
            *out = 2;
            true
        }
        fn this_loaded(&mut self) -> bool {
            true
        }
        fn get_3d(&mut self) {
            self.log.push("get3d".into());
        }
        fn this_position(&mut self) -> Vec3 {
            [10.0, 20.0, 100.0]
        }
        fn this_angle_z(&mut self) -> f32 {
            1.5
        }
        fn init_query(&mut self, kind: u32, flags: u32) {
            self.log.push(format!("init {kind:#x} {flags:#x}"));
        }
        fn next_pick_id(&mut self) -> u32 {
            3
        }
        fn run_ray_query(&mut self, filter: u32, start: Vec3, end: Vec3) -> Option<RayHit> {
            self.log
                .push(format!("query {filter:#x} {start:?} {end:?}"));
            self.hit.clone()
        }
        fn shape_type(&mut self, _shape: u64) -> u32 {
            self.types.pop_front().unwrap_or(0)
        }
        fn collision_object(&mut self, shape: u64) -> u64 {
            shape + 1000
        }
        fn is_surface_flag(&mut self, _object: u64) -> bool {
            false
        }
        fn child_shape(&mut self, shape: u64, key: i32, _slot: usize) -> u64 {
            self.log.push(format!("child {shape} key {key}"));
            shape + 1
        }
        fn check_surface(&mut self, _object: u64, _key: i32, _flag: u32) -> bool {
            true
        }
        fn surface_normal(&mut self) -> Vec3 {
            [0.0, 0.0, 1.0]
        }
        fn apply_normal_rotation(&mut self, normal: Vec3, angle: Vec3) -> Vec3 {
            self.log.push(format!("rot {normal:?} {angle:?}"));
            angle
        }
        fn query_position(&mut self, hit: &RayHit) -> Vec3 {
            hit.hit_position
        }
        fn create_reference(&mut self, form: u64, pos: Vec3, angle: Vec3) -> u64 {
            self.log.push(format!("create {form} {pos:?} {angle:?}"));
            777
        }
        fn set_not_aligned(&mut self, r: u64, v: bool) {
            self.log.push(format!("notaligned {r} {v}"));
        }
        fn or_reference_flags(&mut self, r: u64, bits: u32) {
            self.log.push(format!("flags {r} {bits:#x}"));
        }
        fn set_reference_flag(&mut self, r: u64, v: bool) {
            self.log.push(format!("flag {r} {v}"));
        }
        fn link_pair(&mut self, a: u64, b: u64) {
            self.log.push(format!("link {a} {b}"));
        }
        fn mark_modified(&mut self, t: u64, bits: u32) {
            self.log.push(format!("mark {t} {bits:#x}"));
        }
    }

    #[test]
    fn placement_with_surface_hit() {
        let mut w = FakeWorld {
            hit: Some(RayHit {
                shape: 5,
                keys: [4, -1, 0, 0, 0, 0, 0, 0],
                hit_normal: [0.0, 0.0, 1.0],
                hit_position: [10.0, 20.0, 90.0],
            }),
            types: VecDeque::from(vec![0]),
            ..Default::default()
        };
        assert!(place_reference_at_surface(&mut w, 42, 100, 200));
        // フィルタは 0x27 | (3 << 16)、始点 z+32、終点 z-256。
        assert!(w
            .log
            .iter()
            .any(|l| l.starts_with("query 0x30027 [10.0, 20.0, 132.0] [10.0, 20.0, -156.0]")));
        assert!(w.log.iter().any(|l| l == "create 200 [10.0, 20.0, 90.0] [0.0, 0.0, 1.5]"));
        assert!(w.log.iter().any(|l| l == "notaligned 777 false"));
        assert!(w.log.iter().any(|l| l == "flags 777 0x8000000"));
        let marks: Vec<_> = w.log.iter().filter(|l| l.starts_with("mark")).collect();
        assert_eq!(marks.len(), 2);
    }

    #[test]
    fn placement_without_hit_still_creates() {
        let mut w = FakeWorld::default();
        assert!(place_reference_at_surface(&mut w, 42, 100, 200));
        assert!(w.log.iter().any(|l| l == "notaligned 777 true"));
        assert!(w.log.iter().any(|l| l.starts_with("create 200")));
    }
}
