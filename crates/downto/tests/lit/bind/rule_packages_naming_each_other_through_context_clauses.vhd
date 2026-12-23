-- Two packages whose context clauses name each other depend on each other
-- (LRM 13.5), which the unit index reports once. Neither selects anything
-- from the other, whichever is resolved first; names the failed clauses
-- might have made visible are not reported again. NVC 1.23.1 and GHDL 6.1.0
-- both reject the first clause.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: m -> unresolved
-- CHECK: integer -> std.standard.integer@type
-- CHECK: m -> unresolved
-- CHECK: n -> unresolved
-- CHECK: integer -> std.standard.integer@type
-- CHECK: n -> unresolved
-- CHECK: e.vhd:9..11: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
use work.pb.m;
package pa is
  constant n : integer := 0;
  alias g is m;
end package;
use work.pa.n;
package pb is
  constant m : integer := 0;
  alias h is n;
end package;
