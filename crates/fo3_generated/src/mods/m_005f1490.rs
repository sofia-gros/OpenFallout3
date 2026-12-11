pub fn g005f1490_m_FUN_005f1490_0(env: &mut Env, this_: u32, newValue: i32) -> () {
    let mut self_: u32 = 0;
    let mut oldValue: i32 = 0;
    let mut oldRef: u32 = 0;
    let mut newRef: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    newRef = (env.ptr_add((newValue as u32), (16 as i64)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((newValue as i32) != (0 as i32)) { 2 } else { 0 };
    }
    4 => {
    let __t1 = newValue;
    env.set_fix::<i32>(self_ + 148, __t1);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if ((({ let __v = env.fix::<i32>((oldRef + 4)) - 1; env.set_fix::<i32>((oldRef + 4), __v); __v }) as i32) == (0 as i32)) { 5 } else { 4 };
    }
    7 => {
    oldRef = (env.ptr_add((oldValue as u32), (16 as i64)) as u32);
    __pc = 6;
    }
    8 => {
    __pc = if ((oldValue as i32) != (0 as i32)) { 7 } else { 4 };
    }
    9 => {
    __pc = if ((oldValue as i32) != (newValue as i32)) { 8 } else { 0 };
    }
    10 => {
    oldValue = env.fix::<i32>(self_ + 148);
    __pc = 9;
    }
    11 => {
    self_ = this_;
    __pc = 10;
    }
    _ => { break; }
    }
    }
}

pub fn g005f1490_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
