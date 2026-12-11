pub fn g00730940_m_FUN_00730940_0(env: &mut Env, this_: u32) -> u32 {
    let mut i: i32 = 0;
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
    i = ((i) - 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) >= (0 as i32)) { 5 } else { 1 };
    }
    4 => {
    return env.fix::<u32>((this_ + 1000) + ((i as u32) * 4));
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u8>((this_ + 1024) + ((i as u32) * 1)) != 0) { 4 } else { 2 };
    }
    6 => {
    i = 5;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
