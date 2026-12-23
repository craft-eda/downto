-- An open buffer gets the diagnostics batch eval gives its text: here a
-- missing operand, at the position of the next token.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1
-- CHECK-NEXT: 1:48-1:48 error DT0101 expected an expression
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
-- FILE: a.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + ; begin end;
