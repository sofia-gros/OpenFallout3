pub fn g00a45470_m_A4547Obj_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a45470_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(8);
    g00a45470_m_A4547Obj_1(env, __t1);
    let _ = __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
