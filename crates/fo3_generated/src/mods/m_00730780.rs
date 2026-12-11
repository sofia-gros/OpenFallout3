pub fn g00730780_m_FUN_00730780_0(env: &mut Env, this_: u32) -> bool {
    let mut index: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    index = ((index) - 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as i32) >= (1 as i32)) { 5 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if (env.fix::<u8>((this_ + 1024) + ((index as u32) * 1)) != 0) { 4 } else { 2 };
    }
    6 => {
    index = 5;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
