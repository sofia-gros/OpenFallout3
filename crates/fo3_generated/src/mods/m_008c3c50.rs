pub fn g008c3c50_fn_0(env: &mut Env, pThis: u32, arg1: i32, ppkKeysOut: u32, piKeyOut: u32, piCountOut: u32, pKeySize: u32) -> () {
    let mut pkKey: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<i32>(pkKey + 12) as u32);
    env.set_fix::<u32>(ppkKeysOut, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u8>(pkKey + 20);
    env.set_fix::<u8>(pKeySize, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>(pkKey + 16);
    env.set_fix::<i32>(piCountOut, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(pkKey + 8);
    env.set_fix::<i32>(piKeyOut, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as u8);
    env.set_fix::<u8>(pKeySize, __t5);
    __pc = 0;
    }
    6 => {
    let __t6 = (0 as u32);
    env.set_fix::<u32>(ppkKeysOut, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0;
    env.set_fix::<i32>(piCountOut, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 0;
    env.set_fix::<i32>(piKeyOut, __t8);
    __pc = 7;
    }
    9 => {
    __pc = if (pkKey != PTR_NULL) { 4 } else { 8 };
    }
    10 => {
    pkKey = env.fix::<u32>((env.ptr_add((pThis as u32), (64 as i64)) as u32));
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
