pub fn g00d33da0_fn_0(env: &mut Env) -> () {
    let mut v: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_gptr(44, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_gptr(43, __t2);
    __pc = 1;
    }
    3 => {
    v = env.gptr(42);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
