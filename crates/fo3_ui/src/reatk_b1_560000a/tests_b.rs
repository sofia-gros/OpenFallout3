use crate::reatk_b1_560000a::band_b_00564490::*;

#[test]
fn extract_moves_out_of_order() {
    let mut list = vec![3, 1, 2];
    extract_and_reinsert(&mut list, false, &|a, b, _| a > b, &mut |item, list, _| {
        list.insert(0, item);
    });
    // 3>1: 3 extracted; then pending reinserted at head -> [3,1,2]
    assert_eq!(list, vec![3, 1, 2]);
}
