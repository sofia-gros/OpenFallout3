pub fn g00e47c20_m_FUN_00e47c20_0(env: &mut Env, this_: u32) -> f64 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<i32>((env.ptr_add((this_ as u32), (36 as i64)) as u32)) as i32) - (1 as i32)) as f64);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
