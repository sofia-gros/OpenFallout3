pub fn g00ba3610_fn_0(env: &mut Env, first: u32, count: u32, ch: u32) -> u32 {
    let mut n: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.ptr_add(first, (count as i64));
    __pc = 0;
    }
    2 => {
    n = ((n) - 1);
    p = env.ptr_add(p, 1);
    let _ = env.ptr_add(p, 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((n as u32) > (0 as u32)) { 4 } else { 1 };
    }
    4 => {
    let __t1 = env.fix::<i8>(ch);
    env.set_fix::<i8>(p, __t1);
    __pc = 2;
    }
    5 => {
    p = first;
    __pc = 3;
    }
    6 => {
    n = count;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
