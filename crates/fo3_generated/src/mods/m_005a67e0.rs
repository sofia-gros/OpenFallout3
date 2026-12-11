pub fn g005a67e0_m_FUN_005a67e0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i32>(this_ + 24) as i32) >= (2 as i32)) && (((env.fix::<i32>(this_ + 24) as i32) <= (5 as i32)) || ((env.fix::<i32>(this_ + 24) as i32) == (26 as i32)))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
