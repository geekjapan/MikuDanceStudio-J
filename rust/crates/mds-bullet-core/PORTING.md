# Bullet 2.75 のヘッダー実装と移植先

旧版 `56cc6c79` の `recipes/bullet275/bullet-src/src/` から、下記の 3 領域にある
ヘッダー 89 本と C++ ファイル 60 本を同名の組で整理した。表の左列は拡張子と
先頭の `bt` を省略している。右列のパスは `mds-bullet-core/src` か、同クレートが
取り込む `mds-bullet/src/core` からの相対パス。対応は機能単位で、各オーバーロードや
コンパイル時オプションの互換性まで確認したものではない。

## LinearMath（ヘッダー 23 本、C++ 5 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| Vector3, QuadWord, Matrix3x3, Quaternion, Transform, TransformUtil | `math.rs`、`linear.rs`、`util.rs`、`mesh.rs` の対角化。XYZ と XYZW は別の配列型。四元数の符号選択と球面補間は別操作。 |
| AabbUtil2, ConvexHull, GeometryUtil | `dbvt.rs`、`raycast.rs`、`geometry.rs`、`mesh.rs`。 |
| Scalar, MinMax, MmdMath | `mds-crtmath` と各演算箇所。SSE の内積順は `math.rs` の `dot_sse`、逆慣性は `body.rs`。 |
| MotionState, DefaultMotionState | `util.rs` の `MotionState` で重心と描画オフセットを変換する。 |
| IDebugDraw, Quickprof | `diagnostics.rs` の `DebugDraw`、`Profiler`。 |
| HashMap, PoolAllocator, StackAlloc | `util.rs` の `DenseMap`、`Pool`、`Stack`。 |
| AlignedAllocator, AlignedObjectArray, List | 所有権とコレクションで管理。独自アロケータの差し替え、侵入型リストのポインタ操作は個別 API として未提供。 |
| Random | C ランタイムの乱数と外部 MT19937 へのラッパー。この 3 領域内の呼び出しは見つからず、同じ大域状態を使う API は未提供。 |

## BulletDynamics（ヘッダー 28 本、C++ 20 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| RigidBody | `body.rs`。力・トルク・力積、指定点の速度、分母を含む。車両も同じ剛体計算を使う。 |
| DynamicsWorld, SimpleDynamicsWorld, DiscreteDynamicsWorld, ContinuousDynamicsWorld | `discrete_dynamics_world.rs`、`dynamics.rs`、`dynamics/`。ワールドの剛体登録は `Shape` の基本形状に限る。 |
| ActionInterface, CharacterControllerInterface, KinematicCharacterController | `dynamics/actions.rs`、`character.rs`。任意の利用者定義アクション登録は未提供。 |
| RaycastVehicle, VehicleRaycaster, WheelInfo | `vehicle.rs` と `dynamics/actions.rs`。コールバックとワールドのレイ判定。 |
| ConstraintSolver, SequentialImpulseConstraintSolver, SolverBody, SolverConstraint, ContactSolverInfo, TypedConstraint | `solver.rs`、`contact_solver.rs`、`joint_rows.rs`。ソルバー設定の一部は固定値。 |
| Generic6DofConstraint, Generic6DofSpringConstraint | `joint_coordinates.rs`、`joint_rows.rs`。 |
| Point2PointConstraint, HingeConstraint, Hinge2Constraint, UniversalConstraint, SliderConstraint, ConeTwistConstraint | `constraints.rs` と `constraints/`。 |
| ContactConstraint, Solve2LinearConstraint, JacobianEntry | `constraints/pair.rs` と `contact_solver.rs`。ヤコビアンは内部計算で利用。 |
| Bullet-C-API | `sdk.rs` と `mds-bullet-sys` の C インターフェース。 |

## BulletCollision/CollisionShapes（ヘッダー 38 本、C++ 35 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| CollisionShape, CollisionMargin, ConvexShape, ConvexInternalShape, PolyhedralConvexShape, ConcaveShape | `shape.rs`、`convex.rs`、`narrowphase.rs`、`collision/dispatch.rs`。基本形状のスケールは等倍に固定。 |
| BoxShape, Box2dShape | `shape.rs`、`convex.rs` の `BoxFeatures`、`collision/box2d.rs`。2D の接触用四角形とマージンを除いた箱の頂点は区別する。 |
| SphereShape, CapsuleShape, StaticPlaneShape | `shape.rs`、`convex.rs`、`contact.rs`。 |
| Convex2dShape, CylinderShape, ConeShape, MultiSphereShape, MinkowskiSumShape, UniformScalingShape | `convex.rs` の `Convex`。 |
| ConvexHullShape, ConvexPointCloudShape, ShapeHull, TetrahedronShape, TriangleShape | `convex.rs` と `geometry.rs`。優先貫通方向は `Collider::preferred`。 |
| EmptyShape | `collision/dispatch.rs` の `Surface::Empty`。座標とマージンで境界を決め、三角形は返さない。 |
| CompoundShape | `mesh.rs` の `Compound`。子要素は `Convex` に限り、複合形状の入れ子は未対応。 |
| OptimizedBvh, BvhTriangleMeshShape, ScaledBvhTriangleMeshShape | `bvh.rs` と `mesh.rs` の `BvhMesh`。負のスケールも扱う。 |
| HeightfieldTerrainShape, TriangleMeshShape, ConvexTriangleMeshShape, TriangleMesh | `mesh.rs` の `Terrain`、`Mesh`、`MeshPart`。 |
| Material, MultimaterialTriangleMeshShape, TriangleIndexVertexMaterialArray, TriangleIndexVertexArray, StridingMeshInterface | `mesh.rs`。インデックスや頂点を読み込んで所有し、外部ポインタのロックは行わない。 |
| TriangleBuffer, TriangleCallback | `mesh.rs` の `Triangle` と `process` のコールバック。保存する場合は `Vec<Triangle>` を利用。 |

## インライン関数の比較

`tests/fixtures/inline.txt` は旧版を Linux x86_64 で SSE と `mds-crtmath` を使い、
浮動小数点演算の縮約を無効にして実行した値。各行は種類名に続いて単精度の
ビット列を 16 進数で格納している。`tests/inline.rs` に同じ入力と出力順を記載した。

| 種類 | 条件 | 比較する値の数 |
| --- | --- | ---: |
| rot | 通常の 3 姿勢と正負のジンバルロック。ZYX の両解、YPR、非単位四元数との補間 | 195 |
| body | 回転した慣性テンソルで軸制限を掛けた静的・動的剛体 | 34 |
| box | 頂点、辺、平面、優先貫通方向、境界の許容差 | 141 |
| empty | 回転と負のスケールを与えた空形状の境界 | 6 |

`rust/` から以下を実行する。

```sh
cargo test --locked -p mds-bullet-core --test inline
cargo test --locked -p mds-bullet-core --test inline --release
cargo test --locked -p mds-bullet --test pure_bullet body_kernel
```
