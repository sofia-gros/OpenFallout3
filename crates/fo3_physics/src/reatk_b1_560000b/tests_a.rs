use crate::reatk_b1_560000b::band_a::*;
#[test]
fn af90_skips_and_marks() {
    let es = vec![
        SweepEntry { cast_link: None, body: Some(false), payload_slot: None },
        SweepEntry { cast_link: Some(1), body: None, payload_slot: None },
        SweepEntry { cast_link: Some(1), body: Some(true), payload_slot: None },
        SweepEntry { cast_link: Some(1), body: Some(false), payload_slot: Some(5) },
    ];
    let mut c = 0; let mut log = Vec::new();
    sweep_0056af90(&es, &mut c, false, &mut log);
    assert_eq!(log, vec!["mark_3_4".to_string(), "slot_call_5_arg1".to_string()]);
    sweep_count_0056af90(&[true, false, true], &mut c);
    assert_eq!(c, 2);
}
#[test]
fn pair_entities_matches() {
    let es = vec![Ent { key: Some(4), secondary: 1 }, Ent { key: Some(4), secondary: 1 },
                  Ent { key: Some(4), secondary: 2 }, Ent { key: Some(9), secondary: 3 }];
    let mut log = Vec::new(); pair_entities_00570ad0(&es, &mut log);
    assert_eq!(log, vec![(4, 0, 2)]);
}
