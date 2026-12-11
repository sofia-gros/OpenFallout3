pub fn g00d4f150_fn_0(env: &mut Env, aiUnused: i32, b: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 28;
    env.set_fix::<i32>((b + ((0 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 3;
    env.set_fix::<i32>((b + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
