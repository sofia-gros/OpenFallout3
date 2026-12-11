pub fn g00446ec0_m_FUN_00446ec0_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(env.fix::<u32>(this_ + 1024) + ((((index as u32) - (1 as u32)) as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 1024) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    return this_;
    __pc = 3;
    }
    5 => {
    __pc = if ((index as u32) == (0 as u32)) { 4 } else { 3 };
    }
    6 => {
    __pc = if ((index as u32) <= (env.fix::<u32>(this_ + 1020) as u32)) { 5 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
