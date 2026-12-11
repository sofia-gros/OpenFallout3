pub fn g00a56ba0_m_FUN_00a56ba0_0(env: &mut Env, this_: u32, input: u32, position: u32) -> () {
    let mut tempScale: f32 = 0.0;
    let mut dx: i32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>((this_ + 28), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>((this_ + 32) + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(position + 12);
    env.set_fix::<f32>(((this_ + 32) + 12), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(position + 8);
    env.set_fix::<f32>((this_ + 32) + 8, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(position + 4);
    env.set_fix::<f32>((this_ + 32) + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(position + 0);
    env.set_fix::<f32>((this_ + 32) + 0, __t6);
    __pc = 5;
    }
    7 => {
    env.set_fix::<u16>(input + 6, ((env.fix::<u16>(input + 6)) + 1));
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<u16>(input + 4) as i32) != (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    let __t7 = input;
    env.set_fix::<u32>(this_ + 24, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = (env.obj_base(56, 4) as u32);
    env.set_fix::<u32>(this_ + 20, __t8);
    __pc = 9;
    }
    11 => {
    let __t9 = (env.obj_base(55, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t9);
    __pc = 10;
    }
    12 => {
    let __t10 = 12;
    env.set_fix::<i32>(this_ + 12, __t10);
    __pc = 11;
    }
    13 => {
    let __t11 = tempScale;
    env.set_fix::<f32>(this_ + 16, __t11);
    __pc = 12;
    }
    14 => {
    let __t12 = 0;
    env.set_fix::<i32>(this_ + 8, __t12);
    __pc = 13;
    }
    15 => {
    let __t13 = (dx as u16);
    env.set_fix::<u16>(this_ + 6, __t13);
    __pc = 14;
    }
    16 => {
    dx = 1;
    __pc = 15;
    }
    17 => {
    tempScale = env.fix::<f32>(input + 16);
    __pc = 16;
    }
    _ => { break; }
    }
    }
}
