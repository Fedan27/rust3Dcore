use crate::geometry::*;
use crate::math::{Point3, Vector3};

pub trait Projectable<S> {
    type Output;
    fn project_onto(self, surface: S) -> Self::Output;
}

impl Projectable<Plane> for Point3 {
    type Output = Point3;
    fn project_onto(self, plane: Plane) -> Point3 {
        // Ортогональная проекция точки на плоскость
        let w = Vector3 {
            x: self.x - plane.origin.x,
            y: self.y - plane.origin.y,
            z: self.z - plane.origin.z,
        };
        let dist = w.x * plane.normal.x + w.y * plane.normal.y + w.z * plane.normal.z;
        Point3 {
            x: self.x - dist * plane.normal.x,
            y: self.y - dist * plane.normal.y,
            z: self.z - dist * plane.normal.z,
        }
    }
}

impl Projectable<SurfacePrimitive> for Point3 {
    type Output = Point3;
    fn project_onto(self, surface: SurfacePrimitive) -> Point3 {
        match surface {
            SurfacePrimitive::Plane(p) => self.project_onto(p),
            SurfacePrimitive::PlaneRect(pr) => self.project_onto(pr.base),
            SurfacePrimitive::SphericalSurface(s) => {
                // Проекция на базовую сферу
                let dx = self.x - s.base.center.x;
                let dy = self.y - s.base.center.y;
                let dz = self.z - s.base.center.z;
                let len = (dx * dx + dy * dy + dz * dz).sqrt();
                if len == 0.0 {
                    return self; // Если точка в центре сферы, возвращаем саму точку
                }
                let k = s.base.radius / len;
                Point3 {
                    x: s.base.center.x + dx * k,
                    y: s.base.center.y + dy * k,
                    z: s.base.center.z + dz * k,
                }
            }
            _ => unimplemented!("Проекция точки на эту поверхность ещё не реализована"),
        }
    }
}

// Проекция кривых на поверхности

impl Projectable<Plane> for CurvePrimitive {
    type Output = CurvePrimitive;
    fn project_onto(self, plane: Plane) -> CurvePrimitive {
        match self {
            CurvePrimitive::Line(l) => {
                // Проекция прямой на плоскость - тоже прямая
                CurvePrimitive::Line(Line {
                    origin: l.origin.project_onto(plane),
                    direction: {
                        let end = l.origin + l.direction;
                        let end_proj = end.project_onto(plane);
                        let origin_proj = l.origin.project_onto(plane);
                        Vector3 {
                            x: end_proj.x - origin_proj.x,
                            y: end_proj.y - origin_proj.y,
                            z: end_proj.z - origin_proj.z,
                        }
                    },
                })
            }
            CurvePrimitive::Circle(c) => {
                let n_c = c.normal; // нормаль плоскости круга
                let n_p = plane.normal; // нормаль плоскости проекции

                // Скалярное произведение и длины нормалей
                let dot = n_c.x * n_p.x + n_c.y * n_p.y + n_c.z * n_p.z;
                let len_c = (n_c.x * n_c.x + n_c.y * n_c.y + n_c.z * n_c.z).sqrt();
                let len_p = (n_p.x * n_p.x + n_p.y * n_p.y + n_p.z * n_p.z).sqrt();

                // cos угла между нормалями (всегда ≥ 0 благодаря abs)
                let cos_theta = (dot / (len_c * len_p)).abs();

                // Векторное произведение нормалей
                // Направление линии пересечения двух плоскостей
                let cross = Vector3 {
                    x: n_c.y * n_p.z - n_c.z * n_p.y,
                    y: n_c.z * n_p.x - n_c.x * n_p.z,
                    z: n_c.x * n_p.y - n_c.y * n_p.x,
                };
                let cross_len = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt();

                // Проекция центра круга на плоскость
                let center_proj = c.center.project_onto(plane);

                // нормали параллельны → круг остаётся кругом
                if cross_len < 1e-6 {
                    return CurvePrimitive::Circle(Circle {
                        center: center_proj,
                        normal: n_p,
                        radius: c.radius,
                    });
                }

                // общий случай → эллипс
                // Нормализованное направление большой полуоси
                let major_dir = Vector3 {
                    x: cross.x / cross_len,
                    y: cross.y / cross_len,
                    z: cross.z / cross_len,
                };

                CurvePrimitive::Ellipse(Ellipse {
                    center: center_proj,
                    normal: n_p,
                    // Большая полуось: направление * длина
                    major_axis: Vector3 {
                        x: major_dir.x * c.radius,
                        y: major_dir.y * c.radius,
                        z: major_dir.z * c.radius,
                    },
                    // Малая полуось: R · cos θ
                    minor_radius: c.radius * cos_theta,
                })
            }

            _ => unimplemented!("Проекция этой кривой на плоскость ещё не реализована"),
        }
    }
}

impl Projectable<SurfacePrimitive> for CurvePrimitive {
    type Output = CurvePrimitive;
    fn project_onto(self, surface: SurfacePrimitive) -> CurvePrimitive {
        match surface {
            SurfacePrimitive::Plane(p) => self.project_onto(p),
            SurfacePrimitive::PlaneRect(pr) => self.project_onto(pr.base),
            _ => unimplemented!(),
        }
    }
}

// Проекция тел на поверхности

impl Projectable<Plane> for SolidPrimitive {
    type Output = SurfacePrimitive;
    fn project_onto(self, plane: Plane) -> SurfacePrimitive {
        match self {
            SolidPrimitive::Sphere(s) => {
                // Тень сферы на плоскость — круг
                let center_proj = s.center.project_onto(plane);
                SurfacePrimitive::Plane(Plane {
                    origin: center_proj,
                    normal: plane.normal,
                })
            }
            _ => unimplemented!(),
        }
    }
}

impl Projectable<SurfacePrimitive> for SolidPrimitive {
    type Output = SurfacePrimitive;
    fn project_onto(self, surface: SurfacePrimitive) -> SurfacePrimitive {
        match surface {
            SurfacePrimitive::Plane(p) => self.project_onto(p),
            SurfacePrimitive::PlaneRect(pr) => self.project_onto(pr.base),
            _ => unimplemented!(),
        }
    }
}
