pub fn g00501330_fn_0(env: &mut Env, key: u32, x: u32, y: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (key as i16);
    env.set_fix::<i16>(y, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((key as u32) >> ((16) as u32)) as i16);
    env.set_fix::<i16>(x, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
