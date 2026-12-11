pub fn g00562c30_m_FUN_00562c30_0(env: &mut Env, this_: u32) -> u32 {
    let mut value: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.obj_base(0, 0) as u32);
    value = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (value == 0) { 2 } else { 1 };
    }
    4 => {
    value = env.fix::<u32>(this_ + 24);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
