pub fn g00a4d1b0_m_GetLightTypeName_0(env: &mut Env, this_: u32) -> u32 {
    let mut flag: u8 = 0;
    let mut result: u32 = 0;
    let mut __pc: u32 = 5;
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
    let __t1 = env.lit_str(&[68, 105, 102, 102, 117, 115, 101]);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (!(((flag as i32) & (1 as i32)) != 0)) { 2 } else { 1 };
    }
    4 => {
    result = env.lit_str(&[65, 109, 98, 105, 101, 110, 116]);
    __pc = 3;
    }
    5 => {
    flag = env.fix::<u8>((env.ptr_add((this_ as u32), (56 as i64)) as u32));
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
