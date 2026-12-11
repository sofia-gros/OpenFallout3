pub fn g00602060_m_FUN_00602060_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<u8>(this_ + 76) as i32) == (2 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
