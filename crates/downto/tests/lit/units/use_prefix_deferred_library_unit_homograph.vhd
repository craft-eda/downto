-- With `use work.all`, a library unit named inner and a package inner nested
-- in outer are potentially visible homographs. The index leaves the prefix
-- to name resolution and records the library unit as a potential
-- dependency: over-approximating dependencies keeps the analysis order
-- correct, while missing one could not.
-- RUN: downto units outer.vhd user.vhd | FileCheck %s
-- CHECK: bundled std.standard
-- CHECK-NEXT: work.inner package outer.vhd:{{[0-9.]+}}
-- CHECK-NEXT: work.outer package outer.vhd:{{[0-9.]+}}
-- CHECK-NEXT: work.user entity user.vhd:{{[0-9.]+}}
-- CHECK-NEXT: deps work.outer work.inner
-- CHECK-NEXT: order work.inner
-- CHECK-NEXT: order work.outer
-- CHECK-NEXT: order work.user
-- CHECK-NOT: {{[a-z]}}
-- FILE: outer.vhd
package outer is
  package inner is
    constant k : integer := 3;
  end package;
end package;
package inner is
  constant k : integer := 5;
end package;
-- FILE: user.vhd
use work.all;
use work.outer.all;
use inner.all;
entity user is end;
