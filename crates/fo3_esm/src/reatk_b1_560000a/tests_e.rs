use crate::reatk_b1_560000a::band_e_005607c0::*;

#[test]
fn race_copy_defaults() {
    let src = RaceData { scalars: [1; 6], fa0: 0.0, fa4: -1.0, floats: [1.0; 4], i70: 7, bonuses: [(1, 2); 7] };
    let mut dst = RaceData { scalars: [0; 6], fa0: 0.0, fa4: 0.0, floats: [0.0; 4], i70: 0, bonuses: [(0, 0); 7] };
    let mut ev = Vec::new();
    copy_race(Some(&src), 42.0, &mut dst, &mut ev);
    assert_eq!(dst.fa0, 5.0);
    assert_eq!(dst.fa4, 42.0);
    assert_eq!(ev.len(), 1 + 32 + 14 + 1);
    let mut ev2 = Vec::new();
    copy_race(None, 42.0, &mut dst, &mut ev2);
    assert!(ev2.is_empty());
}
