pub fn g00d033f0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.gptr(2);
    env.set_gptr(5, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.gptr(2);
    env.set_gptr(4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.gptr(2);
    env.set_gptr(3, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.gptr(0);
    env.set_gptr(1, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
