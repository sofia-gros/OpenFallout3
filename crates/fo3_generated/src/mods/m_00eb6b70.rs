pub fn g00eb6b70_m_FUN_00eb6b70_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<i32>(this_ + 128) != 0) || (env.fix::<i32>(this_ + 132) != 0));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
