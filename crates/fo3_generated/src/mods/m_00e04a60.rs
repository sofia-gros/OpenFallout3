pub fn g00e04a60_fn_0(env: &mut Env, pData: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>(env.ptr_add((pData as u32), (13 as i64)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (29 as i8);
    env.set_fix::<i8>(env.ptr_add((pData as u32), (12 as i64)), __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i8>(env.ptr_add((pData as u32), (12 as i64))) as i32) == (20 as i32)) && ((env.fix::<i8>(env.ptr_add((pData as u32), (13 as i64))) as i32) == (2 as i32))) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
