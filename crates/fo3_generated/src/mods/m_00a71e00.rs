pub fn g00a71e00_m_GetTriangleVertices_0(env: &mut Env, this_: u32, m_usTriangleID: u16, pkP0: u32, pkP1: u32, pkP2: u32) -> () {
    let mut pkModelData: u32 = 0;
    let mut pkVertex: u32 = 0;
    let mut usIndex0: u16 = 0;
    let mut usIndex1: u16 = 0;
    let mut usIndex2: u16 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (pkVertex + ((usIndex2 as u32) * 12));
    env.set_fix::<u32>(pkP2, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (pkVertex + ((usIndex1 as u32) * 12));
    env.set_fix::<u32>(pkP1, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (pkVertex + ((usIndex0 as u32) * 12));
    env.set_fix::<u32>(pkP0, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    pkVertex = env.fix::<u32>(pkModelData + 32);
    __pc = 5;
    }
    7 => {
    pkModelData = env.fix::<u32>((env.ptr_add((this_ as u32), (184 as i64)) as u32));
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00a71e00_vdisp_1(env: &mut Env, obj: u32, a0: u16, a1: u32, a2: u32, a3: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
