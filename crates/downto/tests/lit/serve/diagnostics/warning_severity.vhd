-- A warning of batch eval is published with severity 2, here the report
-- LRM 9.2.3 asks of a matching ordering operator with a '-' operand.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish t.vhd v1
-- CHECK-NEXT: 3:34-3:44 warning DT0407 STD_LOGIC_1164: '-' operand for matching ordering operator (LRM 9.2.3, severity ERROR)
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open t.vhd
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  constant bad_lt : std_ulogic := '-' ?< '1';
end package;
