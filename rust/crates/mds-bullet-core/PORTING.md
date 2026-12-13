# Bullet 2.75 のヘッダー実装と移植先

旧版 `56cc6c79` の `recipes/bullet275/bullet-src/src/` から、直下と各ディレクトリの
ヘッダー 180 本と C++ ファイル 121 本を同名の組で整理した。表の左列は拡張子と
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
| DynamicsWorld, SimpleDynamicsWorld, DiscreteDynamicsWorld, ContinuousDynamicsWorld | `discrete_dynamics_world.rs`、`dynamics.rs`、`dynamics/`。`DynamicsWorld` と `ContinuousDynamicsWorld` は `create_shaped_body` で拡張形状を受け付ける。 |
| ActionInterface, CharacterControllerInterface, KinematicCharacterController | `dynamics/actions.rs`、`character.rs`。`add_action` で独自の処理を登録し、`remove_custom_action` で解除する。 |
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
| CompoundShape | `mesh.rs` の `Compound`。`add_child` で凸形状、`add_compound` で別の複合形状を登録できる。凹形状は単独で登録する。 |
| OptimizedBvh, BvhTriangleMeshShape, ScaledBvhTriangleMeshShape | `bvh.rs` と `mesh.rs` の `BvhMesh`。負のスケールも扱う。 |
| HeightfieldTerrainShape, TriangleMeshShape, ConvexTriangleMeshShape, TriangleMesh | `mesh.rs` の `Terrain`、`Mesh`、`MeshPart`。 |
| Material, MultimaterialTriangleMeshShape, TriangleIndexVertexMaterialArray, TriangleIndexVertexArray, StridingMeshInterface | `mesh.rs`。インデックスや頂点を読み込んで所有し、外部ポインタのロックは行わない。 |
| TriangleBuffer, TriangleCallback | `mesh.rs` の `Triangle` と `process` のコールバック。保存する場合は `Vec<Triangle>` を利用。 |

## BulletCollision/BroadphaseCollision（ヘッダー 12 本、C++ 10 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| AxisSweep3, SimpleBroadphase, MultiSapBroadphase | `axis_sweep.rs`、`broadphase.rs`。16・32 ビットの掃引を扱う。 |
| Dbvt, DbvtBroadphase, QuantizedBvh | `dbvt.rs`、`dbvt_broadphase.rs`、`bvh.rs`。 |
| BroadphaseInterface, BroadphaseProxy, OverlappingPairCache, OverlappingPairCallback | `pair_cache.rs`、`broadphase.rs` と各探索器。 |
| CollisionAlgorithm, Dispatcher | `dispatcher.rs`、`collision/dispatch.rs`。 |

## BulletCollision/CollisionDispatch（ヘッダー 24 本、C++ 22 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| CollisionObject, CollisionWorld, GhostObject, ActivatingCollisionAlgorithm | `world_objects.rs`、`discrete_collision_world.rs`、`character.rs`、`activation.rs`。 |
| CollisionConfiguration, DefaultCollisionConfiguration, CollisionCreateFunc, CollisionDispatcher, EmptyCollisionAlgorithm | `dispatcher.rs`、`collision/dispatch.rs`。形状の組ごとに列挙型を照合する。 |
| Box2dBox2dCollisionAlgorithm, Convex2dConvex2dAlgorithm, BoxBoxCollisionAlgorithm, BoxBoxDetector | `collision/box2d.rs`、`narrowphase.rs`、`box_box.rs`。 |
| SphereTriangleDetector, SphereTriangleCollisionAlgorithm, SphereSphereCollisionAlgorithm, SphereBoxCollisionAlgorithm | `collision.rs`、`contact.rs`。 |
| CompoundCollisionAlgorithm, ConvexConcaveCollisionAlgorithm, ConvexConvexAlgorithm, ConvexPlaneCollisionAlgorithm | `collision/dispatch.rs`、`narrowphase.rs`、`contact.rs`。 |
| ManifoldResult, SimulationIslandManager, UnionFind | `contact.rs`、`islands.rs`。 |

## BulletCollision/NarrowPhaseCollision（ヘッダー 16 本、C++ 11 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| ContinuousConvexCollision, ConvexCast, GjkConvexCast, SubSimplexConvexCast, RaycastCallback | `continuous.rs`、`narrowphase.rs`、`raycast.rs`。 |
| ConvexPenetrationDepthSolver, GjkEpa2, GjkEpaPenetrationDepthSolver, MinkowskiPenetrationDepthSolver | `gjk_epa.rs`、`narrowphase.rs`。 |
| DiscreteCollisionDetectorInterface, GjkPairDetector, PointCollector, SimplexSolverInterface, VoronoiSimplexSolver | `gjk_pair.rs`、`simplex.rs`。 |
| ManifoldPoint, PersistentManifold | `contact.rs` と `contact_solver.rs`。 |

## BulletCollision/Gimpact（ヘッダー 27 本、C++ 11 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| GImpactBvh, GImpactQuantizedBvh, Quantization, gim_box_set | `gimpact.rs`、`gimpact/tree.rs`、`bvh.rs`。 |
| GImpactShape, GImpactCollisionAlgorithm, GImpactMassUtil, TriangleShapeEx, ContactProcessing, gim_contact, gim_tri_collision | `gimpact.rs`、`gimpact/hard.rs`。 |
| BoxCollision, ClipPolygon, GeometryOperations, gim_basic_geometry_operations, gim_box_collision, gim_clip_polygon, gim_geom_types, gim_geometry, gim_linear_math, gim_math | `gimpact/hard.rs`、`geometry.rs`、`math.rs`。 |
| GenericPoolAllocator, gim_array, gim_bitset, gim_hash_table, gim_memory, gim_radixsort | `gimpact/containers.rs`、`util.rs`、標準の `Vec`。グローバルなメモリフックは提供しない。旧版のビット配列拡大時の無限ループと基数ソート後の二重解放を避け、旧版との比較には配列確保とソートの内部関数を使った。 |

## BulletSoftBody（ヘッダー 9 本、C++ 7 本）

| 旧版 | Rust 側の主な対応と制限 |
| --- | --- |
| SoftBody, SoftBodyInternals, SoftBodyHelpers | `softbody/` の body、topology、forces、pose、solver、cluster、joints、helpers、draw。 |
| SoftRigidDynamicsWorld, SoftBodyRigidBodyCollisionConfiguration, SoftSoftCollisionAlgorithm, SoftRigidCollisionAlgorithm | `softbody/world.rs`、`surface.rs`、`rigid.rs`。呼び出し側が剛体の状態を渡す。 |
| SparseSDF, SoftBodyConcaveCollisionAlgorithm | `softbody/sdf.rs` と `world.rs`。三角形の表裏に 0.06 ずつ厚みを加え、剛体・部品・面ごとに距離場を保存する。剛体の削除時には `clear_surface_cache` を呼ぶ。 |

`tests/fixtures/softbody-concave.txt` は旧版の三角形コールバックに対するロープの状態。
三角形の頂点は (-5,0,-5)、(0,0,5)、(5,0,-5)。アンカーによる衝突無効、質量 2、静止剛体の
順で各 12 フレームを 1/60 秒ずつ進める。`tests/softbody.rs` の `triangle_contacts` が
節点・リンク・面の数、位置・速度・接触数・剛体速度などのハッシュを比較する。

## 直下のヘッダー 3 本

`btBulletCollisionCommon.h` と `btBulletDynamicsCommon.h` は各モジュールの公開項目に対応。
`Bullet-C-Api.h` は `sdk.rs` と `mds-bullet-sys/src/pl.rs` に分けて実装した。
C 呼び出し用の境界では旧版と同じく、ハンドルと参照先の寿命を呼び出し側が管理する。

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

## ダイナミクスへの形状とアクションの登録

`create_shaped_body(desc, shape)` は `desc` の質量、初期姿勢、摩擦、衝突フィルターを使い、
形状だけを `shape` から受け取る。拡張形状のデータはワールドが借用する。
`Surface` と三角形単体は静的またはキネマティックな剛体として扱う。
`Compound::members()` は直下の子を返し、`children()` は入れ子を展開した末端の凸形状を返す。
子の更新・削除には `add_child` と `add_compound` の戻り値を使う。
削除した位置には末尾の子が移る。

拡張形状を照会するときはワールドの `shape`、`ray_test`、`extended_manifolds` を使う。
`collision()` は基本形状用の内部ワールドで、拡張形状の `BodyData.shape` には
局所包囲箱が入る。拡張形状が参加する衝突では実形状から接触点を作り、接触キャッシュを
同じソルバーに渡す。既存の MMD 用ワールドと C インターフェースの登録方法は変わらない。

`add_action` には `ActionContext` と時間刻みを受け取るクロージャーを渡す。
車両とキャラクターと同じ配列に格納し、各サブステップの姿勢積分後に実行する。
コールバック内では `body_mut` で剛体を更新し、`ray_test` でワールドを検索できる。
登録解除すると末尾のアクションがその位置へ移る。

`tests/fixtures/extended.txt` は上記と同じ旧版の実行環境で、入れ子の静的床、
BVH メッシュ、円柱と平面、独自アクション 2 件の登録と解除、動く複合形状、メッシュに
対する CCD の順で記録した。21 フレームの位置、速度、角速度、描画座標とアクションの
記録を合わせて 268 値。`rust/` から `cargo test --locked -p mds-bullet-core --test extended`
を実行して照合する。
