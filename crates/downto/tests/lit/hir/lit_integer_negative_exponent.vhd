-- An integer literal with a negative exponent is a lexical error; HIR keeps an error literal.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := <error>
-- CHECK-NEXT: p.vhd:40..43: error[DT0016]: integer literal has a negative exponent
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 1E-3;
end package;
