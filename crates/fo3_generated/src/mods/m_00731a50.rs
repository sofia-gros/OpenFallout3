pub fn g00731a50_m_FUN_00731a50_0(env: &mut Env, this_: u32) -> i32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(p + ((((44 as i32) / (4 as i32)) as u32) * 4));
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 280);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
