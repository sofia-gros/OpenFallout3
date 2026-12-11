pub fn g00475660_fn_0(env: &mut Env, value: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.ptr_add((value as u32), (env.fix::<i8>(value + 16) as i64));
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(value + 24) as i32) == (2 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
