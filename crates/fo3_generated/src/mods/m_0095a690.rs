pub fn g0095a690_m_FUN_0095a690_0(env: &mut Env, this_: u32, a: i32, b: i8) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (-((((1 as i64)) * 4)))), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (-((((2 as i64)) * 4)))), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (-((((3 as i64)) * 4)))), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (-((((4 as i64)) * 4)))), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (-((((5 as i64)) * 4)))), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (-((((6 as i64)) * 4)))), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (((5 as i64)) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (((4 as i64)) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (((3 as i64)) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (((2 as i64)) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = 0.0f32;
    env.set_fix::<f32>(env.ptr_add(p, (((1 as i64)) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = 0.0f32;
    env.set_fix::<f32>(p, __t12);
    __pc = 11;
    }
    13 => {
    p = (((env.fix::<i32>((((env.fix::<i32>((((a as i32) + (40 as i32)) as u32)) as i32) + (28 as i32)) as u32)) as i32) + (24 as i32)) as u32);
    __pc = 12;
    }
    14 => {
    __pc = if (((a != 0) && (env.fix::<i32>((((a as i32) + (40 as i32)) as u32)) != 0)) && (env.fix::<i32>((((env.fix::<i32>((((a as i32) + (40 as i32)) as u32)) as i32) + (28 as i32)) as u32)) != 0)) { 13 } else { 0 };
    }
    15 => {
    let __t13 = (((!(b != 0))) as i8);
    env.set_fix::<i8>(((this_ as u32) + ((242 as u32) * 1)), __t13);
    __pc = 14;
    }
    16 => {
    let __t14 = b;
    env.set_fix::<i8>(((this_ as u32) + ((162 as u32) * 1)), __t14);
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
