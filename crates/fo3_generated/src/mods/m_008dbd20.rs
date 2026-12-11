pub fn g008dbd20_m_FUN_008dbd20_0(env: &mut Env, this_: u32, i: i32) -> i32 {
    let mut j: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 8) + ((j as u32) * 4));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if ((j as i32) < (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    j = env.fix::<i32>(env.fix::<u32>(this_ + 32) + ((i as u32) * 4));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
