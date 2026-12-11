pub fn g0051dfe0_m_FUN_0051dfe0_0(env: &mut Env, this_: u32, first: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = (this_ + 1016);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (first != 0) { 2 } else { 1 };
    }
    4 => {
    result = (this_ + 1112);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
