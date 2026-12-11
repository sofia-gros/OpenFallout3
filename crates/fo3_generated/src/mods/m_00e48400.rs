pub fn g00e48400_m_FUN_00e48400_0(env: &mut Env, this_: u32, source: u32) -> () {
    let mut state: u8 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(source + 36);
    env.set_fix::<i32>(this_ + 36, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(source + 32);
    env.set_fix::<i32>(this_ + 32, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>(source + 28);
    env.set_fix::<i32>(this_ + 28, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(source + 24);
    env.set_fix::<i32>(this_ + 24, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>(source + 20);
    env.set_fix::<i32>(this_ + 20, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.obj_base(62, 4);
    env.set_fix::<u32>(this_ + 0, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(source + 16);
    env.set_fix::<f32>(this_ + 16, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(source + 12);
    env.set_fix::<f32>(this_ + 12, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = state;
    env.set_fix::<u8>(this_ + 8, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.obj_base(61, 4);
    env.set_fix::<u32>((this_ + 0), __t10);
    __pc = 9;
    }
    11 => {
    state = env.fix::<u8>(source + 8);
    __pc = 10;
    }
    12 => {
    let __t11 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = env.obj_base(60, 4);
    env.set_fix::<u32>(this_ + 0, __t12);
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
