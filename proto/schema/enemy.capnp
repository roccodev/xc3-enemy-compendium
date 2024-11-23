@0xf7b10b48042f1095;

using Drops = import "drops.capnp";

struct Enemy {
    # The enemy ID from FLD_EnemyData
    fldId @0 : UInt32;
    # The enemy ID from BTL_Enemy
    btlId @1 : UInt32;
    # The enemy's default level
    defaultLevel @2 : UInt16;
    # Other levels the enemy can be found at, e.g. due to level 
    # randomization or superboss refights
    extraLevels @3 : List(UInt16);
    # The enemy's main category
    type @4 : EnemyType;
    # Enemy stat modifiers
    stats @5 : EnemyStats;
    # Enemy art slots, a 0 is an empty slot (art IDs start at 1)
    artSlots @6 : List(UInt32);
    # Enemy passives
    effectSlots @7 : List(UInt32);
    # HP threshold for the enemy to enrage
    rageHpThreshold @8 : UInt8;
    # frame interval for the enemy to refresh their enrage status
    rageInterval @9 : UInt32;
    # First AI profile, or 0 if none
    enemyAiHead @10: UInt32;
    # Last AI profile, or 0 if none
    enemyAiTail @11: UInt32;
    # The enemy's name
    name @12 : Text;
    soulhacker : union {
        none @13 : Void;
        art @14 : Text;
        skill @15 : Text; 
    }
    expRate @16 : UInt16;
    goldRate @17 : UInt16;
    dropTables @18 : Drops.EnemyDropTables;
    # Whether the enemy is affected by level differences
    hasLvRev @19 : Bool;
    locations @20 : List(EnemyLocation);
    weakness @21 : EnemyWeaknessDlc4;
    # Whether the enemy is 100% from Future Redeemed
    isDlc4 @22 : Bool;
    summonedBy @23 : List(UInt32);
    rageStance @24 : UInt32;
    openingBuff @25 : UInt32;
    autoAttackSlots @26 : List(UInt32);
    hasLvAttack @27 : Bool;
    hasSightSense @28 : Bool;
    hasDistanceSense @29 : Bool;
    sightSenseMaxDist @30 : UInt16;
    sightSenseAngle @31 : UInt16;
    distanceSense @32 : UInt16;
}

struct EnemyStats {
    hp @0 : UInt32;
    strength @1 : UInt32;
    healPower @2 : UInt32;
    dexterity @3 : UInt32;
    agility @4 : UInt32;
    physDef @5 : Int32;
    ethDef @6 : Int32;
    critRate @7 : UInt8;
    blockRateF @8 : UInt8;
    blockRateB @9 : UInt8;
    blockRateL @10 : UInt8;
    blockRateR @11 : UInt8;
    resistBreak @12 : UInt16;
    resistKnock @13 : UInt16;
    resistBlow @14 : UInt16;
    resistDebuffPhys @15 : UInt16;
    resistDebuffEth @16 : UInt16;
    resistSmash @17 : UInt16;
}

struct EnemyBaseStats {
    baseHpMax @0 : UInt32;
    baseStrength @1 : UInt32;
    baseHealPow @2 : UInt32;
    baseDex @3 : UInt32;
    baseAgi @4 : UInt32;
}

enum EnemyType {
    normal @0;
    boss @1;
    unique @2;
}

enum EnemyWeaknessDlc4 {
    none @0;
    front @1;
    side @2;
    back @3;
    air @4;
}

enum EnemyQualifier {
    none @0;
    elite @1;
    ally @2;
    alwaysNoTarget @3;
}

struct EnemyLocation {
    map @0 : Text;
    location @1 : Text;
    x @2 : UInt32;
    z @3 : UInt32;
    qualifier @4 : EnemyQualifier;
    imgFile @5 : Text;
}