pub fn g005c4630_fn_0(env: &mut Env, a: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>((env.fix::<u32>((env.ptr_add((a as u32), (8 as i64)) as u32)) as u32)) as i32) == (4 as i32))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
