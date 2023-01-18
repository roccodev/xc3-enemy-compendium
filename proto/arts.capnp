@0xedf3ad51989abc03;

struct EnemyArt {
    id @0 : UInt32;
    name @1 : Text;
    specialEffect @2 : UInt8;
    buffDebuff @3 : Text;
    accuracyMod @4 : UInt8;
    critMod @5 : UInt8;
    chargeGauge @6 : Bool;
    fieldSetUp @7 : Text;
    hitFrames @8 : List(UInt16);
    reactions @9 : List(UInt16);
    hitSplit @10 : List(UInt16);
    dmgMultiplier @11 : UInt32;
    effects @12 : List(UInt32);
    stances @13 : List(UInt32);
    summons @14 : List(UInt32);
}