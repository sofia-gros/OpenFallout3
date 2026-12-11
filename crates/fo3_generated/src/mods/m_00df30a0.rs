pub fn g00df30a0_fn_0(env: &mut Env, piTarget: u32, iValue: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = iValue;
    env.set_fix::<i32>(piTarget, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
