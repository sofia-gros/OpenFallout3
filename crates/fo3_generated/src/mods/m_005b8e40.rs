pub fn g005b8e40_m_FUN_005b8e40_0(env: &mut Env, this_: u32, index: i32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 248) + ((index as u32) * 40));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
