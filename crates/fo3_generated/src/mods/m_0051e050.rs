pub fn g0051e050_m_FUN_0051e050_0(env: &mut Env, this_: u32, input: bool) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 3;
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
    let __t1 = (result as u8);
    env.set_fix::<u8>(this_ + 544, __t1);
    __pc = 1;
    }
    3 => {
    result = (if (env.fix::<bool>(this_ + 543) && input) { 1 } else { 0 });
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
