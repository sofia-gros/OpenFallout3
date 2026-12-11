pub fn g0055c7b0_m_FUN_0055c7b0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 96, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t2 = (((env.fix::<u8>(this_ + 60) as i32) | (1 as i32)) as u8);
    env.set_fix::<u8>(this_ + 60, __t2);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0055c7b0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
