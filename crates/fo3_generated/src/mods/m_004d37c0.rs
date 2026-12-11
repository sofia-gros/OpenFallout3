pub fn g004d37c0_m_FUN_004d37c0_0(env: &mut Env, this_: u32, input: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = input;
    env.set_fix::<u32>(this_ + 192, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((env.fix::<u8>(this_ + 36) as i32) & (1 as i32)) != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
