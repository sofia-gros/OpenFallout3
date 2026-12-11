pub fn g00723f00_m_FUN_00723f00_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (73 as i32)) { 4 } else { 0 };
    }
    3 => {
    let __t1 = true;
    env.set_fix::<bool>(((this_ + 0) + ((i as u32) * 48)) + 5, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = (env.x87_to_i64((0.0f32 as f64)) as i32);
    env.set_fix::<i32>(((this_ + 0) + ((i as u32) * 48)) + 8, __t2);
    __pc = 3;
    }
    5 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
