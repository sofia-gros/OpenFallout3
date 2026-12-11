pub fn g00c5ced0_m_FUN_00c5ced0_0(env: &mut Env, this_: u32, a: i32, b: i32, c: i32, d: i32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = d;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (208 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = c;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (204 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = b;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (200 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = a;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (196 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.obj_base(17, 4);
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (0 as i64)) as u32), __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
