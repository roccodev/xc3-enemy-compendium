@0xdfe161287db71c46;

struct Location {
    map @0 : Text;
    name @1 : Text;
}

struct Pos {
    loc @0 : Location;
    x @1 : Float32;
    y @2 : Float32;
    z @3 : Float32;
}