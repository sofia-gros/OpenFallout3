pub fn g007ad430_m_Elem7ad430_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 4, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g007ad430_fn_0(env: &mut Env, p: u32, n: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (n as u32)) { 3 } else { 0 };
    }
    3 => {
    let __t1: u32 = env.alloc(8);
    g007ad430_m_Elem7ad430_1(env, __t1);
    let _ = __t1;
    __pc = 1;
    }
    4 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
