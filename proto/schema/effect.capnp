@0xf9be1046a75c4643;

struct Effect {
    name @0 : Text;
    par3 @1 : UInt16;
}

struct EffectInstance {
    effect @0 : UInt32;
    format @1 : Text;
    par1 @2 : Float32;
    par2 @3 : Float32;
}

struct Stance {
    time @0 : UInt32;
    effects @1 : List(UInt32);
}

struct Buff {
    name @0 : Text;
}