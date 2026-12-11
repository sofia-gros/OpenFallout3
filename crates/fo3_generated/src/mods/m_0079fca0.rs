pub fn g0079fca0_m_FUN_0079fca0_0(env: &mut Env, this_: u32) -> () {
    let mut n: u32 = 0;
    let mut offset: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((n as u32) != (0 as u32)) { 4 } else { 0 };
    }
    2 => {
    let __t1 = n;
    n = ((__t1) - 1);
    __pc = 1;
    }
    3 => {
    let __t2 = ((offset as i32) + (20 as i32));
    offset = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>((env.ptr_add(env.ptr_add((env.fix::<u32>(this_ + 28) as u32), (offset as i64)), (4 as i64)) as u32), __t3);
    __pc = 3;
    }
    5 => {
    offset = 0;
    __pc = 4;
    }
    6 => {
    return;
    __pc = 5;
    }
    7 => {
    __pc = if ((n as u32) <= (0 as u32)) { 6 } else { 5 };
    }
    8 => {
    n = env.fix::<u32>(this_ + 32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
