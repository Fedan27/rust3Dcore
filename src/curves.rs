use crate::primitives::*;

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
