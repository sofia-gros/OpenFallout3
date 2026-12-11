pub fn g006a10f0_m_FUN_006a10f0_0(env: &mut Env, this_: u32, arg: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(this_ + 24) as i32) | (256 as i32));
    env.set_fix::<i32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((arg != 0) && (((env.fix::<u8>(arg + 4) as i32) == (24 as i32)) || ((env.fix::<u8>(arg + 4) as i32) == (26 as i32)))) { 1 } else { 0 };
    }
    3 => {
    let __t2 = arg;
    env.set_fix::<u32>(this_ + 60, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
