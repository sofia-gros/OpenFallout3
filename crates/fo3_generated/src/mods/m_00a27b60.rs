pub fn g00a27b60_fn_0(env: &mut Env, mut apDest: u32, mut apSource: u32) -> () {
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>((apSource as u32) + 8);
    env.set_fix::<u32>((apDest as u32) + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>((apSource as u32) + 4);
    env.set_fix::<u32>((apDest as u32) + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>((apSource as u32) + 0);
    env.set_fix::<u32>((apDest as u32) + 0, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.ptr_add((apSource as u32), (52 as i64)) as u32);
    apSource = __t4;
    __pc = 3;
    }
    5 => {
    let __t5 = (env.ptr_add((apDest as u32), (52 as i64)) as u32);
    apDest = __t5;
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<u32>(apSource + 48);
    env.set_fix::<u32>(apDest + 48, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<u32>(apSource + 44);
    env.set_fix::<u32>(apDest + 44, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<u32>(apSource + 40);
    env.set_fix::<u32>(apDest + 40, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<u32>(apSource + 36);
    env.set_fix::<u32>(apDest + 36, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<u32>(apSource + 32);
    env.set_fix::<u32>(apDest + 32, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<u32>(apSource + 28);
    env.set_fix::<u32>(apDest + 28, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<u32>(apSource + 24);
    env.set_fix::<u32>(apDest + 24, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<u32>(apSource + 20);
    env.set_fix::<u32>(apDest + 20, __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<u32>(apSource + 16);
    env.set_fix::<u32>(apDest + 16, __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<u32>(apSource + 12);
    env.set_fix::<u32>(apDest + 12, __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = env.fix::<u32>(apSource + 8);
    env.set_fix::<u32>(apDest + 8, __t16);
    __pc = 15;
    }
    17 => {
    let __t17 = env.fix::<u32>(apSource + 4);
    env.set_fix::<u32>(apDest + 4, __t17);
    __pc = 16;
    }
    18 => {
    let __t18 = env.fix::<f32>(apSource + 0);
    env.set_fix::<f32>(apDest + 0, __t18);
    __pc = 17;
    }
    _ => { break; }
    }
    }
}
