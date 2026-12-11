pub fn g00d17280_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.gptr(54);
    env.set_gptr(55, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.gptr(51);
    env.set_gptr(53, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.gptr(51);
    env.set_gptr(52, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
