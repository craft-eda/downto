-- A deferred constant without a full declaration is reported once, at its
-- declaration (DT0220); its names in the package body are not reported
-- again as named before the full declaration (LRM 4.8).
-- RUN: not downto bind m.vhd 2>&1 | FileCheck %s
-- CHECK: m.vhd:24..25: error[DT0220]: deferred constant b has no full declaration
-- CHECK-NOT: error
-- FILE: m.vhd
package m is
  constant b : integer;
  function f return integer;
end package;
package body m is
  function f return integer is
  begin
    return b;
  end function;
end package body;
