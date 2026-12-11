pub fn g00434d40_m_FUN_00434d40_0(env: &mut Env, this_: u32) -> () {
    let mut r: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_g::<u8>(137, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_gptr(136, __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((({ let __v = env.fix::<i32>(((env.gptr(136) + 8) as u32)) - 1; env.set_fix::<i32>(((env.gptr(136) + 8) as u32), __v); __v }) as i32) == (0 as i32)) { 3 } else { 2 };
    }
    5 => {
    r = (env.gptr(136) as u32);
    __pc = 4;
    }
    6 => {
    __pc = if (env.gptr(136) != 0) { 5 } else { 1 };
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if (env.gptr(61) != 0) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00434d40_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00434d40_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
