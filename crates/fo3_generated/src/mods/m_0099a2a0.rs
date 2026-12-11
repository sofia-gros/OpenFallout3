pub fn g0099a2a0_fn_0(env: &mut Env, apEntries: u32, count: i32) -> () {
    let mut i: i32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((i as i32) < (count as i32)) { 5 } else { 0 };
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>((env.ptr_add((p as u32), (16 as i64)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 1;
    env.set_fix::<i32>(p, __t2);
    __pc = 2;
    }
    4 => {
    i = ((i) + 1);
    __pc = 3;
    }
    5 => {
    p = env.ptr_add(env.fix::<u32>(apEntries + ((i as u32) * 4)), (((12 as i64)) * 4));
    __pc = 4;
    }
    6 => {
    __pc = if ((count as i32) > (0 as i32)) { 5 } else { 0 };
    }
    7 => {
    i = 0;
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
