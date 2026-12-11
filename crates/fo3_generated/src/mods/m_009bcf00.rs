pub fn g009bcf00_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as i8);
    env.set_fix::<i8>(env.ptr_add((p as u32), (48 as i64)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1;
    env.set_fix::<u32>((env.ptr_add((p as u32), (4 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 2;
    env.set_fix::<u32>((env.ptr_add((p as u32), (36 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 3;
    env.set_fix::<u32>((env.ptr_add((p as u32), (32 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 4;
    env.set_fix::<u32>((env.ptr_add((p as u32), (28 as i64)) as u32), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 5;
    env.set_fix::<u32>((env.ptr_add((p as u32), (24 as i64)) as u32), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 6;
    env.set_fix::<u32>((env.ptr_add((p as u32), (20 as i64)) as u32), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = 7;
    env.set_fix::<u32>((env.ptr_add((p as u32), (16 as i64)) as u32), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = 8;
    env.set_fix::<u32>((env.ptr_add((p as u32), (12 as i64)) as u32), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = 9;
    env.set_fix::<u32>((env.ptr_add((p as u32), (8 as i64)) as u32), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = 10;
    env.set_fix::<u32>((env.ptr_add((p as u32), (40 as i64)) as u32), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = 11;
    env.set_fix::<u32>((env.ptr_add((p as u32), (44 as i64)) as u32), __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = 12;
    env.set_fix::<u32>((env.ptr_add((p as u32), (0 as i64)) as u32), __t13);
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
