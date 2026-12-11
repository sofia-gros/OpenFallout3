pub fn g006a1260_m_FUN_006a1260_0(env: &mut Env, this_: u32, value: i32) -> bool {
    let mut result: bool = false;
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
    let __t1 = true;
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 40, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((value as i32) == (env.fix::<i32>(this_ + 40) as i32)) { 3 } else { 1 };
    }
    5 => {
    result = false;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
