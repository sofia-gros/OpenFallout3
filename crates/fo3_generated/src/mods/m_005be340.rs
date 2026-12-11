pub fn g005be340_m_FUN_005be340_0(env: &mut Env, this_: u32, key: u32) -> i32 {
    let mut i: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 216) as u32)) { 5 } else { 1 };
    }
    4 => {
    return (i as i32);
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 212) + ((i as u32) * 4)) + 12) == env.fix::<u32>(key)) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
