-- A host STANDARD that is not a package is diagnosed once, at its declaration.
-- RUN: not downto units --std=none std=s.vhd a.vhd b.vhd 2>&1 | FileCheck %s
-- CHECK: s.vhd:7..15: error[DT0204]: std.standard is an entity, expected the package every design unit uses implicitly
-- CHECK-NOT: error
-- FILE: s.vhd
entity standard is
end;
-- FILE: a.vhd
entity a is
end;
-- FILE: b.vhd
entity b is
end;
