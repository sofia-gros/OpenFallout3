pub fn g00d3dc10_fn_0(env: &mut Env, apObject: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(((apObject as u32) + ((17 as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>(((apObject as u32) + ((16 as u32) * 1)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 1;
    env.set_fix::<u32>(((apObject as u32) + ((3 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 2;
    env.set_fix::<u32>(((apObject as u32) + ((2 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 3;
    env.set_fix::<u32>(((apObject as u32) + ((1 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 4;
    env.set_fix::<u32>(((apObject as u32) + ((0 as u32) * 4)), __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
