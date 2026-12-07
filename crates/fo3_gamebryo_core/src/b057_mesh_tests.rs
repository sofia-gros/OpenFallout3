//! B057 メッシュ粒子システムのテスト。期待値は台帳トレース由来の独立リテラル。
//!
//! 共有 b057_tests.rs（コミット f1a739f）から nimeshparticlesystem 分のみを
//! 逐語抽出（MG-10 の b057_strip_tests.rs と同じ方式）。

#[cfg(test)]
mod tests {
    use crate::b057_mesh_particle::*;

    #[test]
    fn 選択更新は剛体を落としてフラグを落とす() {
        let mut rigid = true;
        let mut flags = 0x1fu32;
        let args = update_selective(true, false, &mut rigid, &mut flags);
        assert_eq!(args, (true, true, true));
        assert!(!rigid);
        assert_eq!(flags, 0x0f);
    }
    #[test]
    fn 粒子色オフセットは表引き計算どおり() {
        assert_eq!(particle_color_offset(1, 2, 3), Some((64, 3 * 0x84 + 0x6c)));
        assert_eq!(particle_color_offset(0, 2, 3), None);
    }
    #[test]
    fn 未対応警告は雨ファイルで消える() {
        let rain = unsupported_warning(Some("Meshes\\Sky\\RainHeavy.NIF"), "", true);
        assert!(rain.callback_message.is_none());
        assert_eq!(rain.base_calls, 1);
        let w = unsupported_warning(Some("a.nif"), "", true);
        assert!(w.callback_message.unwrap().contains("Please remove it."));
        assert_eq!(w.base_calls, 1);
        // コールバックが無ければメッセージは渡されないが基本処理は呼ばれる
        let no_cb = unsupported_warning(Some("a.nif"), "", false);
        assert!(no_cb.callback_message.is_none());
        assert_eq!(no_cb.base_calls, 1);
    }
    #[test]
    fn 構築の最終時刻は有限最大値の負数() {
        let s = MeshParticleSystem::new_system();
        assert_eq!(s.last_time, -f32::MAX);
        assert!(s.pre_systems);
    }
    #[test]
    fn 複製は複製処理シームを挟んで写す() {
        let src = MeshParticleSystem { last_time: 2.5, flag114: true, ..MeshParticleSystem::allocated() };
        let (c, calls) = src.clone_system();
        assert_eq!(calls, 1);
        assert_eq!(c.last_time, 2.5);
        assert!(c.flag114);
    }
    #[test]
    fn 遅延更新のシーム列は正典順() {
        let mut s = MeshParticleSystem::new_system();
        let mut d = UpdateData { extra_flag: true, time: 4.0, ..Default::default() };
        let calls = update_particle_deferred(&mut s, &mut d, &[true, false, true], &[false, true, false]);
        assert_eq!(
            calls,
            vec![
                DeferredCall::NodeFlagged,
                DeferredCall::NodeFlagged,
                DeferredCall::ObjectDirect,
                DeferredCall::ObjectDirect,
                DeferredCall::WalkEnd,
                DeferredCall::DeferredObject,
                DeferredCall::AlwaysEnd,
            ]
        );
        assert_eq!(s.last_time, 4.0);
        assert!(s.flag114);
        // 追加フラグなし: 走査後と常時末尾だけ
        let mut d2 = UpdateData { extra_flag: false, time: 5.0, ..Default::default() };
        let calls2 = update_particle_deferred(&mut s, &mut d2, &[true], &[true]);
        assert_eq!(calls2, vec![DeferredCall::WalkEnd, DeferredCall::AlwaysEnd]);
        assert!(!s.flag114);
    }
    #[test]
    fn ノードコピーは基本コピー先行で変換9語を写す() {
        let src = CopyNode { v68: [1, 2, 3, 4, 5, 6, 7, 8, 9], v8c: [10, 11, 12], v98: -3.0, ..Default::default() };
        let mut dst = CopyNode::default();
        copy_from_node(&src, &mut dst);
        assert_eq!(dst.base_calls, 1);
        assert_eq!(dst.target34, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(dst.target58, [10, 11, 12]);
        assert_eq!(dst.target64, 3.0);
        assert_eq!(dst.tail_calls, 1);
    }
    #[test]
    fn 出力コピーは再読込シームを先に呼ぶ() {
        let src = SourceBlock { v00: 1, v04: 2, v08: 3, v0c: 4.0 };
        let mut out = SourceBlock::default();
        let refresh = copy_source_to_output(Some(&src), &SourceBlock::default(), &mut out);
        assert_eq!(refresh, 1);
        assert_eq!(out, src);
    }
    #[test]
    fn 連結適用は基本先行で全ての子を更新する() {
        let r = apply_linked_objects(Some(Some(7)), &[(ObjectKind::Mesh, vec![Some(1), None, Some(2)]), (ObjectKind::Other, vec![Some(3)])]);
        assert_eq!(r.base_calls, 1);
        assert_eq!(r.linked_updates, 1);
        assert_eq!(r.apply_calls, 1);
        assert_eq!(r.node_updates, 2);
        // 連結先はあるが子が無い: 更新なし、全適用あり
        let r2 = apply_linked_objects(Some(None), &[]);
        assert_eq!((r2.linked_updates, r2.apply_calls), (0, 1));
        // 連結先なし: どちらもなし
        let r3 = apply_linked_objects(None, &[]);
        assert_eq!((r3.linked_updates, r3.apply_calls), (0, 0));
    }
}
