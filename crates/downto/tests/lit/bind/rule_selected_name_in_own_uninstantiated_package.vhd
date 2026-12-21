-- Within its own package body an expanded name may select a declaration
-- of the uninstantiated package (LRM 8.3); the rule that hides its items
-- applies outside the package only (LRM 4.7). GHDL accepts it; NVC
-- rejects it.
-- RUN: downto bind t.vhd | FileCheck %s
-- CHECK: work.gp package body t.vhd
-- CHECK-NEXT: 160..167 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 194..196 gp -> work.gp@package
-- CHECK-NEXT: 197..201 size -> work.gp.size@constant
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (w : natural);
  constant size : natural := w;
  function twice return natural;
end package;
package body gp is
  function twice return natural is
  begin
    return 2 * gp.size;
  end function;
end package body;
