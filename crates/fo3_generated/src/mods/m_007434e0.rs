pub fn g007434e0_m_FUN_007434e0_0(env: &mut Env, this_: u32) -> u32 {
    let mut zero: i32 = 0;
    let mut field: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.obj_base(74, 4) as i32);
    env.set_fix::<i32>(this_ + 20, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.obj_base(73, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t3 = zero;
    env.set_fix::<i32>(this_ + 24, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (env.obj_base(42, 4) as u32);
    env.set_fix::<u32>(((this_ + 20) as u32), __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (field as i32);
    env.set_fix::<i32>(this_ + 16, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = zero;
    env.set_fix::<i32>(field, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (env.obj_base(75, 4) as u32);
    env.set_fix::<u32>(this_ + 8, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = (env.obj_base(72, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = zero;
    env.set_fix::<i32>(this_ + 4, __t9);
    __pc = 10;
    }
    12 => {
    field = ((this_ + 12) as u32);
    __pc = 11;
    }
    13 => {
    zero = 0;
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
