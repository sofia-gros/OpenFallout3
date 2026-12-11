pub fn g007a65e0_m_FUN_007a65e0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.cell::<i32>(37, ((env.fix::<i32>(this_ + 4) as u32) * 4) as usize);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
