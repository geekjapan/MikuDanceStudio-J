/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
/* Altered single precision C declarations for the Rust port of Bullet 2.75. */
#ifndef BULLET_C_API_H
#define BULLET_C_API_H

typedef float plReal;
typedef plReal plVector3[3];
typedef plReal plQuaternion[4];

typedef struct plPhysicsSdkHandle__ *plPhysicsSdkHandle;
typedef struct plDynamicsWorldHandle__ *plDynamicsWorldHandle;
typedef struct plRigidBodyHandle__ *plRigidBodyHandle;
typedef struct plCollisionShapeHandle__ *plCollisionShapeHandle;
typedef struct plMeshInterfaceHandle__ *plMeshInterfaceHandle;

plPhysicsSdkHandle plNewBulletSdk(void);
void plDeletePhysicsSdk(plPhysicsSdkHandle physicsSdk);
plDynamicsWorldHandle plCreateDynamicsWorld(plPhysicsSdkHandle physicsSdk);
void plDeleteDynamicsWorld(plDynamicsWorldHandle world);
void plStepSimulation(plDynamicsWorldHandle, plReal timeStep);
void plAddRigidBody(plDynamicsWorldHandle world, plRigidBodyHandle object);
void plRemoveRigidBody(plDynamicsWorldHandle world, plRigidBodyHandle object);
plRigidBodyHandle plCreateRigidBody(void* user_data, float mass, plCollisionShapeHandle cshape);
void plDeleteRigidBody(plRigidBodyHandle body);
plCollisionShapeHandle plNewSphereShape(plReal radius);
plCollisionShapeHandle plNewBoxShape(plReal x, plReal y, plReal z);
plCollisionShapeHandle plNewCapsuleShape(plReal radius, plReal height);
plCollisionShapeHandle plNewConeShape(plReal radius, plReal height);
plCollisionShapeHandle plNewCylinderShape(plReal radius, plReal height);
plCollisionShapeHandle plNewCompoundShape(void);
void plAddChildShape(plCollisionShapeHandle compoundShape, plCollisionShapeHandle childShape, plVector3 childPos, plQuaternion childOrn);
void plDeleteShape(plCollisionShapeHandle shape);
plCollisionShapeHandle plNewConvexHullShape(void);
void plAddVertex(plCollisionShapeHandle convexHull, plReal x, plReal y, plReal z);
plMeshInterfaceHandle plNewMeshInterface(void);
void plSetScaling(plCollisionShapeHandle shape, plVector3 scaling);
void plGetOpenGLMatrix(plRigidBodyHandle object, plReal* matrix);
void plGetPosition(plRigidBodyHandle object, plVector3 position);
void plGetOrientation(plRigidBodyHandle object, plQuaternion orientation);
void plSetPosition(plRigidBodyHandle object, const plVector3 position);
void plSetOrientation(plRigidBodyHandle object, const plQuaternion orientation);
void plSetEuler(plReal yaw, plReal pitch, plReal roll, plQuaternion orient);
void plSetOpenGLMatrix(plRigidBodyHandle object, plReal* matrix);
double plNearestPoints(float p1[3], float p2[3], float p3[3], float q1[3], float q2[3], float q3[3], float *pa, float *pb, float normal[3]);

#endif
