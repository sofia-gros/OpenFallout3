pub fn g00df30c0_fn_0(env: &mut Env, self_: u32, v: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<i32>(self_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
