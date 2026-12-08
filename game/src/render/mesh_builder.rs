//! Вспомогательный построитель low-poly 3D-мешей с вершинными цветами (`ATTRIBUTE_COLOR`)
//! для гибридного Bevy-рендера (`flowers`, `effects`, `characters`, `world`).

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Создаёт бесшовную 128x128 процедурную текстуру классического пластика Roblox со штырьками (Studs) и сглаженной фаской.
pub fn create_roblox_stud_plastic_texture() -> Image {
    let mut buf = vec![0u8; 128 * 128 * 4];
    for y in 0..128i32 {
        for x in 0..128i32 {
            let idx = ((y as usize) * 128 + (x as usize)) * 4;
            // 2x2 сетка штырьков в 128x128 (шаг 64px)
            let lx = (x % 64) as f32 + 0.5 - 32.0;
            let ly = (y % 64) as f32 + 0.5 - 32.0;
            let dist = (lx * lx + ly * ly).sqrt();
            let seam = (x % 64 == 0) || (y % 64 == 0);
            let mut val: f32 = if seam { 235.0 } else { 246.0 };

            // Внешнее кольцо тени/блика вокруг штырька (r = 16..20.5)
            let ring_cov = ((dist - 15.5).min(20.8 - dist)).clamp(0.0, 1.0);
            if ring_cov > 0.0 {
                let rim_v = if lx + ly < -1.0 { 255.0 } else { 218.0 };
                val = val * (1.0 - ring_cov) + rim_v * ring_cov;
            }
            // Верхняя платообразная грань штырька (r < 16.0)
            let top_cov = (16.0 - dist + 0.5).clamp(0.0, 1.0);
            if top_cov > 0.0 {
                let top_v = 244.0 - ((lx + ly) * 0.35).clamp(-10.0, 10.0);
                // Тонкая центральная метка внутри штырька (r = 6..7.5)
                let inner_ring = (1.2 - (dist - 7.0).abs()).clamp(0.0, 1.0);
                let final_top = top_v * (1.0 - inner_ring * 0.35) + 232.0 * (inner_ring * 0.35);
                val = val * (1.0 - top_cov) + final_top * top_cov;
            }
            let u = val.round().clamp(0.0, 255.0) as u8;
            buf[idx..idx + 4].copy_from_slice(&[u, u, u, 255]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut desc = ImageSamplerDescriptor::linear();
    desc.address_mode_u = ImageAddressMode::Repeat;
    desc.address_mode_v = ImageAddressMode::Repeat;
    img.sampler = ImageSampler::Descriptor(desc);
    img
}

/// Создаёт бесшовную 128x128 текстуру матового/гладкого пластика Roblox (SmoothPlastic) с деликатным микро-шумом.
pub fn create_roblox_smooth_plastic_texture() -> Image {
    let mut buf = vec![0u8; 128 * 128 * 4];
    for y in 0..128u32 {
        for x in 0..128u32 {
            let idx = ((y as usize) * 128 + (x as usize)) * 4;
            let h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263)) ^ 0x5BF0_3635;
            let noise = ((h >> 24) & 7) as u8;
            let v = 248_u8.saturating_add(noise.min(7));
            buf[idx..idx + 4].copy_from_slice(&[v, v, v, 255]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut desc = ImageSamplerDescriptor::linear();
    desc.address_mode_u = ImageAddressMode::Repeat;
    desc.address_mode_v = ImageAddressMode::Repeat;
    img.sampler = ImageSampler::Descriptor(desc);
    img
}

/// Создаёт бесшовную 128x128 текстуру шлифованного металла Roblox (Metal) с анизотропными бликами.
pub fn create_roblox_metal_texture() -> Image {
    let mut buf = vec![0u8; 128 * 128 * 4];
    for y in 0..128u32 {
        for x in 0..128u32 {
            let idx = ((y as usize) * 128 + (x as usize)) * 4;
            let wave = (((y as f32) * 0.24 + (x as f32) * 0.049).sin() * 0.5 + 0.5) * 14.0;
            let streak = (((y * 5 + x / 8) % 24) as i32 - 12).abs() as f32;
            let h = x.wrapping_mul(265_443_576).wrapping_add(y.wrapping_mul(159_733_467));
            let grain = ((h >> 26) & 5) as f32;
            let v = (222.0 + wave + streak * 0.8 + grain).round().clamp(210.0, 255.0) as u8;
            buf[idx..idx + 4].copy_from_slice(&[v, v, v, 255]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut desc = ImageSamplerDescriptor::linear();
    desc.address_mode_u = ImageAddressMode::Repeat;
    desc.address_mode_v = ImageAddressMode::Repeat;
    img.sampler = ImageSampler::Descriptor(desc);
    img
}

/// Создаёт бесшовную 128x128 текстуру фактурного дерева / коры с мягкими годовыми волокнами.
pub fn create_roblox_wood_texture() -> Image {
    let mut buf = vec![0u8; 128 * 128 * 4];
    for y in 0..128u32 {
        for x in 0..128u32 {
            let idx = ((y as usize) * 128 + (x as usize)) * 4;
            let fx = (x as f32) * 0.09817;
            let fy = (y as f32) * 0.04908;
            let grain = ((fx * 2.0 + fy.sin() * 1.4).sin() * 0.5 + 0.5) * 20.0;
            let seam = if x % 32 == 0 { -16.0 } else { 0.0 };
            let v = (232.0 + grain + seam).round().clamp(198.0, 255.0) as u8;
            buf[idx..idx + 4].copy_from_slice(&[v, v.saturating_sub(2), v.saturating_sub(4), 255]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let mut desc = ImageSamplerDescriptor::linear();
    desc.address_mode_u = ImageAddressMode::Repeat;
    desc.address_mode_v = ImageAddressMode::Repeat;
    img.sampler = ImageSampler::Descriptor(desc);
    img
}

/// Индексированный буфер вершин с позициями, нормалями и линейными вершинными цветами.
#[derive(Debug, Default, Clone)]
pub struct ColorMeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl ColorMeshBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub fn color_rgba(color: Color) -> [f32; 4] {
        LinearRgba::from(color).to_f32_array()
    }

    /// Применяет мягкое полусферное тёпло-солнечное и прохладно-теневое затенение по нормали для 3D-объёмов.
    #[inline]
    pub fn lit_color(color: Color, normal: Vec3) -> Color {
        let l = LinearRgba::from(color);
        if l.alpha < 0.99 {
            return color;
        }
        let sun = Vec3::new(0.35, 0.85, 0.40).normalize();
        let n = normal.normalize_or_zero();
        let hemi = (n.y * 0.5 + 0.5).clamp(0.0, 1.0);
        let ndotl = n.dot(sun).clamp(-1.0, 1.0);
        let shade = (0.85 + 0.14 * hemi + 0.09 * ndotl.max(0.0)).clamp(0.80, 1.12);
        let warm_r = 1.0 + 0.03 * ndotl.max(0.0);
        let warm_g = 1.0 + 0.015 * ndotl.max(0.0);
        let cool_b = 1.0 + 0.04 * (-ndotl).max(0.0);
        Color::LinearRgba(LinearRgba::new(
            (l.red * shade * warm_r).clamp(0.0, 1.0),
            (l.green * shade * warm_g).clamp(0.0, 1.0),
            (l.blue * shade * cool_b).clamp(0.0, 1.0),
            l.alpha,
        ))
    }

    /// Добавляет треугольник с автоматической tri-planar проекцией UV (для процедурных текстур Roblox),
    /// гарантируя направление нормали близкое к `outward_hint`.
    pub fn push_tri_oriented(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        outward_hint: Vec3,
        color: Color,
    ) {
        let n = (b - a).cross(c - a);
        let ax = n.x.abs();
        let ay = n.y.abs();
        let az = n.z.abs();
        let uv_scale = 0.55;
        let project = |p: Vec3| -> [f32; 2] {
            if ay >= ax && ay >= az {
                [p.x * uv_scale, p.z * uv_scale]
            } else if ax >= az {
                [p.z * uv_scale, p.y * uv_scale]
            } else {
                [p.x * uv_scale, p.y * uv_scale]
            }
        };
        self.push_tri_oriented_uv(
            a,
            b,
            c,
            project(a),
            project(b),
            project(c),
            outward_hint,
            color,
        );
    }

    /// Добавляет треугольник с явными UV-координатами и автоматической корректировкой порядка обхода.
    #[allow(clippy::too_many_arguments)]
    pub fn push_tri_oriented_uv(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        uv_a: [f32; 2],
        uv_b: [f32; 2],
        uv_c: [f32; 2],
        outward_hint: Vec3,
        color: Color,
    ) {
        let mut ab = b - a;
        let mut ac = c - a;
        let mut n = ab.cross(ac);
        let (vb, vc, uvb, uvc) = if n.dot(outward_hint) < 0.0 {
            ab = c - a;
            ac = b - a;
            n = ab.cross(ac);
            (c, b, uv_c, uv_b)
        } else {
            (b, c, uv_b, uv_c)
        };
        let n_arr = n.normalize_or_zero().to_array();
        let c_arr = Self::color_rgba(color);
        let base = self.positions.len() as u32;
        self.positions
            .extend_from_slice(&[a.to_array(), vb.to_array(), vc.to_array()]);
        self.normals.extend_from_slice(&[n_arr, n_arr, n_arr]);
        self.uvs.extend_from_slice(&[uv_a, uvb, uvc]);
        self.colors.extend_from_slice(&[c_arr, c_arr, c_arr]);
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// Добавляет четырёхугольник `(a, b, c, d)` в порядке обхода с желаемой нормалью `outward_hint`.
    pub fn push_quad_oriented(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        outward_hint: Vec3,
        color: Color,
    ) {
        self.push_tri_oriented(a, b, c, outward_hint, color);
        self.push_tri_oriented(a, c, d, outward_hint, color);
    }

    /// Добавляет четырёхугольник `(a, b, c, d)` с явными UV-координатами.
    #[allow(clippy::too_many_arguments)]
    pub fn push_quad_oriented_uv(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        uv_a: [f32; 2],
        uv_b: [f32; 2],
        uv_c: [f32; 2],
        uv_d: [f32; 2],
        outward_hint: Vec3,
        color: Color,
    ) {
        self.push_tri_oriented_uv(a, b, c, uv_a, uv_b, uv_c, outward_hint, color);
        self.push_tri_oriented_uv(a, c, d, uv_a, uv_c, uv_d, outward_hint, color);
    }

    /// Добавляет куб с текстурированной верхней гранью (`+Y` получает UV `0.015..0.968`)
    /// и вершинным цветом стенок (`UV = [0.992, 0.992]` на белый угловой тексель).
    pub fn push_textured_top_box(
        &mut self,
        center: Vec3,
        size: Vec3,
        side_col: Color,
        top_col: Color,
    ) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let p000 = center + Vec3::new(-hx, -hy, -hz);
        let p100 = center + Vec3::new(hx, -hy, -hz);
        let p110 = center + Vec3::new(hx, hy, -hz);
        let p010 = center + Vec3::new(-hx, hy, -hz);
        let p001 = center + Vec3::new(-hx, -hy, hz);
        let p101 = center + Vec3::new(hx, -hy, hz);
        let p111 = center + Vec3::new(hx, hy, hz);
        let p011 = center + Vec3::new(-hx, hy, hz);

        let white_uv = [0.992, 0.992];
        // Верхняя грань с изображением цветка (область 62x62 без белого углового пикселя)
        self.push_quad_oriented_uv(
            p010,
            p110,
            p111,
            p011,
            [0.015, 0.015],
            [0.968, 0.015],
            [0.968, 0.968],
            [0.015, 0.968],
            Vec3::Y,
            Self::lit_color(top_col, Vec3::Y),
        );
        // Низ и боковые стенки
        self.push_quad_oriented_uv(
            p001,
            p101,
            p100,
            p000,
            white_uv,
            white_uv,
            white_uv,
            white_uv,
            Vec3::NEG_Y,
            Self::lit_color(side_col, Vec3::NEG_Y),
        );
        self.push_quad_oriented_uv(
            p001,
            p011,
            p111,
            p101,
            white_uv,
            white_uv,
            white_uv,
            white_uv,
            Vec3::Z,
            Self::lit_color(side_col, Vec3::Z),
        );
        self.push_quad_oriented_uv(
            p100,
            p110,
            p010,
            p000,
            white_uv,
            white_uv,
            white_uv,
            white_uv,
            Vec3::NEG_Z,
            Self::lit_color(side_col, Vec3::NEG_Z),
        );
        self.push_quad_oriented_uv(
            p101,
            p111,
            p110,
            p100,
            white_uv,
            white_uv,
            white_uv,
            white_uv,
            Vec3::X,
            Self::lit_color(side_col, Vec3::X),
        );
        self.push_quad_oriented_uv(
            p000,
            p010,
            p011,
            p001,
            white_uv,
            white_uv,
            white_uv,
            white_uv,
            Vec3::NEG_X,
            Self::lit_color(side_col, Vec3::NEG_X),
        );
    }

    /// Добавляет сплошной куб со всеми гранями на `white_uv = [0.992, 0.992]` для ступенчатых травяных пьедесталов.
    pub fn push_solid_white_uv_box(&mut self, center: Vec3, size: Vec3, color: Color) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let p000 = center + Vec3::new(-hx, -hy, -hz);
        let p100 = center + Vec3::new(hx, -hy, -hz);
        let p110 = center + Vec3::new(hx, hy, -hz);
        let p010 = center + Vec3::new(-hx, hy, -hz);
        let p001 = center + Vec3::new(-hx, -hy, hz);
        let p101 = center + Vec3::new(hx, -hy, hz);
        let p111 = center + Vec3::new(hx, hy, hz);
        let p011 = center + Vec3::new(-hx, hy, hz);
        let w = [0.992, 0.992];

        self.push_quad_oriented_uv(p010, p110, p111, p011, w, w, w, w, Vec3::Y, Self::lit_color(color, Vec3::Y));
        self.push_quad_oriented_uv(p001, p101, p100, p000, w, w, w, w, Vec3::NEG_Y, Self::lit_color(color, Vec3::NEG_Y));
        self.push_quad_oriented_uv(p001, p011, p111, p101, w, w, w, w, Vec3::Z, Self::lit_color(color, Vec3::Z));
        self.push_quad_oriented_uv(p100, p110, p010, p000, w, w, w, w, Vec3::NEG_Z, Self::lit_color(color, Vec3::NEG_Z));
        self.push_quad_oriented_uv(p101, p111, p110, p100, w, w, w, w, Vec3::X, Self::lit_color(color, Vec3::X));
        self.push_quad_oriented_uv(p000, p010, p011, p001, w, w, w, w, Vec3::NEG_X, Self::lit_color(color, Vec3::NEG_X));
    }

    /// Добавляет кубический блок цветка со скошенной фаской по верхнему периметру:
    /// плоская верхняя коронка `+Y` получает цветочные UV (`0.015..0.968`), а 4 фаски
    /// и 4 боковые стенки используют `white_uv = [0.992, 0.992]` с полусферным затенением `side_col`.
    pub fn push_beveled_textured_top_box(
        &mut self,
        center: Vec3,
        size: Vec3,
        bevel: f32,
        side_col: Color,
        top_col: Color,
    ) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let b = bevel.max(0.0).min(hx * 0.35).min(hz * 0.35).min(hy * 0.48);
        if b <= 1e-5 {
            self.push_textured_top_box(center, size, side_col, top_col);
            return;
        }

        let ix = hx - b;
        let iz = hz - b;
        let y_top = hy;
        let y_sh = hy - b;
        let y_bot = -hy;

        // Верхняя плоская грань (внутренний прямоугольник)
        let t00 = center + Vec3::new(-ix, y_top, -iz);
        let t10 = center + Vec3::new(ix, y_top, -iz);
        let t11 = center + Vec3::new(ix, y_top, iz);
        let t01 = center + Vec3::new(-ix, y_top, iz);

        // Внешний плечевой пояс под фаской
        let s00 = center + Vec3::new(-hx, y_sh, -hz);
        let s10 = center + Vec3::new(hx, y_sh, -hz);
        let s11 = center + Vec3::new(hx, y_sh, hz);
        let s01 = center + Vec3::new(-hx, y_sh, hz);

        // Нижнее основание
        let b00 = center + Vec3::new(-hx, y_bot, -hz);
        let b10 = center + Vec3::new(hx, y_bot, -hz);
        let b11 = center + Vec3::new(hx, y_bot, hz);
        let b01 = center + Vec3::new(-hx, y_bot, hz);

        let white_uv = [0.992, 0.992];

        // +Y текстурированная шапка цветка
        self.push_quad_oriented_uv(
            t00,
            t10,
            t11,
            t01,
            [0.015, 0.015],
            [0.968, 0.015],
            [0.968, 0.968],
            [0.015, 0.968],
            Vec3::Y,
            Self::lit_color(top_col, Vec3::Y),
        );

        // 4 верхние скошенные фаски (плавно ловят свет)
        let bevel_side = Self::shade_color(side_col, 1.06);
        for (a, b_pt, c, d, n_hint) in [
            (s00, s10, t10, t00, Vec3::new(0.0, 1.0, -1.0)),
            (s11, s01, t01, t11, Vec3::new(0.0, 1.0, 1.0)),
            (s10, s11, t11, t10, Vec3::new(1.0, 1.0, 0.0)),
            (s01, s00, t00, t01, Vec3::new(-1.0, 1.0, 0.0)),
        ] {
            self.push_quad_oriented_uv(
                a,
                b_pt,
                c,
                d,
                white_uv,
                white_uv,
                white_uv,
                white_uv,
                n_hint,
                Self::lit_color(bevel_side, n_hint),
            );
        }

        // Низ (-Y)
        self.push_quad_oriented_uv(
            b01,
            b11,
            b10,
            b00,
            white_uv,
            white_uv,
            white_uv,
            white_uv,
            Vec3::NEG_Y,
            Self::lit_color(side_col, Vec3::NEG_Y),
        );

        // 4 вертикальные стенки
        for (a, b_pt, c, d, n_hint) in [
            (b01, s01, s11, b11, Vec3::Z),
            (b10, s10, s00, b00, Vec3::NEG_Z),
            (b11, s11, s10, b10, Vec3::X),
            (b00, s00, s01, b01, Vec3::NEG_X),
        ] {
            self.push_quad_oriented_uv(
                a,
                b_pt,
                c,
                d,
                white_uv,
                white_uv,
                white_uv,
                white_uv,
                n_hint,
                Self::lit_color(side_col, n_hint),
            );
        }
    }

    /// Добавляет параллелепипед со скруглённым ощущением или строгий `Cuboid`, центрированный по `center`.
    pub fn push_box(&mut self, center: Vec3, size: Vec3, color: Color) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let p000 = center + Vec3::new(-hx, -hy, -hz);
        let p100 = center + Vec3::new(hx, -hy, -hz);
        let p110 = center + Vec3::new(hx, hy, -hz);
        let p010 = center + Vec3::new(-hx, hy, -hz);
        let p001 = center + Vec3::new(-hx, -hy, hz);
        let p101 = center + Vec3::new(hx, -hy, hz);
        let p111 = center + Vec3::new(hx, hy, hz);
        let p011 = center + Vec3::new(-hx, hy, hz);

        // Верх / низ
        self.push_quad_oriented(p010, p110, p111, p011, Vec3::Y, Self::lit_color(color, Vec3::Y));
        self.push_quad_oriented(p001, p101, p100, p000, Vec3::NEG_Y, Self::lit_color(color, Vec3::NEG_Y));
        // Перед (+Z) / зад (-Z)
        self.push_quad_oriented(p001, p011, p111, p101, Vec3::Z, Self::lit_color(color, Vec3::Z));
        self.push_quad_oriented(p100, p110, p010, p000, Vec3::NEG_Z, Self::lit_color(color, Vec3::NEG_Z));
        // Право (+X) / лево (-X)
        self.push_quad_oriented(p101, p111, p110, p100, Vec3::X, Self::lit_color(color, Vec3::X));
        self.push_quad_oriented(p000, p010, p011, p001, Vec3::NEG_X, Self::lit_color(color, Vec3::NEG_X));
    }

    /// Добавляет ориентированный параллелепипед (`yaw_rad` вокруг Y, `pitch_rad` вокруг локального Z)
    /// с автоматическим освещением всех 6 граней по повёрнутым нормалям.
    pub fn push_rotated_box(
        &mut self,
        center: Vec3,
        size: Vec3,
        yaw_rad: f32,
        pitch_rad: f32,
        color: Color,
    ) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let rot = Quat::from_rotation_y(yaw_rad) * Quat::from_rotation_z(pitch_rad);
        let xf = |x: f32, y: f32, z: f32| center + rot * Vec3::new(x, y, z);

        let p000 = xf(-hx, -hy, -hz);
        let p100 = xf(hx, -hy, -hz);
        let p110 = xf(hx, hy, -hz);
        let p010 = xf(-hx, hy, -hz);
        let p001 = xf(-hx, -hy, hz);
        let p101 = xf(hx, -hy, hz);
        let p111 = xf(hx, hy, hz);
        let p011 = xf(-hx, hy, hz);

        let ny = (rot * Vec3::Y).normalize_or_zero();
        let nny = -ny;
        let nz = (rot * Vec3::Z).normalize_or_zero();
        let nnz = -nz;
        let nx = (rot * Vec3::X).normalize_or_zero();
        let nnx = -nx;

        self.push_quad_oriented(p010, p110, p111, p011, ny, Self::lit_color(color, ny));
        self.push_quad_oriented(p001, p101, p100, p000, nny, Self::lit_color(color, nny));
        self.push_quad_oriented(p001, p011, p111, p101, nz, Self::lit_color(color, nz));
        self.push_quad_oriented(p100, p110, p010, p000, nnz, Self::lit_color(color, nnz));
        self.push_quad_oriented(p101, p111, p110, p100, nx, Self::lit_color(color, nx));
        self.push_quad_oriented(p000, p010, p011, p001, nnx, Self::lit_color(color, nnx));
    }

    /// Добавляет вертикальный low-poly цилиндр (или усечённый конус) от `y0` до `y1`.
    pub fn push_tapered_cylinder(
        &mut self,
        center_xz: Vec2,
        y0: f32,
        y1: f32,
        r_bottom: f32,
        r_top: f32,
        segments: usize,
        color: Color,
        cap_top: bool,
    ) {
        let segs = segments.max(3);
        let c_top = Vec3::new(center_xz.x, y1, center_xz.y);
        let c_bot = Vec3::new(center_xz.x, y0, center_xz.y);
        let top_col = Self::lit_color(color, Vec3::Y);
        let bot_col = Self::lit_color(color, Vec3::NEG_Y);
        for i in 0..segs {
            let a0 = (i as f32) * std::f32::consts::TAU / (segs as f32);
            let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segs as f32);
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();

            let b0 = Vec3::new(center_xz.x + c0 * r_bottom, y0, center_xz.y + s0 * r_bottom);
            let b1 = Vec3::new(center_xz.x + c1 * r_bottom, y0, center_xz.y + s1 * r_bottom);
            let t0 = Vec3::new(center_xz.x + c0 * r_top, y1, center_xz.y + s0 * r_top);
            let t1 = Vec3::new(center_xz.x + c1 * r_top, y1, center_xz.y + s1 * r_top);

            let mid_ang = (a0 + a1) * 0.5;
            let outward = Vec3::new(mid_ang.cos(), 0.25, mid_ang.sin());
            self.push_quad_oriented(b0, t0, t1, b1, outward, Self::lit_color(color, outward));
            if cap_top && r_top > 0.0001 {
                self.push_tri_oriented(c_top, t1, t0, Vec3::Y, top_col);
            }
            if r_bottom > 0.0001 {
                self.push_tri_oriented(c_bot, b0, b1, Vec3::NEG_Y, bot_col);
            }
        }
    }

    /// Добавляет фасочный 3D-параллелепипед (`chamfer`-скругление всех 12 рёбер и 8 углов).
    pub fn push_beveled_box(&mut self, center: Vec3, size: Vec3, chamfer: f32, color: Color) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let c = chamfer.max(0.0).min(hx * 0.42).min(hy * 0.42).min(hz * 0.42);
        if c <= 1e-5 {
            self.push_box(center, size, color);
            return;
        }
        let ix = hx - c;
        let iy = hy - c;
        let iz = hz - c;

        let vx = |sx: f32, sy: f32, sz: f32| center + Vec3::new(sx * hx, sy * iy, sz * iz);
        let vy = |sx: f32, sy: f32, sz: f32| center + Vec3::new(sx * ix, sy * hy, sz * iz);
        let vz = |sx: f32, sy: f32, sz: f32| center + Vec3::new(sx * ix, sy * iy, sz * hz);

        // 6 основных граней
        self.push_quad_oriented(vy(-1.0, 1.0, -1.0), vy(1.0, 1.0, -1.0), vy(1.0, 1.0, 1.0), vy(-1.0, 1.0, 1.0), Vec3::Y, Self::lit_color(color, Vec3::Y));
        self.push_quad_oriented(vy(-1.0, -1.0, 1.0), vy(1.0, -1.0, 1.0), vy(1.0, -1.0, -1.0), vy(-1.0, -1.0, -1.0), Vec3::NEG_Y, Self::lit_color(color, Vec3::NEG_Y));
        self.push_quad_oriented(vz(-1.0, -1.0, 1.0), vz(-1.0, 1.0, 1.0), vz(1.0, 1.0, 1.0), vz(1.0, -1.0, 1.0), Vec3::Z, Self::lit_color(color, Vec3::Z));
        self.push_quad_oriented(vz(1.0, -1.0, -1.0), vz(1.0, 1.0, -1.0), vz(-1.0, 1.0, -1.0), vz(-1.0, -1.0, -1.0), Vec3::NEG_Z, Self::lit_color(color, Vec3::NEG_Z));
        self.push_quad_oriented(vx(1.0, -1.0, 1.0), vx(1.0, 1.0, 1.0), vx(1.0, 1.0, -1.0), vx(1.0, -1.0, -1.0), Vec3::X, Self::lit_color(color, Vec3::X));
        self.push_quad_oriented(vx(-1.0, -1.0, -1.0), vx(-1.0, 1.0, -1.0), vx(-1.0, 1.0, 1.0), vx(-1.0, -1.0, 1.0), Vec3::NEG_X, Self::lit_color(color, Vec3::NEG_X));

        // 12 фасок на рёбрах и 8 угловых треугольников
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                let n_edge = Vec3::new(sx, sy, 0.0);
                self.push_quad_oriented(
                    vx(sx, sy, -1.0),
                    vx(sx, sy, 1.0),
                    vy(sx, sy, 1.0),
                    vy(sx, sy, -1.0),
                    n_edge,
                    Self::lit_color(color, n_edge),
                );
                for sz in [-1.0_f32, 1.0] {
                    let n_corner = Vec3::new(sx, sy, sz);
                    self.push_tri_oriented(
                        vx(sx, sy, sz),
                        vy(sx, sy, sz),
                        vz(sx, sy, sz),
                        n_corner,
                        Self::lit_color(color, n_corner),
                    );
                }
            }
            for sz in [-1.0_f32, 1.0] {
                let n_edge = Vec3::new(sx, 0.0, sz);
                self.push_quad_oriented(
                    vx(sx, -1.0, sz),
                    vx(sx, 1.0, sz),
                    vz(sx, 1.0, sz),
                    vz(sx, -1.0, sz),
                    n_edge,
                    Self::lit_color(color, n_edge),
                );
            }
        }
        for sy in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                let n_edge = Vec3::new(0.0, sy, sz);
                self.push_quad_oriented(
                    vy(-1.0, sy, sz),
                    vy(1.0, sy, sz),
                    vz(1.0, sy, sz),
                    vz(-1.0, sy, sz),
                    n_edge,
                    Self::lit_color(color, n_edge),
                );
            }
        }
    }

    /// Добавляет ориентированный 3D-сегмент конечности/рога/хвоста между точками `a` и `b` с закруглёнными торцами.
    pub fn push_capsule_segment(
        &mut self,
        a: Vec3,
        b: Vec3,
        r_a: f32,
        r_b: f32,
        segments: usize,
        color: Color,
    ) {
        let diff = b - a;
        let len = diff.length();
        if len <= 1e-5 {
            self.push_oriented_ellipsoid(a, Vec3::splat(r_a.max(r_b)), 0.0, 0.0, 0.0, 2, segments.max(6), color);
            return;
        }
        let dir = diff / len;
        let rot = Quat::from_rotation_arc(Vec3::Y, dir);
        let segs = segments.max(6);
        let apex_a = a - dir * (r_a * 0.42);
        let apex_b = b + dir * (r_b * 0.42);

        for i in 0..segs {
            let t0 = (i as f32) * std::f32::consts::TAU / (segs as f32);
            let t1 = ((i + 1) as f32) * std::f32::consts::TAU / (segs as f32);
            let (s0, c0) = t0.sin_cos();
            let (s1, c1) = t1.sin_cos();
            let dir0 = rot * Vec3::new(c0, 0.0, s0);
            let dir1 = rot * Vec3::new(c1, 0.0, s1);

            let p_a0 = a + dir0 * r_a;
            let p_a1 = a + dir1 * r_a;
            let p_b0 = b + dir0 * r_b;
            let p_b1 = b + dir1 * r_b;

            let mid = (dir0 + dir1) * 0.5;
            self.push_quad_oriented(p_a0, p_b0, p_b1, p_a1, mid, Self::lit_color(color, mid));
            if r_a > 0.0001 {
                self.push_tri_oriented(apex_a, p_a0, p_a1, -dir, Self::lit_color(color, -dir));
            }
            if r_b > 0.0001 {
                self.push_tri_oriented(apex_b, p_b1, p_b0, dir, Self::lit_color(color, dir));
            }
        }
    }

    /// Добавляет приплюснутый эллиптический диск/лепесток в локальной системе, повернутый по `yaw` и `pitch`.
    pub fn push_oriented_ellipsoid(
        &mut self,
        center: Vec3,
        radii: Vec3,
        yaw: f32,
        pitch: f32,
        roll: f32,
        rings: usize,
        sectors: usize,
        color: Color,
    ) {
        let r_cnt = rings.max(2);
        let s_cnt = sectors.max(4);
        let rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

        let pt = |u_idx: usize, v_idx: usize| -> Vec3 {
            let theta = (u_idx as f32) * std::f32::consts::PI / (r_cnt as f32);
            let phi = (v_idx as f32) * std::f32::consts::TAU / (s_cnt as f32);
            let st = theta.sin();
            let ct = theta.cos();
            let local = Vec3::new(
                radii.x * st * phi.cos(),
                radii.y * ct,
                radii.z * st * phi.sin(),
            );
            center + rot * local
        };

        for u in 0..r_cnt {
            for v in 0..s_cnt {
                let p00 = pt(u, v);
                let p10 = pt(u + 1, v);
                let p11 = pt(u + 1, v + 1);
                let p01 = pt(u, v + 1);
                let out = ((p00 + p10 + p11 + p01) * 0.25) - center;
                let shaded = Self::lit_color(color, out);
                if u == 0 {
                    self.push_tri_oriented(p00, p11, p10, out, shaded);
                } else if u + 1 == r_cnt {
                    self.push_tri_oriented(p00, p01, p10, out, shaded);
                } else {
                    self.push_quad_oriented(p00, p01, p11, p10, out, shaded);
                }
            }
        }
    }

    /// Добавляет звездообразную плоскую/объёмную корону-многоугольник с чередующимися радиусами.
    pub fn push_star_prism(
        &mut self,
        center: Vec3,
        points_count: usize,
        outer_r: f32,
        inner_r: f32,
        height: f32,
        angle_offset: f32,
        color: Color,
        side_color: Color,
    ) {
        let n = points_count.max(4);
        let hy = height * 0.5;
        let top_c = center + Vec3::new(0.0, hy, 0.0);
        let bot_c = center - Vec3::new(0.0, hy, 0.0);
        let top_col = Self::lit_color(color, Vec3::Y);
        let bot_col = Self::lit_color(side_color, Vec3::NEG_Y);

        for i in 0..n {
            let a0 = angle_offset + (i as f32) * std::f32::consts::TAU / (n as f32);
            let a1 = angle_offset + ((i + 1) as f32) * std::f32::consts::TAU / (n as f32);
            let r0 = if i % 2 == 0 { outer_r } else { inner_r };
            let r1 = if (i + 1) % 2 == 0 { outer_r } else { inner_r };

            let p0 = Vec3::new(a0.cos() * r0, 0.0, a0.sin() * r0);
            let p1 = Vec3::new(a1.cos() * r1, 0.0, a1.sin() * r1);
            let t0 = center + p0 + Vec3::Y * hy;
            let t1 = center + p1 + Vec3::Y * hy;
            let b0 = center + p0 - Vec3::Y * hy;
            let b1 = center + p1 - Vec3::Y * hy;

            self.push_tri_oriented(top_c, t1, t0, Vec3::Y, top_col);
            self.push_tri_oriented(bot_c, b0, b1, Vec3::NEG_Y, bot_col);
            let mid = ((p0 + p1) * 0.5).normalize_or_zero();
            self.push_quad_oriented(b0, t0, t1, b1, mid, Self::lit_color(side_color, mid));
        }
    }

    /// Добавляет тонкое кольцо (для BloomPop-ореола внутри меша).
    pub fn push_ring_band(
        &mut self,
        center: Vec3,
        inner_r: f32,
        outer_r: f32,
        thickness: f32,
        segments: usize,
        color: Color,
    ) {
        let segs = segments.max(8);
        let hy = thickness * 0.5;
        for i in 0..segs {
            let a0 = (i as f32) * std::f32::consts::TAU / (segs as f32);
            let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (segs as f32);
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();

            let it0 = center + Vec3::new(c0 * inner_r, hy, s0 * inner_r);
            let it1 = center + Vec3::new(c1 * inner_r, hy, s1 * inner_r);
            let ot0 = center + Vec3::new(c0 * outer_r, hy, s0 * outer_r);
            let ot1 = center + Vec3::new(c1 * outer_r, hy, s1 * outer_r);

            let ob0 = center + Vec3::new(c0 * outer_r, -hy, s0 * outer_r);
            let ob1 = center + Vec3::new(c1 * outer_r, -hy, s1 * outer_r);

            self.push_quad_oriented(it0, ot0, ot1, it1, Vec3::Y, color);
            let out = Vec3::new((c0 + c1) * 0.5, 0.0, (s0 + s1) * 0.5);
            self.push_quad_oriented(ob0, ot0, ot1, ob1, out, color);
        }
    }

    /// Линейно смешивает два цвета в линейном пространстве.
    #[inline]
    pub fn mix_color(a: Color, b: Color, t: f32) -> Color {
        let la = LinearRgba::from(a);
        let lb = LinearRgba::from(b);
        let k = t.clamp(0.0, 1.0);
        Color::LinearRgba(LinearRgba::new(
            la.red + (lb.red - la.red) * k,
            la.green + (lb.green - la.green) * k,
            la.blue + (lb.blue - la.blue) * k,
            la.alpha + (lb.alpha - la.alpha) * k,
        ))
    }

    /// Осветляет (`factor > 1.0`) или затемняет (`factor < 1.0`) цвет, сохраняя альфу.
    #[inline]
    pub fn shade_color(color: Color, factor: f32) -> Color {
        let l = LinearRgba::from(color);
        let f = factor.max(0.0);
        Color::LinearRgba(LinearRgba::new(
            (l.red * f).clamp(0.0, 1.0),
            (l.green * f).clamp(0.0, 1.0),
            (l.blue * f).clamp(0.0, 1.0),
            l.alpha,
        ))
    }

    /// Добавляет верхний купол (полусферу/полуэллипсоид) с закрытым плоским основанием.
    pub fn push_dome(
        &mut self,
        center: Vec3,
        radii: Vec3,
        yaw: f32,
        pitch: f32,
        roll: f32,
        rings: usize,
        sectors: usize,
        color: Color,
    ) {
        let r_cnt = rings.max(2);
        let s_cnt = sectors.max(5);
        let rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        let base_c = center;
        let down = rot * Vec3::NEG_Y;

        let pt = |u_idx: usize, v_idx: usize| -> Vec3 {
            let theta = (u_idx as f32) * std::f32::consts::FRAC_PI_2 / (r_cnt as f32);
            let phi = (v_idx as f32) * std::f32::consts::TAU / (s_cnt as f32);
            let st = theta.sin();
            let ct = theta.cos();
            let local = Vec3::new(
                radii.x * st * phi.cos(),
                radii.y * ct,
                radii.z * st * phi.sin(),
            );
            center + rot * local
        };

        for u in 0..r_cnt {
            for v in 0..s_cnt {
                let p00 = pt(u, v);
                let p10 = pt(u + 1, v);
                let p11 = pt(u + 1, v + 1);
                let p01 = pt(u, v + 1);
                let out = ((p00 + p10 + p11 + p01) * 0.25) - center;
                let shaded = Self::lit_color(color, out);
                if u == 0 {
                    self.push_tri_oriented(p00, p11, p10, out, shaded);
                } else {
                    self.push_quad_oriented(p00, p01, p11, p10, out, shaded);
                }
            }
        }
        let bottom_col = Self::shade_color(color, 0.86);
        for v in 0..s_cnt {
            let b0 = pt(r_cnt, v);
            let b1 = pt(r_cnt, v + 1);
            self.push_tri_oriented(base_c, b0, b1, down, bottom_col);
        }
    }

    /// Добавляет гранёный кристалл-бипирамиду (`sides` граней, верх и низ разного оттенка).
    pub fn push_faceted_gem(
        &mut self,
        center: Vec3,
        radius: f32,
        height: f32,
        sides: usize,
        top_col: Color,
        bot_col: Color,
    ) {
        let n = sides.max(4);
        let hy = height * 0.5;
        let top_p = center + Vec3::Y * hy;
        let bot_p = center - Vec3::Y * hy;
        for i in 0..n {
            let a0 = (i as f32) * std::f32::consts::TAU / (n as f32);
            let a1 = ((i + 1) as f32) * std::f32::consts::TAU / (n as f32);
            let mid = (a0 + a1) * 0.5;
            let p0 = center + Vec3::new(a0.cos() * radius, 0.0, a0.sin() * radius);
            let p1 = center + Vec3::new(a1.cos() * radius, 0.0, a1.sin() * radius);
            let out_top = Vec3::new(mid.cos(), 0.55, mid.sin());
            let out_bot = Vec3::new(mid.cos(), -0.55, mid.sin());
            self.push_tri_oriented(top_p, p1, p0, out_top, top_col);
            self.push_tri_oriented(bot_p, p0, p1, out_bot, bot_col);
        }
    }

    /// Добавляет изогнутую тороидальную дугу (для подковообразных магнитов, ручек, рогов и ободков).
    pub fn push_torus_arc(
        &mut self,
        center: Vec3,
        major_r: f32,
        minor_r: f32,
        start_ang: f32,
        end_ang: f32,
        arc_segs: usize,
        ring_segs: usize,
        yaw: f32,
        pitch: f32,
        roll: f32,
        color: Color,
    ) {
        let a_cnt = arc_segs.max(4);
        let r_cnt = ring_segs.max(5);
        let rot = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);

        let ring_pt = |ai: usize, ri: usize| -> (Vec3, Vec3) {
            let t = (ai as f32) / (a_cnt as f32);
            let u = start_ang + (end_ang - start_ang) * t;
            let v = (ri as f32) * std::f32::consts::TAU / (r_cnt as f32);
            let (su, cu) = u.sin_cos();
            let (sv, cv) = v.sin_cos();
            let core = Vec3::new(cu * major_r, 0.0, su * major_r);
            let offset = Vec3::new(cu * cv * minor_r, sv * minor_r, su * cv * minor_r);
            (center + rot * (core + offset), rot * offset)
        };

        for ai in 0..a_cnt {
            for ri in 0..r_cnt {
                let (p00, n00) = ring_pt(ai, ri);
                let (p10, n10) = ring_pt(ai + 1, ri);
                let (p11, n11) = ring_pt(ai + 1, ri + 1);
                let (p01, n01) = ring_pt(ai, ri + 1);
                let out = n00 + n10 + n11 + n01;
                self.push_quad_oriented(p00, p01, p11, p10, out, Self::lit_color(color, out));
            }
        }

        // Закрываем торцы дуги
        let cap_col = Self::shade_color(color, 0.90);
        for &(ai, dir_sign) in &[(0usize, -1.0_f32), (a_cnt, 1.0_f32)] {
            let u = if ai == 0 { start_ang } else { end_ang };
            let (su, cu) = u.sin_cos();
            let cap_c = center + rot * Vec3::new(cu * major_r, 0.0, su * major_r);
            let tangent = rot * Vec3::new(-su * dir_sign, 0.0, cu * dir_sign);
            for ri in 0..r_cnt {
                let (p0, _) = ring_pt(ai, ri);
                let (p1, _) = ring_pt(ai, ri + 1);
                self.push_tri_oriented(cap_c, p0, p1, tangent, cap_col);
            }
        }
    }

    /// Добавляет скульптурный изогнутый лепесток / лист пальмы с центральной жилкой и градиентом оттенка.
    pub fn push_petal_blade(
        &mut self,
        base: Vec3,
        yaw: f32,
        length: f32,
        width: f32,
        arch_y: f32,
        tip_dip_y: f32,
        base_col: Color,
        tip_col: Color,
    ) {
        let dir = Vec3::new(yaw.cos(), 0.0, yaw.sin());
        let side = Vec3::new(-yaw.sin(), 0.0, yaw.cos());
        let hw = width * 0.5;
        let thick = (width * 0.09).max(0.008);

        let b_mid = base + dir * (length * 0.06);
        let m_l = base + dir * (length * 0.48) + Vec3::Y * arch_y - side * hw;
        let m_c = base + dir * (length * 0.50) + Vec3::Y * (arch_y + thick);
        let m_r = base + dir * (length * 0.48) + Vec3::Y * arch_y + side * hw;
        let f_l = base + dir * (length * 0.80) + Vec3::Y * (arch_y * 0.65 + tip_dip_y * 0.35) - side * (hw * 0.62);
        let f_c = base + dir * (length * 0.82) + Vec3::Y * (arch_y * 0.68 + tip_dip_y * 0.35 + thick * 0.7);
        let f_r = base + dir * (length * 0.80) + Vec3::Y * (arch_y * 0.65 + tip_dip_y * 0.35) + side * (hw * 0.62);
        let tip = base + dir * length + Vec3::Y * tip_dip_y;

        let mid_col = Self::mix_color(base_col, tip_col, 0.52);
        let under_base = Self::shade_color(base_col, 0.80);
        let under_tip = Self::shade_color(tip_col, 0.84);

        // Верхняя сторона с центральной складкой
        self.push_tri_oriented(b_mid, m_l, m_c, Vec3::Y, base_col);
        self.push_tri_oriented(b_mid, m_c, m_r, Vec3::Y, base_col);
        self.push_quad_oriented(m_l, f_l, f_c, m_c, Vec3::Y, mid_col);
        self.push_quad_oriented(m_c, f_c, f_r, m_r, Vec3::Y, mid_col);
        self.push_tri_oriented(f_l, tip, f_c, Vec3::Y, tip_col);
        self.push_tri_oriented(f_c, tip, f_r, Vec3::Y, tip_col);

        // Нижняя сторона для объёма при любом угле камеры
        self.push_tri_oriented(b_mid, m_c, m_l, Vec3::NEG_Y, under_base);
        self.push_tri_oriented(b_mid, m_r, m_c, Vec3::NEG_Y, under_base);
        self.push_quad_oriented(m_l, m_c, f_c, f_l, Vec3::NEG_Y, under_base);
        self.push_quad_oriented(m_c, m_r, f_r, f_c, Vec3::NEG_Y, under_base);
        self.push_tri_oriented(f_l, f_c, tip, Vec3::NEG_Y, under_tip);
        self.push_tri_oriented(f_c, f_r, tip, Vec3::NEG_Y, under_tip);
    }

    /// Собирает готовый `Mesh` с `ATTRIBUTE_POSITION`, `ATTRIBUTE_NORMAL`, `ATTRIBUTE_UV_0`, `ATTRIBUTE_COLOR`.
    pub fn build(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}
