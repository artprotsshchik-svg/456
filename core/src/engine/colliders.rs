//! Пространственная сетка (`SpatialHashColliderGrid`) для быстрых O(1) коллизий игрока
//! с любыми 3D-объектами мира (деревья, скалы, кусты, бордюры, постройки, ориентиры),
//! за исключением цветов поля.

use std::collections::HashMap;

/// Осевой 3D-коллайдер в координатах симуляции `(x, y)` + высота верхней грани `top_alt`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StaticCollider {
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    /// Высота верхней грани в единицах `player_altitude` (`world_y / SIM_TO_WORLD`).
    pub top_alt: f64,
    /// Можно ли запрыгивать и стоять сверху на этом объекте.
    pub walkable_top: bool,
}

impl StaticCollider {
    #[inline]
    pub fn from_center(
        cx: f64,
        cy: f64,
        half_w: f64,
        half_h: f64,
        top_alt: f64,
        walkable_top: bool,
    ) -> Self {
        Self {
            min_x: cx - half_w.max(1.0),
            max_x: cx + half_w.max(1.0),
            min_y: cy - half_h.max(1.0),
            max_y: cy + half_h.max(1.0),
            top_alt: top_alt.max(1.0),
            walkable_top,
        }
    }
}

/// Пространственный хеш-индекс статических 3D-препятствий.
#[derive(Debug, Clone)]
pub struct SpatialHashColliderGrid {
    cell_size: f64,
    colliders: Vec<StaticCollider>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl Default for SpatialHashColliderGrid {
    fn default() -> Self {
        Self::new(96.0)
    }
}

impl SpatialHashColliderGrid {
    pub fn new(cell_size: f64) -> Self {
        Self {
            cell_size: cell_size.max(32.0),
            colliders: Vec::new(),
            cells: HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        self.colliders.clear();
        self.cells.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.colliders.is_empty()
    }

    pub fn len(&self) -> usize {
        self.colliders.len()
    }

    pub fn from_colliders(colliders: Vec<StaticCollider>) -> Self {
        let mut grid = Self::new(96.0);
        grid.rebuild(colliders);
        grid
    }

    pub fn rebuild(&mut self, colliders: Vec<StaticCollider>) {
        self.clear();
        self.colliders = colliders;
        for (idx, col) in self.colliders.iter().enumerate() {
            let x0 = (col.min_x / self.cell_size).floor() as i32;
            let x1 = (col.max_x / self.cell_size).floor() as i32;
            let y0 = (col.min_y / self.cell_size).floor() as i32;
            let y1 = (col.max_y / self.cell_size).floor() as i32;
            for cy in y0..=y1 {
                for cx in x0..=x1 {
                    self.cells.entry((cx, cy)).or_default().push(idx);
                }
            }
        }
    }

    /// Разрешает столкновение круга игрока `(x, y, radius)` с ближайшими коллайдерами за `O(1)`.
    /// Возвращает максимальную высоту опоры `ground_floor_alt`, если игрок находится над проходимым сверху 3D-объектом.
    pub fn resolve_player_circle(
        &self,
        x: &mut f64,
        y: &mut f64,
        radius: f64,
        player_alt: f64,
    ) -> f64 {
        if self.colliders.is_empty() {
            return 0.0;
        }
        let mut floor_alt = 0.0_f64;
        let r = radius.max(4.0);
        let x0 = ((*x - r) / self.cell_size).floor() as i32;
        let x1 = ((*x + r) / self.cell_size).floor() as i32;
        let y0 = ((*y - r) / self.cell_size).floor() as i32;
        let y1 = ((*y + r) / self.cell_size).floor() as i32;

        let mut candidates: Vec<usize> = Vec::with_capacity(16);
        for cy in y0..=y1 {
            for cx in x0..=x1 {
                if let Some(list) = self.cells.get(&(cx, cy)) {
                    for &idx in list {
                        if !candidates.contains(&idx) {
                            candidates.push(idx);
                        }
                    }
                }
            }
        }

        // Два прохода исключают дребезг в углах между двумя смежными объектами
        for _pass in 0..2 {
            for &idx in &candidates {
                let col = &self.colliders[idx];
                let closest_x = (*x).clamp(col.min_x, col.max_x);
                let closest_y = (*y).clamp(col.min_y, col.max_y);
                let dx = *x - closest_x;
                let dy = *y - closest_y;
                let dist_sq = dx * dx + dy * dy;
                if dist_sq >= r * r {
                    continue;
                }

                // Если игрок запрыгнул на верхнюю грань (или выше) проходимого объекта — опираемся на неё
                if col.walkable_top && player_alt >= col.top_alt - 10.0 {
                    floor_alt = floor_alt.max(col.top_alt);
                    continue;
                }

                if dist_sq > 1e-9 {
                    let dist = dist_sq.sqrt();
                    let push = r - dist;
                    *x += (dx / dist) * push;
                    *y += (dy / dist) * push;
                } else {
                    // Центр оказался строго внутри прямоугольника — выталкиваем по ближайшей грани
                    let d_left = (*x - col.min_x).abs();
                    let d_right = (col.max_x - *x).abs();
                    let d_top = (*y - col.min_y).abs();
                    let d_bot = (col.max_y - *y).abs();
                    let m = d_left.min(d_right).min(d_top).min(d_bot);
                    if m == d_left {
                        *x = col.min_x - r;
                    } else if m == d_right {
                        *x = col.max_x + r;
                    } else if m == d_top {
                        *y = col.min_y - r;
                    } else {
                        *y = col.max_y + r;
                    }
                }
            }
        }

        floor_alt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spatial_hash_blocks_sides_and_supports_walkable_top() {
        let grid = SpatialHashColliderGrid::from_colliders(vec![
            StaticCollider::from_center(100.0, 100.0, 20.0, 20.0, 30.0, true),
            StaticCollider::from_center(300.0, 100.0, 25.0, 25.0, 160.0, false),
        ]);

        // На земле (alt=0) первый куб выталкивает игрока наружу
        let mut px = 105.0;
        let mut py = 100.0;
        let floor = grid.resolve_player_circle(&mut px, &mut py, 16.0, 0.0);
        assert_eq!(floor, 0.0);
        assert!(px >= 120.0 + 15.9 || px <= 80.0 - 15.9);

        // В прыжке выше top_alt (alt=32) можно встать сверху
        let mut px2 = 100.0;
        let mut py2 = 100.0;
        let floor2 = grid.resolve_player_circle(&mut px2, &mut py2, 16.0, 32.0);
        assert_eq!(floor2, 30.0);
        assert!((px2 - 100.0).abs() < 1e-6);

        // Высокое дерево (walkable_top=false) блокирует всегда
        let mut px3 = 305.0;
        let mut py3 = 100.0;
        let floor3 = grid.resolve_player_circle(&mut px3, &mut py3, 16.0, 200.0);
        assert_eq!(floor3, 0.0);
        assert!(px3 >= 325.0 + 15.9);
    }
}
