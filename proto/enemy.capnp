@0xf7b10b48042f1095;

struct Enemy {
    # The enemy ID from FLD_EnemyData
    fld_id @0 : UInt32;
    # The enemy ID from BTL_Enemy
    btl_id @1 : UInt32;
    # The enemy's default level
    default_level @2 : UInt16;
    # Other levels the enemy can be found at, e.g. due to level 
    # randomization or superboss refights
    extra_levels @3 : UInt16[];
    # The enemy's main category
    type @4 : EnemyType;
}

struct EnemyStats {
    
}

enum EnemyType {
    Boss @0;
    Unique @1;
    Elite @2;
    Normal @3;
}