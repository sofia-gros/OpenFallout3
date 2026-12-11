pub fn g00dfbcf0_fn_0(env: &mut Env, self_: u32, flag: i32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (2 as u8);
    env.set_fix::<u8>(self_ + 9, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((flag as i32) != (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = (env.obj_base(144, 1) as u32);
    env.set_fix::<u32>(self_ + 36, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.obj_base(143, 4) as u32);
    env.set_fix::<u32>(self_ + 28, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.obj_base(142, 1) as u32);
    env.set_fix::<u32>((self_ + 36), __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.obj_base(141, 4) as u32);
    env.set_fix::<u32>(self_ + 0, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (0 as u8);
    env.set_fix::<u8>(self_ + 9, __t6);
    __pc = 6;
    }
    8 => {
    __pc = if ((flag as i32) != (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    let __t7 = (env.obj_base(140, 4) as u32);
    env.set_fix::<u32>(self_ + 0, __t7);
    __pc = 8;
    }
    10 => {
    __pc = if (self_ != 0) { 9 } else { 0 };
    }
    _ => { break; }
    }
    }
}
