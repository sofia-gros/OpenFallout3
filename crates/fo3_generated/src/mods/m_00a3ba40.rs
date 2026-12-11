pub fn g00a3ba40_fn_0(env: &mut Env, x: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((((x as u32) >> ((1) as u32)) as u32) & (112 as u32)) as u32) + ((env.obj_base(53, 0) as u32) as u32)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
