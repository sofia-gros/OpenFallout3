use crate::reatk_b1_560000a::band_a_00562f20::*;

#[test]
fn resolve_fields() {
    let mut fields = [
        ResolveField { stored: 100, wanted_type: 0x45 },
        ResolveField { stored: 200, wanted_type: 0x0d },
        ResolveField { stored: 0, wanted_type: 0x48 },
        ResolveField { stored: 400, wanted_type: 0x48 },
    ];
    let mut reports = Vec::new();
    let mut tail = 0u32;
    resolve_references(
        &mut fields,
        &mut |id| id + 1,
        &|id| if id == 101 { Some(0x45) } else if id == 401 { Some(0x47) } else { None },
        &mut |idx, id| reports.push((idx, id)),
        true,
        777,
        &mut tail,
    );
    assert_eq!(fields[0].stored, 101);
    assert_eq!(fields[1].stored, 0);
    assert_eq!(fields[3].stored, 0);
    assert_eq!(reports, vec![(1, 201), (3, 401)]);
    assert_eq!(tail, 777);
}
