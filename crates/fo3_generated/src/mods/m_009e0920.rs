pub fn g009e0920_fn_0(env: &mut Env, a: u32, pHingeLimitsData: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 28;
    env.set_fix::<i32>(pHingeLimitsData + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 3;
    env.set_fix::<i32>(pHingeLimitsData + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
