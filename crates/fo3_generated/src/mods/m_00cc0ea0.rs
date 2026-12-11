pub fn g00cc0ea0_m_FUN_0079fc80_1(env: &mut Env, this_: u32, i: i32, v: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<i32>((env.fix::<u32>(this_ + 28) + ((i as u32) * 20)) + 4, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00cc0ea0_fn_0(env: &mut Env, pOwner: u32, pContext: u32) -> () {
    let mut c: u32 = 0;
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
    __pc = if ((i as i32) < (env.fix::<i32>(c + 32) as i32)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    c = (pContext as u32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
