pub fn g00a6cd00_fn_0(env: &mut Env, mut p: u32, edx: i32) -> u32 {
    let mut n: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return n;
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 4 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(p + 48);
    p = __t1;
    __pc = 2;
    }
    4 => {
    n = ((n) + 1);
    __pc = 3;
    }
    5 => {
    n = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
