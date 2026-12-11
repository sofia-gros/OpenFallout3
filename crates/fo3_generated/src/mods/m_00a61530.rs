pub fn g00a61530_fn_0(env: &mut Env, mut str: u32) -> u32 {
    let mut hash: u32 = 0;
    let mut c: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((hash as u32) % (713 as u32));
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<i8>(str) != 0) { 7 } else { 1 };
    }
    3 => {
    let __t1 = ((((hash as u32) * (33 as u32)) as u32) + (c as u32));
    hash = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if (((c as i32) == (46 as i32)) && (!(env.fix::<i8>(str + ((3 as u32) * 1)) != 0))) { 4 } else { 3 };
    }
    6 => {
    str = env.ptr_add(str, 1);
    __pc = 5;
    }
    7 => {
    c = (if (env.fix::<i8>(str) as i32) >= 65 && (env.fix::<i8>(str) as i32) <= 90 { (env.fix::<i8>(str) as i32) + 32 } else { (env.fix::<i8>(str) as i32) });
    __pc = 6;
    }
    8 => {
    hash = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
