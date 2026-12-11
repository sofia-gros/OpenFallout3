pub fn g008daff0_m_FUN_008daff0_0(env: &mut Env, this_: u32, event: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_fix::<i32>(this_ + 108, ((env.fix::<i32>(this_ + 108)) - 1));
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i32>(this_ + 108) as i32) > (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    __pc = if ((((env.fix::<u32>(env.fix::<u32>(event + 40) + 28) as u32) & (7 as u32)) as u32) == (30 as u32)) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
