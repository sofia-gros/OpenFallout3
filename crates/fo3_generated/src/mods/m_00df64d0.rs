pub fn g00df64d0_fn_0(env: &mut Env, p: u32, b: i32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>((env.ptr_add((p as u32), (16 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1;
    env.set_fix::<i32>((p as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>((env.ptr_add((p as u32), (40 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>((env.ptr_add((p as u32), (36 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as u16);
    env.set_fix::<u16>((env.ptr_add((p as u32), (34 as i64)) as u32), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (0 as u16);
    env.set_fix::<u16>((env.ptr_add((p as u32), (32 as i64)) as u32), __t6);
    __pc = 5;
    }
    7 => {
    __pc = if ((p != PTR_NULL) && (b != 0)) { 6 } else { 0 };
    }
    _ => { break; }
    }
    }
}
