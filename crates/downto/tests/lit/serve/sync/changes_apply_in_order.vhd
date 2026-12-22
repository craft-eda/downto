-- The changes of one notification apply in order, each to the text the one
-- before it left. The first change inserts a line before the error, so the
-- second change names the operand on line 2. Applied to the original text
-- instead, it would fall past the end of line 1 and leave the error.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v2 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open a.vhd
edits a.vhd 1:0 1:0 "-- inserted\n" ; 2:49 2:49 "2"
-- FILE: a.vhd
entity e is end;
architecture a of e is signal s : integer := 1 + ; begin end;
