pub fn g009d1020_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as i8);
    env.set_fix::<i8>(p + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.obj_base(6, 1) as u32);
    env.set_fix::<u32>(p + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.obj_base(5, 1) as u32);
    env.set_fix::<u32>(p + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.obj_base(4, 1) as u32);
    env.set_fix::<u32>(p + 32, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.obj_base(3, 1) as u32);
    env.set_fix::<u32>(p + 28, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.obj_base(2, 1) as u32);
    env.set_fix::<u32>(p + 24, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0;
    env.set_fix::<i32>(p + 20, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 0;
    env.set_fix::<i32>(p + 16, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = 0;
    env.set_fix::<i32>(p + 12, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 0;
    env.set_fix::<i32>(p + 8, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = 0;
    env.set_fix::<i32>(p + 40, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = (env.obj_base(1, 1) as u32);
    env.set_fix::<u32>(p + 44, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = (env.obj_base(0, 1) as u32);
    env.set_fix::<u32>(p + 0, __t13);
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
