pub fn g00606fd0_m_FUN_00606fd0_0(env: &mut Env, this_: u32, count: u32, nodes: u32) -> () {
    let mut cur: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(cur + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as u32) < (((count as u32) - (1 as u32)) as u32)) { 6 } else { 2 };
    }
    5 => {
    let __t2 = env.fix::<u32>(cur + 8);
    cur = __t2;
    __pc = 3;
    }
    6 => {
    let __t3 = env.ptr_add(cur, (((1 as i64)) * 12));
    env.set_fix::<u32>(cur + 8, __t3);
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 4;
    }
    8 => {
    cur = nodes;
    __pc = 7;
    }
    9 => {
    __pc = if ((({ let __o = env.fix::<i32>(((this_ + 4) as u32)); if __o == (0 as i32) { env.set_fix::<i32>(((this_ + 4) as u32), 1 as i32); } __o }) as i32) != (0 as i32)) { 9 } else { 8 };
    }
    10 => {
    let __t5 = nodes;
    env.set_fix::<u32>(this_ + 8, __t5);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
