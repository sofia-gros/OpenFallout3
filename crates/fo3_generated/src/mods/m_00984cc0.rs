pub fn g00984cc0_m_DispatchPairs_0(env: &mut Env, this_: u32, mut pairs: u32, mut aiCount: i32) -> () {
    let mut a: u32 = 0;
    let mut b: u32 = 0;
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    aiCount = ((aiCount) - 1);
    __pc = if ((((aiCount) - 1) as i32) >= (0 as i32)) { 5 } else { 0 };
    }
    2 => {
    let __t1 = pairs;
    pairs = env.ptr_add(__t1, 8);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    b = env.fix::<u32>(pairs + 4);
    __pc = 3;
    }
    5 => {
    a = env.fix::<u32>(pairs + 0);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00984cc0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
