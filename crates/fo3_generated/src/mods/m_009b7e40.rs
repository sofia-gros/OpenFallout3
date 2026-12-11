pub fn g009b7e40_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<i8>(7);
    env.set_fix::<i8>(p, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
