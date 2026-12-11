pub fn g00a75f10_fn_0(env: &mut Env, self_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((env.ptr_add(self_, (76 as i64)) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
