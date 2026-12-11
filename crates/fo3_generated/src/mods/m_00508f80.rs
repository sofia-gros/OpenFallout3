pub fn g00508f80_m_FUN_00508f80_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u32);
    env.set_fix::<u32>((this_ + 48) + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 80, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 76, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 72, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 16.0f32;
    env.set_fix::<f32>((this_ + 48) + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 15.0f32;
    env.set_fix::<f32>((this_ + 48) + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (2 as u32);
    env.set_fix::<u32>((this_ + 48) + 4, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 0.25f32;
    env.set_fix::<f32>((this_ + 48) + 0, __t8);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
