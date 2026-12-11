pub fn g00b43cc0_m_FUN_00b43cc0_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut n: i32 = 0;
    let mut r: i32 = 0;
    let mut e: i32 = 0;
    let mut m: i32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = m;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (124 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((e as i32) <= (m as i32)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = ((env.fix::<i32>((env.ptr_add((this_ as u32), (388 as i64)) as u32)) as i32) - (r as i32));
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (388 as i64)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    m = env.fix::<i32>((env.ptr_add((this_ as u32), (120 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<i32>((env.ptr_add((this_ as u32), (388 as i64)) as u32)) as i32) - (r as i32));
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (388 as i64)) as u32), __t3);
    __pc = 0;
    }
    6 => {
    __pc = if (!(env.fix::<i8>(env.ptr_add((this_ as u32), (372 as i64))) != 0)) { 4 } else { 5 };
    }
    7 => {
    let __t4 = (0 as i8);
    env.set_fix::<i8>(env.ptr_add((this_ as u32), (372 as i64)), __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = ((env.fix::<i32>((env.ptr_add((this_ as u32), (120 as i64)) as u32)) as i32) + (n as i32));
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (120 as i64)) as u32), __t5);
    __pc = 7;
    }
    9 => {
    __pc = if ((e as i32) < (0 as i32)) { 8 } else { 6 };
    }
    10 => {
    __pc = if (env.fix::<i8>(env.ptr_add((this_ as u32), (372 as i64))) != 0) { 9 } else { 6 };
    }
    11 => {
    e = env.fix::<i32>((env.ptr_add((this_ as u32), (124 as i64)) as u32));
    __pc = 10;
    }
    12 => {
    let __t6 = ((env.fix::<i32>((env.ptr_add((this_ as u32), (124 as i64)) as u32)) as i32) - (r as i32));
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (124 as i64)) as u32), __t6);
    __pc = 11;
    }
    13 => {
    r = ((a as i32) % (n as i32));
    __pc = 12;
    }
    14 => {
    n = env.fix::<i32>((env.ptr_add((this_ as u32), (320 as i64)) as u32));
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
