pub fn g005d20c0_fn_0(env: &mut Env, arg: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>((env.fix::<u32>((env.ptr_add((arg as u32), (8 as i64)) as u32)) as u32)) as i32) == (3 as i32))) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
