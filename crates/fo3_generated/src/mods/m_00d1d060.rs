pub fn g00d1d060_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.gptr(59);
    env.set_gptr(60, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.gptr(56);
    env.set_gptr(58, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.gptr(56);
    env.set_gptr(57, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
