@0xa9f23d0f8ca7f5e3;

using Enemies = import "enemy.capnp";
using Arts = import "arts.capnp";
using Drops = import "drops.capnp";
using Ai = import "ai.capnp";
using Effects = import "effect.capnp";

struct Package {
    enemies @0 : List(Enemies.Enemy);
    arts @1 : List(Arts.EnemyArt);
    aiProfiles @2 : List(Ai.AiProfile);
    effects @3 : List(Effects.Effect);
    effectInstances @4 : List(Effects.EffectInstance);
    stances @5 : List(Effects.Stance);
    levelBaseStats @8 : List(Enemies.EnemyBaseStats);
    buffs @9 : List(Effects.Buff);

    enemyMap @6 : IndexMap(Text);
    artsMap @7 : IndexMap(Text);
}

struct IndexMap(Key) {
  entries @0 : List(Entry);
  struct Entry {
    key @0 : Key;
    value @1 : UInt32;
  }
}