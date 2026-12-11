pub fn g00a49420_fn_0(env: &mut Env, self_: u32, arg1: i32, arg2: i32) -> u32 {
    let mut d: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((env.ptr_add((d as u32), (16 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (!(d != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    d = env.fix::<u32>((env.ptr_add(self_, (24 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
