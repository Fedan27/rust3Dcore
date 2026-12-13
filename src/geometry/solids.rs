use crate::math::{Point3, Vector3};

/// Цилиндр
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cylinder {
    pub axis_origin: Point3,
    pub axis_direction: Vector3,
    pub radius: f32,
}

/// Конус
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone {
    pub apex: Point3,
    pub axis_direction: Vector3,
    pub half_angle: f32, // Угол от оси
}

/// Сфера
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    pub center: Point3,
    pub radius: f32,
}

/// Тор
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Torus {
    pub axis_origin: Point3,
    pub axis_direction: Vector3, // Ось вращения
    pub major_radius: f32,       // Радиус до центра образующей окружности
    pub minor_radius: f32,       // Радиус образующей окружности
}

/// Габаритный куб
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub center: Point3,
    pub axis_w: Vector3,
    pub axis_u: Vector3, // v = w × u
    pub half_u: f32,
    pub half_v: f32,
    pub half_w: f32,
}
