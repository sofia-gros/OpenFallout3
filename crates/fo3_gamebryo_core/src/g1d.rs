// Group g1d: binary file-format readers (tag-stream parsers).
// Evidence: 0x00ba40c0, 0x00ba53b0, 0x00bbe370, 0x00ba89c0, 0x00ba3d80,
// 0x00bba060, 0x00ba3c00.

pub trait ReaderHost {
    fn next_tag(&mut self) -> i32; // seam: tag reader
    fn next_float(&mut self) -> f32; // seam: float reader
    fn next_bool(&mut self) -> bool; // seam: bool reader
    fn next_string(&mut self) -> String; // seam: string reader
    fn at_eof(&self) -> bool; // seam: end-of-stream check
    fn basename(&self, s: &str) -> String; // seam: path-to-name conversion (0x00ba3c00)
    fn read_settings(&mut self); // seam: nested settings reader (0x00ba3d80 tag 9005)
    fn load_object(&mut self) -> u32; // seam: object load returning an id (tag 0x32cd companion)
    fn load_geometry(&mut self, id: u32); // seam: geometry load (0x00bba060 tag 0x32cd)
    fn begin_records(&mut self); // seam: record collection reset (tag 0x32d0)
    fn push_record(&mut self, rec: &NamedRecord); // seam: record append
    fn format_error(&self, fmt_id: u32, token: i32) -> String; // seam: formatted message builder
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedRecord {
    pub name: String,
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
}

impl NamedRecord {
    pub fn new() -> Self {
        NamedRecord { name: String::new(), a: 0.5, b: 1.0, c: 0.0, d: 0.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TreeMesh {
    pub count00: i32,
    pub values04: Vec<f32>,
    pub count08: i32,
    pub values0c: Vec<f32>,
    pub count10: i32,
    pub values14: Vec<f32>,
    pub name: String,
    pub tail: [f32; 8], // canon ctor defaults: 1,1,0,1,0,0,1,0
}

impl TreeMesh {
    pub fn new() -> Self {
        TreeMesh { tail: [1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0], ..Default::default() }
    }
}

pub trait MeshFlagHost {
    fn negate_odd(&self) -> bool; // seam flag at 0x01178275
}

// 0x00ba40c0: texture-coordinate mesh reader.
pub fn mesh_read_40c0<H: ReaderHost + MeshFlagHost>(
    host: &mut H,
    flag6c: &mut bool,
    flag6d: &mut bool,
) -> Result<TreeMesh, String> {
    let mut mesh = TreeMesh::new();
    let mut tag = host.next_tag();
    loop {
        match tag {
            0x2712 => {
                mesh.count00 = host.next_tag();
                if mesh.count00 > 0 {
                    let n = mesh.count00 as usize * 8;
                    mesh.values04 = (0..n).map(|_| host.next_float()).collect();
                }
            }
            0x2713 => {
                mesh.count08 = host.next_tag();
                if mesh.count08 > 0 {
                    let n = mesh.count08 as usize * 8;
                    let mut vals = Vec::with_capacity(n);
                    for idx in 0..n {
                        let mut v = host.next_float();
                        if idx % 2 == 1 && host.negate_odd() {
                            v = -v;
                        }
                        vals.push(v);
                    }
                    mesh.values0c = vals;
                }
            }
            0x2714 => {
                mesh.count10 = host.next_tag();
                if mesh.count10 > 0 {
                    let n = mesh.count10 as usize * 8;
                    mesh.values14 = (0..n).map(|_| host.next_float()).collect();
                }
            }
            0x2715 => {
                let s = host.next_string();
                mesh.name = host.basename(&s);
            }
            0x2716 => *flag6d = host.next_bool(),
            0x2717 => *flag6c = host.next_bool(),
            _ => return Err("malformed texture coord info".to_string()),
        }
        if host.at_eof() {
            return Err("premature end of file reached parsing texture coordinate info".to_string());
        }
        tag = host.next_tag();
        if tag == 0x2711 {
            break;
        }
    }
    Ok(mesh)
}

// 0x00ba53b0: texture-coordinate info reader into an existing mesh.
pub fn texcoord_read_53b0<H: ReaderHost>(
    host: &mut H,
    mesh: Option<&mut TreeMesh>,
    flag6c: &mut bool,
    flag6d: &mut bool,
) -> Result<(), String> {
    if let Some(mesh) = mesh {
        let mut tag = host.next_tag();
        loop {
            match tag {
                0x4e22 => {
                    let s = host.next_string();
                    mesh.name = host.basename(&s);
                }
                0x4e23 => *flag6d = host.next_bool(),
                0x4e24 => *flag6c = host.next_bool(),
                0x4e25 => {
                    for i in 0..8 {
                        mesh.tail[i] = host.next_float();
                    }
                }
                _ => return Err("malformed texture coord info".to_string()),
            }
            if host.at_eof() {
                return Err("premature end of file reached parsing texture coordinate info".to_string());
            }
            tag = host.next_tag();
            if tag == 0x4e21 {
                break;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct Flare {
    pub f24: f32,
    pub f28: u32,
    pub f2c: f32,
    pub f30: f32,
    pub f34: f32,
    pub f38: f32,
    pub f3c: f32,
    pub f40: f32,
    pub f44: f32,
    pub f48: f32,
    pub f4c: f32,
}

// 0x00bbe370: flare info reader.
pub fn flare_read_be370<H: ReaderHost>(host: &mut H, flares: &mut [Flare]) -> Result<(), String> {
    for fl in flares.iter_mut() {
        if host.next_tag() != 0x3e82 { return Err("malformed flare info".into()); }
        fl.f24 = host.next_float();
        if host.next_tag() != 0x3e83 { return Err("malformed flare info".into()); }
        fl.f28 = host.next_tag() as u32;
        if host.next_tag() != 0x3e84 { return Err("malformed flare info".into()); }
        fl.f2c = host.next_float();
        if host.next_tag() != 0x3e85 { return Err("malformed flare info".into()); }
        fl.f30 = host.next_float();
        if host.next_tag() != 0x3e86 { return Err("malformed flare info".into()); }
        fl.f34 = host.next_float();
        if host.next_tag() != 0x3e87 { return Err("malformed flare info".into()); }
        fl.f38 = host.next_float();
        if host.next_tag() != 0x3e88 { return Err("malformed flare info".into()); }
        fl.f3c = host.next_float();
        if host.next_tag() != 0x3e89 { return Err("malformed flare info".into()); }
        fl.f40 = host.next_float();
        if host.next_tag() != 0x3e8a { return Err("malformed flare info".into()); }
        fl.f44 = host.next_float();
        if host.next_tag() != 0x3e8b { return Err("malformed flare info".into()); }
        fl.f48 = host.next_float();
        if host.next_tag() != 0x3e8c { return Err("malformed flare info".into()); }
        fl.f4c = host.next_float();
    }
    if host.next_tag() != 0x3e81 { return Err("malformed flare info".into()); }
    Ok(())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    pub kind: i32,
    pub a: [f32; 3],
    pub b: [f32; 3],
}

// 0x00ba89c0: collision object reader.
pub fn collision_read_89c0<H: ReaderHost>(host: &mut H) -> Result<Vec<Shape>, String> {
    let mut out = Vec::new();
    let mut tag = host.next_tag();
    loop {
        let mut s = Shape::default();
        let kind = match tag {
            0x2ee2 => 0,
            0x2ee3 => 1,
            0x2ee4 => 2,
            _ => return Err("malformed collision object info".into()),
        };
        s.kind = kind;
        s.a = [host.next_float(), host.next_float(), host.next_float()];
        match kind {
            0 => {
                s.b[0] = host.next_float();
            }
            1 => {
                s.b[0] = host.next_float();
                s.b[1] = host.next_float();
            }
            2 => {
                s.b[0] = host.next_float();
                s.b[1] = host.next_float();
                s.b[2] = host.next_float();
            }
            _ => return Err("unknown collision object type".into()),
        }
        out.push(s);
        if host.at_eof() {
            return Err("premature end of file reached parsing collision object info".into());
        }
        tag = host.next_tag();
        if tag == 0x2ee1 {
            break;
        }
    }
    Ok(out)
}

