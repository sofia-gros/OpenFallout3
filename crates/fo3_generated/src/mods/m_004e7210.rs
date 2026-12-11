pub fn g004e7210_m_FUN_004e7210_0(env: &mut Env, this_: u32) -> bool {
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
    __pc = if ((env.fix::<u32>(this_ + 28) != PTR_NULL) && ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i32) == (39 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
