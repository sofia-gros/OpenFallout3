pub fn g008a3680_fn_0(env: &mut Env, a: i32, b: i32, c: i32, pDest: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<u8>(6);
    env.set_fix::<u8>(pDest, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
