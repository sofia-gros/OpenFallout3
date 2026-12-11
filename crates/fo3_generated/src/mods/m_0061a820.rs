pub fn g0061a820_fn_0(env: &mut Env, value: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (value as u32);
    env.set_fix::<u32>(env.gptr(1) + 204, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
