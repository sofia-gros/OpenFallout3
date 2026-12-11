pub fn g005c2d40_m_FUN_005c2d40_0(env: &mut Env, this_: u32) -> u32 {
    let mut eax: u32 = 0;
    let mut ecx: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return eax;
    __pc = 0;
    }
    2 => {
    let __t1 = ((((eax as u32) + (eax as u32)) as u32) + (28 as u32));
    eax = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((eax as u32) + (((eax as u32) * (2 as u32)) as u32));
    eax = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = ((ecx as u32) + (((eax as u32) * (2 as u32)) as u32));
    eax = __t3;
    __pc = 3;
    }
    5 => {
    ecx = env.fix::<u32>(this_ + 32);
    __pc = 4;
    }
    6 => {
    eax = env.fix::<u32>(this_ + 48);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}
