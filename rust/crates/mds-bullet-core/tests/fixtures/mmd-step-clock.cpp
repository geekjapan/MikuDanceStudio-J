#include "btBulletDynamicsCommon.h"
#include <cstdint>
#include <cstdio>
#include <cstring>

class ClockWorld : public btDiscreteDynamicsWorld {
 public:
  using btDiscreteDynamicsWorld::btDiscreteDynamicsWorld;
  btScalar remainder() const { return m_localTime; }
};

static uint32_t bits(float v) {
  uint32_t u;
  std::memcpy(&u, &v, sizeof(v));
  return u;
}

int main() {
  btDefaultCollisionConfiguration cfg;
  btCollisionDispatcher disp(&cfg);
  bt32BitAxisSweep3 broadphase(btVector3(-10000, -10000, -10000),
                               btVector3(10000, 10000, 10000), 1500000);
  btSequentialImpulseConstraintSolver solver;
  ClockWorld world(&disp, &broadphase, &solver, &cfg);
  int ticks = 0;
  world.setInternalTickCallback([](btDynamicsWorld* w, btScalar) {
    ++*static_cast<int*>(w->getWorldUserInfo());
  }, &ticks);
  const float fixed = 1.f / 60.f;
  // 30 ms のポンプで catch_up が先に 3 サブステップを消費する。
  const float budget = ((0.03f - fixed) - fixed) - fixed;
  const float inputs[] = {0.f, fixed, fixed, fixed, budget, 0.f, fixed, fixed,
                          fixed, 0.5f, -0.125f, 0.125f, fixed, -0.0f};
  for (float dt : inputs) {
    ticks = 0;
    const int requested = world.stepSimulation(dt, 10, fixed);
    std::printf("%08x\t%d\t%d\t%08x\n", bits(dt), requested, ticks, bits(world.remainder()));
  }
}
