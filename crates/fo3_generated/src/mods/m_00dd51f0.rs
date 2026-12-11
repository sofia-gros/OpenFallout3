pub fn g00dd51f0_fn_0(env: &mut Env, a: u32, piValue: u32) -> i32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>((env.ptr_add((a as u32), (4 as i64)) as u32));
    env.set_fix::<i32>(piValue, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
