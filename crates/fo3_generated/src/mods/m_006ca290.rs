pub fn g006ca290_fn_0(env: &mut Env, target: u32, value2: i32, value3: i32, value4: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value4;
    env.set_fix::<i32>(target + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = value3;
    env.set_fix::<i32>(target + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = value2;
    env.set_fix::<i32>(target + 4, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
