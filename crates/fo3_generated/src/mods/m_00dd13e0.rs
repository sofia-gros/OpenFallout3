pub fn g00dd13e0_fn_0(env: &mut Env, base: u32, index: i32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.ptr_add(env.ptr_add(base, (32 as i64)), (((((index as i32) * (9 as i32)) as i32) << ((4) as u32)) as i64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
