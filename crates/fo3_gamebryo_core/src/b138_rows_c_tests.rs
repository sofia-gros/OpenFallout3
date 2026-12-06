//! B138 行グループ C のテスト（400行上限対応で分離）。
//! 期待値は全て台帳トレースの定数と文順からのみ作る。

use crate::b138_rows_c::*;
use crate::b138_seams::Events;


    #[test]
    fn size_thresholds_from_traces() {
        // トレース由来の閾値: 0x37 / 0x6e / 0x72 / 113 / 64 / 0x2a。
        assert_eq!(s015_17_size(0, 0x37, &mut |_| 10), 14);
        assert_eq!(s015_17_size(0, 0x36, &mut |_| 10), 10);
        assert_eq!(s015_87_size(0, 0x6e, &mut |_| 10), 14);
        assert_eq!(s015_273_pick(0x72), 9);
        assert_eq!(s015_273_pick(0x71), 5);
        assert_eq!(s015_136_size(0, 113, &mut |_| 10), 14);
        assert_eq!(s015_187_size(0, 64, &mut |_| 10), 22);
        assert_eq!(s015_187_size(0, 63, &mut |_| 10), 14);
    }

    #[test]
    fn size_unconditional_adds() {
        // トレース: +4 / +1 / +0x24 / +8。
        assert_eq!(s015_60_size(0, &mut |_| 10), 14);
        assert_eq!(s015_195_size(0, &mut |_| 10), 11);
        assert_eq!(s015_223_size(0, &mut |_| 10), 10 + 0x24);
        assert_eq!(s015_212_size(3, &mut |_, _| 10), 18);
    }

    #[test]
    fn size250_child_and_zero_field() {
        assert_eq!(s015_250_size(0, 0, &mut |_| 10), 15 + 0x1c);
        assert_eq!(s015_250_size(0, 1, &mut |_| 10), 15);
        let mut child = || 7u32;
        assert_eq!(s015_75_size(0, 0x2a, Some(&mut child), &mut |_| 10), 19);
    }

    #[test]
    fn bit241() {
        // (0 >> 5) の反転 & 1 = 1、(0x20 >> 5)=1 の反転 & 1 = 0。
        assert_eq!(s015_241_bit(0), 1);
        assert_eq!(s015_241_bit(0x20), 0);
    }

    #[test]
    fn pred39_bits() {
        assert_eq!(s015_39_pred(0x10, 0b100), 1);
        assert_eq!(s015_39_pred(0x10, 0b110), 0);
        assert_eq!(s015_39_pred(0x11, 0b100), 0);
    }

    #[test]
    fn scale76_constant() {
        // トレース定数 0.1428767293691635。
        let mut d = crate::b138_seams::Vec3f::default();
        let s = crate::b138_seams::Vec3f { x: 7.0, y: 0.0, z: -7.0 };
        s015_76_scale(&mut d, &s);
        assert!((d.x - 1.0).abs() < 0.001);
        assert!((d.z + 1.0).abs() < 0.001);
    }

    #[test]
    fn clear70_and_store10() {
        let mut o = S015x70 { f28: 5 };
        assert!(s015_70_clear(&mut o, 5));
        assert_eq!(o.f28, 0);
        assert!(!s015_70_clear(&mut o, 5));
        let mut s = S015x10::default();
        assert!(s015_10_store(&mut s, 1, 42, &mut |_| 3));
        assert_eq!((s.index18, s.value1c), (3, 42));
        assert!(!s015_10_store(&mut s, 1, 42, &mut |_| -1));
    }
