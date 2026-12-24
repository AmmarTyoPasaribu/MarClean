//! Pohon folder: semua folder hasil pindai dalam satu daftar yang bisa dibuka dan ditutup, terbesar dulu.

use super::pages::{area_of, reveal};
use super::theme::*;
use super::widgets::*;
use super::{App, Dialog};
use crate::fmt;
use crate::scan::{self, Tree};
use crate::win;
use eframe::egui::{self, pos2, vec2, Key, Rect, Stroke, Ui};
use std::collections::HashSet;

const ROW: f32 = 34.0;

/// Satu baris yang tampil: sebuah folder, atau kumpulan file yang langsung berada di dalam folder itu.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Line {
    pub dir: u32,
    pub depth: u16,
    /// True: baris "[N file]" milik `dir`.
    pub files: bool,
}

#[derive(Default)]
pub struct TreeView {
    /// Folder yang sedang dibuka.
    pub open: HashSet<u32>,
    pub selected: Option<Line>,
    /// Baris yang tampil, dihitung ulang bila `stale`.
    pub lines: Vec<Line>,
    /// Jumlah semua subfolder di bawah tiap folder.
    pub folders: Vec<u32>,
    pub stale: bool,
}

impl TreeView {
    /// Mulai dari hasil pindai baru: drive dibuka, yang lain tertutup.
    pub fn reset(&mut self, tree: &Tree, keep_open: bool) {
        if !keep_open {
            self.open = tree.roots.iter().copied().collect();
            self.selected = None;
        }
        let mut count = vec![0u32; tree.dirs.len()];
        // Anak selalu punya indeks lebih besar dari induknya.
        for i in (0..tree.dirs.len()).rev() {
            let p = tree.dirs[i].parent;
            if p != scan::NONE {
                count[p as usize] += count[i] + 1;
            }
        }
        self.folders = count;
        self.stale = true;
    }

    fn build(&mut self, tree: &Tree) {
        fn walk(tree: &Tree, open: &HashSet<u32>, id: u32, depth: u16, out: &mut Vec<Line>) {
            out.push(Line { dir: id, depth, files: false });
            if !open.contains(&id) {
                return;
            }
            let mut kids: Vec<u32> = tree.child_ids(id).collect();
            kids.sort_by_key(|&k| std::cmp::Reverse(tree.dirs[k as usize].size));
            let (own, n) = direct_files(tree, id);
            let mut files_done = n == 0;
            for k in kids {
                // Baris file disisipkan sesuai ukurannya, seperti folder lain.
                if !files_done && own >= tree.dirs[k as usize].size {
                    out.push(Line { dir: id, depth: depth + 1, files: true });
                    files_done = true;
                }
                walk(tree, open, k, depth + 1, out);
            }
            if !files_done {
                out.push(Line { dir: id, depth: depth + 1, files: true });
            }
        }
        self.lines.clear();
        let mut roots = tree.roots.clone();
        roots.sort_by_key(|&k| std::cmp::Reverse(tree.dirs[k as usize].size));
        for r in roots {
            walk(tree, &self.open, r, 0, &mut self.lines);
        }
        self.stale = false;
    }
}

/// Ukuran dan jumlah file yang langsung berada di dalam folder, tanpa subfolder.
fn direct_files(tree: &Tree, id: u32) -> (u64, u64) {
    let d = &tree.dirs[id as usize];
    let (size, files) = tree.children(id).iter().fold((0, 0), |(s, n), c| (s + c.size, n + c.files as u64));
    (d.size.saturating_sub(size), (d.files as u64).saturating_sub(files))
}

impl App {
    pub(super) fn page_tree(&mut self, ui: &mut Ui) {
        let mut r = ui.max_rect();
        let note = t!("Semua folder hasil pindai, terbesar dulu. Klik folder untuk membuka isinya.", "Every scanned folder, largest first. Click a folder to see what is inside.");
        let top = self.header(ui, &mut r, icon::FOLDER, pal().ink, t!("Pohon folder", "Folder tree"), note);
        let Some(res) = &self.result else { return };
        let tree = &res.tree;
        if self.tree.stale || self.tree.folders.len() != tree.dirs.len() {
            if self.tree.folders.len() != tree.dirs.len() {
                self.tree.reset(tree, false);
            }
            self.tree.build(tree);
        }

        // Tombol di kanan judul.
        let mut bar = Rect::from_min_max(pos2(top.right() - 360.0, top.top() + 6.0), pos2(top.right(), top.top() + 42.0));
        let picked = self.tree.selected;
        let mut open_path: Option<String> = None;
        if button(ui, cut_right(&mut bar, 180.0), "pohon explorer", Some(icon::OPEN), t!("Buka di Explorer", "Open in Explorer"), Look::Ghost, picked.is_some()).clicked() {
            open_path = picked.map(|l| tree.path(l.dir));
        }
        cut_right(&mut bar, 8.0);
        let mut collapse = false;
        if button(ui, cut_right(&mut bar, 150.0), "tutup semua", Some(icon::UP), t!("Tutup semua", "Collapse all"), Look::Ghost, self.tree.open.len() > tree.roots.len()).clicked() {
            collapse = true;
        }

        panel(ui.painter(), r);
        let mut r = Rect::from_min_max(r.min + vec2(1.0, 4.0), r.max - vec2(1.0, 13.0));
        let head = cut_top(&mut r, 36.0);
        // Kolom dihitung dari kanan; nama mengisi sisanya.
        let go_x = head.right() - 30.0;
        let wide = head.width() > 760.0;
        let folders_x = go_x - 30.0;
        let files_x = folders_x - if wide { 90.0 } else { 0.0 };
        let bar_w = if head.width() > 640.0 { 150.0 } else { 90.0 };
        // Kolom File butuh ruang untuk angka seperti 100.512; persen punya kolom sendiri.
        let pct_x = files_x - 92.0;
        let share_x = pct_x - 58.0 - bar_w;
        let size_x = share_x - 20.0;
        let p = ui.painter();
        let y = head.center().y;
        line(p, head.left() + 20.0, y, t!("Nama", "Name"), text(12.5), pal().muted, 200.0);
        line_right(p, size_x, y, t!("Ukuran", "Size"), text(12.5), pal().muted);
        line(p, share_x + 6.0, y, t!("% dari induk", "% of parent"), text(12.5), pal().muted, bar_w + 70.0);
        line_right(p, files_x, y, t!("File", "Files"), text(12.5), pal().muted);
        if wide {
            line_right(p, folders_x, y, t!("Folder", "Folders"), text(12.5), pal().muted);
        }
        p.hline(head.x_range(), head.bottom(), Stroke::new(1.0_f32, pal().line));

        // Keyboard: atas/bawah memilih, kanan membuka, kiri menutup atau naik, Enter membuka di Explorer.
        let lines = &self.tree.lines;
        let mut scroll_to = None;
        let mut toggle: Option<u32> = None;
        let mut select: Option<Line> = None;
        if ui.memory(|m| m.focused().is_none()) && self.dialog.is_none() && !lines.is_empty() {
            let at = picked.and_then(|s| lines.iter().position(|&l| l == s));
            let step = ui.input(|i| i.num_presses(Key::ArrowDown) as i64 - i.num_presses(Key::ArrowUp) as i64);
            if step != 0 {
                let to = (at.map_or(-1, |a| a as i64) + step).clamp(0, lines.len() as i64 - 1) as usize;
                select = Some(lines[to]);
                scroll_to = Some(to as f32);
            }
            if let Some(l) = picked.filter(|l| !l.files) {
                let open = self.tree.open.contains(&l.dir);
                if ui.input(|i| i.key_pressed(Key::ArrowRight)) && !open {
                    toggle = Some(l.dir);
                }
                if ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
                    let parent = tree.dirs[l.dir as usize].parent;
                    if open {
                        toggle = Some(l.dir);
                    } else if parent != scan::NONE {
                        select = Some(Line { dir: parent, depth: l.depth.saturating_sub(1), files: false });
                        scroll_to = lines.iter().position(|x| x.dir == parent && !x.files).map(|i| i as f32);
                    }
                }
            }
            if let Some(l) = picked {
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    open_path = Some(tree.path(l.dir));
                }
            }
        }

        let media = &self.media;
        let counts = &self.tree.folders;
        ui.scope_builder(egui::UiBuilder::new().max_rect(r).id_salt("pohon"), |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, ROW, lines.len(), |ui, range| {
                if let Some(to) = scroll_to {
                    let y = ui.min_rect().top() + (to - range.start as f32) * ROW;
                    ui.scroll_to_rect(Rect::from_min_size(pos2(ui.min_rect().left(), y), vec2(10.0, ROW)), None);
                }
                for &l in &lines[range] {
                    let (slot, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), egui::Sense::hover());
                    let d = &tree.dirs[l.dir as usize];
                    let root = d.parent == scan::NONE;
                    let (name, size, files, area) = if l.files {
                        let (own, n) = direct_files(tree, l.dir);
                        (f!("[{} file]", "[{} files]", fmt::count(n)), own, n, None)
                    } else {
                        let name = if root { tree.path(l.dir) } else { d.name.to_string() };
                        (name, d.size, d.files as u64, Some(area_of(tree, media, Some(l.dir))))
                    };
                    let color = area.map_or(pal().steel, |a| a.color());
                    let on = picked == Some(l);
                    let resp = row(ui, slot, ("pohon", l), on, color, &name);
                    if resp.clicked() {
                        select = Some(l);
                        if !l.files {
                            toggle = Some(l.dir);
                        }
                    }
                    let parent_size = if l.files { d.size } else if root { d.size } else { tree.dirs[d.parent as usize].size };
                    let share = if parent_size == 0 { 0.0 } else { size as f32 / parent_size as f32 };

                    let go = Rect::from_center_size(pos2(go_x + 8.0, slot.center().y), vec2(28.0, 26.0));
                    if !l.files && (on || resp.hovered()) {
                        if icon_button_id(ui, go, ("pohon buka", l.dir), icon::OPEN, t!("Buka di Explorer", "Open in Explorer"), true).clicked() {
                            open_path = Some(tree.path(l.dir));
                        }
                    }

                    let p = ui.painter();
                    let y = slot.center().y;
                    let x = slot.left() + 16.0 + l.depth as f32 * 20.0;
                    if !l.files && (!tree.children(l.dir).is_empty() || direct_files(tree, l.dir).1 > 0) {
                        let arrow = if self.tree.open.contains(&l.dir) { icon::SORT_DOWN } else { icon::RIGHT };
                        glyph(p, pos2(x + 6.0, y), arrow, 10.0, pal().muted);
                    }
                    let c = if l.files { icon::FILE } else if root { icon::DRIVE } else { icon::FOLDER };
                    glyph(p, pos2(x + 26.0, y), c, 15.0, color);
                    let weight = if l.depth == 0 { bold(14.0) } else { text(14.0) };
                    let ink = if l.files { pal().muted } else { pal().ink };
                    line(p, x + 42.0, y, &name, weight, ink, size_x - 110.0 - (x + 42.0));
                    line_right(p, size_x, y, &fmt::size(size), display(13.5), pal().ink);
                    let b = Rect::from_min_size(pos2(share_x + 6.0, y - 3.0), vec2(bar_w, 6.0));
                    meter(p, b, share, color);
                    let pct = fmt::decimal(format!("{:.1}%", share * 100.0));
                    line_right(p, pct_x, y, &pct, text(12.5), pal().muted);
                    line_right(p, files_x, y, &fmt::count(files), text(13.0), pal().muted);
                    if wide && !l.files {
                        line_right(p, folders_x, y, &fmt::count(counts[l.dir as usize] as u64), text(13.0), pal().muted);
                    }
                    p.hline(slot.x_range().shrink(14.0), slot.bottom(), Stroke::new(1.0_f32, pal().line.gamma_multiply(0.4)));
                }
            });
        });

        if let Some(l) = select {
            self.tree.selected = Some(l);
        }
        if let Some(dir) = toggle {
            if !self.tree.open.remove(&dir) {
                self.tree.open.insert(dir);
            }
            self.tree.stale = true;
        }
        if collapse {
            if let Some(res) = &self.result {
                self.tree.open = res.tree.roots.iter().copied().collect();
                // Pilihan di dalam folder yang ditutup dipindah ke drivenya.
                self.tree.selected = None;
            }
            self.tree.stale = true;
        }
        if let Some(path) = open_path {
            if !(win::exists(&path) && win::launch("explorer.exe", &format!("\"{path}\""), false)) && !reveal(&path) {
                let body = t!("Folder ini sudah tidak ada setelah pemindaian. Pindai ulang untuk memperbarui daftar.", "This folder was removed after the scan. Scan again to refresh the list.");
                self.dialog = Some(Dialog::notice(t!("Folder sudah tidak ada", "The folder is gone"), body.into(), pal().coral));
            }
        }
        if self.tree.stale {
            ui.ctx().request_repaint();
        }
    }
}
