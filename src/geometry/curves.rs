use crate::math::{Point3, Vector3};

/// Прямая
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub origin: Point3,
    pub direction: Vector3,
}

/// Габаритный отрезок
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    pub base: Line,
    pub start_offset: f32, // расстояние от origin вдоль direction
    pub end_offset: f32,
}

/// Круг
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub center: Point3,
    pub normal: Vector3,
    pub radius: f32,
}

/// Элипс
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    pub center: Point3,
    pub normal: Vector3,
    pub major_axis: Vector3, // Направление и длина большей полуоси
    pub minor_radius: f32,   // Длина меньшей полуоси
}

/// Дуга
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub base: Circle,
    pub reference_dir: Vector3, // От этого направления отсчитываются углы (перпендикулярен base.normal)
    pub start_angle: f32,
    pub end_angle: f32,
}

/// Дуга элипса
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EllipticalArc {
    pub base: Ellipse,
    pub start_angle: f32, // Отсчитываются от base.major_axis
    pub end_angle: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CurveSegment {
    Segment(Segment),
    Arc(Arc),
    EllipticalArc(EllipticalArc),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolyCurve {
    pub segments: Vec<CurveSegment>,
    pub is_closed: bool, // Замыкается ли она в конце
}
