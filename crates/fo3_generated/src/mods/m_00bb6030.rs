pub fn g00bb6030_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u32>(2);
    __pc = 0;
    }
    2 => {
    let __t1 = (((40 as i32) + ((if ((env.g::<i32>(1) as i32) < (2 as i32)) { 0 } else { 74 }) as i32)) as u32);
    env.set_g::<u32>(2, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.g::<u32>(2) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
