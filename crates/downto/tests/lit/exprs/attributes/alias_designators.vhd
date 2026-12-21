-- Character literal and operator symbol alias designators denote an
-- enumeration literal and a function (LRM 6.6.1). NVC accepts this; GHDL
-- 6.1.0 does not parse a character literal as the aliased name, which
-- LRM 8.1 allows.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 386..387 a : work.p.color
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  type logic is ('0', '1');
  function both (a, b : color) return color;
  alias '0' is '0' [return logic];
  alias zero is '0' [return logic];
  alias "and" is both [color, color return color];
  alias first is red [return color];
  alias hue is color;
end;
package body p is
  function both (a, b : color) return color is
  begin
    return a;
  end;
end;
