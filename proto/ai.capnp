@0xcdb0f165409e1d11;

struct AiProfile {
    minLevel @0 : UInt16;
    hpThreshold @1 : UInt32;
    enraged @2 : Bool;
    timeElapsed @3 : UInt32;
    artUsed @4 : UInt32;
    numberOfEnemies @5 : UInt32;
    nearbyEnemy @6 : UInt32;
    fldCond @7 : UInt32;
    enabledArts @8 : List(UInt8);
}