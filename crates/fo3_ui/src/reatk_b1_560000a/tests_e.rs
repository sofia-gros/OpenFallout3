use crate::reatk_b1_560000a::band_e_00566de0::*;

#[test]
fn purge_links() {
    let mut list = vec![10, 20, 30];
    let mut reports = Vec::new();
    purge_link_list(&mut list, &|v| v + 1, &|v| if v == 21 { None } else { Some(v * 10) }, &mut |v| reports.push(v));
    assert_eq!(list, vec![110, 310]);
    assert_eq!(reports, vec![21]);
}
