pub fn g00e3b790_fn_1(env: &mut Env, pkCell: u32, iByte: i32, iPair: i32, ucValue: u8) -> () {
    let mut iShift: i32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((env.fix::<u8>((pkCell + 0) + ((iByte as u32) * 1)) as u8) & ((!(((3 as i32) << ((iShift) as u32)) as u8)) as u8)) as u8) | ((((ucValue as i32) << ((iShift) as u32)) as u8) as u8));
    env.set_fix::<u8>(((pkCell + 0) + ((iByte as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    iShift = ((iPair as i32) * (2 as i32));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00e3b790_fn_0(env: &mut Env, pkGrid: u32, iByte: i32, iPair: i32) -> () {
    let mut pkCell: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    pkCell = (env.fix::<u32>(env.fix::<u32>(pkGrid + 48) + 28) + ((env.fix::<i32>(env.fix::<u32>(pkGrid + 12) + 28) as u32) * 48));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
