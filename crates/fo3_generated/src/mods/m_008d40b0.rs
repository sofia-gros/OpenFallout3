pub fn g008d40b0_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>(p + 12) as i32) | (64 as i32)) as u16);
    env.set_fix::<u16>(p + 12, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
