use crate::wv_b22_lip_weights::*;

#[test]
fn weights_exact() {
    assert_eq!(LIP_CHANNEL_WEIGHTS[0], 0.7);
    assert_eq!(LIP_CHANNEL_WEIGHTS[1], 0.95);
    assert_eq!(LIP_CHANNEL_WEIGHTS[5], 0.4);
    assert_eq!(LIP_CHANNEL_WEIGHTS[8], 0.6);
    assert_eq!(LIP_CHANNEL_WEIGHTS[12], 0.95);
    assert_eq!(LIP_CHANNEL_WEIGHTS[15], 0.4);
    assert_eq!(LIP_CHANNEL_WEIGHTS[2], 0.0);
}

#[test]
fn lip_out_of_range() {
    let rows = [[0.0f32; 16]; 3];
    assert_eq!(lip_weighted_sample(&rows, 10, 9), 0.0);
    assert_eq!(lip_weighted_sample(&rows, 10, 13), 0.0);
}

#[test]
fn lip_selection_and_smoothing() {
    let mut rows = [[0.0f32; 16]; 5];
    for (i, row) in rows.iter_mut().enumerate() {
        row[8] = (i + 1) as f32;
        row[0] = 0.5;
    }
    let got = lip_weighted_sample(&rows, 0, 2);
    assert!((got - 1.8).abs() < 1e-6, "got {}", got);
    let got = lip_weighted_sample(&rows, 0, 1);
    assert!((got - 0.9).abs() < 1e-6, "got {}", got);
    let got = lip_weighted_sample(&rows, 0, 0);
    assert!((got - 0.9).abs() < 1e-6, "got {}", got);
    let one = [rows[1]];
    let got = lip_weighted_sample(&one, 0, 0);
    assert!((got - 1.2).abs() < 1e-6, "got {}", got);
}
