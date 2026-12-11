pub fn g00570df0_m_FUN_00570df0_0(env: &mut Env, this_: u32) -> () {
    let mut node: u32 = 0;
    let mut next: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (node != PTR_NULL) { 6 } else { 0 };
    }
    2 => {
    let __t1 = (env.ptr_add((next as u32), (-((16 as i64)))) as u32);
    node = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    __pc = if (!(next != PTR_NULL)) { 3 } else { 2 };
    }
    5 => {
    next = env.fix::<u32>((node + 16) + 4);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    node = (env.fix::<i32>(this_ + 16) as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00570df0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
