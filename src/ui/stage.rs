//! Animasi besar: file yang tersedot ke dalam cincin, file yang terbang antar drive, dan layar pembuka.
//! Geraknya dihitung langsung dari waktu, jadi tidak ada keadaan yang perlu disimpan antar gambar.

use super::motion::*;
use super::theme::*;
use super::widgets::*;
use super::*;
use crate::rules::Kind;
use eframe::egui::{emath::TSTransform, epaint::Mesh, Painter, Pos2, Shape, Vec2};
use std::f32::consts::TAU;

type Look = (char, Color32);

/// Angka acak 0 sampai 1 yang selalu sama untuk masukan yang sama.
fn chance(i: u32, k: u32, salt: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA77) ^ salt.wrapping_mul(0xC2B2_AE3D);
    for m in [0x2C1B_3C6D, 0x297A_2D39] {
        x = (x ^ (x >> 15)).wrapping_mul(m);
    }
    ((x ^ (x >> 15)) >> 8) as f32 / (1 << 24) as f32
}

/// Rupa file yang ditampilkan: jenis yang benar-benar sudah ditemukan, atau campuran umum bila belum ada.
pub fn looks(found: u32) -> Vec<Look> {
    let mut v: Vec<Look> = Kind::ALL.iter().filter(|k| found & k.bit() != 0).map(|k| kind_look(*k)).collect();
    v.push((icon::FOLDER, pal().amber));
    if v.len() < 4 {
        v.extend([Kind::Document, Kind::Image, Kind::Audio, Kind::Archive, Kind::Log].map(kind_look));
    }
    v
}

/// Kartu kecil berisi ikon file. Ukurannya diubah lewat skala, jadi setiap ikon cukup dibuat sekali di memori.
fn tile(p: &Painter, at: Pos2, size: f32, look: Look, alpha: f32) {
    if alpha <= 0.01 || size < 2.0 {
        return;
    }
    let (c, color) = look;
    let r = Rect::from_center_size(at, Vec2::splat(size));
    let back = pal().panel.lerp_to_gamma(color, 1.6 * pal().tint);
    rounded(p, r, size * 0.28, back.gamma_multiply(alpha), Stroke::new(1.0_f32, color.gamma_multiply(0.35 * alpha)));
    const DRAWN: f32 = 20.0;
    let g = p.layout_no_wrap(c.to_string(), icons(DRAWN), color.gamma_multiply(alpha));
    let scale = size * 0.5 / DRAWN;
    let corner = at - g.size() * scale / 2.0;
    let mut s: Shape = egui::epaint::TextShape::new(Pos2::ZERO, g, color).into();
    s.transform(TSTransform::new(corner.to_vec2(), scale));
    p.add(s);
}

/// Cahaya lembut berbentuk lingkaran.
fn glow(p: &Painter, c: Pos2, radius: f32, color: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(c, color);
    const N: u32 = 56;
    for i in 0..N {
        m.colored_vertex(c + Vec2::angled(i as f32 / N as f32 * TAU) * radius, Color32::TRANSPARENT);
        m.add_triangle(0, 1 + i, 1 + (i + 1) % N);
    }
    p.add(m);
}

pub struct Swarm<'a> {
    pub center: Pos2,
    /// Jari-jari cincin yang menyerap, dan jarak file mulai terlihat.
    pub inner: f32,
    pub outer: f32,
    /// Detik sejak animasi dimulai.
    pub time: f32,
    pub looks: &'a [Look],
    pub count: u32,
    pub color: Color32,
    pub alpha: f32,
    /// Tempat tulisan. File memudar di dekatnya supaya tulisannya tetap terbaca.
    pub quiet: Rect,
}

impl Swarm<'_> {
    /// Semakin jauh dari cincin, lintasannya semakin lebar dan pipih mengikuti bentuk jendela.
    fn at(&self, angle: f32, radius: f32) -> Pos2 {
        let far = ((radius - self.inner) / (self.outer - self.inner)).clamp(0.0, 1.0);
        let d = Vec2::angled(angle) * radius;
        self.center + vec2(d.x * (1.0 + 0.55 * far), d.y * (1.0 - 0.42 * far))
    }

    /// File-file berputar masuk: pelan di luar, makin cepat dan makin kecil mendekati cincin.
    pub fn draw(&self, p: &Painter) {
        let a = self.alpha;
        let breath = 1.0 + 0.06 * (self.time * 1.7).sin();
        glow(p, self.center, self.inner * 2.1 * breath, self.color.gamma_multiply(if pal().dark { 0.20 } else { 0.13 } * a));

        // Lengan spiral tipis yang menunjukkan arah tarikan.
        for arm in 0..3 {
            let turn = arm as f32 / 3.0 * TAU + self.time * 0.55;
            let point = |q: f32| self.at(turn + 2.5 * q * q, self.outer + (self.inner + 6.0 - self.outer) * q);
            const N: usize = 30;
            for j in 0..N {
                let (q, next) = (j as f32 / N as f32, (j + 1) as f32 / N as f32);
                let fade = (q * std::f32::consts::PI).sin() * 0.34 * a;
                p.line_segment([point(q), point(next)], Stroke::new(1.0 + q, pal().faint.gamma_multiply(fade)));
            }
        }

        for i in 0..self.count {
            let period = 2.3 + 1.7 * chance(i, 0, 1);
            let life = self.time / period + chance(i, 0, 2);
            let (k, u) = (life.floor() as u32, life.fract());
            let path = |k: u32| (chance(i, k, 3) * TAU, self.outer * (0.80 + 0.28 * chance(i, k, 4)));
            let look = |k: u32| self.looks[(chance(i, k, 5) * self.looks.len() as f32) as usize % self.looks.len()];
            const SWIRL: f32 = 2.7;

            // Riak di cincin, tepat di tempat file sebelumnya terserap.
            if u < 0.24 && k > 0 && self.time > u * period {
                let t = u / 0.24;
                let at = (path(k - 1).0 + SWIRL + TAU / 4.0) / TAU;
                let half = 0.018 + 0.07 * ease(t);
                arc(p, self.center, self.inner + 7.0 * ease(t), 3.0 * (1.0 - t) + 0.5, at - half, at + half, look(k - 1).1.gamma_multiply(0.75 * (1.0 - t) * a));
            }

            let (start, far) = path(k);
            let place = |u: f32| self.at(start + SWIRL * u.powf(2.5), far + (self.inner - far) * u.powf(2.1));
            let here = look(k);
            let near = (self.quiet.distance_to_pos(place(u)) / 46.0).clamp(0.0, 1.0);
            let alpha = a * near * near * (u / 0.16).min(1.0) * ((1.0 - u) / 0.07).min(1.0);
            // Ekor yang memanjang saat file semakin cepat.
            if u > 0.3 {
                const N: usize = 8;
                for j in 0..N {
                    let (from, to) = (u - (j + 1) as f32 * 0.013, u - j as f32 * 0.013);
                    let fade = (1.0 - j as f32 / N as f32) * 0.42 * alpha * ((u - 0.3) / 0.4).min(1.0);
                    p.line_segment([place(from), place(to)], Stroke::new(2.4 * (1.0 - 0.5 * u), here.1.gamma_multiply(fade)));
                }
            }
            let size = (30.0 + 12.0 * chance(i, k, 6)) * (1.0 - 0.70 * u.powf(2.4));
            tile(p, place(u), size, here, alpha);
        }
    }
}

/// File terbang melengkung dari drive kiri ke drive kanan.
pub fn fly(p: &Painter, from: Pos2, to: Pos2, time: f32, looks: &[Look], moving: bool) {
    let rise = -0.34 * (to.x - from.x);
    let at = |u: f32, lane: f32| {
        let x = u * u * (3.0 - 2.0 * u);
        pos2(egui::lerp(from.x..=to.x, x), egui::lerp(from.y..=to.y, x) + rise * (0.75 + 0.35 * lane) * (x * std::f32::consts::PI).sin())
    };
    const N: usize = 44;
    for j in 0..N {
        let (a, b) = (j as f32 / N as f32, (j + 1) as f32 / N as f32);
        if j % 2 == 0 {
            p.line_segment([at(a, 0.5), at(b, 0.5)], Stroke::new(1.5_f32, pal().line));
        }
    }
    let count = 9;
    for i in 0..count {
        let life = if moving { time / 2.6 } else { 0.35 } + i as f32 / count as f32;
        let (k, u) = (life.floor() as u32, life.fract());
        let look = looks[(chance(i, k, 5) * looks.len() as f32) as usize % looks.len()];
        let size = 34.0 * (0.45 + 0.55 * (u * std::f32::consts::PI).sin());
        tile(p, at(u, chance(i, k, 7)), size, look, (u / 0.12).min(1.0) * ((1.0 - u) / 0.12).min(1.0));
    }
}

/// Gambar drive dengan batang isinya, untuk halaman pemindahan.
pub fn drive_mark(p: &Painter, c: Pos2, name: &str, used: f32, color: Color32) {
    let r = Rect::from_center_size(c, vec2(112.0, 92.0));
    rounded(p, r, 16.0, pal().panel, Stroke::new(1.0_f32, pal().line));
    glyph(p, c - vec2(0.0, 18.0), icon::DRIVE, 30.0, color);
    center(p, c + vec2(0.0, 12.0), name, bold(14.0), pal().ink);
    meter(p, Rect::from_center_size(c + vec2(0.0, 31.0), vec2(80.0, 5.0)), used, color);
}

// ---------------------------------------------------------------- toples pindai

/// Toples bulat berisi cairan pastel yang naik mengikuti kemajuan, bergelombang, dan berisi gelembung yang naik.
/// `level` 0 sampai 1 adalah tinggi cairannya.
pub fn jar(p: &Painter, c: Pos2, radius: f32, level: f32, time: f32, color: Color32) {
    let level = level.clamp(0.0, 1.0);
    let r = Rect::from_center_size(c, Vec2::splat(radius * 2.0));
    shadow(p, r, radius, 1.3);
    p.circle_filled(c, radius, pal().panel);
    let (back, front) = if pal().dark {
        (color.gamma_multiply(0.28), color.gamma_multiply(0.55))
    } else {
        (color.lerp_to_gamma(Color32::WHITE, 0.70), color.lerp_to_gamma(Color32::WHITE, 0.48))
    };
    let base = c.y + radius - 2.0 * radius * level;
    // Gelombang mengecil saat toples hampir kosong atau penuh, supaya cairannya tidak tumpah keluar.
    let calm = (level.min(1.0 - level) * 6.0).clamp(0.0, 1.0);
    let surface = |x: f32, amp: f32, k: f32, speed: f32, phase: f32| base + amp * calm * (x * k + time * speed + phase).sin();
    for (amp, k, speed, phase, tone) in [(5.0, 0.050, 1.7, 0.0, back), (6.0, 0.036, -2.3, 1.7, front)] {
        let mut m = Mesh::default();
        const N: u32 = 56;
        for i in 0..=N {
            let x = c.x - radius + 2.0 * radius * i as f32 / N as f32;
            let half = ((radius * radius - (x - c.x).powi(2)).max(0.0).sqrt() - 0.5).max(0.0);
            let top = surface(x, amp, k, speed, phase).clamp(c.y - half, c.y + half);
            m.colored_vertex(pos2(x, top), tone);
            m.colored_vertex(pos2(x, c.y + half), tone);
            if i > 0 {
                let b = 2 * i;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b + 1, b);
            }
        }
        p.add(m);
    }
    // Gelembung naik di dalam cairan dan hilang di permukaannya.
    for i in 0..10 {
        let x = c.x + (chance(i, 0, 8) - 0.5) * 1.3 * radius;
        let period = 1.5 + 1.4 * chance(i, 0, 9);
        let u = (time / period + chance(i, 0, 10)).fract();
        let y = c.y + radius - u * 2.0 * radius;
        let size = 1.8 + 3.2 * chance(i, 0, 11);
        let top = surface(x, 6.0, 0.036, -2.3, 1.7);
        if y > top + size + 2.0 && (pos2(x, y) - c).length() < radius - size - 3.0 {
            p.circle_stroke(pos2(x + 2.0 * (time * 3.0 + i as f32).sin(), y), size, Stroke::new(1.2_f32, Color32::WHITE.gamma_multiply(if pal().dark { 0.35 } else { 0.85 })));
        }
    }
    // Kilap kaca di kiri atas.
    p.add(Shape::ellipse_filled(c + vec2(-radius * 0.38, -radius * 0.48), vec2(radius * 0.22, radius * 0.10), Color32::WHITE.gamma_multiply(if pal().dark { 0.10 } else { 0.55 })));
    p.circle_stroke(c, radius, Stroke::new(1.0_f32, pal().line));
}

/// Busur tebal berujung bulat.
pub fn thick_arc(p: &Painter, c: Pos2, radius: f32, width: f32, upto: f32, color: Color32) {
    arc(p, c, radius, width, 0.0, 1.0, pal().track);
    if upto <= 0.0 {
        return;
    }
    let upto = upto.min(1.0);
    arc(p, c, radius, width, 0.0, upto, color);
    let at = |f: f32| c + Vec2::angled(f * TAU - TAU / 4.0) * radius;
    p.circle_filled(at(0.0), width / 2.0, color);
    p.circle_filled(at(upto), width / 2.0, color);
}

// ---------------------------------------------------------------- layar pembuka

/// Lama layar pembuka, dan kapan ia mulai membuka jalan ke jendela utama.
const SPLASH: f32 = 2.7;
const LEAVE: f32 = 2.15;
/// Saat lambang jatuh mendarat.
const LAND: f32 = 0.5;

/// Melewati sedikit lalu kembali, untuk kesan memantul.
fn overshoot(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.70158 * u.powi(3) + 1.70158 * u.powi(2)
}

/// Tulisan yang hurufnya meletup satu per satu dari bawah.
fn pop_word(p: &Painter, c: Pos2, s: &str, font: egui::FontId, color: Color32, t: f32, step: f32) {
    let widths: Vec<f32> = s.chars().map(|ch| p.layout_no_wrap(ch.to_string(), font.clone(), color).size().x).collect();
    let mut x = c.x - widths.iter().sum::<f32>() / 2.0;
    for (i, (ch, w)) in s.chars().zip(widths).enumerate() {
        let u = ((t - i as f32 * step) / 0.38).clamp(0.0, 1.0);
        if u > 0.0 {
            let g = p.layout_no_wrap(ch.to_string(), font.clone(), color.gamma_multiply((u * 2.5).min(1.0)));
            let scale = 0.35 + 0.65 * overshoot(u);
            let mid = pos2(x + w / 2.0, c.y + 18.0 * (1.0 - ease(u)));
            let corner = mid - g.size() * scale / 2.0;
            let mut shape: Shape = egui::epaint::TextShape::new(Pos2::ZERO, g, color).into();
            shape.transform(TSTransform::new(corner.to_vec2(), scale));
            p.add(shape);
        }
        x += w;
    }
}

impl App {
    /// Layar pembuka masih menutupi jendela utama.
    pub(super) fn opening(&self) -> bool {
        self.splash.is_some()
    }

    /// Gumpalan lambang jatuh, memantul gepeng, memercikkan bola pastel, lalu menulis huruf M. Nama aplikasi
    /// meletup per huruf, dan akhirnya lambangnya terbang ke tempatnya di sidebar.
    pub(super) fn show_splash(&mut self, ctx: &egui::Context) {
        let Some(at) = self.splash else { return };
        let skip = ctx.input(|i| i.pointer.any_pressed() || i.keys_down.iter().next().is_some());
        let t = at.elapsed().as_secs_f32();
        if t >= SPLASH || skip || !enabled(ctx) {
            self.splash = None;
            self.turned = Instant::now();
            self.filled = self.turned;
            ctx.request_repaint();
            return;
        }
        ctx.request_repaint();
        let full = ctx.content_rect();
        let area = egui::Area::new(egui::Id::new("pembuka")).order(egui::Order::Foreground).fixed_pos(full.min);
        area.show(ctx, |ui| {
            ui.allocate_rect(full, egui::Sense::click());
            let p = ui.painter();
            let leave = ease((t - LEAVE) / (SPLASH - LEAVE));
            let stay = 1.0 - leave;
            p.rect_filled(full, 0.0, pal().bg.gamma_multiply(stay));
            let c = full.center() - vec2(0.0, 70.0);
            const SIZE: f32 = 112.0;

            // Gelembung pastel di latar, meletup masuk lalu melayang naik pelan.
            for i in 0..18 {
                let born = 0.05 + 0.75 * chance(i, 1, 20);
                let u = ((t - born) / 0.45).clamp(0.0, 1.0);
                if u <= 0.0 {
                    continue;
                }
                let home = full.min + vec2(full.width() * (0.04 + 0.92 * chance(i, 1, 21)), full.height() * (0.06 + 0.88 * chance(i, 1, 22)));
                let at = home + vec2(10.0 * (t * 1.3 + i as f32).sin(), -16.0 * t);
                let radius = (12.0 + 46.0 * chance(i, 1, 23)) * overshoot(u);
                // Jauhkan dari lambang dan tulisan supaya keduanya tetap jelas.
                let near = ((at - c).length() / 260.0).clamp(0.0, 1.0);
                let tone = PASTEL[i as usize % PASTEL.len()];
                p.circle_filled(at, radius, tone.gamma_multiply(if pal().dark { 0.22 } else { 0.42 } * near * stay));
            }

            // Jatuh, mendarat, lalu bergoyang gepeng seperti tanah liat.
            let fall = (t / LAND).clamp(0.0, 1.0);
            let drop = -340.0 * (1.0 - fall).powi(2);
            let k = t - LAND;
            let squash = if k < 0.0 { -0.10 * fall } else { 0.26 * (-6.5 * k).exp() * (17.0 * k).cos() };
            let (sx, sy) = (1.0 + squash * stay, 1.0 - squash * stay);
            let floor = c.y + SIZE / 2.0;
            // Bayangan di lantai membesar saat lambang mendekat.
            let near = fall.powi(2);
            p.add(Shape::ellipse_filled(pos2(c.x, floor + 10.0), vec2(SIZE * 0.42 * (0.4 + 0.6 * near) * sx, 7.0 * near), Color32::from_black_alpha(if pal().dark { 90 } else { 26 }).gamma_multiply(stay)));

            if k > 0.0 {
                // Riak saat mendarat.
                let u = (k / 0.7).clamp(0.0, 1.0);
                if u < 1.0 {
                    p.circle_stroke(pos2(c.x, floor - SIZE * 0.3), SIZE * 0.55 + 150.0 * ease(u), Stroke::new(7.0 * (1.0 - u), pal().accent.gamma_multiply(0.5 * (1.0 - u) * stay)));
                }
                // Percikan bola pastel yang terlempar lalu jatuh.
                for i in 0..12 {
                    let a = std::f32::consts::PI * (1.05 + 0.9 * i as f32 / 11.0) + 0.15 * (chance(i, 2, 30) - 0.5);
                    let speed = 300.0 + 160.0 * chance(i, 2, 31);
                    let at = pos2(c.x, floor - 8.0) + Vec2::angled(a) * speed * k + vec2(0.0, 520.0 * k * k);
                    let fade = (1.0 - k / 1.1).clamp(0.0, 1.0);
                    if fade > 0.0 {
                        p.circle_filled(at, (5.0 + 5.0 * chance(i, 2, 32)) * (0.5 + 0.5 * fade), PASTEL[i as usize % PASTEL.len()].gamma_multiply(fade * stay));
                    }
                }
            }

            // Lambangnya: gepeng di lantai, lalu mengecil ke tempatnya di sudut kiri atas.
            let (w, h) = (SIZE * sx, SIZE * sy);
            let big = Rect::from_min_max(pos2(c.x - w / 2.0, floor - h + drop), pos2(c.x + w / 2.0, floor + drop));
            let home = mark_place(full);
            logo(p, Rect::from_min_max(big.min.lerp(home.min, leave), big.max.lerp(home.max, leave)), (t - 0.42) / 0.75);

            let fade = stay.powi(2);
            pop_word(p, pos2(c.x, floor + 58.0), "MarClean", display(40.0), pal().ink.gamma_multiply(fade), t - 0.85, 0.055);
            let words = ease((t - 1.45) / 0.35) * fade;
            center(p, pos2(c.x, floor + 100.0), t!("Menyiapkan aplikasi…", "Getting ready…"), text(14.5), pal().muted.gamma_multiply(words));
            // Tiga bola pemuat yang melompat bergantian.
            for i in 0..3 {
                let hop = ((t * 7.0 - i as f32 * 0.9).sin()).max(0.0) * 12.0;
                p.circle_filled(pos2(c.x + (i as f32 - 1.0) * 22.0, floor + 136.0 - hop), 6.5, PASTEL[i].gamma_multiply(words));
            }
        });
    }
}

/// Tempat lambang di sudut kiri atas jendela.
pub fn mark_place(full: Rect) -> Rect {
    Rect::from_center_size(full.min + vec2(46.0, 43.0), vec2(32.0, 32.0))
}

#[test]
fn file_selalu_berakhir_di_cincin() {
    let s = Swarm { center: pos2(100.0, 50.0), inner: 60.0, outer: 300.0, time: 0.0, looks: &[], count: 0, color: Color32::WHITE, alpha: 1.0, quiet: Rect::NOTHING };
    for i in 0..40 {
        let a = i as f32 * 0.37;
        assert!((s.at(a, 60.0).distance(s.center) - 60.0).abs() < 0.01);
        assert!((0.0..1.0).contains(&chance(i, i * 7, 3)));
    }
}
