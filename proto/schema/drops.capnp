@0xb298091646217d34;

struct EnemyDropTables {
    noReward @0 : Bool;
    normalRate @1 : DropRate;
    materialRate @2 : DropRate;
    tables @3 : List(LevelTable);

    struct LevelTable {
        level @0 : UInt16;
        table @1 : DropTable;
    }
}

struct DropTable {
    exp @0 : UInt32;
    gold @1 : UInt32;
    cp @2 : UInt32;
    sp @3 : UInt32;
    itemDrops @4 : List(ItemDrop);
    itemDropsDlc4 @5 : List(ItemDrop);
}

struct DropRate {
    rate @0 : Float32;
    qtyMin @1 : UInt8;
    qtyMax @2 : UInt8;
}

struct ItemDrop {
    item @0 : Text;
    rate @1 : Float32;
    firstNamed @2 : Bool;
    conditionType @3 : ConditionType;
    luckyRate @4 : Float32;
    rarity @5 : Rarity;
    type @6 : ItemType;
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

enum ItemType {
    accessory @0;
    material @1;
    extra @2;
}

enum Rarity {
    common @0;
    rare @1;
    legendary @2;
}