-- Syntax diagnostics are part of the result; units with a name and final semicolon are still indexed.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: work.f entity
-- CHECK: e.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0101]
-- FILE: e.vhd
entity e is
  port (a : in bit
end;
entity f is
end;
