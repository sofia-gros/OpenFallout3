pub fn g00865770_m_IsEqualTo_0(env: &mut Env, this_: u32, pObject: u32) -> bool {
    let mut pExtra: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((env.fix::<bool>(this_ + 12) as bool) == (env.fix::<bool>(pExtra + 12) as bool)) { true } else { false });
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if (!(pExtra != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    pExtra = (pObject as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
