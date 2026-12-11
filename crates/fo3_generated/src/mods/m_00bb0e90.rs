pub fn g00bb0e90_m_FUN_00bb0e90_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((this_ as u32) + ((((144 as i32) / (4 as i32)) as u32) * 4));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
