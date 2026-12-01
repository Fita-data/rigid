# rigid

A 3D rigid-body physics engine written from scratch in Rust.

I've used physics engines before and always ended up fighting the same problems: a stack of boxes that shakes for no reason, or explodes as soon as something touches it, usually because the collisions or the contact forces aren't calculated well. rigid is my attempt to understand those problems by building the whole thing myself, and to end up with an engine that stays stable, doesn't lag with lots of bodies and is easy to tune.

## What it will have

- **Math.** Vectors, quaternions, matrices and transforms.
- **Bodies and integration.** Mass, inertia for each shape, forces and a fixed time step.
- **Broad phase.** Sweep-and-prune or a bounding volume hierarchy, to find which bodies might be touching.
- **Narrow phase.** Exact contacts between spheres, boxes and capsules, with a proper contact manifold.
- **The solver.** Contacts, friction and joints, solved iteratively with warm starting.
- **Sleeping and islands.** Bodies at rest stop costing time and wake up when something touches them.
- **Configuration and hooks.** Materials, gravity, solver iterations and step size as settings, plus hooks for custom forces and contact callbacks, so the behavior can change without rewriting the engine.
- **Determinism.** The same scene with the same inputs gives a byte-identical result every run.
- **A web viewer.** Play, pause, step and slow motion, with contacts and impulses drawn on top.

## How I'll know it works

- A tower of 20 boxes rests still for 60 simulated seconds.
- 2,000 bodies step within 16 ms per frame.
- Tests fail if a resting stack jitters or if the total energy of a closed scene goes up.
- Running the same scene twice gives the same state hash.

## Status

Early days. The crate has the basic vector type and its first test. Bodies, collisions, the solver and the viewer come next.

## Running it

```bash
cargo test
cargo run
```

## License

Apache License 2.0. See [LICENSE](LICENSE).
