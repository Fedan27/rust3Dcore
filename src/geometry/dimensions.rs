use crate::geometry::curves::*;
use crate::geometry::solids::*;
use crate::geometry::surfaces::*;

/// 1D примитивы
#[derive(Debug, Clone, PartialEq)]
pub enum CurvePrimitive {
    Line(Line),
    Circle(Circle),
    Ellipse(Ellipse),
    Arc(Arc),
    EllipticalArc(EllipticalArc),
    Segment(Segment),
    PolyCurve(PolyCurve),
}

/// 2D примитивы
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurfacePrimitive {
    Plane(Plane),
    SphericalSurface(SphericalSurface),
    ConeSurface(ConeSurface),
    TorusSurface(TorusSurface),
    PlaneRect(PlaneRect),
}

/// 3D примитивы
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SolidPrimitive {
    Sphere(Sphere),
    Cylinder(Cylinder),
    Cone(Cone),
    Torus(Torus),
    BoundingBox(BoundingBox),
}
