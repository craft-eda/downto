-- A package nested in a generic package is reached through an instance of
-- it: the prefix is left to name resolution, and the unit depends on the
-- instance it selected from.
-- RUN: downto units gen.vhd user.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.gen package gen.vhd:{{[0-9.]+}}
-- CHECK-NEXT: work.inst package instance of work.gen gen.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.gen
-- CHECK-NEXT: work.user entity user.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.inst
-- CHECK-NEXT: order work.gen
-- CHECK-NEXT: order work.inst
-- CHECK-NEXT: order work.user
-- CHECK-NOT: {{[a-z]}}
-- FILE: gen.vhd
package gen is
  generic (n : integer);
  package inner2 is
    constant k2 : integer := 2;
  end package;
end package;
package inst is new work.gen generic map (n => 1);
-- FILE: user.vhd
use work.inst.all;
use inner2.all;
entity user is end;
