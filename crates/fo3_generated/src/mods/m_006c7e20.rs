pub fn g006c7e20_m_FUN_006c7e20_0(env: &mut Env, this_: u32) -> i32 {
    let mut value: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if ((!(value != PTR_NULL)) || ((env.fix::<i32>(value) as i32) == (0 as i32))) { 2 } else { 1 };
    }
    4 => {
    let __t1 = value;
    env.set_fix::<u32>(this_ + 32, __t1);
    __pc = 3;
    }
    5 => {
    value = (env.ptr_add((this_ as u32), (12 as i64)) as u32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
