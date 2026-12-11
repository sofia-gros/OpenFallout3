pub fn g00c4edb0_m_FUN_00c4edb0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u8);
    env.set_g::<u8>(65, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (env.g::<u8>(65) != 0) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00c4edb0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
