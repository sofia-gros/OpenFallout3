pub fn g004d35c0_m_FUN_004d35c0_0(env: &mut Env, this_: u32, target: u32) -> () {
    let mut current: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = target;
    env.set_fix::<u32>(this_ + 72, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (current != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = if (current != target) { 3 } else { 0 };
    }
    5 => {
    current = env.fix::<u32>(this_ + 72);
    __pc = 4;
    }
    6 => {
    __pc = if (!(((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0)) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g004d35c0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
