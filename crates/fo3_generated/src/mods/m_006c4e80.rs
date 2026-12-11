pub fn g006c4e80_fn_0(env: &mut Env, material: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.cell::<i32>(377, ((material as u32) * 4) as usize);
    __pc = 1;
    }
    3 => {
    __pc = if (((((material as i32) - (1 as i32)) as u32) as u32) <= (30 as u32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
