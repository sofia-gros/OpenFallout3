pub fn g0095b1e0_m_RemoveReference_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i16>(this_ + 6) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    env.set_fix::<i16>(this_ + 6, ((env.fix::<i16>(this_ + 6)) - 1));
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<u16>(this_ + 4) as i32) != (0 as i32)) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0095b1e0_m_FUN_0095b1e0_0(env: &mut Env, this_: u32) -> () {
    let mut object: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.obj_base(104, 0);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = env.obj_base(105, 0);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    object = env.fix::<u32>(this_ + 12);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0095b1e0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
