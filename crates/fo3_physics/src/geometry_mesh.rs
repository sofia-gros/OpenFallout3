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
