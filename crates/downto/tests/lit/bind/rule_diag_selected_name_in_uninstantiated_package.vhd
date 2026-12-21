-- Items declared in an uninstantiated package cannot be made visible
-- outside the package (LRM 4.7), so work.gp.size in an entity names
-- nothing. NVC and GHDL reject it.
-- RUN: not downto bind t.vhd 2>&1 | FileCheck %s
-- CHECK: 280..282 gp -> work.gp@package
-- CHECK-NEXT: 283..287 size -> unresolved
-- CHECK: t.vhd:283..287: error[DT0215]: size is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK-NOT: error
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
entity e is
  generic (n : natural := work.gp.size);
end entity;
