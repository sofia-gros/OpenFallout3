pub fn g00721a20_fn_0(env: &mut Env, unk: i32, pf: u32, pi: u32, unk2: i32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = 1.0f32;
    env.set_fix::<f32>(pf, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (pf != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = 0;
    env.set_fix::<i32>(pi, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (pi != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
