pub fn g00ada500_fn_0(env: &mut Env) -> u32 {
    let mut i: u32 = 0;
    let mut e: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<i32>(e) as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = ((i as u32) + (1 as u32));
    env.set_g::<u32>(82, __t1);
    __pc = 1;
    }
    3 => {
    e = env.ptr_add(env.gptr(81), (((i as i64)) * 4));
    __pc = 2;
    }
    4 => {
    i = env.g::<u32>(82);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
