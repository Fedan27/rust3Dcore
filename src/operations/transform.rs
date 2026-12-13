use crate::geometry::*;
use crate::math::{Point3, Vector3};
use std::ops::{Add, Sub};

pub trait Transformable {
    fn translate(self, v: Vector3) -> Self;
}

// Точка и Вектор
impl Add<Vector3> for Point3 {
    type Output = Point3;
    fn add(self, v: Vector3) -> Point3 {
        Point3 {
            x: self.x + v.x,
            y: self.y + v.y,
            z: self.z + v.z,
        }
    }
}

impl Sub<Vector3> for Point3 {
    type Output = Point3;
    fn sub(self, v: Vector3) -> Point3 {
        Point3 {
            x: self.x - v.x,
            y: self.y - v.y,
            z: self.z - v.z,
        }
    }
}

macro_rules! impl_translate_single {
    ($t:ty, $pos_field:ident) => {
        impl Add<Vector3> for $t {
            type Output = $t;
            fn add(self, v: Vector3) -> $t {
                let mut res = self;
                res.$pos_field = res.$pos_field + v;
                res
            }
        }
        impl Sub<Vector3> for $t {
            type Output = $t;
            fn sub(self, v: Vector3) -> $t {
                let mut res = self;
                res.$pos_field = res.$pos_field - v;
                res
            }
        }
        impl Transformable for $t {
            fn translate(self, v: Vector3) -> Self {
                self + v
            }
        }
    };
}

impl_translate_single!(Sphere, center);
impl_translate_single!(Circle, center);
impl_translate_single!(Ellipse, center);
impl_translate_single!(Cone, apex);
impl_translate_single!(BoundingBox, center);

macro_rules! impl_translate_multi {
    ($t:ty, $($pos_field:ident),+) => {
        impl Add<Vector3> for $t {
            type Output = $t;
            fn add(self, v: Vector3) -> $t {
                let mut res = self;
                $(
                    res.$pos_field = res.$pos_field + v;
                )+
                res
            }
        }
        impl Sub<Vector3> for $t {
            type Output = $t;
            fn sub(self, v: Vector3) -> $t {
                let mut res = self;
                $(
                    res.$pos_field = res.$pos_field - v;
                )+
                res
            }
        }
        impl Transformable for $t {
            fn translate(self, v: Vector3) -> Self {
                self + v
            }
        }
    };
}

impl_translate_multi!(Line, origin);
impl_translate_multi!(Plane, origin);
impl_translate_multi!(Cylinder, axis_origin);
impl_translate_multi!(Torus, axis_origin);

macro_rules! impl_translate_wrapper {
    ($t:ty) => {
        impl Add<Vector3> for $t {
            type Output = $t;
            fn add(self, v: Vector3) -> $t {
                let mut res = self;
                res.base = res.base + v;
                res
            }
        }
        impl Sub<Vector3> for $t {
            type Output = $t;
            fn sub(self, v: Vector3) -> $t {
                let mut res = self;
                res.base = res.base - v;
                res
            }
        }
        impl Transformable for $t {
            fn translate(self, v: Vector3) -> Self {
                self + v
            }
        }
    };
}

impl_translate_wrapper!(Arc);
impl_translate_wrapper!(EllipticalArc);
impl_translate_wrapper!(SphericalSurface);
impl_translate_wrapper!(ConeSurface);
impl_translate_wrapper!(TorusSurface);
impl_translate_wrapper!(Segment);
impl_translate_wrapper!(PlaneRect);
