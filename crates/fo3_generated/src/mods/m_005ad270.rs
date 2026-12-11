pub fn g005ad270_m_FUN_005ad270_0(env: &mut Env, this_: u32) -> i32 {
    let mut result: i32 = 0;
    let mut v: i8 = 0;
    let mut __pc: u32 = 5;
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
    let __t1 = 9;
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((v as i32) >= (0 as i32)) && (((v as i32) <= (4 as i32)) || ((v as i32) == (5 as i32)))) { 2 } else { 1 };
    }
    4 => {
    v = env.fix::<i8>((this_ as u32));
    __pc = 3;
    }
    5 => {
    result = 5;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
