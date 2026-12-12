#!/usr/bin/env python3
"""Adapt mode_extractone / mode_anim in harness_main.rs to the real fo3_bsa /
fo3_nif APIs (list_files + extract_file(&str), NifFile::read(&mut BufRead)).
Each replacement must occur exactly once."""
import sys

path = "/home/hatch/workspace/openfallout3/p12-key/harness_main.rs"
with open(path, "rb") as f:
    text = f.read().decode("utf-8")
text = text.replace("\r\n", "\n")

REPLACEMENTS = [
    # R1: extractone
    (
        """        let Ok(archive) = fo3_bsa::BsaArchive::open(bsa_path.to_str().unwrap()) else { continue };
        for (name, _folder, file) in archive.iter_files() {
            if name.to_lowercase().contains(&needle) {
                if let Ok(bytes) = archive.extract(file) {
""",
        """        let Ok(mut archive) = fo3_bsa::BsaArchive::open(bsa_path.to_str().unwrap()) else { continue };
        let file_names: Vec<String> = archive.list_files().iter().cloned().collect();
        for name in &file_names {
            if name.to_lowercase().contains(&needle) {
                if let Ok(bytes) = archive.extract_file(name) {
""",
    ),
    # R2: mode_anim archive binding + skeleton collection loop
    (
        """        let archive = match fo3_bsa::BsaArchive::open(bsa_path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("cannot open {bsa_path}: {e}");
                continue;
            }
        };
        // skeleton bytes per directory (for bone-name consistency)
        let mut skeletons: std::collections::HashMap<String, Vec<u8>> = Default::default();
        for (name, _folder, file) in archive.iter_files() {
            let lower = name.to_lowercase();
            if lower.ends_with("skeleton.nif") || lower.ends_with("skeletonbeast.nif") {
                if let Ok(bytes) = archive.extract(file) {
""",
        """        let mut archive = match fo3_bsa::BsaArchive::open(bsa_path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("cannot open {bsa_path}: {e}");
                continue;
            }
        };
        let file_names: Vec<String> = archive.list_files().iter().cloned().collect();
        // skeleton bytes per directory (for bone-name consistency)
        let mut skeletons: std::collections::HashMap<String, Vec<u8>> = Default::default();
        for name in &file_names {
            let lower = name.to_lowercase();
            if lower.ends_with("skeleton.nif") || lower.ends_with("skeletonbeast.nif") {
                if let Ok(bytes) = archive.extract_file(name) {
""",
    ),
    # R3: skeleton NifFile::read
    (
        """            if let Ok(skf) = fo3_nif::NifFile::read(&bytes[..]) {
""",
        """            let mut skf_cursor = std::io::Cursor::new(&bytes[..]);
            if let Ok(skf) = fo3_nif::NifFile::read(&mut skf_cursor) {
""",
    ),
    # R4: mode_anim main loop
    (
        """        for (name, _folder, file) in archive.iter_files() {
            let lower = name.to_lowercase();
            let is_kf = lower.ends_with(".kf");
            let is_nif = lower.ends_with(".nif");
            if !is_kf && !is_nif {
                continue;
            }
            let Ok(bytes) = archive.extract(file) else { continue };
            let Ok(nif) = fo3_nif::NifFile::read(&bytes[..]) else {
""",
        """        for name in &file_names {
            let lower = name.to_lowercase();
            let is_kf = lower.ends_with(".kf");
            let is_nif = lower.ends_with(".nif");
            if !is_kf && !is_nif {
                continue;
            }
            let Ok(bytes) = archive.extract_file(name) else { continue };
            let mut nif_cursor = std::io::Cursor::new(&bytes[..]);
            let Ok(nif) = fo3_nif::NifFile::read(&mut nif_cursor) else {
""",
    ),
    # R5: skel read in skinning check
    (
        """            let Ok(skel) = fo3_nif::NifFile::read(&skel_bytes[..]) else { continue };
""",
        """            let mut skel_cursor = std::io::Cursor::new(&skel_bytes[..]);
            let Ok(skel) = fo3_nif::NifFile::read(&mut skel_cursor) else { continue };
""",
    ),
    # R6: KF search loop in skinning check
    (
        """            for (name, _folder, file) in archive.iter_files() {
                let lower = name.to_lowercase();
                if lower.starts_with(dir.as_str()) && lower.ends_with(".kf") {
                    if let Ok(bytes) = archive.extract(file) {
                        if let Ok(k) = fo3_nif::NifFile::read(&bytes[..]) {
""",
        """            for name in &file_names {
                let lower = name.to_lowercase();
                if lower.starts_with(dir.as_str()) && lower.ends_with(".kf") {
                    if let Ok(bytes) = archive.extract_file(name) {
                        let mut k_cursor = std::io::Cursor::new(&bytes[..]);
                        if let Ok(k) = fo3_nif::NifFile::read(&mut k_cursor) {
""",
    ),
    # R7: mesh search loop in skinning check
    (
        """            'mesh_search: for (name, _folder, file) in archive.iter_files() {
                let lower = name.to_lowercase();
                if !lower.starts_with(dir.as_str()) || !lower.ends_with(".nif") {
                    continue;
                }
                let Ok(bytes) = archive.extract(file) else { continue };
                let Ok(mesh) = fo3_nif::NifFile::read(&bytes[..]) else { continue };
""",
        """            'mesh_search: for name in &file_names {
                let lower = name.to_lowercase();
                if !lower.starts_with(dir.as_str()) || !lower.ends_with(".nif") {
                    continue;
                }
                let Ok(bytes) = archive.extract_file(name) else { continue };
                let mut mesh_cursor = std::io::Cursor::new(&bytes[..]);
                let Ok(mesh) = fo3_nif::NifFile::read(&mut mesh_cursor) else { continue };
""",
    ),
]

for i, (old, new) in enumerate(REPLACEMENTS, 1):
    n = text.count(old)
    if n != 1:
        print(f"R{i}: expected exactly 1 occurrence, found {n}")
        sys.exit(1)
    text = text.replace(old, new)
    print(f"R{i}: replaced")

for bad in ("iter_files", ".extract(file)", "NifFile::read(&bytes", "NifFile::read(&skel_bytes"):
    if bad in text:
        print(f"LEFTOVER pattern still present: {bad}")
        sys.exit(1)

with open(path, "wb") as f:
    f.write(text.encode("utf-8"))
print("written OK")
