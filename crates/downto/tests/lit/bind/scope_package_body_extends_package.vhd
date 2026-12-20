-- A package body extends the declarative region of its package (LRM 12.1), so
-- its declarations see the package's constants; body-local items stay in the body.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.p package e.vhd
-- CHECK-NEXT: 28..35 integer -> std.standard.integer@type
-- CHECK-NEXT: 62..69 integer -> std.standard.integer@type
-- CHECK-NEXT: work.p package body e.vhd
-- CHECK-NEXT: 117..124 integer -> std.standard.integer@type
-- CHECK-NEXT: 128..129 c -> work.p.c@constant
-- CHECK-NEXT: 155..162 integer -> std.standard.integer@type
-- CHECK-NEXT: 185..186 d -> work.p(body).d@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : integer := 1;
  function f return integer;
end package;
package body p is
  constant d : integer := c + 1;
  function f return integer is
  begin
    return d;
  end function;
end package body;
