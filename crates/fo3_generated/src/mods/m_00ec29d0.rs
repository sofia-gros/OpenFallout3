pub fn g00ec29d0_m_WaitForJobCompletion_0(env: &mut Env, this_: u32) -> () {
    let mut busy: u8 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u8>(env.fix::<u32>(this_ + 12) + 36);
    busy = __t1;
    __pc = if (((env.fix::<i32>(this_ + 8) as i32) != (0 as i32)) && ((env.fix::<u32>(this_ + 12) == 0) || ((__t1 as i32) != (0 as i32)))) { 2 } else { 0 };
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
