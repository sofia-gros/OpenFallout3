pub fn g00e484a0_m_ClearReferencedBytes_0(env: &mut Env, this_: u32, arg: u32) -> () {
    let mut i: i32 = 0;
    let mut entry: u32 = 0;
    let mut target: u32 = 0;
    let mut value: u8 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 16) as i32)) { 8 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(target, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = ((env.fix::<u32>(entry) as u32) | (value as u32));
    env.set_fix::<u32>(entry, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (0 as u8);
    env.set_fix::<u8>((entry as u32), __t3);
    __pc = 4;
    }
    6 => {
    value = env.fix::<u8>(target);
    __pc = 5;
    }
    7 => {
    target = env.ptr_add(env.fix::<u32>(arg + 32), (((env.fix::<u32>(entry) as u32) >> ((8) as u32)) as i64));
    __pc = 6;
    }
    8 => {
    entry = (env.fix::<u32>(this_ + 12) + ((i as u32) * 4));
    __pc = 7;
    }
    9 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
