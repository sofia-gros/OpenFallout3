pub fn g00c4ed70_m_FUN_00c4ed70_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    let __t1 = (1 as u8);
    env.set_g::<u8>(65, __t1);
    __pc = 2;
    }
    5 => {
    __pc = if (env.g::<u8>(65) != 0) { 3 } else { 4 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00c4ed70_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
