use crate::geometry::solids::{Cone, Sphere, Torus};
use crate::math::{Point3, Vector3};

/// Плоскость
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    pub origin: Point3,
    pub normal: Vector3,
}

/// Поверхность сферы
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphericalSurface {
    pub base: Sphere,

    pub polar_axis: Vector3, // Ось для полярных координат
    pub theta_start: f32,    // theta ∈ [0, PI]
    pub theta_end: f32,

    pub reference_dir: Vector3, // Нулевой меридиан (перпендикулярен polar_axis)
    pub phi_start: f32,         // phi ∈ [0, 2*PI]
    pub phi_end: f32,
}

/// Поверхность конуса
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConeSurface {
    pub base: Cone,

    pub reference_dir: Vector3, // Направление для отсчёта угла
    pub phi_start: f32,         // phi ∈ [0, 2*PI]
    pub phi_end: f32,

    pub h_start: f32, // Ограничения по высоте по base.axis_direction
    pub h_end: f32,
}

/// Поверхность тора
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TorusSurface {
    pub base: Torus,

    pub reference_dir: Vector3, // Направление для отсчёта major-угла
    pub phi_start: f32,         // phi ∈ [0, 2*PI]
    pub phi_end: f32,

    pub theta_start: f32, // theta (minor-угол) отсчитываем от base.axis_direction
    pub theta_end: f32,   // theta ∈ [0, 2*PI]
}

/// Габаритный прямоугольник
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneRect {
    pub base: Plane,
    pub reference_dir: Vector3, // Направление оси u (перпендикулярен base.normal)
    pub u_min: f32,             // Отсчитываются от base.origin
    pub u_max: f32,
    pub v_min: f32, // Направление v избыточно
    pub v_max: f32,
}
