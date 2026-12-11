pub fn g00dee7f0_m_FUN_00dee7f0_0(env: &mut Env, this_: u32, a: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 8;
    env.set_fix::<i32>((env.ptr_add((a as u32), (12 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 7;
    env.set_fix::<i32>((env.ptr_add((a as u32), (8 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 384;
    env.set_fix::<i32>((env.ptr_add((a as u32), (4 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>((env.ptr_add((a as u32), (0 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 12;
    env.set_fix::<i32>((env.ptr_add((a as u32), (20 as i64)) as u32), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.ptr_add((this_ as u32), (12 as i64)) as i32);
    env.set_fix::<i32>((env.ptr_add((a as u32), (16 as i64)) as u32), __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
