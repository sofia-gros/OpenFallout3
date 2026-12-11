pub fn g00df7d00_fn_0(env: &mut Env, pSource: u32, pDest: u32) -> () {
    let mut s: u32 = 0;
    let mut d: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>((env.ptr_add(s, (64 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (64 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>((env.ptr_add(s, (52 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (52 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>((env.ptr_add(s, (60 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (60 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>((env.ptr_add(s, (48 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (48 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>((env.ptr_add(s, (44 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (44 as i64)) as u32), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>((env.ptr_add(s, (40 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (40 as i64)) as u32), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<i32>((env.ptr_add(s, (56 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (56 as i64)) as u32), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<i32>((env.ptr_add(s, (36 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (36 as i64)) as u32), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<i32>((env.ptr_add(s, (32 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (32 as i64)) as u32), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<i32>((env.ptr_add(s, (16 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (16 as i64)) as u32), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<i32>((env.ptr_add(s, (28 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (28 as i64)) as u32), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<i32>((env.ptr_add(s, (20 as i64)) as u32));
    env.set_fix::<i32>((env.ptr_add(d, (20 as i64)) as u32), __t12);
    __pc = 11;
    }
    13 => {
    d = (pDest as u32);
    __pc = 12;
    }
    14 => {
    s = (pSource as u32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
