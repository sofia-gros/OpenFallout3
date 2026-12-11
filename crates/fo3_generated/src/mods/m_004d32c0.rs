pub fn g004d32c0_m_FUN_004d32c0_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    env.set_fix::<i32>((this_ + 128) + 4, ((env.fix::<i32>((this_ + 128) + 4)) - 1));
    __pc = if ((((env.fix::<i32>((this_ + 128) + 4)) - 1) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    p = (this_ + 128);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
