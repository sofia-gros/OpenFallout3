pub fn g0042b9f0_fn_0(env: &mut Env, value: i32, dst: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(dst, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
