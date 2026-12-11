pub fn g0061a850_fn_0(env: &mut Env, value: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u32>(env.gptr(1) + 208, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
