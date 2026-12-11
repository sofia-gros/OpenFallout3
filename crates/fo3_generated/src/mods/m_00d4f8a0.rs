pub fn g00d4f8a0_fn_0(env: &mut Env, aiUnused: i32, apConstraintData: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 72;
    env.set_fix::<i32>((env.ptr_add((apConstraintData as u32), (0 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 8;
    env.set_fix::<i32>((env.ptr_add((apConstraintData as u32), (4 as i64)) as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
