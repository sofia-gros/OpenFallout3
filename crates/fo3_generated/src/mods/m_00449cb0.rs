pub fn g00449cb0_m_FUN_00449cb0_0(env: &mut Env, this_: u32) -> i32 {
    let mut name: u32 = 0;
    let mut len: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return (len as i32);
    __pc = 1;
    }
    3 => {
    len = (env.fix_strlen(name) as u32);
    __pc = 2;
    }
    4 => {
    __pc = if (name != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    let __t1 = (0 as u8);
    env.set_g::<u8>(50, __t1);
    __pc = 4;
    }
    6 => {
    name = g00449cb0_vdisp_1(env, this_);
    __pc = 5;
    }
    7 => {
    let __t2 = (1 as u8);
    env.set_g::<u8>(50, __t2);
    __pc = 6;
    }
    8 => {
    __pc = if (!(env.g::<u8>(50) != 0)) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00449cb0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
