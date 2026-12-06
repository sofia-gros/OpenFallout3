//! B033 ドラフト (部分着地): 形状アップデータの本体差し替え。
//!
//! 中核 = 所有者/剛体の取得、質量・摩擦・反発への代入 (原典
//! トレースでは摩擦へ角減衰、反発へ線形減衰が入る)、現形状の
//! 頂点データを使った球形状の再生成と差し替え。子形状列の
//! 個別更新ループは名前付きシームとして明示する。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// アップデータのレイアウト。
#[derive(Clone, Copy, Debug)]
pub struct ShapeUpdaterLayout {
    /// 質量
    pub mass: f32,
    /// 角減衰
    pub angular_damping: f32,
    /// 線形減衰
    pub linear_damping: f32,
    /// 半径
    pub radius: f32,
    /// マテリアル ID
    pub material: u32,
}

/// 形状データ (変換の元/先ベクトル)。
#[derive(Clone, Copy, Debug)]
pub struct ShapeData {
    /// 元ベクトル
    pub source: Vec4,
    /// 先ベクトル
    pub target: Vec4,
}

/// 現在の形状。
#[derive(Clone, Copy, Debug)]
pub struct CurrentShape {
    /// マテリアル ID
    pub material: u32,
    /// 形状データ (無い場合はゼロベクトルを使う)
    pub data: Option<ShapeData>,
    /// 参照数
    pub ref_count: i32,
}

/// 新しい形状。
#[derive(Clone, Copy, Debug)]
pub struct NewShape {
    /// 元ベクトル
    pub source: Vec4,
    /// 先ベクトル
    pub target: Vec4,
    /// 半径 (スケール済み)
    pub radius: f32,
    /// マテリアル ID
    pub material: u32,
    /// 参照数 (生成直後に加算され 1)
    pub ref_count: i32,
}

/// 剛体。
#[derive(Clone, Debug)]
pub struct ShapeBody {
    /// 摩擦
    pub friction: f32,
    /// 反発
    pub restitution: f32,
    /// 現在の形状
    pub shape: Option<CurrentShape>,
    /// 差し替え後の形状
    pub installed: Option<NewShape>,
}

/// 所有者。
#[derive(Clone, Debug)]
pub struct ShapeOwner {
    /// 質量 (アップデータが設定する)
    pub mass: f32,
    /// 剛体
    pub body: Option<ShapeBody>,
}

/// 形状を更新する。剛体が無ければ偽。質量を設定し、摩擦へ
/// 角減衰、反発へ線形減衰を入れ、現形状のマテリアルを差し
/// 替える。現形状のデータ (無ければゼロ) と 半径×スケール で
/// 新形状を作って剛体へ設定し、現形状の参照を減らす。最後に
/// 子形状更新シームを呼ぶ。
pub fn shape_updater_apply(
    layout: &ShapeUpdaterLayout,
    owner: &mut ShapeOwner,
    scale: f32,
    update_children: &mut dyn FnMut(&ShapeUpdaterLayout, f32),
) -> bool {
    if owner.body.is_none() {
        return false;
    }
    owner.mass = layout.mass;
    let body = owner.body.as_mut().unwrap();
    body.friction = layout.angular_damping;
    body.restitution = layout.linear_damping;
    let old = match body.shape.as_mut() {
        Some(shape) => shape,
        None => return false,
    };
    old.material = layout.material;
    let (source, target) = match old.data {
        Some(data) => (data.source, data.target),
        None => ([0.0; 4], [0.0; 4]),
    };
    let mut replacement = NewShape {
        source,
        target,
        radius: layout.radius * scale,
        material: layout.material,
        ref_count: 0,
    };
    replacement.ref_count += 1;
    body.installed = Some(replacement);
    if let Some(old) = body.shape.as_mut() {
        old.ref_count -= 1;
    }
    update_children(layout, scale);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updater_swaps_shape() {
        let layout = ShapeUpdaterLayout {
            mass: 5.0,
            angular_damping: 0.1,
            linear_damping: 0.2,
            radius: 3.0,
            material: 9,
        };
        let mut owner = ShapeOwner {
            mass: 0.0,
            body: Some(ShapeBody {
                friction: 0.0,
                restitution: 0.0,
                shape: Some(CurrentShape {
                    material: 1,
                    data: Some(ShapeData {
                        source: [1.0, 0.0, 0.0, 0.0],
                        target: [0.0, 1.0, 0.0, 0.0],
                    }),
                    ref_count: 2,
                }),
                installed: None,
            }),
        };
        let mut children_called = false;
        assert!(shape_updater_apply(&layout, &mut owner, 2.0, &mut |_, _| {
            children_called = true
        }));
        assert!(children_called);
        assert_eq!(owner.mass, 5.0);
        let body = owner.body.as_ref().unwrap();
        assert_eq!(body.friction, 0.1);
        assert_eq!(body.restitution, 0.2);
        let new_shape = body.installed.as_ref().unwrap();
        assert_eq!(new_shape.radius, 6.0);
        assert_eq!(new_shape.material, 9);
        assert_eq!(body.shape.as_ref().unwrap().ref_count, 1);
    }
}
