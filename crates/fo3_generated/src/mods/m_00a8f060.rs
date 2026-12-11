pub fn g00a8f060_m_FUN_00a8f060_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (80 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (84 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (88 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (92 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
