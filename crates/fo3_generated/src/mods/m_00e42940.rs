pub fn g00e42940_fn_0(env: &mut Env, p: i32) -> i32 {
    let mut inner: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((env.fix::<i32>(inner + 32) as i32) == (2 as i32)) { 256 } else { 0 });
    __pc = 0;
    }
    2 => {
    inner = env.fix::<u32>((env.ptr_add((p as u32), (124 as i64)) as u32));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
