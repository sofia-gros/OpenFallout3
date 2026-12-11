pub fn g00c43160_m_IsEqual_1(env: &mut Env, this_: u32, other: u32) -> i8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00c43160_m_FUN_00c43160_0(env: &mut Env, this_: u32, other: u32) -> i8 {
    let mut result: i8 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    result = g00c43160_m_IsEqual_1(env, this_, other);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
