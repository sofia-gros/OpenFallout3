pub fn g00a28310_fn_0(env: &mut Env, flag: u32, unused: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(flag, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
