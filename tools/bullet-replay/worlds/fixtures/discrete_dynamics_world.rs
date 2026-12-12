impl DiscreteDynamicsWorld {
    pub(crate) fn fixture_collision(&mut self) -> &mut DiscreteCollisionWorld {
        &mut self.collision
    }
}
