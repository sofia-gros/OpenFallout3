//! 剛体ラッパーの位置・回転設定、リスト保存、剛体情報の取得生成の下書き。
//!
//! 本体側オブジェクトが存在する場合だけ、ロック相当の前後シーム呼び出しに
//! 挟んで本体へ委譲する形と、メモリ文脈ガード下での遅延生成を再現する。
//! 外部呼び出しはイベント記録シームとして表す。

/// 3 次元点（x, y, z）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// 四元数（x, y, z, w）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Quaternion {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
    /// w 成分。
    pub w: f32,
}

/// 本体側剛体への委譲イベント。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyEvent {
    /// 位置・回転変更前の保護シーム呼び出し。
    GuardEnter,
    /// 本体へ位置を設定した。
    SetWorldPosition(Point3Bits),
    /// 本体へ向きを設定した。
    SetBodyOrientation(QuaternionBits),
    /// 本体へ位置と回転を同時に設定した。
    SetPositionAndRotation(Point3Bits, QuaternionBits),
}

/// f32 ビット列で表した点（イベント比較用）。
pub type Point3Bits = (u32, u32, u32);
/// f32 ビット列で表した四元数（イベント比較用）。
pub type QuaternionBits = (u32, u32, u32, u32);

fn point_bits(p: Point3) -> Point3Bits {
    (p.x.to_bits(), p.y.to_bits(), p.z.to_bits())
}
fn quat_bits(q: Quaternion) -> QuaternionBits {
    (q.x.to_bits(), q.y.to_bits(), q.z.to_bits(), q.w.to_bits())
}

/// 剛体ラッパーの状態。本体が存在するかどうかだけを保持する。
#[derive(Debug, Clone, Copy, Default)]
pub struct RigidBodyWrapper {
    /// 本体側剛体が存在するか。
    pub has_body: bool,
}

impl RigidBodyWrapper {
    /// 位置を設定する。本体がある場合だけ、保護シーム→本体設定→保護シームの順。
    pub fn set_position(&self, p: Point3, events: &mut Vec<BodyEvent>) {
        if self.has_body {
            events.push(BodyEvent::GuardEnter);
            events.push(BodyEvent::SetWorldPosition(point_bits(p)));
            events.push(BodyEvent::GuardEnter);
        }
    }

    /// 回転を設定する。本体がある場合だけ、保護シーム→本体設定→保護シームの順。
    pub fn set_rotation(&self, q: Quaternion, events: &mut Vec<BodyEvent>) {
        if self.has_body {
            events.push(BodyEvent::GuardEnter);
            events.push(BodyEvent::SetBodyOrientation(quat_bits(q)));
            events.push(BodyEvent::GuardEnter);
        }
    }

    /// 位置と回転を同時に設定する。本体がある場合だけ、保護シーム→本体設定の順。
    pub fn set_position_and_rotation(&self, p: Point3, q: Quaternion, events: &mut Vec<BodyEvent>) {
        if self.has_body {
            events.push(BodyEvent::GuardEnter);
            events.push(BodyEvent::SetPositionAndRotation(point_bits(p), quat_bits(q)));
        }
    }
}

/// リスト保存イベント。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveListEvent {
    /// データ生成シーム（生成されたかどうかを返す）。
    CreateData,
    /// データ側の後処理シーム。
    DataPostProcess,
    /// リスト本体の保存シーム（ストリームモード付き）。
    SaveListBody(u8),
    /// 要素数の書き込み（値）。
    WriteCount(u32),
    /// 要素のリンク ID 保存シーム（要素トークン）。
    SaveLinkId(u64),
    /// 末尾の値の書き込み。
    WriteTailValue(u32),
}

/// リンクリストのノードモデル。要素が無いノードで走査が止まる。
#[derive(Debug, Clone, Copy)]
pub struct ListNode {
    /// 要素トークン（0 は要素なし＝終端）。
    pub item: u64,
    /// 次ノードのインデックス。
    pub next: Option<usize>,
}

/// リストを保存する。データがありストリームモードが 1 でない場合に限り、
/// 保存の前後でデータ後処理シームを呼ぶ。要素数は頭から要素のあるノードを数える。
pub fn save_rigid_body_list(
    nodes: &[ListNode],
    head: usize,
    tail_value: u32,
    stream_mode: u8,
    create_data: &mut dyn FnMut() -> bool,
    events: &mut Vec<SaveListEvent>,
) {
    events.push(SaveListEvent::CreateData);
    let has_data = create_data();
    if has_data && stream_mode != 1 {
        events.push(SaveListEvent::DataPostProcess);
    }
    events.push(SaveListEvent::SaveListBody(stream_mode));
    // 要素数を数えながらリンク ID を保存する（走査は 2 回、それぞれ頭から）。
    let mut count: u32 = 0;
    let mut cur = Some(head);
    while let Some(i) = cur {
        if nodes[i].item == 0 {
            break;
        }
        count += 1;
        cur = nodes[i].next;
    }
    events.push(SaveListEvent::WriteCount(count));
    let mut cur = Some(head);
    while let Some(i) = cur {
        if nodes[i].item == 0 {
            break;
        }
        events.push(SaveListEvent::SaveLinkId(nodes[i].item));
        cur = nodes[i].next;
    }
    events.push(SaveListEvent::WriteTailValue(tail_value));
    if has_data && stream_mode != 1 {
        events.push(SaveListEvent::DataPostProcess);
    }
}

/// 剛体情報の所有者モデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct RigidBodyInfoOwner {
    /// 既存の剛体情報があるか。
    pub has_info: bool,
    /// 本体側オブジェクトがあるか。
    pub has_havok_object: bool,
}

/// 剛体情報を取得し、無ければ生成する。
/// 生成時はメモリ文脈を 16 に切り替え（復元は呼び出し側のガード相当として
/// イベント順序にのみ現れる）、本体があれば初期化シームを呼び、
/// 生成したかどうかを `was_created` に書く。
/// 戻り値: 情報が存在する（生成含む）かどうか。
pub fn get_or_create_rigid_body_info(
    owner: &mut RigidBodyInfoOwner,
    was_created: &mut u8,
    events: &mut Vec<&'static str>,
) -> bool {
    events.push("guard_enter_context16");
    if !owner.has_info {
        events.push("alloc_info_aligned16");
        owner.has_info = true;
        if owner.has_havok_object {
            events.push("init_info_from_body");
        }
        *was_created = 1;
    } else {
        *was_created = 0;
    }
    events.push("guard_restore_context");
    owner.has_info
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_position_guards_around_body_call() {
        let w = RigidBodyWrapper { has_body: true };
        let mut ev = Vec::new();
        w.set_position(Point3 { x: 1.0, y: 2.0, z: 3.0 }, &mut ev);
        assert_eq!(ev.len(), 3);
        assert_eq!(ev[0], BodyEvent::GuardEnter);
        assert_eq!(ev[2], BodyEvent::GuardEnter);
        let none = RigidBodyWrapper { has_body: false };
        let mut ev2 = Vec::new();
        none.set_position(Point3::default(), &mut ev2);
        assert!(ev2.is_empty());
    }

    #[test]
    fn set_position_and_rotation_has_single_guard() {
        let w = RigidBodyWrapper { has_body: true };
        let mut ev = Vec::new();
        w.set_position_and_rotation(Point3::default(), Quaternion::default(), &mut ev);
        assert_eq!(ev.len(), 2);
    }

    #[test]
    fn save_list_counts_items_until_empty_node() {
        let nodes = [
            ListNode { item: 10, next: Some(1) },
            ListNode { item: 20, next: Some(2) },
            ListNode { item: 0, next: None },
        ];
        let mut ev = Vec::new();
        save_rigid_body_list(&nodes, 0, 7, 0, &mut || true, &mut ev);
        assert!(ev.contains(&SaveListEvent::WriteCount(2)));
        assert!(ev.contains(&SaveListEvent::SaveLinkId(10)));
        assert!(ev.contains(&SaveListEvent::SaveLinkId(20)));
        // モード 1 では後処理は呼ばれない。
        let mut ev2 = Vec::new();
        save_rigid_body_list(&nodes, 0, 7, 1, &mut || true, &mut ev2);
        assert!(!ev2.contains(&SaveListEvent::DataPostProcess));
    }

    #[test]
    fn get_or_create_sets_created_flag() {
        let mut owner = RigidBodyInfoOwner { has_info: false, has_havok_object: true };
        let mut created = 0u8;
        let mut ev = Vec::new();
        assert!(get_or_create_rigid_body_info(&mut owner, &mut created, &mut ev));
        assert_eq!(created, 1);
        let mut created2 = 9u8;
        assert!(get_or_create_rigid_body_info(&mut owner, &mut created2, &mut ev));
        assert_eq!(created2, 0);
    }
}
