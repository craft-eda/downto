-- A digit beyond the base is a lexical error; HIR keeps an error literal.
-- RUN: not downto hir p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := <error>
-- CHECK-NEXT: p.vhd:43..44: error[DT0010]: digit is not valid for the base
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 2#102#;
end package;
