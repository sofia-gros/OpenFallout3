pub fn g00da4970_fn_0(env: &mut Env, self_: u32, a: i32, b: i32, c: u32) -> () {
    let mut iLimit: i32 = 0;
    let mut p: u32 = 0;
    let mut iDiff: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (env.ptr_key((p as u32)) < env.ptr_key(env.fix::<u32>(self_ + 0))) { 6 } else { 0 };
    }
    2 => {
    p = env.ptr_add(p, 12);
    __pc = 1;
    }
    3 => {
    let __t1 = ((env.fix::<i32>(p + 8) as i32) + (((b as i32) - (a as i32)) as i32));
    env.set_fix::<i32>(p + 8, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = ((iDiff as i32) + (b as i32));
    env.set_fix::<i32>(p + 4, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (((iDiff as i32) >= (0 as i32)) && ((iDiff as i32) < (iLimit as i32))) { 4 } else { 2 };
    }
    6 => {
    iDiff = ((env.fix::<i32>(p + 4) as i32) - (a as i32));
    __pc = 5;
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = if (env.ptr_key((p as u32)) >= env.ptr_key(env.fix::<u32>(self_ + 0))) { 7 } else { 6 };
    }
    9 => {
    p = (env.ptr_add((self_ as u32), (1032 as i64)) as u32);
    __pc = 8;
    }
    10 => {
    return;
    __pc = 9;
    }
    11 => {
    __pc = if (self_ == 0) { 10 } else { 9 };
    }
    12 => {
    iLimit = env.fix::<i32>((c + 0));
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
