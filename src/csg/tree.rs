use crate::geometry::*;
use std::ops::{Add, Sub};

/// Универсальное CSG-дерево для примитивов типа T
#[derive(Debug, Clone, PartialEq)]
pub enum CsgTree<T: Clone> {
    Leaf(T),
    Union(Box<CsgTree<T>>, Box<CsgTree<T>>),
    Difference(Box<CsgTree<T>>, Box<CsgTree<T>>),
    Intersection(Box<CsgTree<T>>, Box<CsgTree<T>>),
}

// Базовые операции для любого дерева
impl<T: Clone> Add for CsgTree<T> {
    type Output = CsgTree<T>;
    fn add(self, rhs: CsgTree<T>) -> CsgTree<T> {
        CsgTree::Union(Box::new(self), Box::new(rhs))
    }
}

impl<T: Clone> Sub for CsgTree<T> {
    type Output = CsgTree<T>;
    fn sub(self, rhs: CsgTree<T>) -> CsgTree<T> {
        CsgTree::Difference(Box::new(self), Box::new(rhs))
    }
}

// Преобразование из примитива в лист дерева
impl<T: Clone> From<T> for CsgTree<T> {
    fn from(p: T) -> Self {
        CsgTree::Leaf(p)
    }
}

// Генерируем операции + и - между:
// - двумя примитивами одной размерности
// - деревом и примитивом
// - примитивом и деревом
macro_rules! impl_csg_ops {
    ($prim:ty) => {
        // примитив +- примитив -> дерево
        impl Add<$prim> for $prim {
            type Output = CsgTree<$prim>;
            fn add(self, rhs: $prim) -> CsgTree<$prim> {
                CsgTree::from(self) + CsgTree::from(rhs)
            }
        }
        impl Sub<$prim> for $prim {
            type Output = CsgTree<$prim>;
            fn sub(self, rhs: $prim) -> CsgTree<$prim> {
                CsgTree::from(self) - CsgTree::from(rhs)
            }
        }

        // дерево +- примитив
        impl Add<$prim> for CsgTree<$prim> {
            type Output = CsgTree<$prim>;
            fn add(self, rhs: $prim) -> CsgTree<$prim> {
                self + CsgTree::from(rhs)
            }
        }
        impl Sub<$prim> for CsgTree<$prim> {
            type Output = CsgTree<$prim>;
            fn sub(self, rhs: $prim) -> CsgTree<$prim> {
                self - CsgTree::from(rhs)
            }
        }

        // примитив +- дерево
        impl Add<CsgTree<$prim>> for $prim {
            type Output = CsgTree<$prim>;
            fn add(self, rhs: CsgTree<$prim>) -> CsgTree<$prim> {
                CsgTree::from(self) + rhs
            }
        }
        impl Sub<CsgTree<$prim>> for $prim {
            type Output = CsgTree<$prim>;
            fn sub(self, rhs: CsgTree<$prim>) -> CsgTree<$prim> {
                CsgTree::from(self) - rhs
            }
        }
    };
}

// Применяем для всех размерностей
impl_csg_ops!(CurvePrimitive);
impl_csg_ops!(SurfacePrimitive);
impl_csg_ops!(SolidPrimitive);
