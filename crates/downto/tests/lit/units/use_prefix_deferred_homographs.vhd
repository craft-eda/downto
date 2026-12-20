-- Homographs among nested packages are for name resolution to judge
-- (LRM 12.4): two packages named inner, made visible by two use clauses,
-- hide each other there. The index reports nothing for the prefix and
-- depends on both library units the earlier clauses name.
-- RUN: downto units outer.vhd user.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.o2 package outer.vhd:{{[0-9.]+}}
-- CHECK-NEXT: work.outer package outer.vhd:{{[0-9.]+}}
-- CHECK-NEXT: work.user entity user.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.o2 work.outer
-- CHECK-NEXT: order work.o2
-- CHECK-NEXT: order work.outer
-- CHECK-NEXT: order work.user
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package inner is
    constant k : integer := 3;
  end package;
end package;
package o2 is
  package inner is
    constant k : integer := 4;
  end package;
end package;
-- FILE: user.vhd
use work.o2.all;
use work.outer.all;
use inner.all;
entity user is end;
