pub fn g00baf6e0_fn_0(env: &mut Env, dst: u32, count: u32, src: u32) -> u32 {
    let mut n: u32 = 0;
    let mut out: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.ptr_add(dst, (((count as i64)) * 2));
    __pc = 0;
    }
    2 => {
    __pc = if ((n as u32) > (0 as u32)) { 5 } else { 1 };
    }
    3 => {
    out = env.ptr_add(out, 2);
    __pc = 2;
    }
    4 => {
    let __t1 = ((n as u32) - (1 as u32));
    n = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = env.fix::<u16>(src);
    env.set_fix::<u16>(out, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if ((n as u32) > (0 as u32)) { 5 } else { 1 };
    }
    7 => {
    out = dst;
    __pc = 6;
    }
    8 => {
    n = count;
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
