pub fn g00a8ff50_m_FUN_00a8ff50_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 8, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as i16);
    env.set_fix::<i16>(this_ + 6, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as i16);
    env.set_fix::<i16>(this_ + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.obj_base(10, 4) as i32);
    env.set_fix::<i32>(this_ + 0, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
