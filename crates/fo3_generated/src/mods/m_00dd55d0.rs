pub fn g00dd55d0_fn_0(env: &mut Env, arg0: i32, piValue: u32) -> i32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(piValue, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
