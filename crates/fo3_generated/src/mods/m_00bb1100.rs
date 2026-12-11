pub fn g00bb1100_m_FUN_00bb1100_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut j: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if false { 5 } else { 0 };
    }
    3 => {
    let __t1 = j;
    j = ((__t1) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if false { 3 } else { 1 };
    }
    5 => {
    j = (0 as u32);
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
