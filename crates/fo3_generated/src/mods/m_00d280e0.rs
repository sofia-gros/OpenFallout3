pub fn g00d280e0_m_FUN_00d280e0_0(env: &mut Env, this_: u32) -> () {
    let mut values: u32 = 0;
    let mut current: u32 = 0;
    let mut end: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (current != end) { 6 } else { 0 };
    }
    2 => {
    current = env.ptr_add(current, 4);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(values + ((env.fix::<i32>(current) as u32) * 4)) as i32) >= (0 as i32)) { 5 } else { 2 };
    }
    4 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(this_ + 0));
    values = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = env.fix::<i32>(values + ((env.fix::<i32>(current) as u32) * 4));
    env.set_fix::<i32>(current, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i32>(current) as i32) >= (0 as i32)) { 3 } else { 2 };
    }
    7 => {
    end = env.ptr_add(current, (((env.fix::<i32>(this_ + 4) as i64)) * 4));
    __pc = 1;
    }
    8 => {
    current = env.fix::<u32>(env.fix::<u32>(this_ + 0));
    __pc = 7;
    }
    9 => {
    values = env.fix::<u32>(env.fix::<u32>(this_ + 0));
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
