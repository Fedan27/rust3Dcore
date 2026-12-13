# rust3Dcore
3D geometric core on Rust

```
src/
├── main.rs
├── math/
│   ├── mod.rs
│   ├── point.rs // Точка
│   └── vector.rs  // Вектор
├── geometry/
│   ├── mod.rs
│   ├── curves.rs // Кривые
│   ├── surfaces.rs // Поверхности
│   ├── solids.rs // Объёмные примитивы
│   └── dimensions.rs  // Перечисления примитивов разных размерностей
├── operations/
│   ├── mod.rs
│   ├── transform.rs  // Преобразования (На данный момент сдвиг на вектор)
│   └── projection.rs  // Проекция примитивов
└── csg/
    ├── mod.rs 
    └── tree.rs // CSG дерево и операции над ним

```