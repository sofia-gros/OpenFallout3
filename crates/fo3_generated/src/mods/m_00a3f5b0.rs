pub fn g00a3f5b0_m_FUN_00a3f5b0_0(env: &mut Env, this_: u32, usChannel: u16) -> u32 {
    let mut pkData: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (env.fix::<u16>((env.ptr_add(pkData, (10 as i64)) as u32)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (pkData != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    pkData = env.fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    return (env.fix::<u16>((env.ptr_add(pkData, (8 as i64)) as u32)) as u32);
    __pc = 1;
    }
    6 => {
    __pc = if (pkData != PTR_NULL) { 5 } else { 1 };
    }
    7 => {
    pkData = env.fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    __pc = 6;
    }
    8 => {
    return (env.fix::<u16>((env.ptr_add(pkData, (12 as i64)) as u32)) as u32);
    __pc = 1;
    }
    9 => {
    __pc = if (pkData != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    pkData = env.fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32));
    __pc = 9;
    }
    11 => {
    __pc = if ((usChannel as i32) == (2 as i32)) { 10 } else { 1 };
    }
    12 => {
    __pc = if ((usChannel as i32) == (1 as i32)) { 7 } else { 11 };
    }
    13 => {
    __pc = if ((usChannel as i32) == (0 as i32)) { 4 } else { 12 };
    }
    _ => { break; }
    }
    }
    return 0;
}
