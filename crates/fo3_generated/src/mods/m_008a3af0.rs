pub fn g008a3af0_fn_0(env: &mut Env, arg0: i32, arg1: i32, arg2: i32, pDest: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pDest;
    __pc = 0;
    }
    2 => {
    let __t1 = env.g::<i32>(3);
    env.set_fix::<i32>((pDest + ((3 as u32) * 4)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<i32>(2);
    env.set_fix::<i32>((pDest + ((2 as u32) * 4)), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.g::<i32>(1);
    env.set_fix::<i32>((pDest + ((1 as u32) * 4)), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.g::<i32>(0);
    env.set_fix::<i32>((pDest + ((0 as u32) * 4)), __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
