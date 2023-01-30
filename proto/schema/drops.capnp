@0xb298091646217d34;

struct DropTable {
    exp @0 : UInt16;
    gold @1 : UInt16;
    cp @2 : UInt16;
    sp @3 : UInt16;
    itemDrops @4 : List(ItemDrop);
}

struct ItemDrop {
    item @0 : Text;
    qtyMin @1 : UInt8;
    qtyMax @2 : UInt8;
    rate @3 : UInt16;
    firstNamed @4 : Bool;
    conditionType @5 : ConditionType;
}

enum ConditionType {
    none @0;
    list @1;
    scenario @2;
    quest @3;
    environment @4;
    flag @5;
    item @6;
    party @7;
    mapGimmick @8;
    uniqueMonster @9;
    tutorial @10;
    playerLevel @11;
    classLevel @12;
}