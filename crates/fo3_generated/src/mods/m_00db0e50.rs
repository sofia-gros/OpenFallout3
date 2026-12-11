pub fn g00db0e50_fn_0(env: &mut Env, vector: u32, flags: u32) -> u32 {
    let mut signs: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((signs as u32) & (7 as u32)) as u32) << ((4) as u32)) as u32) | (((((env.fix::<u32>(flags + 0) as u32) >> ((28) as u32)) as u32) & (8 as u32)) as u32));
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
