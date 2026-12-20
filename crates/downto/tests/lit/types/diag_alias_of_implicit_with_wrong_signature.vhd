-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: alias work.p.plus : untyped (not-a-type)
-- CHECK-NEXT: t.vhd:29..32: error[DT0313]: no visible subprogram or literal "+" matches the signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  alias plus is "+" [bit, bit return bit];
end;
