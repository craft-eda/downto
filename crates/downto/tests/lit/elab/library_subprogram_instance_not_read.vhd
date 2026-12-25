-- The function lf declares the instances q and r and reads only q. Its call for
-- c evaluates r for no name, so the declaration of p does not wait for the body
-- of z, which needs c: c = 4 * 2 + 1 + 3 = 12 and d = 13 (LRM 14.2).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(t)
-- CHECK-NEXT:   constant c : natural = 12
-- CHECK-NEXT:   constant d : natural = 13
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural := w * 2;
end package;
package z is
  constant x : natural;
end package;
package lp is
  function lf(y : natural) return natural;
end package;
package body lp is
  function lf(y : natural) return natural is
    package q is new work.g generic map (w => 4);
    package r is new work.g generic map (w => work.z.x);
  begin
    return q.k + y + work.a.b;
  end function;
end package body;
package p is
  constant c : natural := work.lp.lf(1);
end package;
package a is
  constant b : natural;
end package;
package body a is
  constant b : natural := 3;
end package body;
package body z is
  constant x : natural := work.p.c + 1;
end package body;
entity top is
end entity;
architecture t of top is
  constant c : natural := work.p.c;
  constant d : natural := work.z.x;
begin
end architecture;
