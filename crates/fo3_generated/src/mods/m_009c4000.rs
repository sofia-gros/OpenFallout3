pub fn g009c4000_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>(env.ptr_add(p, (17 as i64)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as i8);
    env.set_fix::<i8>(env.ptr_add(p, (16 as i64)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 1;
    env.set_fix::<u32>((env.ptr_add(p, (12 as i64)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 2;
    env.set_fix::<u32>((env.ptr_add(p, (8 as i64)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 3;
    env.set_fix::<u32>((env.ptr_add(p, (4 as i64)) as u32), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 4;
    env.set_fix::<u32>((env.ptr_add(p, (0 as i64)) as u32), __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
