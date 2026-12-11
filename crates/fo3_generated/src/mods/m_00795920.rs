pub fn g00795920_m_FUN_00795920_0(env: &mut Env, this_: u32, a: i32, b: i32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.cell::<f32>(57, ((((env.fix::<i32>(this_ + 36) as i32) * (3 as i32)) as u32) * 4) as usize);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
