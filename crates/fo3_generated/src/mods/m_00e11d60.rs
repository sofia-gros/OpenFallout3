pub fn g00e11d60_m_FUN_00e11d60_0(env: &mut Env, this_: u32, val: i32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (p != PTR_NULL) { 3 } else { 0 };
    }
    2 => {
    let __t1 = (env.fix::<i32>(p) as u32);
    p = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = val;
    env.set_fix::<i32>(env.ptr_add(p, (((12 as i64)) * 4)), __t2);
    __pc = 2;
    }
    4 => {
    __pc = if (p != PTR_NULL) { 3 } else { 0 };
    }
    5 => {
    p = env.fix::<u32>(this_ + 44);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
