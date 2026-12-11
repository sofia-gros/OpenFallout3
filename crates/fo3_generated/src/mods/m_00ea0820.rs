pub fn g00ea0820_m_FUN_00ea0820_0(env: &mut Env, this_: u32, aPoint1: u32, aPoint2: u32, aPoint3: u32, aPoint4: u32, aPoint5: u32) -> () {
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>((env.ptr_add((aPoint5 as u32), (8 as i64)) as u32));
    env.set_fix::<i32>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>((env.ptr_add((aPoint5 as u32), (4 as i64)) as u32));
    env.set_fix::<i32>(this_ + 44, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>((aPoint5 as u32));
    env.set_fix::<i32>(this_ + 40, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>((env.ptr_add((aPoint4 as u32), (8 as i64)) as u32));
    env.set_fix::<i32>(this_ + 36, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>((env.ptr_add((aPoint4 as u32), (4 as i64)) as u32));
    env.set_fix::<i32>(this_ + 32, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>((aPoint4 as u32));
    env.set_fix::<i32>(this_ + 28, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<i32>((env.ptr_add((aPoint3 as u32), (8 as i64)) as u32));
    env.set_fix::<i32>(this_ + 24, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<i32>((env.ptr_add((aPoint3 as u32), (4 as i64)) as u32));
    env.set_fix::<i32>(this_ + 20, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<i32>((aPoint3 as u32));
    env.set_fix::<i32>(this_ + 16, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>((env.ptr_add((aPoint1 as u32), (8 as i64)) as u32));
    env.set_fix::<f32>(this_ + 60, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>((env.ptr_add((aPoint1 as u32), (4 as i64)) as u32));
    env.set_fix::<f32>(this_ + 56, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>((aPoint1 as u32));
    env.set_fix::<f32>(this_ + 52, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<i32>((env.ptr_add((aPoint2 as u32), (8 as i64)) as u32));
    env.set_fix::<i32>(this_ + 12, __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<i32>((env.ptr_add((aPoint2 as u32), (4 as i64)) as u32));
    env.set_fix::<i32>(this_ + 8, __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<i32>((aPoint2 as u32));
    env.set_fix::<i32>(this_ + 4, __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = (env.obj_base(6, 4) as i32);
    env.set_fix::<i32>(this_ + 0, __t16);
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
