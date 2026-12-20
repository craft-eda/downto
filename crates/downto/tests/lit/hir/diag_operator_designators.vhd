-- Subprogram, alias and instantiation designators that are not operators are DT0110.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 function "+" return integer
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant a in : (subtype integer)
-- CHECK-NEXT: 1 constant b in : (subtype integer)
-- CHECK-NEXT: 1 function "plus" return integer
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant a in : (subtype integer)
-- CHECK-NEXT: 1 constant b in : (subtype integer)
-- CHECK-NEXT: 2 alias "xor" is "+" [integer, integer return integer]
-- CHECK-NEXT: 3 alias "xyz" is "+" [integer, integer return integer]
-- CHECK-NEXT: 4 function "min" instance of work.g.f
-- CHECK-NEXT: p.vhd:72..78: error[DT0110]: operator symbol "plus" does not name an operator
-- CHECK-NEXT: p.vhd:176..181: error[DT0110]: operator symbol "xyz" does not name an operator
-- CHECK-NEXT: p.vhd:235..240: error[DT0110]: operator symbol "min" does not name an operator
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  function "+" (a, b : integer) return integer;
  function "plus" (a, b : integer) return integer;
  alias "xor" is "+" [integer, integer return integer];
  alias "xyz" is "+" [integer, integer return integer];
  function "min" is new work.g.f;
end package;
