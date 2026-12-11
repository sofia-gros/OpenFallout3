pub fn g004e6980_m_FUN_004e6980_0(env: &mut Env, this_: u32, value: i8) -> () {
    let mut flags: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = flags;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((flags as i32) | (512 as i32));
    flags = __t2;
    __pc = 1;
    }
    3 => {
    let __t3 = ((flags as i32) & (16777213 as i32));
    flags = __t3;
    __pc = 1;
    }
    4 => {
    __pc = if ((value as i32) != (0 as i32)) { 2 } else { 3 };
    }
    5 => {
    flags = env.fix::<i32>(this_ + 8);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i8>(env.fix::<u32>(this_ + 28) + 4) as i32) == (34 as i32)) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}
