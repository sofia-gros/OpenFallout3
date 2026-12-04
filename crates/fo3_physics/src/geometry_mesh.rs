//! Geometry-processing mesh operations: triangle validation and plane
//! construction, packed-link triangle topology editing (edge flip, edge
//! removal, edge-pair unbinding), convex-hull helper queries and vertex
//! gathering.
//!
//! The topology model mirrors the original packed edge representation: a
//! link word carries an edge index in its low two bits and identifies the
//! linked triangle in the remaining bits, so a link whose triangle bits
//! are zero is the null edge. In this port the triangle is identified by
//! `(slot + 1)` in those bits, which preserves the null test exactly.

/// Four-component vector used by the geometry-processing routines.
pub type Vec4 = [f32; 4];

fn sub4(a: &Vec4, b: &Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn length_squared3(v: &Vec4) -> f32 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

fn length3(v: &Vec4) -> f32 {
    length_squared3(v).sqrt()
}

fn dot3(a: &Vec4, b: &Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: &Vec4, b: &Vec4) -> Vec4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        a[3],
    ]
}

/// A mesh vertex whose contact position sits after four leading words in
/// the original record layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContactVertex {
    pub leading_words: [u32; 4],
    pub position: Vec4,
}

/// Validates triangles against minimum edge-length and area thresholds
/// and builds their planes. A failed check raises the degenerate flag.
#[derive(Clone, Copy, Debug, Default)]
pub struct TriangleChecker {
    pub min_edge_length_squared: f32,
    pub min_triangle_area_squared: f32,
    pub degenerate: bool,
}

impl TriangleChecker {
    /// Checks the three edges of triangle `a`/`b`/`c` and writes the
    /// normalized plane into `plane_out`: xyz is the unit normal and w is
    /// the negative dot of the normal with `a`. When `report` is set, an
    /// edge whose squared length is at or below the edge tolerance, or a
    /// plane whose length is below the area threshold, marks the checker
    /// degenerate and makes the result false. The plane is produced
    /// either way.
    pub fn check_triangle(
        &mut self,
        a: &Vec4,
        b: &Vec4,
        c: &Vec4,
        plane_out: &mut Vec4,
        report: bool,
    ) -> bool {
        let tolerance = self.min_edge_length_squared;
        let mut ok = true;

        let ab = sub4(b, a);
        if report && length_squared3(&ab) <= tolerance {
            self.degenerate = true;
            ok = false;
        }

        let ac = sub4(c, a);
        if report && length_squared3(&ac) <= tolerance {
            self.degenerate = true;
            ok = false;
        }

        let cb = sub4(c, b);
        if report && length_squared3(&cb) <= tolerance {
            self.degenerate = true;
            ok = false;
        }

        *plane_out = cross(&ab, &ac);
        let len = length3(plane_out);
        plane_out[3] = len;
        if report && len < self.min_triangle_area_squared {
            self.degenerate = true;
            ok = false;
        }

        let scale = 1.0 / plane_out[3];
        for component in plane_out.iter_mut() {
            *component *= scale;
        }
        plane_out[3] = -dot3(plane_out, a);
        ok
    }

    /// Runs the triangle check over the data blocks of three input
    /// records, in first/second/third order.
    pub fn check_triangle_from_blocks(
        &mut self,
        first: &Vec4,
        second: &Vec4,
        third: &Vec4,
        plane_out: &mut Vec4,
        report: bool,
    ) -> bool {
        self.check_triangle(first, second, third, plane_out, report)
    }

    /// Computes the hit normal for a triangle given by three contact
    /// vertices: on a successful check the plane is stored as the hit
    /// normal and the result is true.
    pub fn compute_hit_normal(
        &mut self,
        vertex_a: &ContactVertex,
        vertex_b: &ContactVertex,
        vertex_c: &ContactVertex,
        hit_normal: &mut Vec4,
    ) -> bool {
        let mut plane: Vec4 = [0.0; 4];
        if self.check_triangle(
            &vertex_a.position,
            &vertex_b.position,
            &vertex_c.position,
            &mut plane,
            true,
        ) {
            *hit_normal = plane;
            return true;
        }
        false
    }
}

/// Returns true when any of the triangle's three vertices has a contact
/// position exactly equal to `point` in its first three components.
pub fn triangle_has_vertex_at_point(vertices: &[ContactVertex; 3], point: &[f32; 3]) -> bool {
    for vertex in vertices.iter() {
        let p = &vertex.position;
        if p[0] == point[0] && p[1] == point[1] && p[2] == point[2] {
            return true;
        }
    }
    false
}

/// One node of a singly linked value list.
#[derive(Clone, Copy, Debug, Default)]
pub struct ValueNode {
    pub primary_value: i32,
    pub secondary_value: i32,
    pub next: Option<usize>,
}

/// When both owner guards hold, walks the value list from `head` and
/// copies every node's secondary value over its primary value.
pub fn copy_secondary_values_to_primary(
    nodes: &mut [ValueNode],
    head: Option<usize>,
    owner_has_primary_data: bool,
    owner_has_list: bool,
) {
    if owner_has_primary_data && owner_has_list {
        let mut current = head;
        while let Some(index) = current {
            nodes[index].primary_value = nodes[index].secondary_value;
            current = nodes[index].next;
        }
    }
}

/// A triangle described by three vertex indices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexTriangle {
    pub vertices: [u32; 3],
}

/// A reference to one directed edge of one triangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FaceEdge {
    pub face: usize,
    pub edge_index: usize,
}

/// Finds the directed edge from `vertex_a` to `vertex_b`: faces are
/// scanned in list order and, inside each face, the edge whose start
/// vertex (scanning with the previous index starting at 2) is `vertex_a`
/// and whose end vertex is `vertex_b`. Returns the null edge (None)
/// when no face matches.
pub fn find_edge(faces: &[IndexTriangle], vertex_a: u32, vertex_b: u32) -> Option<FaceEdge> {
    for (face_index, face) in faces.iter().enumerate() {
        let mut prev = 2usize;
        for i in 0..3 {
            if face.vertices[prev] == vertex_a && face.vertices[i] == vertex_b {
                return Some(FaceEdge {
                    face: face_index,
                    edge_index: prev,
                });
            }
            prev = i;
        }
    }
    None
}

/// Appends room for `strided_vertex_count` positions to `out` and fills
/// it with the contact positions of the linked vertices in list order,
/// returning the strided vertex count.
pub fn gather_vertex_positions(
    vertices: &[ContactVertex],
    strided_vertex_count: i32,
    out: &mut Vec<Vec4>,
) -> i32 {
    let start = out.len();
    out.resize(start + strided_vertex_count.max(0) as usize, [0.0; 4]);
    for (offset, vertex) in vertices.iter().enumerate() {
        if start + offset < out.len() {
            out[start + offset] = vertex.position;
        }
    }
    strided_vertex_count
}

/// Returns false as soon as any triangle has an edge-flag word with no
/// bits outside its low two bits; true when every flag word of every
/// triangle carries such a bit.
pub fn all_triangle_edge_flags_marked(triangles: &[[u32; 3]]) -> bool {
    for triangle in triangles {
        for flag in triangle.iter() {
            if (flag & 0xffff_fffc) == 0 {
                return false;
            }
        }
    }
    true
}

/// Scales every vertex position component-wise by `scale`, then runs the
/// face update and the statistics update, in that order.
pub fn scale_hull_vertices(
    vertices: &mut [ContactVertex],
    scale: &Vec4,
    update_faces: &mut dyn FnMut(),
    update_statistics: &mut dyn FnMut(),
) {
    for vertex in vertices.iter_mut() {
        for i in 0..4 {
            vertex.position[i] *= scale[i];
        }
    }
    update_faces();
    update_statistics();
}

/// One triangle in a packed-link mesh: three vertex ids, three packed
/// link words, and doubly-linked list membership.
#[derive(Clone, Copy, Debug)]
pub struct LinkedTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub list_previous: Option<usize>,
    pub list_next: Option<usize>,
}

impl Default for LinkedTriangle {
    fn default() -> Self {
        LinkedTriangle {
            vertices: [0; 3],
            links: [0; 3],
            list_previous: None,
            list_next: None,
        }
    }
}

/// One directed edge of a [`LinkedTriangle`], identified by triangle slot
/// and edge index. A default edge is the null edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshEdge {
    pub triangle: Option<usize>,
    pub index: usize,
}

impl MeshEdge {
    pub fn new(triangle: usize, index: usize) -> MeshEdge {
        MeshEdge {
            triangle: Some(triangle),
            index,
        }
    }

    pub fn null() -> MeshEdge {
        MeshEdge::default()
    }

    pub fn is_valid(&self) -> bool {
        self.triangle.is_some()
    }

    /// Packs this edge into a link word: edge index in the low two bits,
    /// triangle identity in the remaining bits.
    pub fn packed(&self) -> u32 {
        match self.triangle {
            Some(slot) => (((slot as u32) + 1) << 2) | (self.index as u32 & 3),
            None => self.index as u32 & 3,
        }
    }

    /// Unpacks a link word into an edge.
    pub fn from_packed(link: u32) -> MeshEdge {
        let index = (link & 3) as usize;
        if (link & !3u32) == 0 {
            MeshEdge {
                triangle: None,
                index,
            }
        } else {
            MeshEdge {
                triangle: Some(((link >> 2) - 1) as usize),
                index,
            }
        }
    }

    pub fn next(&self) -> MeshEdge {
        MeshEdge {
            triangle: self.triangle,
            index: (9 >> (2 * self.index)) & 3,
        }
    }

    pub fn prev(&self) -> MeshEdge {
        MeshEdge {
            triangle: self.triangle,
            index: (0x12 >> (2 * self.index)) & 3,
        }
    }
}

/// A packed-link triangle mesh with a doubly-linked face list.
#[derive(Clone, Debug, Default)]
pub struct LinkedMesh {
    pub triangles: Vec<LinkedTriangle>,
    pub face_head: Option<usize>,
    pub face_tail: Option<usize>,
    pub face_count: usize,
}

impl LinkedMesh {
    /// Adds a triangle at the tail of the face list and returns its slot.
    pub fn add_triangle(&mut self, vertices: [usize; 3]) -> usize {
        let slot = self.triangles.len();
        let previous = self.face_tail;
        self.triangles.push(LinkedTriangle {
            vertices,
            links: [0; 3],
            list_previous: previous,
            list_next: None,
        });
        if let Some(previous) = previous {
            self.triangles[previous].list_next = Some(slot);
        } else {
            self.face_head = Some(slot);
        }
        self.face_tail = Some(slot);
        self.face_count += 1;
        slot
    }

    /// The edge linked from `edge`, decoded from its packed link word.
    pub fn edge_link(&self, edge: MeshEdge) -> MeshEdge {
        match edge.triangle {
            Some(slot) => MeshEdge::from_packed(self.triangles[slot].links[edge.index]),
            None => MeshEdge::null(),
        }
    }

    /// The vertex id at the start of `edge`.
    pub fn edge_start(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[edge.index]
    }

    fn set_edge_start(&mut self, edge: MeshEdge, vertex: usize) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].vertices[edge.index] = vertex;
    }

    /// The vertex id at the apex of `edge`: the start of its previous
    /// edge.
    pub fn edge_apex(&self, edge: MeshEdge) -> usize {
        self.edge_start(edge.prev())
    }

    /// Binds `edge` to `other`: stores `other` in `edge`'s link slot and,
    /// when `other` is valid, stores `edge` in `other`'s link slot.
    pub fn bind_edge(&mut self, edge: MeshEdge, other: MeshEdge) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].links[edge.index] = other.packed();
        if let Some(other_slot) = other.triangle {
            self.triangles[other_slot].links[other.index] = edge.packed();
        }
    }

    /// Binds two edges through the shared helper: when `b` is valid the
    /// pair is swapped first, then a valid `a` is bound to `b`.
    pub fn bind_edge_pair(&mut self, a: MeshEdge, b: MeshEdge) {
        let (mut a, mut b) = (a, b);
        if b.is_valid() {
            std::mem::swap(&mut a, &mut b);
        }
        if a.is_valid() {
            self.bind_edge(a, b);
        }
    }

    fn remove_from_face_list(&mut self, slot: usize) {
        let next = self.triangles[slot].list_next;
        let previous = self.triangles[slot].list_previous;
        if let Some(next) = next {
            self.triangles[next].list_previous = previous;
        }
        if let Some(previous) = previous {
            self.triangles[previous].list_next = next;
        } else {
            self.face_head = next;
        }
        if self.face_tail == Some(slot) {
            self.face_tail = previous;
        }
        self.face_count -= 1;
    }

    /// Flips `edge` against its linked neighbour: the two triangles swap
    /// apex vertices into each other's start slots and every surrounding
    /// link is rebound, in the original order. Returns the previous edge
    /// of `edge`, or the null edge when `edge` has no linked neighbour.
    pub fn flip_edge(&mut self, edge: MeshEdge) -> MeshEdge {
        let link = self.edge_link(edge);
        if link.is_valid() {
            let next_link = self.edge_link(edge.next());
            let prev_link = self.edge_link(edge.prev());
            let linked_next_link = self.edge_link(link.next());
            let linked_prev_link = self.edge_link(link.prev());
            let link_apex = self.edge_apex(link);
            self.set_edge_start(edge, link_apex);
            let edge_apex = self.edge_apex(edge);
            self.set_edge_start(link, edge_apex);
            self.bind_edge(edge.prev(), link.prev());
            self.bind_edge(edge.next(), next_link);
            self.bind_edge(edge, linked_prev_link);
            self.bind_edge(link.next(), linked_next_link);
            self.bind_edge(link, prev_link);
            return edge.prev();
        }
        MeshEdge::null()
    }

    /// Unbinds the edge pair `a`/`b`: for three steps, each edge's linked
    /// neighbours are rebound to each other when they belong to a
    /// different triangle than the opposite edge, then both edges are
    /// bound to the null edge and the walk advances (`a` to its next
    /// edge, `b` to its previous edge). Afterwards both triangles are
    /// removed from the face list. Always returns true.
    pub fn unbind_edge_pair(&mut self, a: MeshEdge, b: MeshEdge) -> bool {
        let saved_first = a.triangle;
        let saved_second = b.triangle;
        let (mut a, mut b) = (a, b);
        for _ in 0..3 {
            if a.triangle != self.edge_link(b).triangle {
                let mut c = self.edge_link(a);
                let mut d = self.edge_link(b);
                if d.is_valid() {
                    std::mem::swap(&mut c, &mut d);
                }
                if c.is_valid() {
                    self.bind_edge(c, d);
                }
            }
            self.bind_edge(b, MeshEdge::null());
            self.bind_edge(a, MeshEdge::null());
            a = a.next();
            b = b.prev();
        }
        if let Some(slot) = saved_first {
            self.remove_from_face_list(slot);
        }
        if let Some(slot) = saved_second {
            self.remove_from_face_list(slot);
        }
        true
    }

    /// Removes `edge` and its linked opposite from the mesh. The fan of
    /// triangles around the edge's end vertex is first re-pointed at the
    /// anchor vertex (the start of the edge's next edge), notifying each
    /// visited triangle when `notify` is set; then the neighbouring
    /// links on both sides are rebound to each other, the opposite
    /// triangle is unlinked and removed from the face list, and finally
    /// the edge's own triangle is removed from the face list.
    pub fn remove_edge(&mut self, edge: MeshEdge, notify: bool, on_triangle: &mut dyn FnMut(usize)) {
        let anchor_triangle = edge.triangle.unwrap();
        let anchor_index = edge.index;
        let anchor_vertex = self.triangles[anchor_triangle].vertices[(9 >> (2 * anchor_index)) & 3];

        let mut cursor = edge;
        loop {
            self.set_edge_start(cursor, anchor_vertex);
            if notify {
                on_triangle(cursor.triangle.unwrap());
            }
            cursor = self.edge_link(cursor.prev());
            if !(cursor.is_valid() && cursor != MeshEdge::new(anchor_triangle, anchor_index)) {
                break;
            }
        }
        if !cursor.is_valid() {
            cursor = MeshEdge::from_packed(self.triangles[anchor_triangle].links[anchor_index]).next();
            while cursor.is_valid() {
                self.set_edge_start(cursor, anchor_vertex);
                if notify {
                    on_triangle(cursor.triangle.unwrap());
                }
                cursor = self.edge_link(cursor).next();
            }
        }

        let opposite = self.edge_link(edge);
        if opposite.is_valid() {
            let mut a = self.edge_link(opposite.next());
            let mut b = self.edge_link(opposite.prev());
            if b.is_valid() {
                std::mem::swap(&mut a, &mut b);
            }
            if a.is_valid() {
                self.bind_edge(a, b);
                self.bind_edge(opposite.next(), MeshEdge::null());
                self.bind_edge(opposite.prev(), MeshEdge::null());
            }
            let opposite_slot = opposite.triangle.unwrap();
            let packed_link = self.triangles[opposite_slot].links[opposite.index];
            if (packed_link & !3u32) != 0 {
                let linked = MeshEdge::from_packed(packed_link);
                let linked_slot = linked.triangle.unwrap();
                self.triangles[linked_slot].links[linked.index] = 0;
            }
            self.triangles[opposite_slot].links[opposite.index] = 0;
            self.remove_from_face_list(opposite_slot);
        }

        let mut a = self.edge_link(edge.next());
        let mut b = self.edge_link(edge.prev());
        if b.is_valid() {
            std::mem::swap(&mut a, &mut b);
        }
        if a.is_valid() {
            self.bind_edge(a, b);
            self.bind_edge(edge.next(), MeshEdge::null());
            self.bind_edge(edge.prev(), MeshEdge::null());
        }
        self.remove_from_face_list(anchor_triangle);
    }

    /// Unlinks one packed link word: when the word names a triangle, that
    /// triangle's corresponding link slot is cleared; the word itself is
    /// then cleared.
    fn unlink_link(&mut self, owner: usize, index: usize) {
        let link = self.triangles[owner].links[index];
        if (link & !3u32) != 0 {
            let target = MeshEdge::from_packed(link);
            let target_slot = target.triangle.unwrap();
            self.triangles[target_slot].links[target.index] = 0;
        }
        self.triangles[owner].links[index] = 0;
    }

    /// Removes a hull triangle: unlinks its three edge links, then
    /// removes it from the face list.
    pub fn remove_hull_triangle(&mut self, slot: usize) {
        for i in 0..3 {
            self.unlink_link(slot, i);
        }
        self.remove_from_face_list(slot);
    }
}

/// A hull triangle built from three vertices: the vertex positions, three
/// zeroed link slots, the computed plane, and a marker word set to -1.
#[derive(Clone, Copy, Debug)]
pub struct HullTriangle {
    pub vertex_positions: [Vec4; 3],
    pub link_slots: [i32; 3],
    pub plane: Vec4,
    pub marker: i32,
}

/// Creates a hull triangle from three vertices: link slots start zeroed,
/// the marker starts at -1, and the plane is computed with the triangle
/// checker with reporting enabled.
pub fn create_hull_triangle(
    checker: &mut TriangleChecker,
    vertex_a: &Vec4,
    vertex_b: &Vec4,
    vertex_c: &Vec4,
) -> HullTriangle {
    let mut triangle = HullTriangle {
        vertex_positions: [*vertex_a, *vertex_b, *vertex_c],
        link_slots: [0; 3],
        plane: [0.0; 4],
        marker: -1,
    };
    checker.check_triangle(vertex_a, vertex_b, vertex_c, &mut triangle.plane, true);
    triangle
}

/// Returns the stored vector (`first` or `second`) whose dot product
/// with `direction` is larger; ties return `second`.
pub fn select_larger_dot_vector(first: &Vec4, second: &Vec4, direction: &Vec4) -> Vec4 {
    let dot_first = dot3(direction, first);
    let dot_second = dot3(second, direction);
    if dot_first > dot_second {
        *first
    } else {
        *second
    }
}

/// Selects the vertex of a triple whose position has the largest dot
/// product with `direction` and writes it to the output: xyz is the
/// chosen position and the w component's bits are `0x3f000000` combined
/// with the selected index (0, 1 or 2).
pub fn select_dominant_vertex(positions: &[Vec4; 3], direction: &Vec4) -> Vec4 {
    let score_first = dot3(&positions[0], direction);
    let score_second = dot3(&positions[1], direction);
    let score_third = dot3(&positions[2], direction);

    let selected: usize = if score_first > score_second {
        if score_first > score_third {
            0
        } else {
            2
        }
    } else if score_second > score_third {
        1
    } else {
        2
    };

    let mut output = positions[selected];
    output[3] = f32::from_bits(0x3f00_0000 | selected as u32);
    output
}

/// Tracks the closest point found on any triangle so far.
#[derive(Clone, Copy, Debug)]
pub struct ClosestPointCollector {
    pub point: Vec4,
    pub best_distance: f32,
    pub closest_point: Vec4,
    pub closest_weights: Vec4,
    pub best_triangle: Option<usize>,
}

/// Evaluates one triangle through the closest-point routine and, when
/// its distance beats the stored best, records the distance, the closest
/// point, the barycentric weights and the triangle. Returns the stored
/// best distance.
pub fn update_closest_point(
    collector: &mut ClosestPointCollector,
    triangle: usize,
    vertex_a: &Vec4,
    vertex_b: &Vec4,
    vertex_c: &Vec4,
    closest_point_on_triangle: impl Fn(&Vec4, &Vec4, &Vec4, &Vec4) -> (f32, Vec4, Vec4),
) -> f32 {
    let (distance, closest, weights) =
        closest_point_on_triangle(&collector.point, vertex_a, vertex_b, vertex_c);
    if distance < collector.best_distance {
        collector.best_distance = distance;
        collector.closest_point = closest;
        collector.closest_weights = weights;
        collector.best_triangle = Some(triangle);
    }
    collector.best_distance
}

// ---------------------------------------------------------------------------
// Hull construction family: hull building, connectivity flood fill, vertex
// replacement, geometry export, edge splitting, descriptor cover checks,
// node/state resets backed by the shared zero-vector constant, ray casting
// against one triangle body, and edge-collapse hull simplification.
//
// The shared vector constant used by the reset routines is the all-zero
// vector: in the original binary it lives in uninitialized storage (no raw
// bytes and no code reference to its address exist in the file), and the
// decompiled sources bind it to a variable named `zero`.
// ---------------------------------------------------------------------------

/// The all-zero four-component vector stored in the original's
/// uninitialized constant slot and assigned by the reset routines.
pub const ZERO_VECTOR: Vec4 = [0.0; 4];

/// One triangle of a connectivity flood fill: three packed links (a link
/// names the neighbouring triangle and the edge index on it) and a visit
/// tag, plus singly-linked list membership.
#[derive(Clone, Copy, Debug)]
pub struct FloodTriangle {
    pub links: [Option<(usize, usize)>; 3],
    pub visit_tag: i32,
    pub list_next: Option<usize>,
}

impl Default for FloodTriangle {
    fn default() -> Self {
        FloodTriangle {
            links: [None; 3],
            visit_tag: 0,
            list_next: None,
        }
    }
}

/// Counts the connected components of a flood mesh: every triangle's
/// visit tag is first reset to -1, then each unvisited triangle starts a
/// new component whose flood spreads over the packed links with a stack
/// seeded by the start triangle's three edges. A popped edge is replaced
/// by the link it points at; an unvisited target is tagged with the
/// current component index and its two other edges (the ones reached by
/// the (9 >> 2k) & 3 and (18 >> 2k) & 3 index maps) are pushed. Returns
/// the component count.
pub fn count_connected_components(triangles: &mut [FloodTriangle], head: Option<usize>) -> i32 {
    let mut current = head;
    while let Some(index) = current {
        triangles[index].visit_tag = -1;
        current = triangles[index].list_next;
    }

    let mut counter: i32 = 0;
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut current = head;
    while let Some(start) = current {
        let next_in_list = triangles[start].list_next;
        if triangles[start].visit_tag == -1 {
            stack.clear();
            stack.push((start, 0));
            stack.push((start, 1));
            stack.push((start, 2));
            triangles[start].visit_tag = counter;
            counter += 1;
            while let Some(&(node, edge_index)) = stack.last() {
                let link = triangles[node].links[edge_index];
                stack.pop();
                let (target, target_edge) = match link {
                    Some(pair) => pair,
                    None => continue,
                };
                if triangles[target].visit_tag != -1 {
                    continue;
                }
                let doubled = target_edge + target_edge;
                let first = (9 >> doubled) & 3;
                triangles[target].visit_tag = counter - 1;
                stack.push((target, first));
                let second = (18 >> doubled) & 3;
                stack.push((target, second));
            }
        }
        current = next_in_list;
    }
    counter
}

impl LinkedMesh {
    /// The vertex id at the end of `edge`: the start of its next edge.
    pub fn edge_end(&self, edge: MeshEdge) -> usize {
        self.edge_start(edge.next())
    }

    /// True when `edge` has no linked neighbour (its link word carries
    /// no triangle bits).
    pub fn edge_is_naked(&self, edge: MeshEdge) -> bool {
        !self.edge_link(edge).is_valid()
    }

    /// Replaces vertex `from` with vertex `to` in every triangle of the
    /// face list: each triangle that referenced `from` (now referencing
    /// `to`) or already referenced `to` is collected, in walk order and
    /// with duplicates, then every pair of collected triangles has its
    /// matching naked edges bound to each other (a naked edge of the
    /// first whose start/end are the second's end/start), and finally
    /// `from` is removed through the vertex-removal callback.
    pub fn replace_vertex(
        &mut self,
        from: usize,
        to: usize,
        remove_vertex: &mut dyn FnMut(usize),
    ) {
        let mut affected: Vec<usize> = Vec::new();
        let mut current = self.face_head;
        while let Some(slot) = current {
            let next = self.triangles[slot].list_next;
            for i in 0..3 {
                if self.triangles[slot].vertices[i] == from {
                    affected.push(slot);
                    self.triangles[slot].vertices[i] = to;
                } else if self.triangles[slot].vertices[i] == to {
                    affected.push(slot);
                }
            }
            current = next;
        }
        for i in 0..affected.len() {
            for j in (i + 1)..affected.len() {
                let (a, b) = (affected[i], affected[j]);
                for k in 0..3 {
                    let e0 = MeshEdge::new(a, k);
                    if !self.edge_is_naked(e0) {
                        continue;
                    }
                    for l in 0..3 {
                        let e1 = MeshEdge::new(b, l);
                        if self.edge_is_naked(e1)
                            && self.edge_start(e0) == self.edge_end(e1)
                            && self.edge_end(e0) == self.edge_start(e1)
                        {
                            self.bind_edge(e0, e1);
                        }
                    }
                }
            }
        }
        remove_vertex(from);
    }

    fn add_cloned_triangle(&mut self, source: usize) -> usize {
        let mut clone = self.triangles[source];
        clone.list_previous = self.face_tail;
        clone.list_next = None;
        let slot = self.triangles.len();
        self.triangles.push(clone);
        if let Some(previous) = self.face_tail {
            self.triangles[previous].list_next = Some(slot);
        } else {
            self.face_head = Some(slot);
        }
        self.face_tail = Some(slot);
        self.face_count += 1;
        slot
    }

    fn set_triangle_corners(&mut self, slot: usize, corners: [usize; 3]) {
        self.triangles[slot].vertices = corners;
    }

    /// Splits `edge` at a new vertex. When the edge is naked, one new
    /// triangle is cloned from the edge's triangle and given the corners
    /// (vertex, apex, start); the edge's start becomes the vertex and the
    /// new triangle is bound along the edge's previous edge and its link,
    /// with its third edge bound to the null edge. When the edge is
    /// linked, a second triangle is cloned from the linked triangle with
    /// corners (vertex, linked apex, linked end), both starts become the
    /// vertex, and the two new triangles are bound to each other through
    /// the original edge pair. With `update_planes` set, the plane
    /// recompute callback runs on the new triangle(s) first and then on
    /// the original triangle(s), in the original order. Returns the
    /// previous edge of `edge`.
    pub fn split_edge(
        &mut self,
        edge: MeshEdge,
        vertex: usize,
        update_planes: bool,
        recompute_plane: &mut dyn FnMut(usize),
    ) -> MeshEdge {
        let link = self.edge_link(edge);
        if !link.is_valid() {
            let source = edge.triangle.unwrap();
            let t1 = self.add_cloned_triangle(source);
            let corners = [vertex, self.edge_apex(edge), self.edge_start(edge)];
            self.set_triangle_corners(t1, corners);
            self.set_edge_start(edge, vertex);
            let prev_link = self.edge_link(edge.prev());
            self.bind_edge(MeshEdge::new(t1, 1), prev_link);
            self.bind_edge(MeshEdge::new(t1, 0), edge.prev());
            self.bind_edge(MeshEdge::new(t1, 2), MeshEdge::null());
            if update_planes {
                recompute_plane(t1);
                recompute_plane(source);
            }
        } else {
            let source = edge.triangle.unwrap();
            let linked_source = link.triangle.unwrap();
            let t1 = self.add_cloned_triangle(source);
            let t2 = self.add_cloned_triangle(linked_source);
            let corners1 = [vertex, self.edge_apex(edge), self.edge_end(link)];
            self.set_triangle_corners(t1, corners1);
            let corners2 = [vertex, self.edge_apex(link), self.edge_end(edge)];
            self.set_triangle_corners(t2, corners2);
            self.set_edge_start(edge, vertex);
            self.set_edge_start(link, vertex);
            let prev_link = self.edge_link(edge.prev());
            self.bind_edge(MeshEdge::new(t1, 1), prev_link);
            let linked_prev_link = self.edge_link(link.prev());
            self.bind_edge(MeshEdge::new(t2, 1), linked_prev_link);
            self.bind_edge(MeshEdge::new(t1, 0), edge.prev());
            self.bind_edge(MeshEdge::new(t2, 0), link.prev());
            self.bind_edge(MeshEdge::new(t1, 2), link);
            self.bind_edge(MeshEdge::new(t2, 2), edge);
            if update_planes {
                recompute_plane(t1);
                recompute_plane(t2);
                recompute_plane(source);
                recompute_plane(linked_source);
            }
        }
        edge.prev()
    }
}

/// Exports a hull into flat geometry arrays: the hull's vertices are
/// appended in list order (each mapped to `base_index` plus its
/// insertion position) and one index triple per hull triangle is
/// appended, looking each vertex up in the map (missing vertices yield
/// -1), copying the material index, and swapping the second and third
/// indices when `flip_winding` is set. Does nothing when there are no
/// triangles.
pub fn export_hull_geometry(
    vertex_positions: &[Vec4],
    triangles: &[([usize; 3], i32)],
    base_index: i32,
    flip_winding: bool,
    out_vertices: &mut Vec<Vec4>,
    out_triangles: &mut Vec<[i32; 4]>,
) {
    if triangles.is_empty() {
        return;
    }
    let mut index_of: Vec<(usize, i32)> = Vec::new();
    for (position, vertex) in vertex_positions.iter().enumerate() {
        let mapped = index_of.len() as i32 + base_index;
        index_of.push((position, mapped));
        out_vertices.push(*vertex);
    }
    let lookup = |key: usize| -> i32 {
        for &(candidate, value) in index_of.iter() {
            if candidate == key {
                return value;
            }
        }
        -1
    };
    for &(vertices, material) in triangles.iter() {
        let mut triple = [
            lookup(vertices[0]),
            lookup(vertices[1]),
            lookup(vertices[2]),
            material,
        ];
        if flip_winding {
            triple.swap(1, 2);
        }
        out_triangles.push(triple);
    }
}

/// The kind of a hull descriptor: a single triangle, an edge pair, or
/// the fan of triangles around a vertex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HullDescriptorKind {
    Triangle,
    Edge,
    Vertex,
}

/// One hull descriptor: a kind plus the edge it starts from.
#[derive(Clone, Copy, Debug)]
pub struct HullDescriptor {
    pub kind: HullDescriptorKind,
    pub edge: MeshEdge,
}

/// Collects the faces named by a set of descriptors — a triangle
/// descriptor contributes its triangle, an edge descriptor its triangle
/// and its link's triangle when valid, a vertex descriptor every
/// triangle reached by walking previous-edge links until the walk ends
/// or returns to the starting edge — and returns 1 when every
/// descriptor's own triangle is among the collected faces, else 0.
pub fn hull_descriptors_cover_faces(mesh: &LinkedMesh, descriptors: &[HullDescriptor]) -> i32 {
    let mut faces: Vec<usize> = Vec::new();
    for descriptor in descriptors.iter() {
        let mut edge = descriptor.edge;
        match descriptor.kind {
            HullDescriptorKind::Triangle => {
                faces.push(edge.triangle.unwrap());
            }
            HullDescriptorKind::Edge => {
                faces.push(edge.triangle.unwrap());
                edge = mesh.edge_link(edge);
                if edge.is_valid() {
                    faces.push(edge.triangle.unwrap());
                }
            }
            HullDescriptorKind::Vertex => {
                loop {
                    faces.push(edge.triangle.unwrap());
                    edge = mesh.edge_link(edge.prev());
                    if !(edge.is_valid() && edge != descriptor.edge) {
                        break;
                    }
                }
            }
        }
    }
    for descriptor in descriptors.iter() {
        let triangle = descriptor.edge.triangle.unwrap();
        if !faces.contains(&triangle) {
            return 0;
        }
    }
    1
}

/// One node of the hull list whose stored vector is reset: three contact
/// vertices, the stored vector, and list membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct HullVectorNode {
    pub vertices: [ContactVertex; 3],
    pub vector: Vec4,
    pub next: Option<usize>,
}

/// Resets every node in the list: the node's stored vector is set to
/// the zero vector, then the node's hit normal is recomputed from its
/// three contact vertices (the recompute writes the same stored vector
/// on success), and the walk advances to the next node.
pub fn reset_node_vectors(
    checker: &mut TriangleChecker,
    nodes: &mut [HullVectorNode],
    head: Option<usize>,
) {
    let mut current = head;
    while let Some(index) = current {
        nodes[index].vector = ZERO_VECTOR;
        let vertices = nodes[index].vertices;
        let mut vector = nodes[index].vector;
        checker.compute_hit_normal(&vertices[0], &vertices[1], &vertices[2], &mut vector);
        nodes[index].vector = vector;
        current = nodes[index].next;
    }
}

/// Persistent state of a hull builder that can be reset: a stored
/// vector, two item lists, and two flags.
#[derive(Clone, Debug, Default)]
pub struct HullBuilderState {
    pub vector: Vec4,
    pub first_items: Vec<i32>,
    pub second_items: Vec<i32>,
    pub first_flag: bool,
    pub second_flag: bool,
}

impl HullBuilderState {
    /// Resets the state: the held subobject is released through the
    /// callback, the stored vector becomes the zero vector, both item
    /// lists are freed, and both flags are cleared, in that order.
    pub fn reset_state(&mut self, release_subobject: &mut dyn FnMut()) {
        release_subobject();
        self.vector = ZERO_VECTOR;
        self.first_items.clear();
        self.second_items.clear();
        self.first_flag = false;
        self.second_flag = false;
    }
}

/// An object spawned for an edge split: a position, two marker words
/// (both starting at -1), and a stored vector.
#[derive(Clone, Copy, Debug)]
pub struct SpawnedSplitObject {
    pub leading_words: [u32; 4],
    pub position: Vec4,
    pub middle_words: [u32; 4],
    pub vector: Vec4,
    pub first_marker: i32,
    pub second_marker: i32,
}

/// Spawns the object for an edge split: the object is pushed through
/// the pool callback (which receives the two -1 markers), its stored
/// vector is set to the zero vector and its position to the supplied
/// vector, then the split callback runs over it. Returns the object.
pub fn spawn_split_object(
    position: &Vec4,
    push_front: &mut dyn FnMut(i32, i32) -> SpawnedSplitObject,
    split: &mut dyn FnMut(&mut SpawnedSplitObject),
) -> SpawnedSplitObject {
    let mut object = push_front(-1, -1);
    object.vector = ZERO_VECTOR;
    object.position = *position;
    split(&mut object);
    object
}

/// Builds a hull over the owner's vertices: the held subobject is
/// released first; with more than three vertices a builder is created,
/// the vertex positions are gathered, and the builder runs with its two
/// option flags set to false and true. When the builder's status is not
/// 3 the builder is discarded, `builder_present` is cleared and the
/// result is false; otherwise (and for three or fewer vertices) the
/// result is true.
pub fn build_hull(
    vertex_count: i32,
    release_subobject: &mut dyn FnMut(),
    gather_vertices: &mut dyn FnMut(&mut Vec<Vec4>),
    run_builder: &mut dyn FnMut(&[Vec4], bool, bool) -> i32,
    builder_present: &mut bool,
) -> bool {
    release_subobject();
    if vertex_count > 3 {
        *builder_present = true;
        let mut vertices: Vec<Vec4> = Vec::new();
        gather_vertices(&mut vertices);
        let status = run_builder(&vertices, false, true);
        if status != 3 {
            *builder_present = false;
            return false;
        }
    }
    true
}

/// A ray caster over triangle bodies: direction, ray start, the best
/// hit distance so far, and the triangle that produced it.
#[derive(Clone, Copy, Debug)]
pub struct TriangleRayCaster {
    pub direction: Vec4,
    pub ray_start: Vec4,
    pub hit_distance: f32,
    pub hit_triangle: Option<usize>,
}

/// Casts the ray against one triangle body: with `d` the dot of the
/// triangle normal with the ray direction, a `d*d` at or below the
/// machine-epsilon threshold skips the body. Otherwise the ray
/// parameter `t = (0 - dist) / d` is formed from `dist`, the
/// four-component dot of the normal with the ray start whose fourth
/// term uses 1, and when `t` lies strictly between 0 and the stored hit
/// distance and the hit point (start + t * direction) passes the
/// point-in-triangle test with the negative machine-epsilon tolerance,
/// the hit distance and triangle are recorded. Returns the stored hit
/// distance.
pub fn ray_cast_triangle_body(
    caster: &mut TriangleRayCaster,
    triangle: usize,
    normal: &Vec4,
    vertices: &[Vec4; 3],
    point_in_triangle: impl Fn(&Vec4, &Vec4, &Vec4, &Vec4, f32) -> bool,
) -> f32 {
    let direction = caster.direction;
    let d = dot3(normal, &direction);
    if d * d > f32::EPSILON {
        let start = caster.ray_start;
        let dist = normal[0] * start[0] + normal[1] * start[1] + normal[2] * start[2] + normal[3];
        let t = (0.0 - dist) / d;
        let point = [
            start[0] + t * direction[0],
            start[1] + t * direction[1],
            start[2] + t * direction[2],
            start[3] + t * direction[3],
        ];
        if t > 0.0 && t < caster.hit_distance {
            if point_in_triangle(
                &point,
                &vertices[0],
                &vertices[1],
                &vertices[2],
                -f32::EPSILON,
            ) {
                caster.hit_distance = t;
                caster.hit_triangle = Some(triangle);
            }
        }
    }
    caster.hit_distance
}

/// The fan measurements gathered while testing one edge for collapse:
/// the smallest dot over the fan and the old/new area sums.
#[derive(Clone, Copy, Debug, Default)]
pub struct CollapseFanContext {
    pub min_dot: f32,
    pub old_area_sum: f32,
    pub new_area_sum: f32,
}

/// Simplifies a hull by collapsing edges: passes over the face list
/// repeat until a pass changes nothing. For each non-naked edge, the
/// fan context is gathered at the edge's end position; the edge is
/// skipped unless the context's minimum dot reaches `options[0]` and
/// the absolute area error (old minus new area sum) stays within
/// `options[1]`. The edge's fan must be closed (every fan edge and its
/// next edge linked), and the fans of the edge and its opposite must
/// share exactly two end vertices — counted by marking fan ends 0, then
/// adding 1 for the edge's fan and 2 for the opposite fan, and counting
/// marks of 3 — before the edge is removed without notification and the
/// pass restarts its change flag. After the passes, the finish callback
/// runs, the held subobject is released, and the tag callback is invoked
/// with -1, in that order.
#[allow(clippy::too_many_arguments)]
pub fn collapse_hull_edges(
    mesh: &mut LinkedMesh,
    options: &[f32; 2],
    vertex_marks: &mut [i32],
    end_position: &dyn Fn(&LinkedMesh, MeshEdge) -> Vec4,
    fan_context: &mut dyn FnMut(&LinkedMesh, MeshEdge, &Vec4) -> CollapseFanContext,
    fan_edges: &mut dyn FnMut(&LinkedMesh, MeshEdge) -> Vec<MeshEdge>,
    finish: &mut dyn FnMut(&mut LinkedMesh),
    release_subobject: &mut dyn FnMut(),
    set_tag: &mut dyn FnMut(i32),
) {
    loop {
        let mut changed = false;
        let mut face = mesh.face_head;
        while let Some(face_slot) = face {
            let mut next_face = mesh.triangles[face_slot].list_next;
            for edge_index in 0..3 {
                let edge = MeshEdge::new(face_slot, edge_index);
                let opposite = mesh.edge_link(edge);
                if mesh.edge_is_naked(edge) {
                    continue;
                }
                let end = end_position(mesh, edge);
                let context = fan_context(mesh, edge, &end);
                if !(context.min_dot >= options[0]) {
                    continue;
                }
                let mut area_error = context.old_area_sum - context.new_area_sum;
                if area_error < 0.0 {
                    area_error = -area_error;
                }
                if !(area_error <= options[1]) {
                    continue;
                }
                let fan_a = fan_edges(mesh, edge);
                let mut boundary = false;
                for fan_edge in fan_a.iter() {
                    if !mesh.edge_link(*fan_edge).is_valid()
                        || !mesh.edge_link(fan_edge.next()).is_valid()
                    {
                        boundary = true;
                        break;
                    }
                }
                if boundary {
                    continue;
                }
                let fan_b = fan_edges(mesh, opposite);
                for fan_edge in fan_a.iter() {
                    vertex_marks[mesh.edge_end(*fan_edge)] = 0;
                }
                for fan_edge in fan_b.iter() {
                    vertex_marks[mesh.edge_end(*fan_edge)] = 0;
                }
                for fan_edge in fan_a.iter() {
                    vertex_marks[mesh.edge_end(*fan_edge)] += 1;
                }
                for fan_edge in fan_b.iter() {
                    vertex_marks[mesh.edge_end(*fan_edge)] += 2;
                }
                let mut common = 0;
                for fan_edge in fan_a.iter() {
                    if vertex_marks[mesh.edge_end(*fan_edge)] == 3 {
                        common += 1;
                    }
                }
                if common == 2 {
                    if next_face == Some(face_slot) || next_face == opposite.triangle {
                        next_face = mesh.edge_link(edge.next()).triangle;
                    }
                    mesh.remove_edge(edge, false, &mut |_: usize| {});
                    changed = true;
                    break;
                }
            }
            face = next_face;
        }
        if !changed {
            break;
        }
    }
    finish(mesh);
    release_subobject();
    set_tag(-1);
}

// ---------------------------------------------------------------------------
// Mesh cutting family: classification of vertices against a cut plane and
// splitting the mesh along that plane, removing the faces that end up
// exactly on it and optionally separating the two sides.
// ---------------------------------------------------------------------------

/// Lexicographic comparison of two positions over their first three
/// components: -1 when `a` is smaller, 1 when it is larger, 0 when the
/// three components are equal.
fn compare_positions(a: &Vec4, b: &Vec4) -> i32 {
    for i in 0..3 {
        if a[i] < b[i] {
            return -1;
        }
        if a[i] > b[i] {
            return 1;
        }
    }
    0
}

/// One vertex of a cut mesh: a position and a per-channel distance
/// vector whose components hold the signed distances to cut planes.
#[derive(Clone, Copy, Debug, Default)]
pub struct CutVertex {
    pub position: Vec4,
    pub distance: Vec4,
}

/// One triangle of a cut mesh: three vertex ids, three packed link
/// words (same encoding as [`MeshEdge`]), a side tag, and doubly-linked
/// list membership.
#[derive(Clone, Copy, Debug)]
pub struct CutTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub side: i32,
    pub list_previous: Option<usize>,
    pub list_next: Option<usize>,
}

impl Default for CutTriangle {
    fn default() -> Self {
        CutTriangle {
            vertices: [0; 3],
            links: [0; 3],
            side: 0,
            list_previous: None,
            list_next: None,
        }
    }
}

/// A triangle mesh that can be cut by a plane, with the cut plane and
/// the classification tolerance stored on it.
#[derive(Clone, Debug, Default)]
pub struct CutMesh {
    pub vertices: Vec<CutVertex>,
    pub triangles: Vec<CutTriangle>,
    pub face_head: Option<usize>,
    pub face_tail: Option<usize>,
    pub plane: Vec4,
    pub tolerance: f32,
}

impl CutMesh {
    /// Appends a vertex and returns its id.
    pub fn add_vertex(&mut self, position: Vec4) -> usize {
        let id = self.vertices.len();
        self.vertices.push(CutVertex {
            position,
            distance: [0.0; 4],
        });
        id
    }

    /// Adds a triangle at the tail of the face list and returns its slot.
    pub fn add_triangle(&mut self, vertices: [usize; 3]) -> usize {
        let slot = self.triangles.len();
        let previous = self.face_tail;
        self.triangles.push(CutTriangle {
            vertices,
            links: [0; 3],
            side: 0,
            list_previous: previous,
            list_next: None,
        });
        if let Some(previous) = previous {
            self.triangles[previous].list_next = Some(slot);
        } else {
            self.face_head = Some(slot);
        }
        self.face_tail = Some(slot);
        slot
    }

    fn edge_link(&self, edge: MeshEdge) -> MeshEdge {
        match edge.triangle {
            Some(slot) => MeshEdge::from_packed(self.triangles[slot].links[edge.index]),
            None => MeshEdge::null(),
        }
    }

    fn edge_start(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[edge.index]
    }

    fn set_edge_start(&mut self, edge: MeshEdge, vertex: usize) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].vertices[edge.index] = vertex;
    }

    fn bind_edge(&mut self, edge: MeshEdge, other: MeshEdge) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].links[edge.index] = other.packed();
        if let Some(other_slot) = other.triangle {
            self.triangles[other_slot].links[other.index] = edge.packed();
        }
    }

    /// An edge is the master of its pair when the start position
    /// compares less than or equal to the end position, or when the
    /// edge has no link.
    fn edge_is_master(&self, edge: MeshEdge) -> bool {
        let start = self.edge_start(edge);
        let end = self.edge_start(edge.next());
        compare_positions(&self.vertices[start].position, &self.vertices[end].position) <= 0
            || !self.edge_link(edge).is_valid()
    }

    fn add_cloned_triangle_at_head(&mut self, source: usize) -> usize {
        let mut clone = self.triangles[source];
        clone.list_previous = None;
        clone.list_next = self.face_head;
        let slot = self.triangles.len();
        self.triangles.push(clone);
        if let Some(head) = self.face_head {
            self.triangles[head].list_previous = Some(slot);
        } else {
            self.face_tail = Some(slot);
        }
        self.face_head = Some(slot);
        slot
    }

    fn unlink_link(&mut self, owner: usize, index: usize) {
        let link = self.triangles[owner].links[index];
        if (link & !3u32) != 0 {
            let target = MeshEdge::from_packed(link);
            let target_slot = target.triangle.unwrap();
            self.triangles[target_slot].links[target.index] = 0;
        }
        self.triangles[owner].links[index] = 0;
    }

    fn remove_from_face_list(&mut self, slot: usize) {
        let next = self.triangles[slot].list_next;
        let previous = self.triangles[slot].list_previous;
        if let Some(next) = next {
            self.triangles[next].list_previous = previous;
        }
        if let Some(previous) = previous {
            self.triangles[previous].list_next = next;
        } else {
            self.face_head = next;
        }
        if self.face_tail == Some(slot) {
            self.face_tail = previous;
        }
    }

    /// Unbinds the edge at `index` of `slot` when it is linked to a
    /// triangle whose side tag differs from this triangle's.
    fn separate_edge(&mut self, slot: usize, index: usize) {
        let edge = MeshEdge::new(slot, index);
        let link = self.edge_link(edge);
        if link.is_valid() {
            let linked_slot = link.triangle.unwrap();
            if self.triangles[slot].side != self.triangles[linked_slot].side {
                self.triangles[linked_slot].links[link.index] = MeshEdge::null().packed();
                self.triangles[slot].links[index] = MeshEdge::null().packed();
            }
        }
    }

    /// Classifies every vertex against `plane` into distance channel
    /// `channel`: the distance is the three-component dot with the plane
    /// plus the plane's fourth component (summed in y+x, then z, then w
    /// order), zeroed when its square is at or below the tolerance.
    /// Returns 1 when any distance is positive, plus 2 when any is
    /// negative.
    pub fn classify_vertices(&mut self, plane: &Vec4, channel: usize) -> i32 {
        let mut positive = false;
        let mut negative = false;
        for vertex in self.vertices.iter_mut() {
            let product = [
                vertex.position[0] * plane[0],
                vertex.position[1] * plane[1],
                vertex.position[2] * plane[2],
                vertex.position[3] * plane[3],
            ];
            let mut dist = product[1] + product[0];
            dist += product[2];
            dist += plane[3];
            let squared = dist * dist;
            if squared <= self.tolerance {
                dist = 0.0;
            }
            vertex.distance[channel] = dist;
            if dist > 0.0 {
                positive = true;
            } else if dist < 0.0 {
                negative = true;
            }
        }
        let mut code = 0;
        if positive {
            code = 1;
        }
        if negative {
            code += 2;
        }
        code
    }

    /// Cuts the mesh by `plane`. When the plane does not straddle the
    /// mesh (classification code other than 3), every face's side is set
    /// to 0 and the result is 1. Otherwise the plane is stored and edges
    /// are split at the plane until a full pass splits nothing: for each
    /// master edge whose endpoint distances (channel 0) have a negative
    /// product, a new vertex is interpolated at fraction
    /// `a / (a - b)` between the endpoints (its distance vector is the
    /// zero vector) and the incident triangle — or both triangles, when
    /// the edge is linked — is cloned at the head of the face list and
    /// rewired around the new vertex, in the original bind order; the
    /// same edge index is then re-examined. Afterwards, faces whose
    /// three distances sum to exactly zero are unlinked and removed,
    /// the remaining faces are tagged side 0 or 1 by the sign of their
    /// sum, and when at least one face was removed the repair and
    /// release callbacks run in that order. With `split_sides` set,
    /// every link between faces of different sides is unbound and the
    /// link-resolution callback runs. The result is 0.
    pub fn cut_by_plane(
        &mut self,
        plane: &Vec4,
        split_sides: bool,
        repair: &mut dyn FnMut(),
        release_subobject: &mut dyn FnMut(),
        resolve_links: &mut dyn FnMut(),
    ) -> i32 {
        if self.classify_vertices(plane, 0) != 3 {
            let mut current = self.face_head;
            while let Some(slot) = current {
                self.triangles[slot].side = 0;
                current = self.triangles[slot].list_next;
            }
            return 1;
        }
        self.plane = *plane;

        loop {
            let mut changed = false;
            let mut current = self.face_head;
            while let Some(face_slot) = current {
                let next_face = self.triangles[face_slot].list_next;
                let mut i = 0usize;
                while i < 3 {
                    let edge = MeshEdge::new(face_slot, i);
                    if !self.edge_is_master(edge) {
                        i += 1;
                        continue;
                    }
                    let start = self.edge_start(edge);
                    let end = self.edge_start(edge.next());
                    let a = self.vertices[start].distance[0];
                    let b = self.vertices[end].distance[0];
                    if a * b < 0.0 {
                        let fraction = a / (a - b);
                        let origin = self.vertices[start].position;
                        let target = self.vertices[end].position;
                        let mut position = [0.0; 4];
                        for component in 0..4 {
                            position[component] =
                                origin[component] + (target[component] - origin[component]) * fraction;
                        }
                        let vertex = self.vertices.len();
                        self.vertices.push(CutVertex {
                            position,
                            distance: ZERO_VECTOR,
                        });
                        let link = self.edge_link(edge);
                        if !link.is_valid() {
                            let added = self.add_cloned_triangle_at_head(face_slot);
                            let aedge = MeshEdge::new(added, 0);
                            self.set_edge_start(aedge, self.edge_start(edge));
                            self.set_edge_start(aedge.next(), vertex);
                            let prev_start = self.edge_start(edge.prev());
                            self.set_edge_start(aedge.prev(), prev_start);
                            self.set_edge_start(edge, vertex);
                            let prev_link = self.edge_link(edge.prev());
                            self.bind_edge(aedge.prev(), prev_link);
                            self.bind_edge(aedge.next(), edge.prev());
                            self.bind_edge(aedge, MeshEdge::null());
                        } else {
                            let opposite = link;
                            let added = self.add_cloned_triangle_at_head(face_slot);
                            let other = self.add_cloned_triangle_at_head(opposite.triangle.unwrap());
                            let aedge = MeshEdge::new(added, 0);
                            let bedge = MeshEdge::new(other, 0);
                            self.set_edge_start(aedge, self.edge_start(edge));
                            self.set_edge_start(aedge.next(), vertex);
                            let prev_start = self.edge_start(edge.prev());
                            self.set_edge_start(aedge.prev(), prev_start);
                            self.set_edge_start(bedge, self.edge_start(opposite));
                            self.set_edge_start(bedge.next(), vertex);
                            let opposite_prev_start = self.edge_start(opposite.prev());
                            self.set_edge_start(bedge.prev(), opposite_prev_start);
                            self.set_edge_start(opposite, vertex);
                            self.set_edge_start(edge, vertex);
                            let prev_link = self.edge_link(edge.prev());
                            self.bind_edge(aedge.prev(), prev_link);
                            self.bind_edge(aedge.next(), edge.prev());
                            self.bind_edge(aedge, opposite);
                            let opposite_prev_link = self.edge_link(opposite.prev());
                            self.bind_edge(bedge.prev(), opposite_prev_link);
                            self.bind_edge(bedge.next(), opposite.prev());
                            self.bind_edge(bedge, edge);
                        }
                        changed = true;
                        // The same edge index is re-examined after a split.
                        continue;
                    }
                    i += 1;
                }
                current = next_face;
            }
            if !changed {
                break;
            }
        }

        let mut remove: Vec<usize> = Vec::new();
        let mut current = self.face_head;
        while let Some(slot) = current {
            let next = self.triangles[slot].list_next;
            let vertices = self.triangles[slot].vertices;
            let sum = self.vertices[vertices[0]].distance[0]
                + self.vertices[vertices[1]].distance[0]
                + self.vertices[vertices[2]].distance[0];
            if sum == 0.0 {
                remove.push(slot);
            } else {
                self.triangles[slot].side = if sum >= 0.0 { 0 } else { 1 };
            }
            current = next;
        }
        for &slot in remove.iter() {
            for index in 0..3 {
                self.unlink_link(slot, index);
            }
        }
        for &slot in remove.iter() {
            self.remove_from_face_list(slot);
        }
        if !remove.is_empty() {
            repair();
            release_subobject();
        }
        if split_sides {
            let mut current = self.face_head;
            while let Some(slot) = current {
                let next = self.triangles[slot].list_next;
                for index in 0..3 {
                    self.separate_edge(slot, index);
                }
                current = next;
            }
            resolve_links();
        }
        0
    }
}

// ---------------------------------------------------------------------------
// Closest-point and shape-query family: building a closest-point result
// from a tree query, its thin wrapper, the clamped-distance accumulation
// that consumes such a query, and the AABB-tree query wrappers (shape
// hit test, item counting, ray probe).
// ---------------------------------------------------------------------------

/// The raw result of a closest-point tree query: the triangle found (if
/// any), the hit fraction, the closest point direction, and the
/// barycentric weights.
#[derive(Clone, Copy, Debug)]
pub struct ClosestQueryResult {
    pub triangle: Option<usize>,
    pub hit_fraction: f32,
    pub closest: Vec4,
    pub barycentric: Vec4,
}

/// A hit classification: a kind word plus the triangle/vertex location
/// it refers to.
#[derive(Clone, Copy, Debug, Default)]
pub struct MeshHit {
    pub kind: i32,
    pub location: Option<(usize, usize)>,
}

/// The built closest-point result: point, direction, barycentric
/// weights, hit normal, hit fraction, a facing flag, and the hit
/// classification.
#[derive(Clone, Copy, Debug)]
pub struct ClosestPointResult {
    pub point: Vec4,
    pub direction: Vec4,
    pub barycentric: Vec4,
    pub hit_normal: Vec4,
    pub hit_fraction: f32,
    pub hit_flags: bool,
    pub hit: MeshHit,
}

impl Default for ClosestPointResult {
    fn default() -> Self {
        ClosestPointResult {
            point: [0.0; 4],
            direction: [0.0; 4],
            barycentric: [0.0; 4],
            hit_normal: [0.0; 4],
            hit_fraction: 0.0,
            hit_flags: false,
            hit: MeshHit::default(),
        }
    }
}

/// One vertex of a closest-point mesh: a contact position and a hit
/// normal.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClosestVertex {
    pub position: Vec4,
    pub hit_normal: Vec4,
}

/// One triangle of a closest-point mesh: three vertex ids, three packed
/// link words (same encoding as [`MeshEdge`]), and a triangle normal.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClosestTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub normal: Vec4,
}

/// A mesh that answers closest-point queries: whether vertex normals
/// have been assigned, plus its triangles and vertices.
#[derive(Clone, Debug, Default)]
pub struct ClosestPointMesh {
    pub has_vertex_normals: bool,
    pub triangles: Vec<ClosestTriangle>,
    pub vertices: Vec<ClosestVertex>,
}

impl ClosestPointMesh {
    /// Builds the closest-point result for `point`. When vertex normals
    /// have not been assigned, the diagnostic report callback runs
    /// first. The tree query callback then supplies the raw query
    /// result. On a hit, the result starts default, takes the query's
    /// fraction, direction and barycentric weights, normalizes the
    /// direction (all four components scaled by the reciprocal length,
    /// skipped when the squared length is zero), forms the point as the
    /// barycentric blend of the triangle's vertex positions, and then
    /// classifies the hit from which barycentric components are zero:
    /// a single zero component selects that vertex's hit normal and a
    /// vertex hit (kind 3); two zero components add the linked
    /// triangle's normal across the opposite edge (when linked) and
    /// give an edge hit (kind 2); no zero or three zero components keep
    /// the triangle normal and the face hit (kind 1, vertex 0). The
    /// facing flag is set last, from the sign of the dot of the
    /// direction with the chosen normal. On no hit, the direction and
    /// weights become the zero vector, the fraction becomes
    /// 3.40282e+38, the flag is cleared and the hit stays default.
    pub fn query_closest_point(
        &self,
        point: &Vec4,
        report_missing_normals: &mut dyn FnMut(),
        closest_query: &mut dyn FnMut(&Vec4) -> ClosestQueryResult,
    ) -> ClosestPointResult {
        if !self.has_vertex_normals {
            report_missing_normals();
        }
        let query = closest_query(point);
        let mut result = ClosestPointResult::default();
        if let Some(triangle) = query.triangle {
            result.hit_fraction = query.hit_fraction;
            result.direction = query.closest;
            result.barycentric = query.barycentric;
            let length_squared = dot3(&result.direction, &result.direction);
            if length_squared != 0.0 {
                let inverse = 1.0 / length_squared.sqrt();
                for component in result.direction.iter_mut() {
                    *component *= inverse;
                }
            }
            let tri = &self.triangles[triangle];
            let positions = [
                self.vertices[tri.vertices[0]].position,
                self.vertices[tri.vertices[1]].position,
                self.vertices[tri.vertices[2]].position,
            ];
            for i in 0..4 {
                result.point[i] = result.barycentric[0] * positions[0][i]
                    + result.barycentric[1] * positions[1][i]
                    + result.barycentric[2] * positions[2][i];
            }
            result.hit_flags = false;
            result.hit_normal = tri.normal;
            result.hit = MeshHit {
                kind: 1,
                location: Some((triangle, 0)),
            };
            let mask = (if result.barycentric[0] == 0.0 { 0 } else { 1 })
                + (if result.barycentric[1] == 0.0 { 0 } else { 2 })
                + (if result.barycentric[2] == 0.0 { 0 } else { 4 });
            if mask > 0 && mask < 7 {
                match mask {
                    4 => {
                        result.hit_normal = self.vertices[tri.vertices[2]].hit_normal;
                        result.hit = MeshHit {
                            kind: 3,
                            location: Some((triangle, 2)),
                        };
                    }
                    2 => {
                        result.hit_normal = self.vertices[tri.vertices[1]].hit_normal;
                        result.hit = MeshHit {
                            kind: 3,
                            location: Some((triangle, 1)),
                        };
                    }
                    6 => {
                        let link = tri.links[1];
                        if (link & !3u32) != 0 {
                            let linked = MeshEdge::from_packed(link);
                            let linked_normal = self.triangles[linked.triangle.unwrap()].normal;
                            for i in 0..4 {
                                result.hit_normal[i] += linked_normal[i];
                            }
                        }
                        result.hit = MeshHit {
                            kind: 2,
                            location: Some((triangle, 1)),
                        };
                    }
                    1 => {
                        result.hit_normal = self.vertices[tri.vertices[0]].hit_normal;
                        result.hit = MeshHit {
                            kind: 3,
                            location: Some((triangle, 0)),
                        };
                    }
                    5 => {
                        let link = tri.links[2];
                        if (link & !3u32) != 0 {
                            let linked = MeshEdge::from_packed(link);
                            let linked_normal = self.triangles[linked.triangle.unwrap()].normal;
                            for i in 0..4 {
                                result.hit_normal[i] += linked_normal[i];
                            }
                        }
                        result.hit = MeshHit {
                            kind: 2,
                            location: Some((triangle, 2)),
                        };
                    }
                    3 => {
                        let link = tri.links[0];
                        if (link & !3u32) != 0 {
                            let linked = MeshEdge::from_packed(link);
                            let linked_normal = self.triangles[linked.triangle.unwrap()].normal;
                            for i in 0..4 {
                                result.hit_normal[i] += linked_normal[i];
                            }
                        }
                        result.hit = MeshHit {
                            kind: 2,
                            location: Some((triangle, 0)),
                        };
                    }
                    _ => {}
                }
            }
            result.hit_flags = dot3(&result.direction, &result.hit_normal) < 0.0;
        } else {
            result.direction = ZERO_VECTOR;
            result.barycentric = ZERO_VECTOR;
            result.hit_fraction = 3.40282e38_f32;
            result.hit_flags = false;
            result.hit = MeshHit::default();
        }
        result
    }
}

/// Runs a closest-point query through the query callback and unpacks
/// its result: the output vector receives the result's direction, the flag
/// output (when given) receives whether the result's flag word is
/// nonzero — the port maps that word to the result's facing flag — and
/// the result's hit fraction is returned.
pub fn query_closest_result(
    point_id: u32,
    out: &mut Vec4,
    flag_out: Option<&mut bool>,
    run_query: &mut dyn FnMut(u32) -> ClosestPointResult,
) -> f32 {
    let local = run_query(point_id);
    let fraction = local.hit_fraction;
    if let Some(flag) = flag_out {
        *flag = local.hit_flags;
    }
    *out = local.direction;
    fraction
}

/// Accumulates a clamped distance: repeats `count` times — takes the
/// square root of the collide query callback's value (the query
/// receives the output vector, the zero vector, and the shared flag),
/// clamps it to plus or minus half of `limit` (negating it first when
/// the flag is set), and adds the dot of the scaled zero vector with
/// `direction`, broadcast and multiplied by `direction`, into the
/// output vector. Returns the last clamped value (0 when `count` is
/// not positive).
pub fn accumulate_clamped_distance(
    limit: f32,
    direction: &Vec4,
    out: &mut Vec4,
    count: i32,
    collide_query: &mut dyn FnMut(&mut Vec4, &Vec4, &mut bool) -> f64,
) -> f32 {
    let mut result = 0.0f32;
    let half = (limit as f64 * 0.5) as f32;
    let mut flag = false;
    let constant_vector = ZERO_VECTOR;
    if count > 0 {
        let neg_half = -half;
        let mut remaining = count;
        loop {
            let root = collide_query(out, &constant_vector, &mut flag).sqrt();
            let mut value = root as f32;
            value = if value < neg_half {
                neg_half
            } else if value > half {
                half
            } else {
                value
            };
            if flag {
                value = -value;
            }
            result = value;
            let distance = limit - result;
            let scaled = [
                distance * constant_vector[0],
                distance * constant_vector[1],
                distance * constant_vector[2],
                distance * constant_vector[3],
            ];
            let dot = dot3(&scaled, direction);
            for i in 0..4 {
                out[i] = dot * direction[i] + out[i];
            }
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    result
}

/// The collector filled by a shape hit test: the query value, a stored
/// field of the owner, the shape id, the caller's flag, and the hit
/// outcome.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShapeHitCollector {
    pub value: f32,
    pub owner_field: i32,
    pub shape: usize,
    pub flag: bool,
    pub hit: bool,
}

/// Tests a shape for a hit: builds the collector from the value, the
/// owner's stored field, the shape and the flag, runs the tree query
/// callback over it, and returns whether the collector recorded a hit.
pub fn test_shape_hit(
    owner_field: i32,
    shape: usize,
    value: f32,
    flag: bool,
    tree_query: &mut dyn FnMut(&mut ShapeHitCollector),
) -> bool {
    let mut collector = ShapeHitCollector {
        value,
        owner_field,
        shape,
        flag,
        hit: false,
    };
    tree_query(&mut collector);
    collector.hit
}

/// The collector filled by an item-counting query: the three query
/// vertices and the number of items found.
#[derive(Clone, Copy, Debug)]
pub struct ItemCollector {
    pub vertices: [Vec4; 3],
    pub item_count: u32,
}

/// Counts the items overlapping the AABB of three vertices: the
/// collector is built from the vertices, their AABB is computed by the
/// AABB callback, the tree query callback runs over the AABB and the
/// collector, and the collector's item count is returned.
pub fn count_collected_items(
    a: &Vec4,
    b: &Vec4,
    c: &Vec4,
    compute_aabb: impl Fn(&[Vec4; 3]) -> (Vec4, Vec4),
    tree_query: &mut dyn FnMut(&(Vec4, Vec4), &mut ItemCollector),
) -> u32 {
    let mut collector = ItemCollector {
        vertices: [*a, *b, *c],
        item_count: 0,
    };
    let aabb = compute_aabb(&collector.vertices);
    tree_query(&aabb, &mut collector);
    collector.item_count
}

/// A ray probe: the origin and direction vectors, the hit index
/// (starting at 0) and the hit fraction (starting at 1).
#[derive(Clone, Copy, Debug)]
pub struct RayProbe {
    pub origin: Vec4,
    pub direction: Vec4,
    pub index: i32,
    pub fraction: f32,
}

/// Casts a ray between `a` and `b` through the ray-cast callback: the
/// probe starts with origin `a`, direction `b - a`, index 0 and
/// fraction 1, and the callback runs with a maximum fraction of 1.
/// Afterwards the probe's index is written to the index output when one
/// is given, and the probe's fraction is returned.
pub fn cast_ray_probe(
    a: &Vec4,
    b: &Vec4,
    index_out: Option<&mut i32>,
    ray_cast: &mut dyn FnMut(&Vec4, &Vec4, &mut RayProbe, f32),
) -> f32 {
    let mut probe = RayProbe {
        origin: *a,
        direction: sub4(b, a),
        index: 0,
        fraction: 1.0,
    };
    ray_cast(a, b, &mut probe, 1.0);
    let index = probe.index;
    let fraction = probe.fraction;
    if let Some(out) = index_out {
        *out = index;
    }
    fraction
}

// ---------------------------------------------------------------------------
// Small vector / word utilities and thin query wrappers: two-vector
// AABB, triangle AABB, midpoint candidate test, threshold test, packet
// emission, triple evaluation, shared-item test, pair append, and the
// two word-block copy assignments.
// ---------------------------------------------------------------------------

/// Returns the component-wise minimum and maximum of two vectors as a
/// two-vector AABB: the first result is the minimum in every component,
/// the second the maximum.
pub fn two_vector_aabb(first: &Vec4, second: &Vec4) -> [Vec4; 2] {
    let mut lower = *first;
    let mut upper = *first;
    for i in 0..4 {
        lower[i] = lower[i].min(second[i]);
        upper[i] = upper[i].max(second[i]);
    }
    [lower, upper]
}

/// Returns the AABB of a triangle's three vertex positions, computed by
/// the AABB callback over exactly those three positions.
pub fn triangle_aabb(
    vertex_positions: &[Vec4; 3],
    compute_aabb: impl Fn(&[Vec4; 3]) -> (Vec4, Vec4),
) -> (Vec4, Vec4) {
    compute_aabb(vertex_positions)
}

/// A candidate pair for the midpoint test: two vectors and the id that
/// is stored when the pair's midpoint is close enough.
#[derive(Clone, Copy, Debug, Default)]
pub struct CandidatePair {
    pub first: Vec4,
    pub second: Vec4,
    pub id: u32,
}

/// A midpoint candidate tester: a reference vector, a squared-distance
/// threshold, and the last stored candidate id.
#[derive(Clone, Copy, Debug, Default)]
pub struct MidpointTester {
    pub reference: Vec4,
    pub threshold: f32,
    pub stored_id: u32,
}

impl MidpointTester {
    /// Tests one pair: the midpoint of the pair's two vectors (their
    /// component-wise sum scaled by one half in every component) is
    /// compared against the reference vector; when the squared distance
    /// (summed as z-squared plus y-squared plus x-squared) is at most
    /// the threshold, the pair's id is stored. Always returns 1.
    pub fn test_candidate(&mut self, pair: &CandidatePair) -> f32 {
        let mut midpoint: Vec4 = [0.0; 4];
        for i in 0..4 {
            midpoint[i] = (pair.second[i] + pair.first[i]) * 0.5;
        }
        let difference = sub4(&midpoint, &self.reference);
        let squares = [
            difference[0] * difference[0],
            difference[1] * difference[1],
            difference[2] * difference[2],
            difference[3] * difference[3],
        ];
        let distance = squares[2] + (squares[1] + squares[0]);
        if distance <= self.threshold {
            self.stored_id = pair.id;
        }
        1.0
    }
}

/// Returns whether the evaluated value of `first`/`second` (through the
/// evaluate callback, with its mode argument fixed at 1) is at most
/// `threshold`, as an integer truth value.
pub fn is_below_threshold(
    first: i32,
    second: i32,
    threshold: f32,
    evaluate: impl Fn(i32, i32, i32) -> f32,
) -> i32 {
    (evaluate(first, second, 1) <= threshold) as i32
}

/// Emits a vector packet through the owner's second virtual slot: the
/// packet is (1, 0, 0, 0) and the slot receives it together with the
/// third argument; the first two arguments are unused.
pub fn emit_vector_packet(argument: u32, slot: &mut dyn FnMut(&Vec4, u32)) {
    let packet: Vec4 = [1.0, 0.0, 0.0, 0.0];
    slot(&packet, argument);
}

/// An evaluator holding an accumulating flag word and an output vector
/// that the external test may write.
#[derive(Clone, Copy, Debug, Default)]
pub struct TripleEvaluator {
    pub flags: i32,
    pub output: Vec4,
}

impl TripleEvaluator {
    /// Copies the three vectors of the input group, runs the external
    /// test callback over the copies and the output vector, and folds
    /// its truth value into the flag word. Returns 0 when the flag word
    /// is nonzero afterwards, and 1 when it is zero.
    pub fn evaluate_triple(
        &mut self,
        group: &[Vec4; 3],
        test: &mut dyn FnMut(&mut Vec4, &[Vec4; 3]) -> bool,
    ) -> f32 {
        let values: [Vec4; 3] = *group;
        if test(&mut self.output, &values) {
            self.flags |= 1;
        }
        if self.flags != 0 {
            0.0
        } else {
            1.0
        }
    }
}

/// One item of a shared-item triangle: a word that the pair test can
/// zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct SharedItem {
    pub word: f32,
}

/// A triangle seen by the shared-item test: the ids of its three items.
#[derive(Clone, Copy, Debug, Default)]
pub struct ItemTriangle {
    pub items: [usize; 3],
}

/// A tester that counts how often triangle pairs are checked and how
/// often they turn out not to share an item directly.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShareItemTester {
    pub check_count: i32,
    pub miss_count: i32,
}

impl ShareItemTester {
    /// Tests whether two triangles share an item: the check counter is
    /// incremented, then every item of the first triangle is compared
    /// against every item of the second (first index outer, second
    /// index inner) and a match returns true at once. Otherwise the
    /// miss counter is incremented and the wrapper test callback runs
    /// over the two triangles with a zero tolerance; when it passes,
    /// the word of each item of the first triangle and of the
    /// same-indexed item of the second triangle is set to zero. Returns
    /// false.
    pub fn triangles_share_item(
        &mut self,
        a: &ItemTriangle,
        b: &ItemTriangle,
        items: &mut [SharedItem],
        wrapper_test: &dyn Fn(&ItemTriangle, &ItemTriangle, f32) -> bool,
    ) -> bool {
        self.check_count += 1;
        for i in 0..3 {
            for j in 0..3 {
                if a.items[i] == b.items[j] {
                    return true;
                }
            }
        }
        self.miss_count += 1;
        if wrapper_test(a, b, 0.0) {
            for i in 0..3 {
                items[a.items[i]].word = 0.0;
                items[b.items[i]].word = 0.0;
            }
        }
        false
    }
}

/// Appends the source pairs to the pair list, in order.
pub fn append_pairs(destination: &mut Vec<[i32; 2]>, source: &[[i32; 2]]) {
    destination.extend_from_slice(source);
}

/// A three-word block.
#[derive(Clone, Copy, Debug, Default)]
pub struct WordTriple {
    pub words: [u32; 3],
}

impl WordTriple {
    /// Assigns this block from a value and a source block: the first
    /// word becomes `value`, the second becomes the source's first
    /// word, and the third becomes the source's second word (read
    /// before the second word is overwritten).
    pub fn assign_shuffled(&mut self, value: u32, source: &WordTriple) {
        self.words[0] = value;
        let second = source.words[1];
        self.words[1] = source.words[0];
        self.words[2] = second;
    }
}

/// A word block whose copy assignment skips its first two words: a
/// leading pair and the fifteen copied words after it.
#[derive(Clone, Copy, Debug, Default)]
pub struct FieldBlock {
    pub leading: [u32; 2],
    pub fields: [u32; 15],
}

impl FieldBlock {
    /// Copies the fifteen field words from `source`, in order; the
    /// leading pair is not touched.
    pub fn assign_fields_from(&mut self, source: &FieldBlock) {
        self.fields = source.fields;
    }
}

// ---------------------------------------------------------------------------
// List walks and mesh-ordering operations: per-node value assignment,
// keyed triangle-removal walks, entry processing, vertex-normal
// assignment, length sorting, reverse-edge pair matching, the guarded
// average measure, the per-edge matrix measure, overlap queries, the
// edge-points extent sum, the material region flood fill, and the
// flip-stack processor.
// ---------------------------------------------------------------------------

/// One node of an integer-vector list: four integer values and list
/// membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct IntVectorNode {
    pub values: [i32; 4],
    pub next: Option<usize>,
}

/// Assigns `value` into every node of the list: each node's four values
/// are copied out first and the value setter callback then runs on the
/// node with `value` and that copy, in list order. Afterwards the
/// node-vector reset callback runs, and finally the subobject release
/// callback, in that order.
pub fn assign_node_values(
    nodes: &mut [IntVectorNode],
    head: Option<usize>,
    value: i32,
    set_value: &mut dyn FnMut(&mut IntVectorNode, i32, &[i32; 4]),
    reset_node_vectors: &mut dyn FnMut(),
    release_subobject: &mut dyn FnMut(),
) {
    let mut current = head;
    while let Some(index) = current {
        let data = nodes[index].values;
        set_value(&mut nodes[index], value, &data);
        current = nodes[index].next;
    }
    reset_node_vectors();
    release_subobject();
}

/// One node of a keyed triangle list.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyedNode {
    pub key: i32,
    pub next: Option<usize>,
}

/// A triangle list whose nodes are removed by integer key, with a flag
/// that every removal walk clears at the end.
#[derive(Clone, Debug, Default)]
pub struct KeyedTriangleList {
    pub nodes: Vec<KeyedNode>,
    pub head: Option<usize>,
    pub flag: bool,
}

impl KeyedTriangleList {
    /// Walks the list (saving each next pointer before the callback can
    /// remove the node) and runs the removal callback on every node
    /// whose key equals `key`; afterwards the flag is cleared.
    pub fn remove_triangles_with_key(
        &mut self,
        key: i32,
        remove_triangle: &mut dyn FnMut(usize),
    ) {
        let mut current = self.head;
        while let Some(index) = current {
            let next = self.nodes[index].next;
            if self.nodes[index].key == key {
                remove_triangle(index);
            }
            current = next;
        }
        self.flag = false;
    }
}

/// One node of a pointer-keyed triangle list; the key is an opaque id.
#[derive(Clone, Copy, Debug, Default)]
pub struct PointerKeyedNode {
    pub key: usize,
    pub next: Option<usize>,
}

/// A triangle list whose nodes are removed by pointer key, with a flag
/// that every removal walk clears at the end.
#[derive(Clone, Debug, Default)]
pub struct PointerKeyedTriangleList {
    pub nodes: Vec<PointerKeyedNode>,
    pub head: Option<usize>,
    pub flag: bool,
}

impl PointerKeyedTriangleList {
    /// Walks the list (saving each next pointer before the callback can
    /// remove the node) and runs the removal callback on every node
    /// whose key equals `key`; afterwards the flag is cleared.
    pub fn remove_triangles_with_key(
        &mut self,
        key: usize,
        remove_triangle: &mut dyn FnMut(usize),
    ) {
        let mut current = self.head;
        while let Some(index) = current {
            let next = self.nodes[index].next;
            if self.nodes[index].key == key {
                remove_triangle(index);
            }
            current = next;
        }
        self.flag = false;
    }
}

/// A list of entries handed to a handler one by one: the entry ids and
/// two trailing words that processing clears.
#[derive(Clone, Debug, Default)]
pub struct EntryList {
    pub entries: Vec<usize>,
    pub trailing_a: i32,
    pub trailing_b: i32,
}

impl EntryList {
    /// Processes every entry in order through the handler callback,
    /// passing each entry together with the fixed size word 0x288, then
    /// clears the entry list and both trailing words.
    pub fn process_entries(&mut self, process: &mut dyn FnMut(usize, i32)) {
        let mut i = 0;
        while i < self.entries.len() {
            let entry = self.entries[i];
            process(entry, 0x288);
            i += 1;
        }
        self.entries.clear();
        self.trailing_a = 0;
        self.trailing_b = 0;
    }
}

/// One vertex of a normal-assignment mesh: a position, the accumulated
/// normal, and list membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct NormalVertex {
    pub position: Vec4,
    pub accumulated: Vec4,
    pub next: Option<usize>,
}

/// One face of a normal-assignment mesh: three vertex ids, a face
/// normal, and list membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct NormalFace {
    pub vertices: [usize; 3],
    pub normal: Vec4,
    pub next: Option<usize>,
}

/// A mesh whose vertex normals are assigned from its face normals.
#[derive(Clone, Debug, Default)]
pub struct NormalMesh {
    pub vertices: Vec<NormalVertex>,
    pub vertex_head: Option<usize>,
    pub faces: Vec<NormalFace>,
    pub face_head: Option<usize>,
    pub normals_ready: bool,
}

fn squared_length3(v: &Vec4) -> f32 {
    let squares = [v[0] * v[0], v[1] * v[1], v[2] * v[2], v[3] * v[3]];
    squares[2] + (squares[1] + squares[0])
}

fn unit_nonzero(v: &mut Vec4) -> i32 {
    let square = squared_length3(v);
    if square != 0.0 {
        let scale = 1.0 / square.sqrt();
        for component in v.iter_mut() {
            *component *= scale;
        }
        0
    } else {
        1
    }
}

#[cfg(target_arch = "x86_64")]
fn reciprocal_sqrt(value: f32) -> f32 {
    unsafe {
        use std::arch::x86_64::{_mm_load_ss, _mm_rsqrt_ss, _mm_store_ss};
        let mut out = 0.0f32;
        let input = _mm_load_ss(&value);
        let result = _mm_rsqrt_ss(input);
        _mm_store_ss(&mut out, result);
        out
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn reciprocal_sqrt(value: f32) -> f32 {
    1.0 / value.sqrt()
}

fn fast_unit(v: &mut Vec4) {
    let squares = [v[0] * v[0], v[1] * v[1], v[2] * v[2], v[3] * v[3]];
    let length = squares[2] + (squares[1] + squares[0]);
    let r = reciprocal_sqrt(length);
    let scale = if length == 0.0 {
        0.0
    } else {
        (0.5 * r) * (3.0 - (length * r) * r)
    };
    for component in v.iter_mut() {
        *component *= scale;
    }
}

impl NormalMesh {
    /// Assigns vertex normals: every vertex accumulator first becomes
    /// the zero vector. Then, for each face whose normal passes the
    /// validity callback at tolerance 0.0001, each corner contributes
    /// the face normal weighted by the corner angle — the clamped
    /// arc-cosine of the dot of the two unit edge vectors leaving the
    /// corner (a corner contributes only when both edge vectors are
    /// nonzero). Finally each accumulator is fast-normalized; an
    /// accumulator that fails the validity callback afterwards becomes
    /// the zero vector, its w component is set to zero either way, and
    /// the ready flag is set.
    pub fn assign_vertex_normals(
        &mut self,
        vector_is_ok: &dyn Fn(&Vec4, f32) -> bool,
        clamped_acos: &dyn Fn(f32) -> f32,
    ) {
        let mut current = self.vertex_head;
        while let Some(index) = current {
            self.vertices[index].accumulated = ZERO_VECTOR;
            current = self.vertices[index].next;
        }
        let mut face = self.face_head;
        while let Some(face_index) = face {
            let next_face = self.faces[face_index].next;
            let face_data = self.faces[face_index];
            if vector_is_ok(&face_data.normal, 0.0001) {
                for i in 0..3 {
                    let a = face_data.vertices[i];
                    let b = face_data.vertices[(i + 1) % 3];
                    let c = face_data.vertices[(i + 2) % 3];
                    let position_a = self.vertices[a].position;
                    let mut edge_b = sub4(&self.vertices[b].position, &position_a);
                    let mut edge_c = sub4(&self.vertices[c].position, &position_a);
                    if unit_nonzero(&mut edge_b) == 0 && unit_nonzero(&mut edge_c) == 0 {
                        let products = [
                            edge_c[0] * edge_b[0],
                            edge_c[1] * edge_b[1],
                            edge_c[2] * edge_b[2],
                            edge_c[3] * edge_b[3],
                        ];
                        let dot = products[2] + (products[1] + products[0]);
                        let angle = clamped_acos(dot);
                        for k in 0..4 {
                            self.vertices[a].accumulated[k] += angle * face_data.normal[k];
                        }
                    }
                }
            }
            face = next_face;
        }
        let mut current = self.vertex_head;
        if current.is_some() {
            while let Some(index) = current {
                let next = self.vertices[index].next;
                let mut accumulated = self.vertices[index].accumulated;
                fast_unit(&mut accumulated);
                if !vector_is_ok(&accumulated, 0.0001) {
                    accumulated = ZERO_VECTOR;
                }
                accumulated[3] = 0.0;
                self.vertices[index].accumulated = accumulated;
                current = next;
            }
        }
        self.normals_ready = true;
    }
}

/// One node of the length-sorted list: three vertex positions and
/// doubly-linked list membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct SortNode {
    pub vertices: [Vec4; 3],
    pub next: Option<usize>,
    pub prev: Option<usize>,
}

fn sort_node_length(node: &SortNode) -> f32 {
    let edge_b = sub4(&node.vertices[1], &node.vertices[0]);
    let edge_c = sub4(&node.vertices[2], &node.vertices[0]);
    let crossed = cross(&edge_b, &edge_c);
    squared_length3(&crossed).sqrt()
}

/// A doubly-linked list of triangle nodes sorted by scaled area
/// length.
#[derive(Clone, Debug, Default)]
pub struct SortableMesh {
    pub nodes: Vec<SortNode>,
    pub head: Option<usize>,
}

impl SortableMesh {
    /// Bubble-sorts the list so scaled node lengths are non-increasing:
    /// passes repeat until a pass swaps nothing. In a pass, each node
    /// is compared with its successor; when the successor's scaled
    /// length is strictly greater, the successor is unlinked and
    /// reinserted directly before the current node (repairing the
    /// head when the current node was first), the pass is marked as
    /// having swapped, and the walk continues from the successor with
    /// its length as the new reference.
    pub fn sort_nodes_by_scaled_length(&mut self, scale: f32) {
        if self.head.is_none() {
            return;
        }
        loop {
            let mut current = self.head.unwrap();
            let mut reference = sort_node_length(&self.nodes[current]) * scale;
            let mut swapped = false;
            while let Some(next) = self.nodes[current].next {
                let next_length = sort_node_length(&self.nodes[next]) * scale;
                if next_length > reference {
                    if let Some(previous) = self.nodes[next].prev {
                        let successor = self.nodes[next].next;
                        match successor {
                            Some(successor) => {
                                self.nodes[successor].prev = Some(previous);
                                self.nodes[previous].next = Some(successor);
                            }
                            None => {
                                self.nodes[previous].next = None;
                            }
                        }
                        match self.nodes[previous].prev {
                            Some(before) => {
                                self.nodes[before].next = Some(next);
                                self.nodes[next].prev = Some(before);
                            }
                            None => {
                                self.head = Some(next);
                                self.nodes[next].prev = None;
                            }
                        }
                        self.nodes[previous].prev = Some(next);
                        self.nodes[next].next = Some(previous);
                    }
                    swapped = true;
                }
                reference = next_length;
                current = next;
            }
            if !swapped {
                break;
            }
        }
    }
}

/// One object of a reverse-edge matching table: three vertex ids and
/// three packed link words.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkObject {
    pub vertices: [u32; 3],
    pub links: [u32; 3],
}

/// One entry of the matching table: an object (or none) and an edge
/// index on it.
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgePairEntry {
    pub object: Option<usize>,
    pub index: usize,
}

fn remove_at_swap<T: Copy>(entries: &mut Vec<T>, index: usize) {
    let last = entries.len() - 1;
    if last != index {
        entries[index] = entries[last];
    }
    entries.pop();
}

fn edges_are_reversed(objects: &[LinkObject], a: &EdgePairEntry, b: &EdgePairEntry) -> bool {
    let object_a = &objects[a.object.unwrap()];
    let object_b = &objects[b.object.unwrap()];
    object_a.vertices[a.index] == object_b.vertices[(9 >> (2 * b.index)) & 3]
        && object_a.vertices[(9 >> (2 * a.index)) & 3] == object_b.vertices[b.index]
}

/// Matches reverse edge pairs in the entry table: for each entry, the
/// following entries are scanned; the first entry whose object exists
/// and whose edge is not the reverse of the current edge is skipped,
/// while an entry with no object, or with a reversed edge, is matched:
/// both objects' link slots are set to the packed opposite entry (the
/// second object's slot only when it exists), both entries are removed
/// (swap-with-last removal, the later entry first), and the scan
/// restarts at the same position.
pub fn match_reverse_edge_pairs(objects: &mut [LinkObject], entries: &mut Vec<EdgePairEntry>) {
    let mut i = 0;
    while i < entries.len() {
        let mut matched = false;
        let mut j = i + 1;
        while j < entries.len() {
            let first = entries[i];
            let second = entries[j];
            if second.object.is_some() && !edges_are_reversed(objects, &first, &second) {
                j += 1;
                continue;
            }
            if let Some(object) = first.object {
                objects[object].links[first.index] = MeshEdge {
                    triangle: second.object,
                    index: second.index,
                }
                .packed();
            }
            if let Some(object) = second.object {
                objects[object].links[second.index] = MeshEdge {
                    triangle: first.object,
                    index: first.index,
                }
                .packed();
            }
            remove_at_swap(entries, j);
            remove_at_swap(entries, i);
            matched = true;
            break;
        }
        if !matched {
            i += 1;
        }
    }
}

/// Averages a per-node matrix measure over a node list: when every
/// triangle edge-flag word carries a bit outside its low two bits (the
/// already-implemented flag test), each node's three row vectors are
/// passed to the matrix callback and the first component of its result
/// is summed; the sum is divided by 6 (in double precision) and
/// returned. Returns 0 when the flag test fails.
pub fn average_node_measure(
    triangles: &[[u32; 3]],
    nodes: &[[Vec4; 3]],
    apply_matrix: impl Fn(&[Vec4; 3]) -> Vec4,
) -> f32 {
    let mut sum = 0.0f32;
    if all_triangle_edge_flags_marked(triangles) {
        for node in nodes.iter() {
            let result = apply_matrix(node);
            sum += result[0];
        }
        sum = (sum as f64 / 6.0) as f32;
    }
    sum
}

/// One triangle whose vertices are stored as positions directly: three
/// positions and three packed link words.
#[derive(Clone, Copy, Debug, Default)]
pub struct PositionTriangle {
    pub vertices: [Vec4; 3],
    pub links: [u32; 3],
}

/// A mesh of position triangles.
#[derive(Clone, Debug, Default)]
pub struct PositionMesh {
    pub triangles: Vec<PositionTriangle>,
}

impl PositionMesh {
    /// Measures one edge through the matrix-difference callback: the
    /// edge's packed link word gives the linked triangle and the tag
    /// edge on it; a null link returns 0. With the origin at this
    /// edge's start position, the callback receives the differences of
    /// the linked edge's start position, of this triangle's previous
    /// edge's start position, and of the linked triangle's previous
    /// edge's start position, and the first component of its result is
    /// returned. Previous indices come from the (0x12 >> 2k) & 3 map.
    pub fn edge_matrix_measure(
        &self,
        triangle: usize,
        index: usize,
        apply_matrix: impl Fn(&Vec4, &Vec4, &Vec4) -> Vec4,
    ) -> f32 {
        let tagged = self.triangles[triangle].links[index];
        let tag = (tagged & 3) as usize;
        let linked = MeshEdge::from_packed(tagged);
        let linked_triangle = match linked.triangle {
            Some(slot) => slot,
            None => return 0.0,
        };
        let origin = self.triangles[triangle].vertices[index];
        let linked_position = self.triangles[linked_triangle].vertices[tag];
        let own_previous = (0x12 >> (index * 2)) & 3;
        let linked_previous = (0x12 >> (tag * 2)) & 3;
        let own_position = self.triangles[triangle].vertices[own_previous];
        let linked_other = self.triangles[linked_triangle].vertices[linked_previous];
        let first = sub4(&linked_position, &origin);
        let second = sub4(&own_position, &origin);
        let third = sub4(&linked_other, &origin);
        let result = apply_matrix(&first, &second, &third);
        result[0]
    }
}

/// Collects the entries overlapping a query triangle: the triangle's
/// AABB is computed by the AABB callback, the broad-phase callback
/// returns the hit entry ids for that AABB in order, each hit's vertex
/// positions are gathered, and the entries whose triangle passes the
/// overlap callback are appended to the output, in hit order.
#[allow(clippy::too_many_arguments)]
pub fn collect_triangle_overlaps(
    triangle: &[Vec4; 3],
    compute_aabb: impl Fn(&[Vec4; 3]) -> (Vec4, Vec4),
    query_broad_phase: &mut dyn FnMut(&(Vec4, Vec4)) -> Vec<usize>,
    entry_vertices: &[[Vec4; 3]],
    triangles_overlap: &dyn Fn(&[Vec4; 3], &[Vec4; 3]) -> bool,
    out: &mut Vec<usize>,
) {
    let aabb = compute_aabb(triangle);
    let hits = query_broad_phase(&aabb);
    for hit in hits.iter() {
        let other = &entry_vertices[*hit];
        if triangles_overlap(triangle, other) {
            out.push(*hit);
        }
    }
}

/// Sums the extents of the AABB over all edge endpoints: with no edges
/// the result is 0. Otherwise every edge's start and end points are
/// collected in order, their AABB is computed by the AABB callback, and
/// the result is the extent's z component plus its y component plus its
/// x component, in that order.
pub fn edge_points_extent_sum(
    edges: &[[Vec4; 2]],
    compute_aabb: impl Fn(&[Vec4]) -> (Vec4, Vec4),
) -> f32 {
    if edges.is_empty() {
        return 0.0;
    }
    let mut points: Vec<Vec4> = Vec::with_capacity(edges.len() * 2);
    for edge in edges.iter() {
        points.push(edge[0]);
        points.push(edge[1]);
    }
    let (minimum, maximum) = compute_aabb(&points);
    let extent = sub4(&maximum, &minimum);
    extent[2] + (extent[1] + extent[0])
}

/// One triangle of a material region flood fill: three packed links, a
/// material index, a region tag, and list membership.
#[derive(Clone, Copy, Debug)]
pub struct MaterialTriangle {
    pub links: [Option<(usize, usize)>; 3],
    pub material: i32,
    pub region: i32,
    pub list_next: Option<usize>,
}

impl Default for MaterialTriangle {
    fn default() -> Self {
        MaterialTriangle {
            links: [None; 3],
            material: 0,
            region: 0,
            list_next: None,
        }
    }
}

/// Counts the material regions of a mesh: every triangle's region tag
/// is first reset to -1, then each untagged triangle starts a new
/// region whose flood spreads over the packed links with a stack
/// seeded by the start triangle's three edges. A popped edge is
/// replaced by the link it points at; an untagged target reached over
/// an edge whose two triangles share a material (a naked edge also
/// counts as sharing) is tagged with the current region index and its
/// two other edges — the ones reached by the (9 >> 2k) & 3 and
/// (0x12 >> 2k) & 3 index maps — are pushed, in that order. Returns the
/// region count.
pub fn count_material_regions(triangles: &mut [MaterialTriangle], head: Option<usize>) -> i32 {
    let mut current = head;
    while let Some(index) = current {
        triangles[index].region = -1;
        current = triangles[index].list_next;
    }
    let mut regions: i32 = 0;
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut current = head;
    while let Some(start) = current {
        let next_in_list = triangles[start].list_next;
        if triangles[start].region == -1 {
            stack.clear();
            stack.push((start, 0));
            stack.push((start, 1));
            stack.push((start, 2));
            triangles[start].region = regions;
            regions += 1;
            while let Some(&(node, edge_index)) = stack.last() {
                let link = triangles[node].links[edge_index];
                stack.pop();
                let (target, target_edge) = match link {
                    Some(pair) => pair,
                    None => continue,
                };
                if triangles[target].region != -1 {
                    continue;
                }
                let same_material = triangles[node].material == triangles[target].material;
                if !same_material {
                    continue;
                }
                triangles[target].region = regions - 1;
                stack.push((target, (9 >> (target_edge * 2)) & 3));
                stack.push((target, (0x12 >> (target_edge * 2)) & 3));
            }
        }
        current = next_in_list;
    }
    regions
}

/// Processes a stack of edges awaiting flips: repeatedly pops the back
/// edge; when it both needs a flip and can be flipped (the two
/// predicate callbacks), it is flipped through the flip callback and
/// the flipped edge's next edge and its link's previous edge are
/// pushed, in that order. Runs until the stack is empty.
pub fn process_flip_stack(
    mesh: &LinkedMesh,
    stack: &mut Vec<MeshEdge>,
    needs_flip: &dyn Fn(MeshEdge) -> bool,
    flippable: &dyn Fn(MeshEdge) -> bool,
    flip: &mut dyn FnMut(MeshEdge) -> MeshEdge,
) {
    loop {
        let edge = match stack.pop() {
            Some(edge) => edge,
            None => break,
        };
        if needs_flip(edge) && flippable(edge) {
            let flipped = flip(edge);
            stack.push(flipped.next());
            stack.push(mesh.edge_link(flipped).prev());
        }
        if stack.is_empty() {
            break;
        }
    }
}

// ---------------------------------------------------------------------------
// Two-dimensional triangulation edge walking: locating the edge at a
// vertex, walking around a vertex fan to the edge ending at another
// vertex, extracting a boundary loop, and finding the edge between two
// located points. Vertices carry integer coordinates; edges use the
// same packed-link encoding as [`MeshEdge`].
// ---------------------------------------------------------------------------

/// A vertex of a walked triangulation: integer coordinates.
#[derive(Clone, Copy, Debug, Default)]
pub struct WalkVertex {
    pub x: i32,
    pub y: i32,
}

/// One triangle of a walked triangulation: three vertex ids and three
/// packed link words.
#[derive(Clone, Copy, Debug, Default)]
pub struct WalkTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
}

/// A triangulation mesh walked by edges.
#[derive(Clone, Debug, Default)]
pub struct WalkMesh {
    pub triangles: Vec<WalkTriangle>,
    pub vertices: Vec<WalkVertex>,
}

/// The kind of a located point: in a face (0), on an edge (1), or at a
/// vertex (2).
pub const LOCATION_IN_FACE: i32 = 0;
pub const LOCATION_ON_EDGE: i32 = 1;
pub const LOCATION_AT_VERTEX: i32 = 2;

/// The result of locating a point: its kind and the edge it was found
/// on.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocatedPoint {
    pub kind: i32,
    pub edge: MeshEdge,
}

impl WalkMesh {
    /// The vertex id at the start of `edge`.
    pub fn walk_edge_start(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[edge.index]
    }

    /// The vertex id at the end of `edge`: the start of its next edge.
    pub fn walk_edge_end(&self, edge: MeshEdge) -> usize {
        self.walk_edge_start(edge.next())
    }

    /// The edge linked from `edge`, decoded from its packed link word.
    pub fn walk_edge_link(&self, edge: MeshEdge) -> MeshEdge {
        match edge.triangle {
            Some(slot) => MeshEdge::from_packed(self.triangles[slot].links[edge.index]),
            None => MeshEdge::null(),
        }
    }

    /// True when `edge` has no linked neighbour.
    pub fn walk_edge_is_naked(&self, edge: MeshEdge) -> bool {
        !self.walk_edge_link(edge).is_valid()
    }

    /// Ensures an edge starts at `vertex`: when the edge's start
    /// vertex is already `vertex`, the edge is returned unchanged;
    /// otherwise the find callback locates the edge at the vertex's
    /// coordinates and its edge is returned.
    pub fn find_edge_at_vertex(
        &self,
        edge: MeshEdge,
        vertex: usize,
        find: impl Fn(&WalkMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> MeshEdge {
        if self.walk_edge_start(edge) != vertex {
            let point = self.vertices[vertex];
            return find(self, edge, point.x, point.y);
        }
        edge
    }

    /// Walks to the edge ending at `target`: the edge is first moved
    /// to start at `vertex` (through [`WalkMesh::find_edge_at_vertex`]).
    /// When it already ends at `target` it is returned. When its start
    /// vertex lies on the domain border (a coordinate equal to 0 or to
    /// 0x7fff), the walk first advances over linked next edges until a
    /// naked edge. Then it steps over previous-edge links until the
    /// edge ends at `target`, and returns that edge.
    pub fn walk_edge_to_vertex(
        &self,
        edge: MeshEdge,
        vertex: usize,
        target: usize,
        find: impl Fn(&WalkMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> MeshEdge {
        let mut current = self.find_edge_at_vertex(edge, vertex, find);
        if self.walk_edge_end(current) == target {
            return current;
        }
        let start = self.vertices[self.walk_edge_start(current)];
        if start.x == 0 || start.x == 0x7fff || start.y == 0 || start.y == 0x7fff {
            while !self.walk_edge_is_naked(current) {
                current = self.walk_edge_link(current).next();
            }
        }
        while self.walk_edge_end(current) != target {
            current = self.walk_edge_link(current.prev());
        }
        current
    }

    /// Extracts the boundary loop starting at a naked edge: returns
    /// none when the edge is not naked. Otherwise the walk collects
    /// edges — pushing the current edge, advancing to its next edge
    /// and then over linked next edges until a naked edge — until the
    /// current edge's end is the start edge's start vertex or the walk
    /// returns to the start edge. The loop is then validated: when the
    /// first collected edge's start vertex differs from the vertex
    /// after the last collected edge, the collection is discarded;
    /// a two-edge collection is kept only when its two edges are exact
    /// reverses of each other; a collection shorter than three edges
    /// (other than that case) is discarded. Returns the collected
    /// edges, or none when discarded.
    pub fn extract_boundary(&self, start: MeshEdge) -> Option<Vec<MeshEdge>> {
        if !self.walk_edge_is_naked(start) {
            return None;
        }
        let mut edges: Vec<MeshEdge> = Vec::new();
        let mut current = start;
        loop {
            edges.push(current);
            if self.walk_edge_end(current) == self.walk_edge_start(start) {
                break;
            }
            current = current.next();
            while !self.walk_edge_is_naked(current) {
                current = self.walk_edge_link(current).next();
            }
            if current == start {
                break;
            }
        }
        if !edges.is_empty() {
            let first = edges[0];
            let last = edges[edges.len() - 1];
            let last_next = (9 >> (last.index * 2)) & 3;
            if self.triangles[first.triangle.unwrap()].vertices[first.index]
                != self.triangles[last.triangle.unwrap()].vertices[last_next]
            {
                edges.clear();
            }
        }
        if edges.len() < 3 {
            if edges.len() == 2 {
                let first = edges[0];
                let second = edges[1];
                let second_next = (9 >> (second.index * 2)) & 3;
                if self.triangles[first.triangle.unwrap()].vertices[first.index]
                    == self.triangles[second.triangle.unwrap()].vertices[second_next]
                {
                    let first_next = (9 >> (first.index * 2)) & 3;
                    if self.triangles[first.triangle.unwrap()].vertices[first_next]
                        == self.triangles[second.triangle.unwrap()].vertices[second.index]
                    {
                        return Some(edges);
                    }
                }
            }
            return None;
        }
        Some(edges)
    }

    /// Finds the edge between two points: both points are located
    /// through the locate callback; when both are at a vertex, the
    /// edge from the first located edge to the second point's vertex
    /// is found by walking (through
    /// [`WalkMesh::walk_edge_to_vertex`], starting from the first
    /// located edge's start vertex). Otherwise the null edge is
    /// returned.
    pub fn edge_between_points(
        &self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        locate: impl Fn(&WalkMesh, i32, i32) -> LocatedPoint,
        find: impl Fn(&WalkMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> MeshEdge {
        let first = locate(self, x0, y0);
        let second = locate(self, x1, y1);
        if first.kind == LOCATION_AT_VERTEX && second.kind == LOCATION_AT_VERTEX {
            let from_first = self.walk_edge_start(first.edge);
            let from_second = self.walk_edge_start(second.edge);
            return self.walk_edge_to_vertex(first.edge, from_first, from_second, find);
        }
        MeshEdge::null()
    }
}

// ---------------------------------------------------------------------------
// Pointer-array quicksort by triangle area, the sorted node collection
// built on it, and the coplanar-region grouping built on the collection.
// ---------------------------------------------------------------------------

/// The area measure of one triangle: the square root (scalar component)
/// of the dot of the cross product of its two edge vectors with itself,
/// the dot summed z plus (y plus x).
fn triangle_area_measure(vertices: &[Vec4; 3]) -> f32 {
    let first_edge = sub4(&vertices[1], &vertices[0]);
    let second_edge = sub4(&vertices[2], &vertices[0]);
    let crossed = cross(&first_edge, &second_edge);
    let dot = crossed[2] * crossed[2] + (crossed[1] * crossed[1] + crossed[0] * crossed[0]);
    dot.sqrt()
}

/// Quick-sorts triangle ids in place between `low` and `high`
/// (inclusive), descending by the area measure: the pivot is the middle
/// element's triangle, elements are scanned from both ends while the
/// left element's area exceeds the pivot's and the pivot's exceeds the
/// right element's, out-of-order pairs are swapped, the left part is
/// sorted recursively and the loop continues on the right part.
pub fn quicksort_triangles_by_area(
    triangles: &mut [usize],
    triangle_vertices: &[[Vec4; 3]],
    mut low: i32,
    high: i32,
) {
    loop {
        let mut i = low;
        let mut j = high;
        let pivot = triangles[((low + high) >> 1) as usize];
        loop {
            while triangle_area_measure(&triangle_vertices[triangles[i as usize]])
                > triangle_area_measure(&triangle_vertices[pivot])
            {
                i += 1;
            }
            while triangle_area_measure(&triangle_vertices[pivot])
                > triangle_area_measure(&triangle_vertices[triangles[j as usize]])
            {
                j -= 1;
            }
            if i <= j {
                if j != i {
                    triangles.swap(i as usize, j as usize);
                }
                j -= 1;
                i += 1;
            }
            if i > j {
                break;
            }
        }
        if low < j {
            quicksort_triangles_by_area(triangles, triangle_vertices, low, j);
        }
        if i < high {
            low = i;
            continue;
        }
        break;
    }
}

/// One node of the sorted-collection owner's list: the next node and a
/// tag word.
#[derive(Clone, Copy, Debug, Default)]
pub struct CollectNode {
    pub next: Option<usize>,
    pub tag: i32,
}

/// The owner of the sorted node collection: its node list head and the
/// capacity it requires of a collected list.
#[derive(Clone, Debug, Default)]
pub struct NodeCollector {
    pub nodes: Vec<CollectNode>,
    pub head: Option<usize>,
    pub required_capacity: i32,
}

impl NodeCollector {
    /// Collects the owner's nodes, in list order, into `list` (whose
    /// count is first reset to zero; growing it to the required
    /// capacity is container substrate): when the low byte of `flag` is
    /// set, each node's tag is first set to -1. Afterwards the flag's
    /// low byte is cleared, and when more than one node was collected
    /// the list is sorted through the `sort_nodes` callback, which
    /// receives the list, 0, the last index, and the cleared flag word
    /// — the original passes that word as the area-sort comparator
    /// object of the quicksort row above.
    pub fn collect_sorted_nodes(
        &mut self,
        list: &mut Vec<usize>,
        flag: i32,
        sort_nodes: &mut dyn FnMut(&mut Vec<usize>, i32, i32, i32),
    ) {
        list.clear();
        let need = self.required_capacity;
        if (list.capacity() as i32) < need {
            list.reserve((need - list.capacity() as i32) as usize);
        }
        let mut node = self.head;
        if node.is_some() {
            let tag_value = -1;
            loop {
                let current = node.unwrap();
                if (flag & 0xff) != 0 {
                    self.nodes[current].tag = tag_value;
                }
                list.push(current);
                node = self.nodes[current].next;
                if node.is_none() {
                    break;
                }
            }
        }
        let cleared_flag = flag & !0xff;
        if list.len() > 1 {
            let last = list.len() as i32 - 1;
            sort_nodes(list, 0, last, cleared_flag);
        }
    }
}

/// One triangle of the coplanar grouping: a normal, three packed link
/// words, a region tag, a group word, and list membership.
#[derive(Clone, Copy, Debug, Default)]
pub struct GroupTriangle {
    pub next: Option<usize>,
    pub normal: Vec4,
    pub links: [u32; 3],
    pub region: i32,
    pub group: i32,
}

/// Groups triangles into coplanar regions: the sorted collection of
/// triangles is walked (through the `collect_sorted` callback, the
/// collection row above on the grouping owner's own list); each
/// untagged triangle whose normal passes the vector-is-ok callback at
/// tolerance 0.0001 starts a region — its normal is recorded, the
/// triangle takes the region index, and a stack flood follows links to
/// untagged triangles (restricted to the same group word when
/// `same_group_only` is set) whose normal's dot with the region normal
/// (summed z plus (y plus x)) is at least `min_dot` and whose normal's
/// w differs from the region normal's w by at most `max_w_difference`;
/// reached triangles take the region index and push their next and
/// previous edges (the (9 >> 2k) & 3 and (0x12 >> 2k) & 3 maps of the
/// entry edge). Returns the number of regions.
#[allow(clippy::too_many_arguments)]
pub fn group_coplanar_triangles(
    triangles: &mut [GroupTriangle],
    head: Option<usize>,
    min_dot: f32,
    max_w_difference: f32,
    same_group_only: bool,
    collect_sorted: &mut dyn FnMut(&mut Vec<usize>),
    vector_is_ok: &dyn Fn(&Vec4, f32) -> bool,
    groups: &mut Vec<Vec4>,
    group_triangles: &mut Vec<usize>,
) -> i32 {
    groups.clear();
    group_triangles.clear();
    if head.is_none() {
        return 0;
    }
    let mut order: Vec<usize> = Vec::new();
    collect_sorted(&mut order);
    let mut stack: Vec<MeshEdge> = Vec::new();
    for &triangle in order.iter() {
        if triangles[triangle].region < 0 {
            if vector_is_ok(&triangles[triangle].normal, 0.0001) {
                let dot = triangles[triangle].normal;
                triangles[triangle].region = groups.len() as i32;
                stack.clear();
                for index in 0..3 {
                    stack.push(MeshEdge::new(triangle, index));
                }
                groups.push(dot);
                group_triangles.push(triangle);
                while let Some(edge) = stack.pop() {
                    let link_word = triangles[edge.triangle.unwrap()].links[edge.index];
                    let entry_index = (link_word & 3) as usize;
                    let next_triangle = MeshEdge::from_packed(link_word).triangle;
                    let next_triangle = match next_triangle {
                        Some(next) => next,
                        None => continue,
                    };
                    if triangles[next_triangle].region != -1 {
                        continue;
                    }
                    if same_group_only
                        && triangles[next_triangle].group != triangles[triangle].group
                    {
                        continue;
                    }
                    let next_normal = triangles[next_triangle].normal;
                    let product = [
                        next_normal[0] * dot[0],
                        next_normal[1] * dot[1],
                        next_normal[2] * dot[2],
                        next_normal[3] * dot[3],
                    ];
                    let link = product[2] + (product[1] + product[0]);
                    if !(link >= min_dot) {
                        continue;
                    }
                    let w_difference = (dot[3] - next_normal[3]).abs();
                    if !(w_difference <= max_w_difference) {
                        continue;
                    }
                    triangles[next_triangle].region = triangles[triangle].region;
                    stack.push(MeshEdge::new(
                        next_triangle,
                        (9 >> (2 * entry_index)) & 3,
                    ));
                    stack.push(MeshEdge::new(
                        next_triangle,
                        (0x12 >> (2 * entry_index)) & 3,
                    ));
                }
            }
        }
    }
    groups.len() as i32
}

/// One vertex of the unreferenced-vertex sweep: list membership and a
/// mark written as a float.
#[derive(Clone, Copy, Debug, Default)]
pub struct MarkVertex {
    pub next: Option<usize>,
    pub mark: f32,
}

/// One triangle of the unreferenced-vertex sweep: list membership and
/// its three vertex ids.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReferenceTriangle {
    pub next: Option<usize>,
    pub vertices: [usize; 3],
}

/// A mesh swept for unreferenced vertices.
#[derive(Clone, Debug, Default)]
pub struct UnreferencedVertexMesh {
    pub vertices: Vec<MarkVertex>,
    pub vertex_head: Option<usize>,
    pub triangles: Vec<ReferenceTriangle>,
    pub triangle_head: Option<usize>,
}

impl UnreferencedVertexMesh {
    /// Removes every vertex no triangle references: all vertex marks
    /// are set to 0, each triangle's three vertices are marked 1, then
    /// the vertex list is walked (next saved before removal) removing
    /// the still-unmarked vertices. When at least one was removed the
    /// `release_subobject` callback runs. Returns the removal count.
    pub fn remove_unreferenced_vertices(
        &mut self,
        release_subobject: &mut dyn FnMut(),
    ) -> i32 {
        let mut removed = 0i32;
        let mut vertex = self.vertex_head;
        while let Some(current) = vertex {
            self.vertices[current].mark = 0.0;
            vertex = self.vertices[current].next;
        }
        let mut triangle = self.triangle_head;
        while let Some(current) = triangle {
            for &marked in self.triangles[current].vertices.iter() {
                self.vertices[marked].mark = 1.0;
            }
            triangle = self.triangles[current].next;
        }
        let mut previous: Option<usize> = None;
        let mut vertex = self.vertex_head;
        while let Some(current) = vertex {
            let next = self.vertices[current].next;
            if self.vertices[current].mark == 0.0 {
                match previous {
                    Some(prev) => self.vertices[prev].next = next,
                    None => self.vertex_head = next,
                }
                removed += 1;
            } else {
                previous = Some(current);
            }
            vertex = next;
        }
        if removed != 0 {
            release_subobject();
        }
        removed
    }
}

/// One triangle of the edge-linking mesh: list membership, three vertex
/// ids, and three packed link words.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkTriangle {
    pub next: Option<usize>,
    pub vertices: [usize; 3],
    pub links: [u32; 3],
}

/// A mesh whose unlinked edges are linked to matching triangles.
#[derive(Clone, Debug, Default)]
pub struct EdgeLinkMesh {
    pub triangles: Vec<LinkTriangle>,
    pub head: Option<usize>,
    pub repair_flag: bool,
}

impl EdgeLinkMesh {
    fn edge_start(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[edge.index]
    }

    fn edge_end(&self, edge: MeshEdge) -> usize {
        self.edge_start(edge.next())
    }

    /// Links one edge to the matching triangle: an already-linked edge
    /// succeeds at once. Otherwise the edge's start and end vertices
    /// are taken and the face list is scanned for an edge whose end is
    /// this edge's start and whose start is this edge's end (skipping
    /// linked edges when `skip_linked` is set); on a match both link
    /// slots are set to the packed opposite edge and the result is
    /// true. When nothing matches, the diagnostic callback runs if
    /// `report` is set, and the result is false.
    pub fn link_edge(
        &mut self,
        edge: MeshEdge,
        skip_linked: bool,
        report: bool,
        report_unmatched: &mut dyn FnMut(),
    ) -> bool {
        let triangle = edge.triangle.unwrap();
        if (self.triangles[triangle].links[edge.index] & !3) != 0 {
            return true;
        }
        let start = self.edge_start(edge);
        let end = self.edge_end(edge);
        let mut node = self.head;
        while let Some(current) = node {
            for index in 0..3 {
                if skip_linked && (self.triangles[current].links[index] & !3) != 0 {
                    continue;
                }
                let candidate = MeshEdge::new(current, index);
                if self.edge_end(candidate) != start {
                    continue;
                }
                if self.edge_start(candidate) != end {
                    continue;
                }
                self.triangles[current].links[index] = edge.packed();
                if let Some(own) = edge.triangle {
                    self.triangles[own].links[edge.index] = candidate.packed();
                }
                return true;
            }
            node = self.triangles[current].next;
        }
        if report {
            report_unmatched();
        }
        false
    }

    /// Repairs unlinked edges: every naked edge of the face list is
    /// collected (in face order, edges in index order); each collected
    /// edge is matched against the following ones — an edge matches
    /// when the other edge is the null edge or runs between the same
    /// vertices reversed — and a match binds both link slots, removes
    /// the later entry (swap-with-last), counts one fix, and restarts
    /// the scan at the same position. When the initial count was
    /// nonzero the report callback receives it and twice the fix
    /// count. The repair flag is cleared at the end.
    pub fn repair_unlinked_edges(&mut self, report: &mut dyn FnMut(i32, i32)) {
        let mut collected: Vec<MeshEdge> = Vec::new();
        let mut face = self.head;
        while let Some(current) = face {
            for index in 0..3 {
                if (self.triangles[current].links[index] & !3) == 0 {
                    collected.push(MeshEdge::new(current, index));
                }
            }
            face = self.triangles[current].next;
        }
        let original_count = collected.len() as i32;
        let mut fixed = 0i32;
        let mut i = 0usize;
        while i < collected.len() {
            let mut j = i + 1;
            if j >= collected.len() {
                i += 1;
                continue;
            }
            let mut matched = false;
            while j < collected.len() {
                let first = collected[i];
                let second = collected[j];
                let matches = match second.triangle {
                    None => true,
                    Some(_) => {
                        self.edge_start(first) == self.edge_end(second)
                            && self.edge_end(first) == self.edge_start(second)
                    }
                };
                if !matches {
                    j += 1;
                    continue;
                }
                let first_triangle = first.triangle.unwrap();
                self.triangles[first_triangle].links[first.index] = second.packed();
                if let Some(second_triangle) = second.triangle {
                    self.triangles[second_triangle].links[second.index] = first.packed();
                }
                remove_at_swap(&mut collected, j);
                fixed += 1;
                matched = true;
                break;
            }
            if !matched {
                i += 1;
            }
        }
        if original_count != 0 {
            report(original_count, fixed * 2);
        }
        self.repair_flag = false;
    }
}

// ---------------------------------------------------------------------------
// Pair-result hash lookup and the flagged-entry link check.
// ---------------------------------------------------------------------------

/// One searchable item: the two hash words the lookup mixes.
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchItem {
    pub hash_x: u32,
    pub hash_y: u32,
}

/// One hash-bucket entry: the item pair it was stored for and its
/// result.
#[derive(Clone, Copy, Debug, Default)]
pub struct PairEntry {
    pub left: usize,
    pub right: usize,
    pub result: i32,
}

/// The pair-result hash table: its buckets in order.
#[derive(Clone, Debug, Default)]
pub struct PairResultTable {
    pub buckets: Vec<Vec<PairEntry>>,
}

/// A search path: the item ids visited and the current depth.
#[derive(Clone, Debug, Default)]
pub struct SearchPath {
    pub nodes: Vec<usize>,
    pub depth: i32,
}

/// Looks up the stored result for the pair of items the path selects:
/// without a path or a table the result is 0. The left item is the
/// node at depth + 2 and the right item the node at ((9 >> 2*depth) & 3)
/// + 2; the left hash is hash_y * 0x3442a5 plus hash_x * 0x21528000 and
/// the right hash is hash_y * 0x1958e9 minus hash_x * 0x538b8000 (all
/// wrapping); the bucket is (left ^ right) modulo the bucket count,
/// and the first entry stored for exactly that pair yields its result.
/// No match yields 0.
pub fn lookup_pair_result(
    table: Option<&PairResultTable>,
    items: &[SearchItem],
    path: Option<&SearchPath>,
) -> i32 {
    let (path, table) = match (path, table) {
        (Some(path), Some(table)) => (path, table),
        _ => return 0,
    };
    let depth = path.depth;
    let left = path.nodes[(depth + 2) as usize];
    let right = path.nodes[(((9u32).wrapping_shr((depth * 2) as u32) & 3) + 2) as usize];
    let mut left_hash = items[left].hash_y.wrapping_mul(0x3442a5);
    left_hash = left_hash.wrapping_add(items[left].hash_x.wrapping_mul(0x21528000));
    let mut right_hash = items[right].hash_y.wrapping_mul(0x1958e9);
    right_hash = right_hash.wrapping_sub(items[right].hash_x.wrapping_mul(0x538b8000));
    let bucket = &table.buckets[((left_hash ^ right_hash) % table.buckets.len() as u32) as usize];
    let count = bucket.len() as i32;
    let mut i = 0i32;
    if count > 0 {
        loop {
            let entry = &bucket[i as usize];
            if entry.left == left && entry.right == right {
                if i == -1 {
                    return 0;
                }
                return bucket[i as usize].result;
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    0
}

/// A reference handed to the link-check visit callback: the entry it
/// belongs to (as its id) and an extra word — the edge index for an
/// entry's own reference, the link's tag for a linked reference.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkReference {
    pub value: usize,
    pub extra: u32,
}

/// One entry of the link-check list: list membership, three packed
/// link words, and a flags word.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkCheckEntry {
    pub next: Option<usize>,
    pub links: [u32; 3],
    pub flags: u32,
}

/// The list whose flagged entries' links are checked.
#[derive(Clone, Debug, Default)]
pub struct LinkCheckList {
    pub entries: Vec<LinkCheckEntry>,
    pub head: Option<usize>,
}

impl LinkCheckList {
    /// Checks the links of every entry carrying flag 0x10: for each of
    /// its three edges the entry's own reference (its id, the edge
    /// index) is visited; for a linked edge the linked reference (the
    /// linked entry's id, the link's tag) is visited only when the own
    /// visit failed, and its success counts as bad while the own
    /// visit's success counts as good; for a naked edge a failed own
    /// visit counts as bad directly. Returns whether good exceeds bad.
    pub fn check_links(&self, visit: &mut dyn FnMut(&LinkReference) -> bool) -> bool {
        let mut good = 0i32;
        let mut bad = 0i32;
        let mut entry = self.head;
        while let Some(current) = entry {
            let record = &self.entries[current];
            if record.flags & 0x10 != 0 {
                for index in 0..3 {
                    let own = LinkReference {
                        value: current,
                        extra: index as u32,
                    };
                    let link = record.links[index];
                    if (link & !3) != 0 {
                        let linked = LinkReference {
                            value: MeshEdge::from_packed(link).triangle.unwrap(),
                            extra: link & 3,
                        };
                        if visit(&own) {
                            good += 1;
                        } else if visit(&linked) {
                            bad += 1;
                        }
                    } else if visit(&own) {
                        good += 1;
                    } else {
                        bad += 1;
                    }
                }
            }
            entry = record.next;
        }
        good > bad
    }
}

// ---------------------------------------------------------------------------
// Triangulator block pools: block builders (typed and raw-byte), the
// vertex/triangle append operations that consume them, pool item
// release, and a returning append.
// ---------------------------------------------------------------------------

/// One vertex-pool element: list links, the two data words copied on
/// append, and a flags word.
#[derive(Clone, Copy, Debug, Default)]
pub struct PoolVertex {
    pub next: Option<usize>,
    pub previous: Option<usize>,
    pub x: i32,
    pub y: i32,
    pub flags: u32,
}

/// One vertex-pool block: the arena index of its first element, its
/// free-list head, and its allocated count.
#[derive(Clone, Copy, Debug, Default)]
pub struct VertexBlock {
    pub first: usize,
    pub free: Option<usize>,
    pub used: i32,
}

/// The vertex pool: an arena of elements, its blocks, the element list
/// head, and the element count.
#[derive(Clone, Debug, Default)]
pub struct VertexPool {
    pub elements: Vec<PoolVertex>,
    pub blocks: Vec<VertexBlock>,
    pub head: Option<usize>,
    pub count: i32,
}

impl VertexPool {
    /// Builds a new block of 32 elements chained into a free list
    /// (each element's next is the following element, the last's is
    /// none; the free head is the first element and the allocated
    /// count is 0), appends it to the block list, swaps it with the
    /// first block when there are several, and returns its block
    /// index (the swap leaves a fresh block first, as the original's
    /// callers observe it through the block list head).
    pub fn add_vertex_block(&mut self) -> usize {
        let first = self.elements.len();
        for offset in 0..32 {
            self.elements.push(PoolVertex {
                next: if offset < 31 {
                    Some(first + offset + 1)
                } else {
                    None
                },
                ..Default::default()
            });
        }
        self.blocks.push(VertexBlock {
            first,
            free: Some(first),
            used: 0,
        });
        if self.blocks.len() > 1 {
            let last = self.blocks.len() - 1;
            self.blocks.swap(0, last);
        }
        0
    }

    /// Appends a vertex copied from `source`: when the pool is empty
    /// or its current block (the first block) has no free element, a
    /// new block is built (the block-builder row above); the block's
    /// free head is taken (its successor becomes the free head, the
    /// block's allocated count grows). The taken element receives the
    /// source's two data words; its flags word is merged in two steps
    /// — first its bit 0 is taken from the source while its own bits
    /// above bit 0 are kept, then its bits above bit 0 are taken from
    /// the source while the merged bit 0 is kept (so the final flags
    /// equal the source's); its previous link is cleared, it is
    /// linked at the list head (the old head's previous link points
    /// back), the count grows, and the new element's id is returned.
    pub fn append_vertex(&mut self, source: &PoolVertex) -> usize {
        let block_index = if self.blocks.is_empty() || self.blocks[0].free.is_none() {
            self.add_vertex_block()
        } else {
            0
        };
        let element = self.blocks[block_index].free.unwrap();
        let following = self.elements[element].next;
        self.blocks[block_index].free = following;
        self.blocks[block_index].used += 1;
        self.elements[element].x = source.x;
        self.elements[element].y = source.y;
        self.elements[element].flags =
            (self.elements[element].flags & !1) | (source.flags & 1);
        self.elements[element].flags =
            (source.flags & !1) | (self.elements[element].flags & 1);
        self.elements[element].previous = None;
        self.elements[element].next = self.head;
        if let Some(head) = self.head {
            self.elements[head].previous = Some(element);
        }
        self.count += 1;
        self.head = Some(element);
        element
    }
}

/// One triangle-pool element: list links plus the payload (three
/// vertex ids, three packed link words, and a flags word).
#[derive(Clone, Copy, Debug, Default)]
pub struct PoolTriangle {
    pub next: Option<usize>,
    pub previous: Option<usize>,
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub flags: u32,
}

/// One triangle-pool block: the arena index of its first element, its
/// free-list head, and its allocated count.
#[derive(Clone, Copy, Debug, Default)]
pub struct TriangleBlock {
    pub first: usize,
    pub free: Option<usize>,
    pub used: i32,
}

/// The triangle pool: an arena of elements, its blocks, the element
/// list head, and the element count.
#[derive(Clone, Debug, Default)]
pub struct TrianglePool {
    pub elements: Vec<PoolTriangle>,
    pub blocks: Vec<TriangleBlock>,
    pub head: Option<usize>,
    pub count: i32,
}

impl TrianglePool {
    /// Builds a new block of 32 elements chained into a free list,
    /// appends it to the block list, swaps it with the first block
    /// when there are several, and returns its block index — the same
    /// construction as the vertex block builder, on triangle elements.
    pub fn add_triangle_block(&mut self) -> usize {
        let first = self.elements.len();
        for offset in 0..32 {
            self.elements.push(PoolTriangle {
                next: if offset < 31 {
                    Some(first + offset + 1)
                } else {
                    None
                },
                ..Default::default()
            });
        }
        self.blocks.push(TriangleBlock {
            first,
            free: Some(first),
            used: 0,
        });
        if self.blocks.len() > 1 {
            let last = self.blocks.len() - 1;
            self.blocks.swap(0, last);
        }
        0
    }

    /// Appends a triangle copied from `source`: when the pool is
    /// empty or its first block has no free element, a new block is
    /// built (the block-builder row above); the block's free head is
    /// taken and its allocated count grows. The taken element receives
    /// the source's whole payload, its previous link is cleared, it is
    /// linked at the list head (the old head's previous link points
    /// back), the count grows, and the new element's id is returned.
    pub fn append_triangle(&mut self, source: &PoolTriangle) -> usize {
        let block_index = if self.blocks.is_empty() || self.blocks[0].free.is_none() {
            self.add_triangle_block()
        } else {
            0
        };
        let element = self.blocks[block_index].free.unwrap();
        let following = self.elements[element].next;
        self.blocks[block_index].free = following;
        self.blocks[block_index].used += 1;
        self.elements[element].vertices = source.vertices;
        self.elements[element].links = source.links;
        self.elements[element].flags = source.flags;
        self.elements[element].previous = None;
        self.elements[element].next = self.head;
        if let Some(head) = self.head {
            self.elements[head].previous = Some(element);
        }
        self.count += 1;
        self.head = Some(element);
        element
    }
}

/// A pool of raw byte blocks whose free slots are chained inside the
/// block bytes themselves: each slot's first word holds the previous
/// slot's byte offset (0 for the chain's tail, the original's null
/// pointer), the head word near the block end holds the first free
/// slot's offset, and the last word holds the allocated count.
#[derive(Clone, Debug, Default)]
pub struct RawBlockPool {
    pub blocks: Vec<Vec<u8>>,
}

fn raw_block_store_word(block: &mut [u8], offset: usize, value: u32) {
    block[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

impl RawBlockPool {
    fn add_raw_block(
        &mut self,
        size: usize,
        first_slot: usize,
        slot_step: usize,
        head_word: usize,
        count_word: usize,
    ) -> usize {
        let mut block = vec![0u8; size];
        let mut previous = 0u32;
        let mut current = first_slot as i32;
        let mut counter = 0x1fi32;
        loop {
            raw_block_store_word(&mut block, current as usize, previous);
            previous = current as u32;
            counter -= 1;
            current -= slot_step as i32;
            if counter < 0 {
                break;
            }
        }
        raw_block_store_word(&mut block, count_word, 0);
        raw_block_store_word(
            &mut block,
            head_word,
            (first_slot - 31 * slot_step) as u32,
        );
        self.blocks.push(block);
        if self.blocks.len() > 1 {
            let last = self.blocks.len() - 1;
            self.blocks.swap(0, last);
        }
        0
    }

    /// Builds a 0xa08-byte block: 32 free slots of stride 0x50 chained
    /// from offset 0x9b0 down to offset 0, the free head stored at
    /// 0xa00 and a zero allocated count at 0xa04; the block is
    /// appended to the block list and swapped with the first block
    /// when there are several. Returns the new block's index.
    pub fn add_large_raw_block(&mut self) -> usize {
        self.add_raw_block(0xa08, 0x9b0, 0x50, 0xa00, 0xa04)
    }

    /// Builds a 0x388-byte block: 32 free slots of stride 0x1c chained
    /// from offset 0x364 down to offset 0, the free head stored at
    /// 0x380 and a zero allocated count at 0x384; the block is
    /// appended to the block list and swapped with the first block
    /// when there are several. Returns the new block's index.
    pub fn add_small_raw_block(&mut self) -> usize {
        self.add_raw_block(0x388, 0x364, 0x1c, 0x380, 0x384)
    }
}

/// One block of the item-release pool: the first item id it owns (it
/// owns 32 consecutive ids) and its allocated count.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReleaseBlock {
    pub first_item: usize,
    pub allocated_count: i32,
}

/// The pool items are released back to.
#[derive(Clone, Debug, Default)]
pub struct ItemReleasePool {
    pub blocks: Vec<ReleaseBlock>,
}

impl ItemReleasePool {
    /// Releases one item: a missing item does nothing. The block whose
    /// 32-id range holds the item has its allocated count decremented;
    /// when it reaches zero the block is removed (swap-with-last
    /// removal, the block array's own removal operation; releasing the
    /// block's storage is allocator substrate). When no block holds
    /// the item, the diagnostic callback runs.
    pub fn release_item(&mut self, item: Option<usize>, report: &mut dyn FnMut()) {
        let item = match item {
            Some(item) => item,
            None => return,
        };
        for index in 0..self.blocks.len() {
            let block = self.blocks[index];
            if item >= block.first_item && item <= block.first_item + 31 {
                self.blocks[index].allocated_count -= 1;
                if self.blocks[index].allocated_count == 0 {
                    remove_at_swap(&mut self.blocks, index);
                }
                return;
            }
        }
        report();
    }
}

/// A list of entry ids built by repeated appends.
#[derive(Clone, Debug, Default)]
pub struct EntryAccumulator {
    pub entries: Vec<usize>,
}

impl EntryAccumulator {
    /// Appends one entry id to the list (growing it is container
    /// substrate) and returns 1.0.
    pub fn append_entry(&mut self, entry: usize) -> f64 {
        self.entries.push(entry);
        1.0
    }
}

/// The stored state the closest-query result is constructed with: the
/// two global words copied into each new result.
#[derive(Clone, Copy, Debug, Default)]
pub struct ResultGlobals {
    pub initialized: bool,
    pub first: u32,
    pub second: u32,
}

/// A closest-query result: direction, hit normal, barycentric
/// coordinates, and point vectors, the hit fraction, the hit flag, a
/// counter, and the two global words.
#[derive(Clone, Copy, Debug)]
pub struct ClosestResultState {
    pub direction: Vec4,
    pub hit_normal: Vec4,
    pub barycentric: Vec4,
    pub point: Vec4,
    pub hit_fraction: f32,
    pub hit_flags: bool,
    pub counter: u32,
    pub global_first: u32,
    pub global_second: u32,
}

impl Default for ClosestResultState {
    fn default() -> Self {
        ClosestResultState {
            direction: ZERO_VECTOR,
            hit_normal: ZERO_VECTOR,
            barycentric: ZERO_VECTOR,
            point: ZERO_VECTOR,
            hit_fraction: 0.0,
            hit_flags: false,
            counter: 0,
            global_first: 0,
            global_second: 0,
        }
    }
}

/// Constructs a closest-query result: the direction, hit normal, and
/// barycentric vectors are the zero vector (the point vector is not
/// set by the construction; the port's default zero stands for its
/// uninitialised original), the hit fraction is 3.402820018375656e+38,
/// the hit flag is cleared, and the counter is zero. The global pair
/// is initialised to zero on first use (guarded by its flag word),
/// then copied into the result.
pub fn new_closest_result(globals: &mut ResultGlobals) -> ClosestResultState {
    let mut result = ClosestResultState::default();
    result.hit_fraction = 3.402820018375656e38;
    if !globals.initialized {
        globals.initialized = true;
        globals.first = 0;
        globals.second = 0;
    }
    result.global_first = globals.first;
    result.global_second = globals.second;
    result
}

// ---------------------------------------------------------------------------
// Scene bone-vector selection and AABB construction.
// ---------------------------------------------------------------------------

/// One scene bone: its position vector and the two field vectors the
/// bone-vector routines combine.
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneBone {
    pub position: Vec4,
    pub field20: Vec4,
    pub field30: Vec4,
}

/// Selects the bone vector most aligned with `direction`: the first
/// bone's position (loaded through the `copy_bone` callback, the bone
/// copy routine) is stored with its w bits set to 0x3f000000 and
/// becomes the output and the best score's vector; the score is the
/// component product sum with `direction`, summed z plus (y plus x).
/// Then for i from 1 to 5 the bone at index i >> 1 is copied; on odd i
/// the broadcast of its field30 y component times its field20 vector
/// is added in; its w bits become i | 0x3f000000; when its dot with
/// `direction` (same summation order) exceeds the best score, it
/// becomes the output and the score.
pub fn select_best_bone_vector(
    bones: &[SceneBone; 3],
    direction: &Vec4,
    copy_bone: &dyn Fn(&SceneBone) -> Vec4,
    out: &mut Vec4,
) {
    let mut local = copy_bone(&bones[0]);
    local[3] = f32::from_bits(0x3f000000);
    *out = local;
    out[3] = f32::from_bits(0x3f000000);
    let product = [
        direction[0] * out[0],
        direction[1] * out[1],
        direction[2] * out[2],
        direction[3] * out[3],
    ];
    let mut best = product[2] + (product[1] + product[0]);
    for i in 1..6i32 {
        let bone = &bones[(i >> 1) as usize];
        local = copy_bone(bone);
        if i & 1 != 0 {
            let spread = bone.field30[1];
            for component in 0..4 {
                local[component] = spread * bone.field20[component] + local[component];
            }
        }
        let iteration_bits = (i as u32) | 0x3f000000;
        local[3] = f32::from_bits(iteration_bits);
        let score = local[2] * direction[2] + (local[1] * direction[1] + local[0] * direction[0]);
        if score > best {
            *out = local;
            out[3] = f32::from_bits(iteration_bits);
            best = score;
        }
    }
}

/// Builds the six scene vectors and hands them to the AABB callback
/// together with `buffer_address`, which is also the return value:
/// for each of the three bones, one vector is its position with w
/// bits 0x3f000000 plus twice its index, and the next is that position
/// plus the broadcast of its field30 y component times its field20
/// vector, with w bits one higher.
pub fn build_scene_vectors_aabb(
    bones: &[SceneBone; 3],
    buffer_address: usize,
    compute_aabb: impl Fn(&[Vec4; 6], usize),
) -> usize {
    let mut vectors = [[0.0f32; 4]; 6];
    for (pair, bone) in bones.iter().enumerate() {
        let base = pair * 2;
        vectors[base] = bone.position;
        vectors[base][3] = f32::from_bits(0x3f000000 + base as u32);
        vectors[base + 1] = bone.position;
        let spread = bone.field30[1];
        for component in 0..4 {
            vectors[base + 1][component] =
                spread * bone.field20[component] + vectors[base + 1][component];
        }
        vectors[base + 1][3] = f32::from_bits(0x3f000000 + (base + 1) as u32);
    }
    compute_aabb(&vectors, buffer_address);
    buffer_address
}

// ---------------------------------------------------------------------------
// Grid point location in a triangulation.
// ---------------------------------------------------------------------------

/// One triangle of the located triangulation: list membership and
/// three packed link words.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocateTriangle {
    pub next: Option<usize>,
    pub links: [u32; 3],
}

/// The result of locating a point: a kind word (0 in face, 1 on edge,
/// 2 at vertex, 3 degenerate, 4 cycle) and the edge found.
#[derive(Clone, Copy, Debug, Default)]
pub struct LocateResult {
    pub kind: i32,
    pub edge: MeshEdge,
}

/// A triangulation with a 16-wide lookup grid over its triangles.
#[derive(Clone, Debug)]
pub struct LocateMesh {
    pub triangles: Vec<LocateTriangle>,
    pub head: Option<usize>,
    pub grid: [Option<usize>; 256],
    pub max_iterations: i32,
}

impl Default for LocateMesh {
    fn default() -> Self {
        LocateMesh {
            triangles: Vec::new(),
            head: None,
            grid: [None; 256],
            max_iterations: 0,
        }
    }
}

impl LocateMesh {
    fn locate_link(&self, edge: MeshEdge) -> MeshEdge {
        MeshEdge::from_packed(self.triangles[edge.triangle.unwrap()].links[edge.index])
    }

    /// Locates the point (x, y): the start edge is the grid triangle
    /// at (y >> 11) * 16 + (x >> 11), or the head triangle when the
    /// cell is empty, at index 0. For each root triangle in the list:
    /// the edge is walked across links while the orientation callback
    /// reports it negative; then, up to the maximum iteration count,
    /// the next and previous edges' orientations decide — when the
    /// better of the two is not negative, the zero-pattern of the
    /// three orientations selects the result (in-face on the current
    /// edge, on the better/next/previous edge, at a vertex on the
    /// next/previous/current edge, or the degenerate result with the
    /// null edge); otherwise the walk crosses the better edge's link
    /// with the negated orientation. The next root restarts from the
    /// previous root's triangle at index 0. When every root is
    /// exhausted the cycle diagnostic callback runs and the result is
    /// kind 4 with the null edge.
    pub fn locate_point(
        &self,
        x: i32,
        y: i32,
        orientation: &dyn Fn(MeshEdge, i32, i32) -> i32,
        report_cycle: &mut dyn FnMut(),
    ) -> LocateResult {
        let start = self.grid[((y >> 11) * 16 + (x >> 11)) as usize].or(self.head);
        let mut edge = MeshEdge {
            triangle: start,
            index: 0,
        };
        let mut root = self.head;
        while let Some(root_triangle) = root {
            let iterations = self.max_iterations;
            let mut current = orientation(edge, x, y);
            while current < 0 {
                edge = self.locate_link(edge).next();
                current = orientation(edge, x, y);
            }
            let mut remaining = iterations;
            while remaining > 0 {
                let edges = [edge.next(), edge.prev()];
                let orients = [
                    orientation(edges[0], x, y),
                    orientation(edges[1], x, y),
                ];
                let best = if orients[0] >= orients[1] { 1 } else { 0 };
                let best_orient = orients[best];
                if best_orient >= 0 {
                    let code = (if current == 0 { 1 } else { 0 })
                        + (if orients[0] == 0 { 2 } else { 0 })
                        + (if orients[1] == 0 { 4 } else { 0 });
                    return match code {
                        0 => LocateResult { kind: 0, edge },
                        1 => LocateResult { kind: 1, edge },
                        2 => LocateResult {
                            kind: 1,
                            edge: edges[0],
                        },
                        4 => LocateResult {
                            kind: 1,
                            edge: edges[1],
                        },
                        3 => LocateResult {
                            kind: 2,
                            edge: edges[0],
                        },
                        6 => LocateResult {
                            kind: 2,
                            edge: edges[1],
                        },
                        5 => LocateResult { kind: 2, edge },
                        _ => LocateResult {
                            kind: 3,
                            edge: MeshEdge::null(),
                        },
                    };
                }
                current = -best_orient;
                edge = self.locate_link(edges[best]);
                remaining -= 1;
            }
            edge = MeshEdge {
                triangle: Some(root_triangle),
                index: 0,
            };
            root = self.triangles[root_triangle].next;
        }
        report_cycle();
        LocateResult {
            kind: 4,
            edge: MeshEdge::null(),
        }
    }
}

// ---------------------------------------------------------------------------
// Constraint-item processing along linked edges, edge-filter removal,
// and the two-item edge process that combines lookup and removal.
// ---------------------------------------------------------------------------

/// One triangle carrying only packed link words, for the item
/// processing walks.
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkedItemTriangle {
    pub links: [u32; 3],
}

/// One processable item: an enabled byte and its data word.
#[derive(Clone, Copy, Debug, Default)]
pub struct ProcessItem {
    pub enabled: bool,
    pub data: i32,
}

/// Processes at most two items along a linked edge chain: for each of
/// the two items, an enabled item is applied (through the `apply_item`
/// callback, the item-application row of the constraint table) with
/// the current edge and its data; then the current edge's link is
/// read, and when it is the null edge the walk returns, otherwise the
/// walk continues at the linked edge.
pub fn process_items_along_edge(
    triangles: &[LinkedItemTriangle],
    mut edge: MeshEdge,
    items: &[ProcessItem; 2],
    apply_item: &mut dyn FnMut(MeshEdge, i32),
) {
    for item in items.iter() {
        if item.enabled {
            apply_item(edge, item.data);
        }
        let next = triangles[edge.triangle.unwrap()].links[edge.index];
        if (next & !3) == 0 {
            return;
        }
        edge = MeshEdge::from_packed(next);
    }
}

/// One entry of the edge-filter map: the vertex pair it is keyed by
/// and its filter value.
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgeFilterEntry {
    pub first: usize,
    pub second: usize,
    pub filter_value: u32,
}

/// The edge-filter map: entries in storage order (lookup and removal
/// by exact vertex pair; the count is the entry count).
#[derive(Clone, Debug, Default)]
pub struct EdgeFilterMap {
    pub entries: Vec<EdgeFilterEntry>,
}

impl EdgeFilterMap {
    fn get(&self, first: usize, second: usize) -> Option<EdgeFilterEntry> {
        self.entries
            .iter()
            .find(|entry| entry.first == first && entry.second == second)
            .copied()
    }

    fn remove(&mut self, first: usize, second: usize) {
        if let Some(position) = self
            .entries
            .iter()
            .position(|entry| entry.first == first && entry.second == second)
        {
            self.entries.remove(position);
        }
    }
}

/// Removes one edge from the filter map: without a map nothing
/// happens. The edge's start and end vertex ids are taken; when the
/// map holds an entry for that pair, its filter value is passed to
/// the `insert_filter` callback (the filter-set insertion) and the
/// entry is removed. When the map is then empty, the `cleanup`
/// callback runs (the owner's empty-map cleanup).
pub fn remove_edge_filter_entry(
    triangles: &[WalkTriangle],
    edge: MeshEdge,
    map: &mut Option<EdgeFilterMap>,
    insert_filter: &mut dyn FnMut(u32),
    cleanup: &mut dyn FnMut(),
) {
    if let Some(map) = map {
        let triangle = &triangles[edge.triangle.unwrap()];
        let first = triangle.vertices[edge.index];
        let second = triangle.vertices[(9 >> (2 * edge.index)) & 3];
        if let Some(entry) = map.get(first, second) {
            insert_filter(entry.filter_value);
            map.remove(first, second);
        }
        if map.entries.is_empty() {
            cleanup();
        }
    }
}

/// Processes the two items of an edge and its linked edge: both
/// items' enabled bytes are cleared first. For each of the two steps
/// the pair-result lookup callback is run on the current edge; a
/// nonzero value is assigned into the item (through the `assign`
/// callback), the item is enabled, and the filter-removal callback
/// runs on the edge. The step's result words are recorded — the
/// current triangle and its link word — and when the link is the null
/// edge the walk breaks; otherwise it continues at the linked edge
/// and the result's low word becomes the linked triangle. Returns the
/// packed pair: the last recorded triangle in the high word and the
/// last recorded word in the low word.
pub fn process_edge_pair_items(
    triangles: &[LinkedItemTriangle],
    mut edge: MeshEdge,
    items: &mut [ProcessItem; 2],
    lookup: &mut dyn FnMut(MeshEdge) -> u32,
    assign: &mut dyn FnMut(&mut ProcessItem, u32),
    remove_filter: &mut dyn FnMut(MeshEdge),
) -> u64 {
    items[0].enabled = false;
    items[1].enabled = false;
    let mut result_last = 0u32;
    let mut result_previous = 0u32;
    for item in items.iter_mut() {
        let value = lookup(edge);
        if value != 0 {
            assign(item, value);
            item.enabled = true;
            remove_filter(edge);
        }
        let node = edge.triangle.unwrap();
        let packed = triangles[node].links[edge.index];
        result_previous = node as u32;
        result_last = packed;
        if (packed & !3) == 0 {
            break;
        }
        edge = MeshEdge::from_packed(packed);
        result_last = edge.triangle.unwrap() as u32;
    }
    ((result_previous as u64) << 32) | (result_last as u64)
}

// ---------------------------------------------------------------------------
// Averaged closest distance over repeated closest queries.
// ---------------------------------------------------------------------------

/// Averages a closest-query measure over `count` points: a temporary
/// list collects, for each step, the point moved by the broadcast of
/// (scale minus the signed root) halved — the signed root is the
/// square root of the query callback's return (the owner's closest
/// query, the implemented closest-result row on another owner type),
/// negated when the query's flag is set — times the query's output
/// vector, added to the point. The point then becomes the sum of the
/// collected vectors scaled by the reciprocal of the count, a final
/// query's signed root is computed the same way, and that value is
/// returned.
pub fn averaged_closest_distance(
    scale: f32,
    point: &mut Vec4,
    count: i32,
    query: &mut dyn FnMut(&Vec4, &mut Vec4, &mut bool) -> f32,
) -> f32 {
    let mut flag = false;
    let mut temporary: Vec4 = ZERO_VECTOR;
    let mut collected: Vec<Vec4> = Vec::new();
    for _ in 0..count {
        let root = (query(point, &mut temporary, &mut flag) as f64).sqrt() as f32;
        let mut signed = root;
        if flag {
            signed = -signed;
        }
        let factor = ((scale - signed) as f64 * 0.5) as f32;
        let moved = [
            factor * temporary[0] + point[0],
            factor * temporary[1] + point[1],
            factor * temporary[2] + point[2],
            factor * temporary[3] + point[3],
        ];
        *point = moved;
        collected.push(moved);
    }
    *point = ZERO_VECTOR;
    for item in collected.iter() {
        for component in 0..4 {
            point[component] = item[component] + point[component];
        }
    }
    let reciprocal = 1.0f32 / collected.len() as f32;
    for component in 0..4 {
        point[component] *= reciprocal;
    }
    let root = (query(point, &mut temporary, &mut flag) as f64).sqrt() as f32;
    let mut signed = root;
    if flag {
        signed = -signed;
    }
    signed
}

// ---------------------------------------------------------------------------
// Boundary-loop extraction and merging, the conforming flip pass, and
// the AABB-tree build over a triangle list.
// ---------------------------------------------------------------------------

/// One face of the loop-extraction mesh: list membership, three
/// vertex ids, three packed link words, and a material index.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoopFace {
    pub next: Option<usize>,
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub material: i32,
}


/// Swap-with-last removal for the loop list (the loop array's own
/// removal operation, as in the repair row above).
fn remove_loop_at_swap(loops: &mut Vec<Vec<MeshEdge>>, index: usize) {
    let last = loops.len() - 1;
    if last != index {
        loops.swap(index, last);
    }
    loops.pop();
}

/// Extracts boundary loops: every naked edge of every face whose
/// material matches `material` (or of every face when it is -1)
/// starts its own one-edge loop. The loops are then merged in
/// repeated passes until a pass merges nothing: a pair of loops whose
/// ends are not closed is joined when the second starts where the
/// first ends (its edges are appended to the first and it is removed,
/// swap-with-last) or when the first starts where the second ends
/// (the first's edges are appended to the second, the two loop slots
/// are swapped, and the slot then holding the first is removed). The
/// loop with the greatest extent (the `loop_extent` callback, the
/// implemented edge-extent row on the loop's edges) is swapped to the
/// front, all loops are appended to `out_loops`, and the loop count
/// is returned. No loops returns 0.
#[allow(clippy::too_many_arguments)]
pub fn extract_boundary_loops(
    faces: &[LoopFace],
    head: Option<usize>,
    material: i32,
    loop_extent: &dyn Fn(&[MeshEdge], &[LoopFace]) -> f32,
    out_loops: &mut Vec<Vec<MeshEdge>>,
) -> i32 {
    let mut loops: Vec<Vec<MeshEdge>> = Vec::new();
    let mut face = head;
    while let Some(current) = face {
        let record = &faces[current];
        if material == -1 || record.material == material {
            for index in 0..3 {
                if (record.links[index] & !3) == 0 {
                    loops.push(vec![MeshEdge::new(current, index)]);
                }
            }
        }
        face = record.next;
    }
    if loops.is_empty() {
        return 0;
    }
    let loop_start = |loops: &[Vec<MeshEdge>], which: usize| -> usize {
        let edge = loops[which][0];
        faces[edge.triangle.unwrap()].vertices[edge.index]
    };
    let loop_end = |loops: &[Vec<MeshEdge>], which: usize| -> usize {
        let edge = *loops[which].last().unwrap();
        faces[edge.triangle.unwrap()].vertices[(9 >> (2 * edge.index)) & 3]
    };
    loop {
        let mut merged_any = false;
        let mut i = 0i32;
        while (i as usize) < loops.len() {
            let mut k = i + 1;
            while (k as usize) < loops.len() {
                let ends_a = (loop_start(&loops, i as usize), loop_end(&loops, i as usize));
                if ends_a.0 == ends_a.1 {
                    k += 1;
                    continue;
                }
                let ends_b = (loop_start(&loops, k as usize), loop_end(&loops, k as usize));
                if ends_b.0 == ends_b.1 {
                    k += 1;
                    continue;
                }
                if ends_b.0 == ends_a.1 {
                    let taken = loops[k as usize].clone();
                    loops[i as usize].extend(taken);
                    remove_loop_at_swap(&mut loops, k as usize);
                    merged_any = true;
                    // The original decrements k and the loop increment
                    // restores it: the same slot is examined again.
                    continue;
                } else if ends_a.0 == ends_b.1 {
                    let taken = loops[i as usize].clone();
                    loops[k as usize].extend(taken);
                    loops.swap(i as usize, k as usize);
                    remove_loop_at_swap(&mut loops, k as usize);
                    merged_any = true;
                    // The original sets k to one before the removed
                    // slot and the loop increment restores it: the
                    // same slot is examined again.
                    continue;
                }
                k += 1;
            }
            i += 1;
        }
        if !merged_any {
            break;
        }
    }
    let mut best_index = 0usize;
    let mut best = loop_extent(&loops[0], faces);
    for index in 1..loops.len() {
        let area = loop_extent(&loops[index], faces);
        if area > best {
            best = area;
            best_index = index;
        }
    }
    if best_index != 0 {
        loops.swap(0, best_index);
    }
    let count = loops.len() as i32;
    out_loops.extend(loops);
    count
}

/// Repeatedly flips non-conforming edges until a full pass flips
/// nothing: each pass walks the face list and, for every edge that
/// does not conform (the `conforms` callback) and is flippable (the
/// `flippable` callback), flips it (the `flip` callback) and marks
/// the pass changed.
pub fn conform_all_edges(
    head: Option<usize>,
    faces: &[LocateTriangle],
    conforms: &dyn Fn(MeshEdge) -> bool,
    flippable: &dyn Fn(MeshEdge) -> bool,
    flip: &mut dyn FnMut(MeshEdge) -> MeshEdge,
) {
    loop {
        let mut changed = false;
        let mut face = head;
        while let Some(current) = face {
            for index in 0..3 {
                let mut edge = MeshEdge::new(current, index);
                if !conforms(edge) && flippable(edge) {
                    edge = flip(edge);
                    let _ = edge;
                    changed = true;
                }
            }
            face = faces[current].next;
        }
        if !changed {
            break;
        }
    }
}

/// One triangle of the tree build: list membership, its three vertex
/// positions, its checked vector, and its tree index.
#[derive(Clone, Copy, Debug, Default)]
pub struct TreeTriangle {
    pub next: Option<usize>,
    pub vertices: [Vec4; 3],
    pub checked: Vec4,
    pub tree_index: i32,
}

/// The mesh an AABB tree is built over.
#[derive(Clone, Debug, Default)]
pub struct TreeMesh {
    pub triangles: Vec<TreeTriangle>,
    pub head: Option<usize>,
}

impl TreeMesh {
    /// Builds the AABB tree over the triangle list: the sub-object
    /// reset callback runs first (the tree owner's own reset). Each
    /// triangle whose checked vector passes the vector-is-ok callback
    /// at tolerance 0.0001 gets a box from the box callback, expanded
    /// on both sides by the box diagonal's length — square root of the
    /// (low minus high) squared length, summed z plus (y plus x) —
    /// halved and scaled by 0.01 (both in double precision before the
    /// float store); it takes the next sequential tree index and is
    /// collected with its box. Failing triangles take index
    /// 0x7fffffff. The tree-build callback then receives the boxes and
    /// collected triangle ids and returns the index mapping, which is
    /// written back into every collected triangle.
    pub fn build_aabb_tree(
        &mut self,
        reset_subobject: &mut dyn FnMut(),
        vector_is_ok: &dyn Fn(&Vec4, f32) -> bool,
        compute_box: &dyn Fn(&[Vec4; 3]) -> (Vec4, Vec4),
        build_tree: &mut dyn FnMut(&[(Vec4, Vec4)], &[usize]) -> Vec<i32>,
    ) {
        reset_subobject();
        let mut boxes: Vec<(Vec4, Vec4)> = Vec::new();
        let mut nodes: Vec<usize> = Vec::new();
        let mut index = 0i32;
        let mut triangle = self.head;
        while let Some(current) = triangle {
            let record = self.triangles[current];
            if vector_is_ok(&record.checked, 0.0001) {
                let (low, high) = compute_box(&record.vertices);
                let difference = sub4(&low, &high);
                let squared = [
                    difference[0] * difference[0],
                    difference[1] * difference[1],
                    difference[2] * difference[2],
                    difference[3] * difference[3],
                ];
                let sum = squared[2] + (squared[1] + squared[0]);
                let mut length = (sum.sqrt() as f64 * 0.5) as f32;
                length = (length as f64 * 0.009999999776482582) as f32;
                let expanded_low = [
                    low[0] - length,
                    low[1] - length,
                    low[2] - length,
                    low[3] - length,
                ];
                let expanded_high = [
                    high[0] + length,
                    high[1] + length,
                    high[2] + length,
                    high[3] + length,
                ];
                self.triangles[current].tree_index = index;
                index += 1;
                boxes.push((expanded_low, expanded_high));
                nodes.push(current);
            } else {
                self.triangles[current].tree_index = 0x7fffffff;
            }
            triangle = record.next;
        }
        let mapping = build_tree(&boxes, &nodes);
        let mut triangle = self.head;
        while let Some(current) = triangle {
            let stored = self.triangles[current].tree_index;
            if stored != 0x7fffffff {
                self.triangles[current].tree_index = mapping[stored as usize];
            }
            triangle = self.triangles[current].next;
        }
    }
}

// ---------------------------------------------------------------------------
// Offset point emission: sample points displaced along normals from a
// mesh's nodes and face edges, keeping those whose queried value lies
// within tolerance of the target.
// ---------------------------------------------------------------------------

/// Parameters of the offset point emission: the tolerance and the
/// offset are both scaled by `value` before use.
#[derive(Clone, Copy, Debug, Default)]
pub struct OffsetParams {
    pub tolerance: f32,
    pub value: f32,
    pub offset: f32,
    pub angle: f32,
    pub spacing: f32,
    pub filter: i32,
    pub determinant_check: bool,
    pub nodes_enabled: bool,
    pub faces_enabled: bool,
    pub midpoint_only: bool,
}

/// One node of the offset mesh: a position, a normal, and the next node
/// in the list.
#[derive(Clone, Copy, Debug, Default)]
pub struct OffsetNode {
    pub position: Vec4,
    pub normal: Vec4,
    pub next: Option<usize>,
}

/// One face of the offset mesh: three vertex ids, three packed edge
/// links, a normal, and the next face in the list.
#[derive(Clone, Copy, Debug, Default)]
pub struct OffsetFace {
    pub vertices: [usize; 3],
    pub edges: [u32; 3],
    pub normal: Vec4,
    pub next: Option<usize>,
}

/// A mesh of offset nodes and faces over shared vertex positions.
#[derive(Clone, Debug, Default)]
pub struct OffsetMesh {
    pub vertices: Vec<Vec4>,
    pub nodes: Vec<OffsetNode>,
    pub node_head: Option<usize>,
    pub faces: Vec<OffsetFace>,
    pub face_head: Option<usize>,
}

impl OffsetMesh {
    /// Emits offset sample points into `out`. The tolerance used is
    /// `params.tolerance * params.value` and the offset distance is
    /// `params.offset * params.value`. When nodes are enabled, each
    /// node's position displaced by the offset times its normal is
    /// queried (the closest-distance query seam, the implemented
    /// averaged-closest-distance row on another owner type) and emitted
    /// with the absolute query result in its w component when the
    /// result exceeds the tolerance. When faces are enabled, each face
    /// with a usable normal (the vector-is-ok seam at tolerance
    /// 0.0001) contributes, per edge: the edge is skipped when a
    /// componentwise comparison shows the edge's base vertex beyond
    /// its picked vertex ((9 >> 2i) & 3) and the edge is linked; a
    /// linked edge also requires the neighbour's normal to be usable,
    /// the neighbour-to-face normal dot (summed z + (y + x)) to not
    /// exceed the angle limit, and — when the determinant check is on —
    /// the determinant of the three edge vectors from the base vertex
    /// (the matrix-apply seam) to be at least 1.1920928955078125e-7.
    /// The (possibly summed) normal is normalised and sample points
    /// are interpolated between the base and picked vertices at
    /// fractions k / count for k = 0..=count, where count is
    /// (int)(distance / spacing + 0.5) + 3 capped at 64 (or only the
    /// midpoint fraction 0.5 when midpoint-only is set); a sample is
    /// emitted with the absolute query result in w when the result's
    /// distance from `params.value` is below the tolerance.
    pub fn emit_offset_points(
        &self,
        params: &OffsetParams,
        out: &mut Vec<Vec4>,
        query: &mut dyn FnMut(f32, &Vec4, i32) -> f32,
        vector_is_ok: &dyn Fn(&Vec4, f32) -> bool,
        determinant: &dyn Fn(&[Vec4; 3]) -> f32,
    ) {
        let tolerance = params.tolerance * params.value;
        let offset_scale = params.offset * params.value;
        if params.nodes_enabled {
            let mut current = self.node_head;
            while let Some(index) = current {
                let node = &self.nodes[index];
                let mut point = [
                    offset_scale * node.normal[0] + node.position[0],
                    offset_scale * node.normal[1] + node.position[1],
                    offset_scale * node.normal[2] + node.position[2],
                    offset_scale * node.normal[3] + node.position[3],
                ];
                let result = query(params.value, &point, params.filter);
                if result > tolerance {
                    point[3] = result.abs();
                    out.push(point);
                }
                current = node.next;
            }
        }
        if !params.faces_enabled {
            return;
        }
        let mut current = self.face_head;
        while let Some(face_index) = current {
            let face = &self.faces[face_index];
            let next_face = face.next;
            if vector_is_ok(&face.normal, 0.0001) {
                'edges: for i in 0..3 {
                    let pick_index = (9 >> (i << 1)) & 3;
                    let base_position = self.vertices[face.vertices[i]];
                    let pick_position = self.vertices[face.vertices[pick_index]];
                    let mut skip = false;
                    for d in 0..3 {
                        if base_position[d] < pick_position[d] {
                            break;
                        }
                        if base_position[d] > pick_position[d] {
                            if face.edges[i] & !3 != 0 {
                                skip = true;
                            }
                            break;
                        }
                    }
                    if skip {
                        continue 'edges;
                    }
                    let mut normal = face.normal;
                    if face.edges[i] & !3 != 0 {
                        let linked = MeshEdge::from_packed(face.edges[i]);
                        let other = &self.faces[linked.triangle.unwrap()];
                        if !vector_is_ok(&other.normal, 0.0001) {
                            continue 'edges;
                        }
                        let dot = other.normal[2] * face.normal[2]
                            + (other.normal[1] * face.normal[1]
                                + other.normal[0] * face.normal[0]);
                        if dot > params.angle {
                            continue 'edges;
                        }
                        normal = [
                            normal[0] + other.normal[0],
                            normal[1] + other.normal[1],
                            normal[2] + other.normal[2],
                            normal[3] + other.normal[3],
                        ];
                        if params.determinant_check {
                            let third_index = (0x12 >> (i << 1)) & 3;
                            let third_position = self.vertices[face.vertices[third_index]];
                            let prev_edge = linked.prev();
                            let across_position = self.vertices[self.faces
                                [prev_edge.triangle.unwrap()]
                            .vertices[prev_edge.index]];
                            let rows = [
                                sub4(&pick_position, &base_position),
                                sub4(&third_position, &base_position),
                                sub4(&across_position, &base_position),
                            ];
                            let det = determinant(&rows);
                            if det < 1.1920928955078125e-7f32 {
                                continue 'edges;
                            }
                        }
                    }
                    let squared = [
                        normal[0] * normal[0],
                        normal[1] * normal[1],
                        normal[2] * normal[2],
                        normal[3] * normal[3],
                    ];
                    let sum = squared[2] + (squared[1] + squared[0]);
                    if sum != 0.0 {
                        let length = (sum as f64).sqrt() as f32;
                        let inverse = 1.0f32 / length;
                        let unit = [
                            normal[0] * inverse,
                            normal[1] * inverse,
                            normal[2] * inverse,
                            normal[3] * inverse,
                        ];
                        let diff = sub4(&base_position, &pick_position);
                        let products = [
                            diff[0] * diff[0],
                            diff[1] * diff[1],
                            diff[2] * diff[2],
                            diff[3] * diff[3],
                        ];
                        let distance = (products[2] + (products[1] + products[0])).sqrt();
                        let mut count = (distance / params.spacing + 0.5) as i32 + 3;
                        if count > 64 {
                            count = 64;
                        }
                        let mut k = 0;
                        while k <= count {
                            let fraction: f32 = if params.midpoint_only {
                                0.5
                            } else {
                                (k as f64 / count as f64) as f32
                            };
                            let mut point = [
                                (1.0 - fraction) * base_position[0]
                                    + pick_position[0] * fraction
                                    + offset_scale * unit[0],
                                (1.0 - fraction) * base_position[1]
                                    + pick_position[1] * fraction
                                    + offset_scale * unit[1],
                                (1.0 - fraction) * base_position[2]
                                    + pick_position[2] * fraction
                                    + offset_scale * unit[2],
                                (1.0 - fraction) * base_position[3]
                                    + pick_position[3] * fraction
                                    + offset_scale * unit[3],
                            ];
                            let result = query(params.value, &point, params.filter);
                            let delta = result - params.value;
                            if delta.abs() < tolerance {
                                point[3] = result.abs();
                                out.push(point);
                            }
                            if params.midpoint_only {
                                break;
                            }
                            k += 1;
                        }
                    }
                }
            }
            current = next_face;
        }
    }
}

// ---------------------------------------------------------------------------
// Edge data table: a 0x407-bucket hash table keyed by an edge's two
// endpoint vertices, each entry owning a list of attached data words.
// ---------------------------------------------------------------------------

/// One attached data list: words appended without duplicates.
#[derive(Clone, Debug, Default)]
pub struct EdgeDataList {
    pub values: Vec<u32>,
}

/// One table entry: the edge's start and end vertex ids and the index
/// of its data list in the table's arena.
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgeDataEntry {
    pub start: usize,
    pub end: usize,
    pub data: usize,
}

/// The edge data hash table: bucket vectors, the total entry count,
/// and the arena of data lists (allocation absorbed as owned storage).
#[derive(Clone, Debug, Default)]
pub struct EdgeDataTable {
    pub buckets: Vec<Vec<EdgeDataEntry>>,
    pub item_count: i32,
    pub data_lists: Vec<EdgeDataList>,
}

/// Creates the edge data table: a fresh header (no buckets, count 0)
/// is grown to 0x407 buckets — the masked capacity 0 is doubled to 0,
/// still at or below 0x407, so the target becomes 0x407 — the slots
/// from the old count up to 0x407 are initialised empty (the release
/// loop over slots beyond the new count runs zero times, as the old
/// count is 0), the bucket count is set to 0x407, and every bucket's
/// element count is zeroed. Allocation and growth are absorbed into
/// the owned bucket vector.
pub fn create_edge_data_table() -> EdgeDataTable {
    let mut buckets: Vec<Vec<EdgeDataEntry>> = Vec::new();
    buckets.resize_with(0x407, Vec::new);
    EdgeDataTable {
        buckets,
        item_count: 0,
        data_lists: Vec::new(),
    }
}

/// The packed key of a vertex position: (x << 15) + y, wrapping.
fn edge_data_vertex_key(position: &WalkVertex) -> u32 {
    (position.x as u32)
        .wrapping_shl(15)
        .wrapping_add(position.y as u32)
}

/// The hash of an edge's two endpoint keys:
/// (keyA * 0x3442a5) ^ (keyB * 0x1958e9), wrapping.
fn edge_data_hash(start_key: u32, end_key: u32) -> u32 {
    start_key.wrapping_mul(0x3442a5) ^ end_key.wrapping_mul(0x1958e9)
}

// ---------------------------------------------------------------------------
// Edge filter map release: the cleanup counterpart of the edge-filter
// removal — destroys the owner's map object when one is present.
// ---------------------------------------------------------------------------

/// An owner of an edge filter map object, identified by an arena id.
#[derive(Clone, Copy, Debug, Default)]
pub struct EdgeFilterMapOwner {
    pub map_object: Option<usize>,
}

/// Releases the edge filter map object: when the owner holds a map
/// object, the object's deleting destructor runs first (the `destroy`
/// seam — allocator/lifetime substrate), then the holder interface's
/// release slot runs with the object and the size word 0x10 (the
/// `release` seam), and the owner's reference is cleared. Without a
/// map object nothing happens.
pub fn release_edge_filter_map(
    owner: &mut EdgeFilterMapOwner,
    destroy: &mut dyn FnMut(usize),
    release: &mut dyn FnMut(usize, i32),
) {
    if let Some(object) = owner.map_object {
        destroy(object);
        release(object, 0x10);
        owner.map_object = None;
    }
}

// ---------------------------------------------------------------------------
// Constraint insertion over a walked triangulation: edges carry a
// per-edge constraint flag on their canonical (master) side, flips
// preserve the flags of the two edges they cross, and a segment is
// inserted by locating its start, walking to its target, and flipping
// the edges it crosses.
// ---------------------------------------------------------------------------

/// One triangle of a constraint mesh: three vertex ids, three packed
/// link words, the three constraint flag bits, and the cache visited
/// flag.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub constraints: u8,
    pub visited: bool,
}

/// The result of a constraint insertion: a status word and the edge
/// it refers to.
#[derive(Clone, Copy, Debug, Default)]
pub struct ConstraintResult {
    pub status: i32,
    pub edge: MeshEdge,
}

/// A triangulation mesh with constraint flags, an edge work stack,
/// a 16-wide cache grid over its triangles, and the edge data table.
#[derive(Clone, Debug)]
pub struct ConstraintMesh {
    pub vertices: Vec<WalkVertex>,
    pub triangles: Vec<ConstraintTriangle>,
    pub work_edges: Vec<MeshEdge>,
    pub cells: [Option<usize>; 256],
    pub edge_data: Option<EdgeDataTable>,
}

impl Default for ConstraintMesh {
    fn default() -> Self {
        ConstraintMesh {
            vertices: Vec::new(),
            triangles: Vec::new(),
            work_edges: Vec::new(),
            cells: [None; 256],
            edge_data: None,
        }
    }
}

/// The orientation determinant of the point (cx, cy) against the
/// directed line from (ax, ay) to (bx, by): with the inputs shifted
/// by a, the negated cross product -(by * cx - bx * cy).
fn constraint_orient_raw(ax: i32, ay: i32, bx: i32, by: i32, cx: i32, cy: i32) -> i32 {
    let bx = bx.wrapping_sub(ax);
    let by = by.wrapping_sub(ay);
    let cx = cx.wrapping_sub(ax);
    let cy = cy.wrapping_sub(ay);
    by.wrapping_mul(cx).wrapping_sub(bx.wrapping_mul(cy)).wrapping_neg()
}

/// Whether the directed border segment from (ax, ay) to (bx, by) is
/// allowed: a vertical segment on the x = 0 border must not run
/// downward, on the x = 32767 border must not run upward; a
/// horizontal segment on the y = 0 border must not run leftward, on
/// the y = 32767 border must not run rightward.
fn constraint_allowed(ax: i32, ay: i32, bx: i32, by: i32) -> bool {
    if ax == bx {
        if ax == 0 && ay < by {
            return false;
        } else if ax == 32767 && ay > by {
            return false;
        }
    }
    if ay == by {
        if ay == 0 && ax > bx {
            return false;
        } else if ay == 32767 && ax < bx {
            return false;
        }
    }
    true
}

impl ConstraintMesh {
    fn vertex_id(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[edge.index]
    }

    fn end_id(&self, edge: MeshEdge) -> usize {
        self.vertex_id(edge.next())
    }

    fn apex_id(&self, edge: MeshEdge) -> usize {
        self.triangles[edge.triangle.unwrap()].vertices[(0x12 >> (edge.index << 1)) & 3]
    }

    fn link(&self, edge: MeshEdge) -> MeshEdge {
        MeshEdge::from_packed(self.triangles[edge.triangle.unwrap()].links[edge.index])
    }

    fn bind(&mut self, edge: MeshEdge, other: MeshEdge) {
        self.triangles[edge.triangle.unwrap()].links[edge.index] = other.packed();
        if let Some(triangle) = other.triangle {
            self.triangles[triangle].links[other.index] = edge.packed();
        }
    }

    fn is_naked(&self, edge: MeshEdge) -> bool {
        !self.link(edge).is_valid()
    }

    /// Lexicographic position comparison: x first, then y.
    fn compare_positions(&self, a: usize, b: usize) -> i32 {
        let first = self.vertices[a];
        let second = self.vertices[b];
        if first.x < second.x {
            return -1;
        }
        if first.x > second.x {
            return 1;
        }
        if first.y < second.y {
            return -1;
        }
        if first.y > second.y {
            return 1;
        }
        0
    }

    fn is_master(&self, edge: MeshEdge) -> bool {
        self.compare_positions(self.vertex_id(edge), self.end_id(edge)) <= 0
            || !self.link(edge).is_valid()
    }

    fn canonical(&self, edge: MeshEdge) -> MeshEdge {
        if self.is_master(edge) {
            edge
        } else {
            self.link(edge)
        }
    }

    fn is_constrained(&self, edge: MeshEdge) -> bool {
        let canonical = self.canonical(edge);
        self.triangles[canonical.triangle.unwrap()].constraints & (1 << canonical.index) != 0
    }

    fn set_constraint(&mut self, edge: MeshEdge) {
        let canonical = self.canonical(edge);
        self.triangles[canonical.triangle.unwrap()].constraints |= 1 << canonical.index;
    }

    fn clear_constraint(&mut self, edge: MeshEdge) {
        let canonical = self.canonical(edge);
        self.triangles[canonical.triangle.unwrap()].constraints &= !(1 << canonical.index);
    }

    fn take_constraint(&mut self, edge: MeshEdge) -> bool {
        let had = self.is_constrained(edge);
        if had {
            self.clear_constraint(edge);
        }
        had
    }

    fn orient_vertices(&self, a: usize, b: usize, c: usize) -> i32 {
        let first = self.vertices[a];
        let second = self.vertices[b];
        let third = self.vertices[c];
        constraint_orient_raw(first.x, first.y, second.x, second.y, third.x, third.y)
    }

    fn orient_point(&self, a: usize, b: usize, x: i32, y: i32) -> i32 {
        let first = self.vertices[a];
        let second = self.vertices[b];
        constraint_orient_raw(first.x, first.y, second.x, second.y, x, y)
    }

    fn orient_input(&self, a: usize, bx: i32, by: i32, cx: i32, cy: i32) -> i32 {
        let first = self.vertices[a];
        constraint_orient_raw(first.x, first.y, bx, by, cx, cy)
    }

    /// Whether the edge can be flipped: it must be linked, must not
    /// be constrained, and both orientation tests of its four
    /// surrounding vertices must be positive.
    fn can_flip(&self, edge: MeshEdge) -> bool {
        if !self.link(edge).is_valid() || self.is_constrained(edge) {
            return false;
        }
        let opposite = self.link(edge);
        let before = edge.prev();
        let across = opposite.prev();
        self.orient_vertices(
            self.vertex_id(before),
            self.vertex_id(edge),
            self.vertex_id(across),
        ) > 0
            && self.orient_vertices(
                self.vertex_id(across),
                self.vertex_id(opposite),
                self.vertex_id(before),
            ) > 0
    }

    /// The base flip: the edge's start vertex becomes the across
    /// edge's start, the linked edge's start becomes the previous
    /// edge's start, the linked edge is bound to the previous edge's
    /// link, this edge is bound to the across edge's link, and the
    /// previous edge is bound to the across edge; returns the edge's
    /// previous edge.
    fn flip_base(&mut self, edge: MeshEdge) -> MeshEdge {
        let other = self.link(edge);
        let back = edge.prev();
        let across = other.prev();
        let across_start = self.triangles[across.triangle.unwrap()].vertices[across.index];
        let back_start = self.triangles[back.triangle.unwrap()].vertices[back.index];
        self.triangles[edge.triangle.unwrap()].vertices[edge.index] = across_start;
        self.triangles[other.triangle.unwrap()].vertices[other.index] = back_start;
        let back_link = self.link(back);
        self.bind(other, back_link);
        let across_link = self.link(across);
        self.bind(edge, across_link);
        self.bind(back, across);
        edge.prev()
    }

    /// Flips the edge, carrying the constraint flags across: the
    /// previous edge's flag and the linked previous edge's flag are
    /// taken first; after the base flip, a taken first flag is set on
    /// the result's linked next edge and a taken second flag on the
    /// result's next edge.
    fn flip(&mut self, edge: MeshEdge) -> MeshEdge {
        let first = self.take_constraint(edge.prev());
        let second_edge = self.link(edge).prev();
        let second = self.take_constraint(second_edge);
        let result = self.flip_base(edge);
        if first {
            let target = self.link(result).next();
            self.set_constraint(target);
        }
        if second {
            let target = result.next();
            self.set_constraint(target);
        }
        result
    }

    fn find_edge_at_vertex(
        &self,
        edge: MeshEdge,
        vertex: usize,
        find: &dyn Fn(&ConstraintMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> MeshEdge {
        if self.vertex_id(edge) != vertex {
            let point = self.vertices[vertex];
            return find(self, edge, point.x, point.y);
        }
        edge
    }

    /// The edge walk of the implemented walk-to-vertex row, on this
    /// mesh's edge model.
    fn walk_edge_to_vertex(
        &self,
        edge: MeshEdge,
        vertex: usize,
        target: usize,
        find: &dyn Fn(&ConstraintMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> MeshEdge {
        let mut current = self.find_edge_at_vertex(edge, vertex, find);
        if self.end_id(current) == target {
            return current;
        }
        let start = self.vertices[self.vertex_id(current)];
        if start.x == 0 || start.x == 0x7fff || start.y == 0 || start.y == 0x7fff {
            while !self.is_naked(current) {
                current = self.link(current).next();
            }
        }
        while self.end_id(current) != target {
            current = self.link(current.prev());
        }
        current
    }

    /// Pushes the edge's next and previous edges and, when linked,
    /// the linked edge's next and previous edges onto the work stack,
    /// runs the flip-stack processing seam (the implemented
    /// flip-stack row, on another owner type), and walks the edge
    /// back to start at its original start vertex and end at its
    /// original end vertex (the walk seam's find callback).
    fn optimize_edge(
        &mut self,
        edge: MeshEdge,
        process_flips: &mut dyn FnMut(&mut ConstraintMesh),
        find: &dyn Fn(&ConstraintMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> MeshEdge {
        let start = self.vertex_id(edge);
        let end = self.end_id(edge);
        self.work_edges.push(edge.next());
        self.work_edges.push(edge.prev());
        let linked = self.link(edge);
        if linked.is_valid() {
            self.work_edges.push(linked.next());
            self.work_edges.push(linked.prev());
        }
        process_flips(self);
        self.walk_edge_to_vertex(edge, start, end, find)
    }

    /// Caches a triangle in the grid: the cell is
    /// ((average y) >> 11) * 16 + ((average x) >> 11) over its three
    /// vertices (integer division by 3 first), and the triangle is
    /// marked visited.
    fn cache_triangle(&mut self, triangle: usize) {
        let first = self.triangles[triangle].vertices[0];
        let second = self.triangles[triangle].vertices[1];
        let third = self.triangles[triangle].vertices[2];
        let row = ((self.vertices[first].y + self.vertices[second].y + self.vertices[third].y)
            / 3)
            >> 11;
        let col = ((self.vertices[first].x + self.vertices[second].x + self.vertices[third].x)
            / 3)
            >> 11;
        self.cells[((row << 4) + col) as usize] = Some(triangle);
        self.triangles[triangle].visited = true;
    }

    /// Attaches data words to the edge between the edge's start and
    /// end vertices: the edge data table is created first when absent
    /// (through [`create_edge_data_table`]). The entry keyed by the
    /// two endpoint vertex ids is found in the bucket selected by the
    /// edge hash modulo the bucket count; when missing, the entry
    /// count is incremented, the entry is appended with a freshly
    /// allocated data list (allocation absorbed into the table's
    /// arena), and each input word not already present in the entry's
    /// list is appended, in input order.
    pub fn attach_edge_data(&mut self, edge: MeshEdge, data: &[u32]) {
        if self.edge_data.is_none() {
            self.edge_data = Some(create_edge_data_table());
        }
        let start = self.vertex_id(edge);
        let end = self.end_id(edge);
        let start_key = edge_data_vertex_key(&self.vertices[start]);
        let end_key = edge_data_vertex_key(&self.vertices[end]);
        let hash = edge_data_hash(start_key, end_key);
        let table = self.edge_data.as_mut().unwrap();
        let bucket_index = (hash % table.buckets.len() as u32) as usize;
        let found = table.buckets[bucket_index]
            .iter()
            .position(|entry| entry.start == start && entry.end == end);
        let entry_index = match found {
            Some(index) => index,
            None => {
                table.item_count += 1;
                let data_index = table.data_lists.len();
                table.buckets[bucket_index].push(EdgeDataEntry {
                    start,
                    end,
                    data: data_index,
                });
                table.data_lists.push(EdgeDataList { values: Vec::new() });
                table.buckets[bucket_index].len() - 1
            }
        };
        let data_index = table.buckets[bucket_index][entry_index].data;
        let list = &mut table.data_lists[data_index];
        for &value in data {
            if !list.values.contains(&value) {
                list.values.push(value);
            }
        }
    }

    /// Inserts the constraint segment from (x0, y0) to (x1, y1) and
    /// reports the outcome in the returned result. Identical
    /// endpoints report status 9 on the null edge. The start point is
    /// located through the point-location seam; a location not at a
    /// vertex reports status 6 on the null edge. The inner edge is
    /// rotated over linked next edges while the target lies negatively
    /// against it, then stepped over previous-edge links while the
    /// previous edge still reaches the target positively; an invalid
    /// edge there reports status 8. When the inner edge already ends
    /// at the target: a constrained edge reports status 1 on it;
    /// otherwise it is constrained, the data (when given) is attached
    /// through [`ConstraintMesh::attach_edge_data`], the edge is
    /// optimised when requested, its triangle is cached, and status 0
    /// is reported on it. Otherwise a disallowed border direction
    /// reports status 8; the fan around the start is searched over
    /// the inner edge's next edge — crossing constrained edges report
    /// status 4 on the side edge (or its next edge) when the input
    /// segment touches one of its endpoints, else status 3 on it —
    /// until the side edge reaches the target; a source equal to the
    /// target reports 9, a side edge not ending on the target line
    /// reports 7, a target vertex not at the target point reports
    /// status 4 on the side edge, a border-aligned source/target pair
    /// reports 8 on the side edge, and a target on the inner edge
    /// reports 4 on its next edge or on the side edge. Finally the
    /// walk from the inner edge to the target flips flippable edges
    /// (with the scan/invalid bookkeeping of the original walk), the
    /// inner edge is constrained, the data is attached when given,
    /// the edge is optimised when requested, its triangle is cached,
    /// and status 0 is reported on it.
    pub fn insert_constraint_segment(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        optimize_edge_flag: bool,
        data: Option<&[u32]>,
        locate: &mut dyn FnMut(&ConstraintMesh, i32, i32) -> LocatedPoint,
        process_flips: &mut dyn FnMut(&mut ConstraintMesh),
        find: &dyn Fn(&ConstraintMesh, MeshEdge, i32, i32) -> MeshEdge,
    ) -> ConstraintResult {
        if x0 == x1 && y0 == y1 {
            return ConstraintResult {
                status: 9,
                edge: MeshEdge::null(),
            };
        }
        let located = locate(self, x0, y0);
        if located.kind != 2 {
            return ConstraintResult {
                status: 6,
                edge: MeshEdge::null(),
            };
        }
        let mut inner = located.edge;
        let source = self.vertex_id(inner);
        while self.orient_point(self.vertex_id(inner), self.end_id(inner), x1, y1) < 0 {
            inner = self.link(inner).next();
        }
        while inner.is_valid() {
            let previous = inner.prev();
            if self.orient_point(self.vertex_id(previous), self.end_id(previous), x1, y1) > 0 {
                break;
            }
            inner = self.link(previous);
        }
        if !inner.is_valid() {
            return ConstraintResult {
                status: 8,
                edge: MeshEdge::null(),
            };
        }
        let target: usize;
        {
            let mut side = inner.next();
            if self.vertices[self.end_id(inner)].x == x1
                && self.vertices[self.end_id(inner)].y == y1
            {
                if self.is_constrained(inner) {
                    return ConstraintResult {
                        status: 1,
                        edge: inner,
                    };
                }
                self.set_constraint(inner);
                if let Some(data) = data {
                    self.attach_edge_data(inner, data);
                }
                if optimize_edge_flag {
                    let optimized = self.optimize_edge(inner, process_flips, find);
                    inner = optimized;
                }
                let triangle = inner.triangle.unwrap();
                self.cache_triangle(triangle);
                return ConstraintResult {
                    status: 0,
                    edge: inner,
                };
            }
            if !constraint_allowed(x1, y1, x0, y0) {
                return ConstraintResult {
                    status: 8,
                    edge: MeshEdge::null(),
                };
            }
            while self.orient_point(self.vertex_id(side), self.end_id(side), x1, y1) < 0 {
                if self.is_constrained(side) {
                    if self.orient_input(self.vertex_id(side), x0, y0, x1, y1) == 0 {
                        return ConstraintResult {
                            status: 4,
                            edge: side,
                        };
                    }
                    if self.orient_input(self.end_id(side), x0, y0, x1, y1) == 0 {
                        return ConstraintResult {
                            status: 4,
                            edge: side.next(),
                        };
                    }
                    return ConstraintResult {
                        status: 3,
                        edge: side,
                    };
                }
                side = self.link(side);
                let sign = self.orient_point(source, self.apex_id(side), x1, y1);
                if sign < 0 {
                    side = side.next();
                } else if sign > 0 {
                    side = side.prev();
                } else {
                    let apex = self.apex_id(side);
                    if !(self.vertices[apex].x == x1 && self.vertices[apex].y == y1) {
                        return ConstraintResult {
                            status: 4,
                            edge: side.prev(),
                        };
                    }
                    side = side.prev();
                }
            }
            target = self.vertex_id(side);
            if source == target {
                return ConstraintResult {
                    status: 9,
                    edge: MeshEdge::null(),
                };
            }
            if self.orient_point(self.vertex_id(side), self.end_id(side), x1, y1) != 0 {
                return ConstraintResult {
                    status: 7,
                    edge: MeshEdge::null(),
                };
            }
            if !(self.vertices[target].x == x1 && self.vertices[target].y == y1) {
                return ConstraintResult {
                    status: 4,
                    edge: side,
                };
            }
            let source_position = self.vertices[source];
            let target_position = self.vertices[target];
            if (source_position.x == target_position.x
                && (source_position.x == 0 || source_position.x == 32767))
                || (source_position.y == target_position.y
                    && (source_position.y == 0 || source_position.y == 32767))
            {
                return ConstraintResult {
                    status: 8,
                    edge: side,
                };
            }
            if self.orient_vertices(
                self.vertex_id(inner),
                self.end_id(inner),
                target,
            ) == 0
            {
                return ConstraintResult {
                    status: 4,
                    edge: inner.next(),
                };
            }
            if self.orient_vertices(
                self.vertex_id(inner),
                self.end_id(inner),
                target,
            ) < 0
            {
                return ConstraintResult {
                    status: 4,
                    edge: side,
                };
            }
        }
        let mut invalid = 0i32;
        while self.end_id(inner) != target {
            let old = inner;
            inner = inner.next();
            while self.orient_vertices(source, target, self.end_id(inner)) > 0 {
                inner = self.link(inner).next();
            }
            let pivot = self.end_id(inner);
            if self.orient_vertices(
                self.vertex_id(old),
                self.vertex_id(inner),
                pivot,
            ) > 0
            {
                inner = old.next();
                let mut scan = 0i32;
                while self.end_id(inner) != pivot {
                    if self.can_flip(inner) {
                        inner = self.flip(inner);
                        inner = self.link(inner);
                        if scan != 0 {
                            inner = self.link(inner.next());
                            scan -= 1;
                        } else {
                            inner = inner.prev();
                        }
                        continue;
                    }
                    scan += 1;
                    inner = self.link(inner).next();
                }
                inner = self.link(inner.next());
                if invalid != 0 {
                    while self.orient_vertices(source, target, self.apex_id(inner)) > 0 {
                        inner = self.link(inner.prev());
                    }
                    inner = inner.prev();
                    invalid -= 1;
                }
            } else {
                invalid += 1;
            }
        }
        self.set_constraint(inner);
        if let Some(data) = data {
            self.attach_edge_data(inner, data);
        }
        if optimize_edge_flag {
            inner = self.optimize_edge(inner, process_flips, find);
        }
        let triangle = inner.triangle.unwrap();
        self.cache_triangle(triangle);
        ConstraintResult {
            status: 0,
            edge: inner,
        }
    }
}

// ---------------------------------------------------------------------------
// Butterfly split family: vertices whose triangle fan does not cover all
// of their references are split, one copy per separate fan.
// ---------------------------------------------------------------------------

/// The data carried by one butterfly-mesh vertex: three four-component
/// integer vectors, a triangle reference count, and an operation tag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButterflyVertexData {
    pub point_a: [i32; 4],
    pub point_b: [i32; 4],
    pub third_value: [i32; 4],
    pub reference_count: i32,
    pub operation_type: i32,
}

/// One vertex of the butterfly mesh, in the vertex list.
#[derive(Clone, Copy, Debug, Default)]
pub struct ButterflyVertex {
    pub data: ButterflyVertexData,
    pub next: Option<usize>,
    pub previous: Option<usize>,
}

/// One triangle of the butterfly mesh: three vertex ids, three packed
/// edge links, and the triangle-list links.
#[derive(Clone, Copy, Debug, Default)]
pub struct ButterflyTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub next: Option<usize>,
    pub previous: Option<usize>,
}

/// A mesh whose vertices can be split per triangle fan.
#[derive(Clone, Debug, Default)]
pub struct ButterflyMesh {
    pub vertices: Vec<ButterflyVertex>,
    pub vertex_head: Option<usize>,
    pub triangles: Vec<ButterflyTriangle>,
    pub triangle_head: Option<usize>,
}

impl ButterflyMesh {
    /// Appends a vertex at the head of the vertex list and returns its
    /// slot (the pool allocation of the original is absorbed into the
    /// owned vertex vector).
    pub fn append_vertex(&mut self, data: ButterflyVertexData) -> usize {
        let slot = self.vertices.len();
        let head = self.vertex_head;
        self.vertices.push(ButterflyVertex {
            data,
            next: head,
            previous: None,
        });
        if let Some(head) = head {
            self.vertices[head].previous = Some(slot);
        }
        self.vertex_head = Some(slot);
        slot
    }

    /// The edge linked from `edge`, decoded from its packed link word.
    fn butterfly_edge_link(&self, edge: MeshEdge) -> MeshEdge {
        match edge.triangle {
            Some(slot) => MeshEdge::from_packed(self.triangles[slot].links[edge.index]),
            None => MeshEdge::null(),
        }
    }

    /// Splits "butterfly" vertices: counts the triangle references of
    /// every vertex, then walks the fan of edges around each vertex; a
    /// vertex whose fan covers fewer edges than its reference count gets
    /// a copy that takes over the fan's triangles, both copies are
    /// tagged with `operation_type`, and the original's reference count
    /// drops by the fan size. When at least one vertex was split, the
    /// split count is reported through `report` (the diagnostic channel
    /// of the original, which formats the text "Butterflies found: "
    /// followed by the count, with the source file
    /// ".\GeometryProcessing\Mesh\hkgpMesh.cpp" at line 2829). Returns
    /// the number of vertices split.
    pub fn split_butterfly_vertices(
        &mut self,
        operation_type: i32,
        report: &mut dyn FnMut(i32),
    ) -> i32 {
        let mut num_splits: i32 = 0;
        let mut current = self.vertex_head;
        while let Some(slot) = current {
            self.vertices[slot].data.reference_count = 0;
            current = self.vertices[slot].next;
        }
        let mut current = self.triangle_head;
        while let Some(slot) = current {
            for i in 0..3 {
                let vertex = self.triangles[slot].vertices[i];
                self.vertices[vertex].data.reference_count += 1;
            }
            current = self.triangles[slot].next;
        }
        let mut current = self.triangle_head;
        while let Some(slot) = current {
            let triangle_next = self.triangles[slot].next;
            for i in 0..3 {
                let start = MeshEdge::new(slot, i);
                let vertex = self.triangles[slot].vertices[i];
                let mut fan: Vec<MeshEdge> = Vec::new();
                let mut edge = start;
                loop {
                    fan.push(edge);
                    edge = self.butterfly_edge_link(edge.prev());
                    if !(edge.is_valid() && edge.packed() != start.packed()) {
                        break;
                    }
                }
                if !edge.is_valid() {
                    let mut walked = self.butterfly_edge_link(start).next();
                    while walked.is_valid() {
                        fan.push(walked);
                        walked = self.butterfly_edge_link(walked).next();
                    }
                }
                if (fan.len() as i32) < self.vertices[vertex].data.reference_count {
                    let data = self.vertices[vertex].data;
                    let new_vertex = self.append_vertex(data);
                    self.vertices[vertex].data.reference_count -= fan.len() as i32;
                    self.vertices[vertex].data.operation_type = operation_type;
                    self.vertices[new_vertex].data.reference_count = fan.len() as i32;
                    self.vertices[new_vertex].data.operation_type = operation_type;
                    for fan_edge in &fan {
                        let fan_slot = fan_edge.triangle.unwrap();
                        self.triangles[fan_slot].vertices[fan_edge.index] = new_vertex;
                    }
                    num_splits += 1;
                }
            }
            current = triangle_next;
        }
        if num_splits != 0 {
            report(num_splits);
        }
        num_splits
    }
}

// ---------------------------------------------------------------------------
// Region layer family: a flood fill over linked faces assigns region
// layers, crossing unconstrained edges within a layer and constrained
// edges into the next layer.
// ---------------------------------------------------------------------------

/// A vertex of the layer mesh: the two integer coordinates its ordering
/// compares.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayerVertex {
    pub x: i32,
    pub y: i32,
}

/// One face of the layer mesh: three vertex ids, three packed edge
/// links, the constraint marks (one bit per edge), the region layer, and
/// the face-list link.
#[derive(Clone, Copy, Debug, Default)]
pub struct LayerFace {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub marks: u32,
    pub region: i32,
    pub next: Option<usize>,
}

/// A mesh whose faces are flood-filled into region layers, with its own
/// pending edge stack.
#[derive(Clone, Debug, Default)]
pub struct LayerMesh {
    pub vertices: Vec<LayerVertex>,
    pub faces: Vec<LayerFace>,
    pub face_head: Option<usize>,
    pub pending_edges: Vec<MeshEdge>,
}

impl LayerMesh {
    /// The edge linked from `edge`, decoded from its packed link word.
    fn layer_edge_link(&self, edge: MeshEdge) -> MeshEdge {
        match edge.triangle {
            Some(slot) => MeshEdge::from_packed(self.faces[slot].links[edge.index]),
            None => MeshEdge::null(),
        }
    }

    /// The vertex id at the start of `edge`.
    fn layer_edge_start(&self, edge: MeshEdge) -> usize {
        self.faces[edge.triangle.unwrap()].vertices[edge.index]
    }

    /// The vertex id at the end of `edge`.
    fn layer_edge_end(&self, edge: MeshEdge) -> usize {
        let slot = edge.triangle.unwrap();
        self.faces[slot].vertices[(9 >> (edge.index << 1)) & 3]
    }

    /// Whether the start vertex of `edge` is ordered before its end
    /// vertex (first coordinate, then second; equal counts as ordered),
    /// or the edge is unlinked.
    fn layer_edge_is_master(&self, edge: MeshEdge) -> bool {
        let start = self.vertices[self.layer_edge_start(edge)];
        let end = self.vertices[self.layer_edge_end(edge)];
        let compare = if start.x < end.x {
            -1
        } else if start.x > end.x {
            1
        } else if start.y < end.y {
            -1
        } else if start.y > end.y {
            1
        } else {
            0
        };
        compare <= 0 || !self.layer_edge_link(edge).is_valid()
    }

    /// The canonical form of `edge`: itself when it is the master edge,
    /// otherwise its link.
    fn layer_edge_canonical(&self, edge: MeshEdge) -> MeshEdge {
        if self.layer_edge_is_master(edge) {
            edge
        } else {
            self.layer_edge_link(edge)
        }
    }

    /// Whether `edge` is constrained: the mark bit of its canonical
    /// edge.
    fn layer_edge_constrained(&self, edge: MeshEdge) -> bool {
        let canonical = self.layer_edge_canonical(edge);
        let slot = canonical.triangle.unwrap();
        self.faces[slot].marks & (1 << canonical.index) != 0
    }

    /// Flood-fills faces from the seed edge returned by `locate` (the
    /// mesh's own point-location query, kept as a seam: only its result
    /// edge is consumed) and returns the total layer count. Every face
    /// first has its region reset to 4095. Layers are processed with two
    /// alternating edge stacks: a face whose region is still 4095 takes
    /// the current layer, its linked neighbours with region 4095 are
    /// pushed onto the current stack when the connecting edge is
    /// unconstrained and onto the next stack when it is constrained.
    /// The mesh's own pending stack is cleared at the first swap, as in
    /// the original.
    pub fn assign_region_layers(&mut self, locate: &dyn Fn(i32, i32) -> MeshEdge) -> i32 {
        let mut current_face = self.face_head;
        while let Some(slot) = current_face {
            self.faces[slot].region = 4095;
            current_face = self.faces[slot].next;
        }
        let mut local_edges: Vec<MeshEdge> = Vec::new();
        let mut current = std::mem::take(&mut self.pending_edges);
        let mut next = std::mem::take(&mut local_edges);
        let mut layer: i32 = -1;
        next.push(locate(0, 0));
        loop {
            std::mem::swap(&mut current, &mut next);
            next.clear();
            layer += 1;
            while let Some(edge) = current.pop() {
                let face = edge.triangle.unwrap();
                if self.faces[face].region == 4095 {
                    self.faces[face].region = layer;
                    for i in 0..3 {
                        let neighbor = self.layer_edge_link(MeshEdge::new(face, i));
                        if neighbor.is_valid() {
                            let neighbor_face = neighbor.triangle.unwrap();
                            if self.faces[neighbor_face].region == 4095 {
                                if self.layer_edge_constrained(neighbor) {
                                    next.push(neighbor);
                                } else {
                                    current.push(neighbor);
                                }
                            }
                        }
                    }
                }
            }
            if next.is_empty() {
                break;
            }
        }
        self.pending_edges = current;
        layer + 1
    }
}

// ---------------------------------------------------------------------------
// Split-by-plane family: faces of one tag are split by the planes of
// overlapping faces of another tag.
// ---------------------------------------------------------------------------

/// One face of the split mesh: three vertex ids, a plane, a tag, and the
/// face-list link.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitFace {
    pub vertices: [usize; 3],
    pub plane: Vec4,
    pub tag: i32,
    pub next: Option<usize>,
}

/// A mesh whose overlapping faces are split by each other's planes. The
/// trailing flag is the one the split routine clears when it finishes.
#[derive(Clone, Debug, Default)]
pub struct SplitHullMesh {
    pub vertices: Vec<Vec4>,
    pub faces: Vec<SplitFace>,
    pub face_head: Option<usize>,
    pub split_flag: bool,
}

/// The plane dot used by the split routine: the z product plus the
/// plane's w, plus the y and x products, in that order.
fn split_plane_dot(point: &Vec4, plane: &Vec4) -> f32 {
    (point[2] * plane[2] + plane[3]) + (point[1] * plane[1] + point[0] * plane[0])
}

/// The three-component sum used by the split routine: z + (y + x).
fn split_sum3(value: &Vec4) -> f32 {
    value[2] + (value[1] + value[0])
}

/// The length used by the split routine: the square root of the
/// three-component sum of squares.
fn split_length(value: &Vec4) -> f32 {
    let squares = [
        value[0] * value[0],
        value[1] * value[1],
        value[2] * value[2],
        value[3] * value[3],
    ];
    split_sum3(&squares).sqrt()
}

/// The area measure used by the split routine: the length of the cross
/// product of the two edges from the first point.
fn split_area(first: &Vec4, second: &Vec4, third: &Vec4) -> f32 {
    let edge_a = sub4(second, first);
    let edge_b = sub4(third, first);
    split_length(&cross(&edge_b, &edge_a))
}

impl SplitHullMesh {
    /// Splits overlapping faces tagged `second_tag` by the planes of
    /// faces tagged `first_tag`. Each pass rebuilds the broadphase tree
    /// (the `build_tree` seam), enumerates candidate face pairs (the
    /// `enumerate_pairs` seam; the pair ids name faces directly, the
    /// original's id-to-face map being absorbed into the model), and for
    /// each pair — swapped so the first face carries `first_tag` —
    /// requires the tags to match, the second face's area measure to
    /// exceed 1e-4 (compared in double precision), and the faces to
    /// overlap (the `triangles_overlap` seam). The second face's signed
    /// plane distances are zeroed within the 0.0001 tolerance, the three
    /// edge/plane intersections are interpolated with the ones vector,
    /// and the crossing mask is pruned by the endpoint-distance and
    /// on-plane checks before the surviving edges are split through the
    /// `split_edge` seam (the implemented split-edge row on another
    /// owner type) in the mask's case order; an impossible mask reports
    /// through `report` (the diagnostic channel of the original, at
    /// source line 3334; its message prefix and file strings are not
    /// literally defined in the decompilation, so the seam carries the
    /// mask only) and continues. A pass that split anything restarts;
    /// the mesh's split flag is cleared at the end.
    #[allow(clippy::too_many_arguments)]
    pub fn split_overlapping_faces(
        &mut self,
        first_tag: i32,
        second_tag: i32,
        build_tree: &mut dyn FnMut(&mut SplitHullMesh),
        enumerate_pairs: &mut dyn FnMut(&SplitHullMesh) -> Vec<(i32, i32)>,
        triangles_overlap: &dyn Fn(&[Vec4; 3], &[Vec4; 3]) -> bool,
        split_edge: &mut dyn FnMut(&mut SplitHullMesh, MeshEdge, &Vec4) -> MeshEdge,
        report: &mut dyn FnMut(i32),
    ) {
        let tolerance: f32 = 0.0001;
        let mut pass: i32 = 0;
        while pass < 1 {
            build_tree(self);
            let pairs = enumerate_pairs(self);
            for pair in &pairs {
                let mut a = pair.0 as usize;
                let mut b = pair.1 as usize;
                if self.faces[b].tag == first_tag {
                    std::mem::swap(&mut a, &mut b);
                }
                if self.faces[a].tag != first_tag || self.faces[b].tag != second_tag {
                    continue;
                }
                let a_positions = [
                    self.vertices[self.faces[a].vertices[0]],
                    self.vertices[self.faces[a].vertices[1]],
                    self.vertices[self.faces[a].vertices[2]],
                ];
                let b_positions = [
                    self.vertices[self.faces[b].vertices[0]],
                    self.vertices[self.faces[b].vertices[1]],
                    self.vertices[self.faces[b].vertices[2]],
                ];
                if !(split_area(&b_positions[0], &b_positions[1], &b_positions[2]) as f64
                    > f64::from(1e-4f32))
                {
                    continue;
                }
                if !triangles_overlap(&a_positions, &b_positions) {
                    continue;
                }
                let plane = self.faces[a].plane;
                let mut distance = [
                    split_plane_dot(&b_positions[0], &plane),
                    split_plane_dot(&b_positions[1], &plane),
                    split_plane_dot(&b_positions[2], &plane),
                ];
                for item in distance.iter_mut() {
                    if item.abs() <= tolerance {
                        *item = 0.0;
                    }
                }
                let mut intersections = [[0.0f32; 4]; 3];
                for edge in 0..3 {
                    let next = (edge + 1) % 3;
                    let t = distance[edge] / (distance[edge] - distance[next]);
                    for component in 0..4 {
                        intersections[edge][component] = (1.0 - t) * b_positions[edge][component]
                            + t * b_positions[next][component];
                    }
                }
                let mut mask: i32 = (if distance[0] * distance[1] < 0.0 { 1 } else { 0 })
                    + (if distance[1] * distance[2] < 0.0 { 2 } else { 0 })
                    + (if distance[2] * distance[0] < 0.0 { 4 } else { 0 });
                for edge in 0..3 {
                    if mask & (1 << edge) != 0 {
                        let start_position = b_positions[edge];
                        let end_position = b_positions[(edge + 1) % 3];
                        if split_length(&sub4(&intersections[edge], &start_position)) <= tolerance
                            || split_length(&sub4(&intersections[edge], &end_position)) <= tolerance
                        {
                            mask &= !(1 << edge);
                        }
                    }
                }
                for edge in 0..3 {
                    if mask & (1 << edge) != 0 {
                        let error = split_plane_dot(&intersections[edge], &plane);
                        if error.abs() > tolerance {
                            mask = 0;
                            break;
                        }
                    }
                }
                match mask {
                    0 => continue,
                    1 => {
                        split_edge(self, MeshEdge::new(b, 0), &intersections[0]);
                    }
                    2 => {
                        split_edge(self, MeshEdge::new(b, 1), &intersections[1]);
                    }
                    3 => {
                        let split = split_edge(self, MeshEdge::new(b, 0), &intersections[0]);
                        split_edge(self, split.prev(), &intersections[1]);
                    }
                    4 => {
                        split_edge(self, MeshEdge::new(b, 2), &intersections[2]);
                    }
                    6 => {
                        let split = split_edge(self, MeshEdge::new(b, 1), &intersections[1]);
                        split_edge(self, split.prev(), &intersections[2]);
                    }
                    5 => {
                        let split = split_edge(self, MeshEdge::new(b, 2), &intersections[2]);
                        split_edge(self, split.prev(), &intersections[0]);
                    }
                    _ => {
                        report(mask);
                        continue;
                    }
                }
                pass = -1;
            }
            pass += 1;
        }
        self.split_flag = false;
    }
}

// ---------------------------------------------------------------------------
// Weld-build family: a mesh is built from raw geometry, welding vertices
// within a tolerance, linking shared edges, and dropping the triangles
// that fail validation.
// ---------------------------------------------------------------------------

/// One vertex of the welded mesh: its position and a secondary vector
/// that starts at zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeldVertex {
    pub position: Vec4,
    pub secondary: Vec4,
}

/// One triangle of the welded mesh: three vertex ids, three packed edge
/// links, the material given at build time, the source triangle's own
/// material, its plane, and the triangle-list links.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeldTriangle {
    pub vertices: [usize; 3],
    pub links: [u32; 3],
    pub material: i32,
    pub source_material: i32,
    pub plane: Vec4,
    pub next: Option<usize>,
    pub previous: Option<usize>,
    pub released: bool,
}

/// One source triangle: three indices into the source vertex list and
/// its own material.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeldSourceTriangle {
    pub indices: [usize; 3],
    pub material: i32,
}

/// One entry of the weld edge hash: an unordered vertex pair, the first
/// edge seen on it, and how many edges have been seen.
#[derive(Clone, Copy, Debug, Default)]
struct WeldEdgeEntry {
    point_a: usize,
    point_b: usize,
    edge: MeshEdge,
    count: i32,
}

/// The weld edge hash: buckets of edge entries plus an item count. The
/// bucket count is set at build time.
#[derive(Clone, Debug, Default)]
struct WeldEdgeHash {
    buckets: Vec<Vec<WeldEdgeEntry>>,
    item_count: i32,
}

impl WeldEdgeHash {
    /// Clears the hash and recreates it with `size` empty buckets.
    fn set_bucket_count(&mut self, size: usize) {
        self.buckets.clear();
        self.item_count = 0;
        self.buckets.resize_with(size, Vec::new);
    }

    /// The hash of an edge's vertex pair: the smaller identity value
    /// times 45564901 xor the larger times 95564881, modulo 5564887.
    /// A vertex's identity value is its slot in the welded mesh.
    fn hash_of(point_a: usize, point_b: usize) -> i32 {
        let mut a = point_a as i32;
        let mut b = point_b as i32;
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        (a.wrapping_mul(45564901) ^ b.wrapping_mul(95564881)) % 5564887
    }

    /// The bucket index for a hash.
    fn bucket_index(&self, hash: i32) -> usize {
        (hash as u32 as usize) % self.buckets.len()
    }

    /// Finds the entry for an unordered vertex pair, returning its
    /// (bucket, position) when present.
    fn find(&self, point_a: usize, point_b: usize) -> Option<(usize, usize)> {
        let bucket = self.bucket_index(Self::hash_of(point_a, point_b));
        for (position, entry) in self.buckets[bucket].iter().enumerate() {
            if (entry.point_a == point_a && entry.point_b == point_b)
                || (entry.point_a == point_b && entry.point_b == point_a)
            {
                return Some((bucket, position));
            }
        }
        None
    }

    /// Inserts a new entry for a vertex pair and returns its
    /// (bucket, position).
    fn insert(&mut self, point_a: usize, point_b: usize) -> (usize, usize) {
        self.item_count += 1;
        let bucket = self.bucket_index(Self::hash_of(point_a, point_b));
        self.buckets[bucket].push(WeldEdgeEntry {
            point_a,
            point_b,
            edge: MeshEdge::null(),
            count: 0,
        });
        (bucket, self.buckets[bucket].len() - 1)
    }
}

/// A mesh built from raw geometry with vertex welding, with the weld
/// tolerance used by the build.
#[derive(Clone, Debug, Default)]
pub struct WeldMesh {
    pub vertices: Vec<WeldVertex>,
    pub triangles: Vec<WeldTriangle>,
    pub triangle_head: Option<usize>,
    pub weld_tolerance: f32,
}

impl WeldMesh {
    /// Allocates a triangle at the head of the triangle list (the pool
    /// allocation of the original is absorbed into the owned triangle
    /// vector) with zeroed links, and returns its slot.
    fn allocate_weld_triangle(&mut self, vertices: [usize; 3], material: i32, source_material: i32) -> usize {
        let slot = self.triangles.len();
        let head = self.triangle_head;
        self.triangles.push(WeldTriangle {
            vertices,
            links: [0; 3],
            material,
            source_material,
            plane: [0.0; 4],
            next: head,
            previous: None,
            released: false,
        });
        if let Some(head) = head {
            self.triangles[head].previous = Some(slot);
        }
        self.triangle_head = Some(slot);
        slot
    }

    /// Binds two edges to each other through their packed link words.
    fn bind_weld_edge(&mut self, edge: MeshEdge, other: MeshEdge) {
        let slot = edge.triangle.unwrap();
        self.triangles[slot].links[edge.index] = other.packed();
        if other.is_valid() {
            let other_slot = other.triangle.unwrap();
            self.triangles[other_slot].links[other.index] = edge.packed();
        }
    }

    /// Unbinds one edge: clears the counterpart's link slot when the
    /// edge is linked, then clears its own.
    fn unbind_weld_edge(&mut self, edge: MeshEdge) {
        let slot = edge.triangle.unwrap();
        let link = MeshEdge::from_packed(self.triangles[slot].links[edge.index]);
        if link.is_valid() {
            let link_slot = link.triangle.unwrap();
            self.triangles[link_slot].links[link.index] = 0;
        }
        self.triangles[slot].links[edge.index] = 0;
    }

    /// Releases a triangle: splices it out of the triangle list and
    /// marks it released.
    fn release_weld_triangle(&mut self, slot: usize) {
        let previous = self.triangles[slot].previous;
        let next = self.triangles[slot].next;
        if let Some(previous) = previous {
            self.triangles[previous].next = next;
        } else {
            self.triangle_head = next;
        }
        if let Some(next) = next {
            self.triangles[next].previous = previous;
        }
        self.triangles[slot].released = true;
    }

    /// Builds the mesh from source geometry. Each source vertex is
    /// transformed (the `transform_point` seam, the original's transform
    /// apply) and welded: the broadphase query (the `query_closest`
    /// seam, which receives the vertex's tolerance box — centre plus and
    /// minus the weld tolerance on every component, with w zeroed — and
    /// the weld tolerance, and yields the closest already-built vertex
    /// when one is in range) either reuses a vertex or a new one is
    /// created with a zero secondary vector and registered (the
    /// `register_vertex` seam). Each non-degenerate source triangle (no
    /// two welded vertices equal) becomes a triangle with the given
    /// `material`, the source triangle's own material, zeroed links and
    /// a computed plane (the `compute_plane` seam, the implemented
    /// triangle-plane row on another owner type, called with reporting
    /// enabled). Its three edges — visited in (2, 0), (0, 1), (1, 2)
    /// order — are counted in the edge hash (0x2000 buckets): the first
    /// edge is stored, a second edge in the reverse direction binds the
    /// pair and clears the stored edge, a second edge in the same
    /// direction reports bad orientation (the `report_bad_orientation`
    /// seam), and any further edge reports a non-manifold edge (the
    /// `report_non_manifold` seam); both reports receive the edge's two
    /// vertex positions in edge order. Triangles that fail validation
    /// (the `validate_triangle` seam, the implemented triangle check on
    /// another owner type, writing the plane it checks) or whose plane
    /// is not usable (the `vector_is_ok` seam at 1e-4) are collected;
    /// when any exist, their count is reported (the `report_invalid`
    /// seam; the original's message is "Removing " followed by the count
    /// and " invalid triangles", from ".\GeometryProcessing\Mesh\hkgpMesh.cpp"
    /// at line 1685), their three edges are unbound, and they are
    /// released. Finally the mesh cleanup and subobject release members
    /// run (the `cleanup` and `release_subobject` seams).
    #[allow(clippy::too_many_arguments)]
    pub fn build_from_geometry(
        &mut self,
        source_vertices: &[Vec4],
        source_triangles: &[WeldSourceTriangle],
        material: i32,
        transform_point: &dyn Fn(&Vec4) -> Vec4,
        query_closest: &mut dyn FnMut(&[Vec4; 2], f32) -> Option<usize>,
        register_vertex: &mut dyn FnMut(&[Vec4; 2], usize),
        compute_plane: &dyn Fn(&Vec4, &Vec4, &Vec4, &mut Vec4),
        report_bad_orientation: &mut dyn FnMut(&Vec4, &Vec4),
        report_non_manifold: &mut dyn FnMut(&Vec4, &Vec4),
        validate_triangle: &mut dyn FnMut(&WeldTriangle, &mut Vec4) -> bool,
        vector_is_ok: &dyn Fn(&Vec4, f32) -> bool,
        report_invalid: &mut dyn FnMut(i32),
        cleanup: &mut dyn FnMut(&mut WeldMesh),
        release_subobject: &mut dyn FnMut(&mut WeldMesh),
    ) {
        let mut vertex_map: Vec<Option<usize>> = vec![None; source_vertices.len()];
        let mut edges = WeldEdgeHash::default();
        edges.set_bucket_count(0x2000);
        for i in 0..source_vertices.len() {
            let transformed = transform_point(&source_vertices[i]);
            let extent = [self.weld_tolerance; 4];
            let mut minimum = sub4(&transformed, &extent);
            minimum[3] = 0.0;
            let mut maximum = [
                transformed[0] + extent[0],
                transformed[1] + extent[1],
                transformed[2] + extent[2],
                transformed[3] + extent[3],
            ];
            maximum[3] = 0.0;
            let aabb = [minimum, maximum];
            if let Some(closest) = query_closest(&aabb, self.weld_tolerance) {
                vertex_map[i] = Some(closest);
            } else {
                let slot = self.vertices.len();
                self.vertices.push(WeldVertex {
                    position: transformed,
                    secondary: [0.0; 4],
                });
                vertex_map[i] = Some(slot);
                register_vertex(&aabb, slot);
            }
        }
        for source in source_triangles {
            let welded = [
                vertex_map[source.indices[0]].unwrap(),
                vertex_map[source.indices[1]].unwrap(),
                vertex_map[source.indices[2]].unwrap(),
            ];
            if welded[0] == welded[1] || welded[1] == welded[2] || welded[2] == welded[0] {
                continue;
            }
            let positions = [
                self.vertices[welded[0]].position,
                self.vertices[welded[1]].position,
                self.vertices[welded[2]].position,
            ];
            let slot = self.allocate_weld_triangle(welded, material, source.material);
            let mut plane = [0.0f32; 4];
            compute_plane(&positions[0], &positions[1], &positions[2], &mut plane);
            self.triangles[slot].plane = plane;
            for (i, j) in [(2usize, 0usize), (0, 1), (1, 2)] {
                let key_a = self.triangles[slot].vertices[i];
                let key_b = self.triangles[slot].vertices[j];
                let (bucket, position) = match edges.find(key_a, key_b) {
                    Some(found) => found,
                    None => edges.insert(key_a, key_b),
                };
                edges.buckets[bucket][position].count += 1;
                let count = edges.buckets[bucket][position].count;
                match count {
                    1 => {
                        edges.buckets[bucket][position].edge = MeshEdge::new(slot, i);
                    }
                    2 => {
                        let entry = edges.buckets[bucket][position];
                        if key_a == entry.point_b && key_b == entry.point_a {
                            self.bind_weld_edge(MeshEdge::new(slot, i), entry.edge);
                            edges.buckets[bucket][position].edge = MeshEdge::null();
                        } else {
                            let first = self.vertices[key_a].position;
                            let second = self.vertices[key_b].position;
                            report_bad_orientation(&first, &second);
                        }
                    }
                    _ => {
                        let first = self.vertices[key_a].position;
                        let second = self.vertices[key_b].position;
                        report_non_manifold(&first, &second);
                    }
                }
            }
        }
        let mut invalid: Vec<usize> = Vec::new();
        let mut current = self.triangle_head;
        while let Some(slot) = current {
            let next = self.triangles[slot].next;
            let triangle = self.triangles[slot];
            let mut plane = [0.0f32; 4];
            if !validate_triangle(&triangle, &mut plane) || !vector_is_ok(&plane, 1e-4) {
                invalid.push(slot);
            }
            current = next;
        }
        if !invalid.is_empty() {
            report_invalid(invalid.len() as i32);
        }
        for &slot in &invalid {
            for i in 0..3 {
                self.unbind_weld_edge(MeshEdge::new(slot, i));
            }
        }
        for &slot in &invalid {
            self.release_weld_triangle(slot);
        }
        cleanup(self);
        release_subobject(self);
    }
}
