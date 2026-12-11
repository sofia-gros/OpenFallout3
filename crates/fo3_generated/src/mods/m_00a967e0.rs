pub fn g00a967e0_m_FUN_00a967e0_0(env: &mut Env, this_: u32, usActive: u16) -> () {
    let mut active: u16 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = usActive;
    env.set_fix::<u16>((env.ptr_add((this_ as u32), (80 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = active;
    env.set_fix::<u16>((env.ptr_add((this_ as u32), (80 as i64)) as u32), __t2);
    __pc = 0;
    }
    3 => {
    __pc = if ((usActive as u16) <= (active as u16)) { 1 } else { 2 };
    }
    4 => {
    active = env.fix::<u16>((env.ptr_add((this_ as u32), (8 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
