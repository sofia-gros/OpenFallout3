pub fn g005d3de0_m__FUN_005d3de0_0(env: &mut Env, this_: u32) -> () {
    let mut self_: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    self_ = this_;
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g005d3de0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
