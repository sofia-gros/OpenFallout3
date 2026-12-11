pub fn g00bb2ce0_m_FUN_00bb2ce0_0(env: &mut Env, this_: u32, out: u32) -> i32 {
    let mut count: i32 = 0;
    let mut begin: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 24) as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = ((((((((count as i32) * (4 as i32)) as i32) - ((env.fix::<u32>(this_ + 24) as i32) as i32)) as i32) + ((begin as i32) as i32)) as i32) >> ((2) as u32));
    env.set_fix::<i32>(out, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((((begin != 0) && (env.fix::<u32>(this_ + 16) != 0)) && ((env.fix::<i32>(env.fix::<u32>(this_ + 16)) as i32) != (0 as i32))) && (env.fix::<u32>(this_ + 24) != 0)) { 3 } else { 1 };
    }
    5 => {
    begin = env.fix::<u32>(this_ + 24);
    __pc = 4;
    }
    6 => {
    count = ((((env.fix::<u16>(this_ + 28) as u16) * (env.fix::<u16>(this_ + 8) as u16)) as i32) << ((5) as u32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
