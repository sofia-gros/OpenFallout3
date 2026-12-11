pub fn g00de4a80_m_FUN_00de4a80_0(env: &mut Env, this_: u32) -> () {
    let mut zero: i32 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 152, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 148, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = zero;
    env.set_fix::<i32>(this_ + 156, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 144, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = env.obj_base(377, 4);
    env.set_fix::<u32>((this_ as u32), __t5);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    let __t6 = 1.0f32;
    env.set_fix::<f32>(this_ + 56, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = 1.0f32;
    env.set_fix::<f32>(this_ + 36, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = 1.0f32;
    env.set_fix::<f32>(this_ + 16, __t8);
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    let __t9 = (zero as u32);
    env.set_fix::<u32>(this_ + 8, __t9);
    __pc = 15;
    }
    17 => {
    let __t10 = 5;
    env.set_fix::<i32>(this_ + 80, __t10);
    __pc = 16;
    }
    18 => {
    let __t11 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t11);
    __pc = 17;
    }
    19 => {
    zero = 0;
    __pc = 18;
    }
    _ => { break; }
    }
    }
}
