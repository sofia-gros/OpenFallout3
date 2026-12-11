pub fn g008a75e0_fn_0(env: &mut Env, afBlendWeight: f32, pA: u32, pB: u32, pOut: u32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>((pA + 4) + 8);
    env.set_fix::<i32>(pOut + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>((pA + 4) + 4);
    env.set_fix::<i32>(pOut + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>((pA + 4) + 0);
    env.set_fix::<i32>(pOut + 0, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>((pB + 4) + 8);
    env.set_fix::<i32>(pOut + 8, __t4);
    __pc = 0;
    }
    5 => {
    let __t5 = env.fix::<i32>((pB + 4) + 4);
    env.set_fix::<i32>(pOut + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>((pB + 4) + 0);
    env.set_fix::<i32>(pOut + 0, __t6);
    __pc = 5;
    }
    7 => {
    __pc = if ((afBlendWeight as f64) < (1.0f32 as f64)) { 3 } else { 6 };
    }
    _ => { break; }
    }
    }
}
