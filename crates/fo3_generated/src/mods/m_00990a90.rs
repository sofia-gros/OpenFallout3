pub fn g00990a90_fn_0(env: &mut Env, a: u16, pivot: u16, k: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((((a as u16) - (pivot as u16)) as u32) as u32) >> ((31) as u32)) as u32) + ((((((env.fix::<u16>(k + 0) as u16) - (pivot as u16)) as u32) as u32) >> ((31) as u32)) as u32)) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
