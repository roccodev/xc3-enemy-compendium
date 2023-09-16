@0xedf3ad51989abc03;

struct EnemyArt {
    id @0 : UInt32;
    union {
        art :group {
            name @1 : Text;
        }
        autoAttack @2 :Void;
    }
    specialEffect @3 : UInt8;
    removedBuffDebuff @4 : UInt32;
    accuracyMod @5 : UInt8;
    critMod @6 : UInt8;
    chargeGauge @7 : Bool;
    fieldSetUp @8 : Text;
    hits @9 : List(HitData);
    dmgMultiplier @10 : UInt32;
    effects @11 : List(UInt32);
    stances @12 : List(UInt32);
    summons @13 : List(UInt32);
    comboFlags @14 : UInt8;
    rechargeTime @15 : UInt32;
    initialRecharge @16 : UInt8;
    areaOfEffect @17 : Bool;
    buffDebuffs @18 : List(UInt32);
}

struct HitData {
    frame @0 : UInt16;
    reaction @1 : UInt16;
    split @2 : UInt16;
}