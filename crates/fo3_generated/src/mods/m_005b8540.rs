pub fn g005b8540_fn_0(env: &mut Env, a1: i32, a2: i16, a3: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return a1;
    __pc = 0;
    }
    2 => {
    let __t1 = a3;
    env.set_fix::<i32>((((a1 as i32) + (6 as i32)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = a2;
    env.set_fix::<i16>((((a1 as i32) + (4 as i32)) as u32), __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
