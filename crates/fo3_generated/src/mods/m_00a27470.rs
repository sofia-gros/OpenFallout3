pub fn g00a27470_fn_0(env: &mut Env, a: i32, b: i32, c: i32, pOut: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.g::<u32>(2) as i32);
    env.set_fix::<i32>((pOut + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.g::<u32>(1) as i32);
    env.set_fix::<i32>((pOut + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.g::<i32>(0);
    env.set_fix::<i32>((pOut + ((0 as u32) * 4)), __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
