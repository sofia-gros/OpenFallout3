pub fn g00625ae0_fn_1(env: &mut Env, pThis: u32) -> u32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u32>(129);
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_g::<u32>(129, __t1);
    __pc = 1;
    }
    3 => {
    return env.fix::<u32>((env.fix::<u32>(pThis + 12) + 4) + 0);
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(pThis + 12) != PTR_NULL) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00625ae0_fn_0(env: &mut Env, pThis: u32, iUnused: i32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (g00625ae0_fn_1(env, pThis) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
