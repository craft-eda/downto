-- A subprogram body whose parameter type marks are spelled differently from
-- its declaration but denote the same base types is a homograph of the
-- declaration (LRM 12.3), so it is that declaration's body and does not
-- conform to it (LRM 4.10, DT0221); one whose marks denote other types is
-- another subprogram, and the declaration has no body (DT0220). NVC 1.23.1
-- reports the same three errors; GHDL 6.1.0 reports each of them when the
-- packages are analysed one at a time.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.p4 package e.vhd
-- CHECK-NEXT: 18..22 ieee -> ieee@library
-- CHECK-NEXT: 23..37 std_logic_1164 -> ieee.std_logic_1164@package
-- CHECK-NEXT: 76..85 std_logic -> ieee.std_logic_1164.std_logic@subtype
-- CHECK-NEXT: work.p4 package body e.vhd
-- CHECK-NEXT: 139..149 std_ulogic -> ieee.std_logic_1164.std_ulogic@type
-- CHECK-NEXT: work.p5 package e.vhd
-- CHECK-NEXT: 226..233 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p5 package body e.vhd
-- CHECK-NEXT: 287..290 bit -> std.standard.bit@type
-- CHECK-NEXT: work.p6 package e.vhd
-- CHECK-NEXT: 367..374 integer -> std.standard.integer@type
-- CHECK-NEXT: 408..415 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p6 package body e.vhd
-- CHECK-NEXT: 469..474 small -> work.p6.small@subtype
-- CHECK-NOT: error
-- CHECK: e.vhd:132..133: error[DT0221]: the body of p does not conform to its declaration
-- CHECK: e.vhd:219..220: error[DT0220]: procedure p has no body
-- CHECK: e.vhd:462..463: error[DT0221]: the body of p does not conform to its declaration
-- CHECK-NOT: error
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
package p4 is
  procedure p (x : std_logic);
end package;
package body p4 is
  procedure p (x : std_ulogic) is begin end procedure;
end package body;
package p5 is
  procedure p (x : integer);
end package;
package body p5 is
  procedure p (x : bit) is begin end procedure;
end package body;
package p6 is
  subtype small is integer range 0 to 3;
  procedure p (x : integer);
end package;
package body p6 is
  procedure p (x : small) is begin end procedure;
end package body;
