-- Under --strict the read of a declaration before it is elaborated is an
-- error (DT0917), which is the reason of what depends on it, in the unit the
-- value is given to as well. That of a deferred constant stays a warning
-- (DT0468), so what depends on it has a DT0600 (DS-12, LRM 4.8, 14.4.1).
-- RUN: not downto design --strict --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic n: error, DT0917 at t.vhd:{{[0-9.]+}}: a is read by the evaluation of its own declaration, so the read has no value (LRM 14.4.1, 14.4.2.1), in the call of f
-- CHECK-NEXT: generic n : type 0 = unknown 0 at
-- CHECK: unit 1: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant early: error, DT0917 at t.vhd:{{[0-9.]+}}: a is read by the evaluation of its own declaration, so the read has no value (LRM 14.4.1, 14.4.2.1), in the call of f
-- CHECK-NEXT: unknown 1: the value of constant deferred: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant deferred is not evaluated (order) (in work.top(a))
-- CHECK-NEXT: constant early : type 0 = unknown 0 at
-- CHECK-NEXT: constant deferred : type 0 = unknown 1 at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- FILE: t.vhd
package r is
  constant wrong : bit := 5;
  function h (n : integer) return integer;
end package;
package body r is
  function h (n : integer) return integer is
  begin
    if n = 9 then
      return bit'pos(wrong);
    end if;
    return n;
  end function;
end package body;

package p0 is
  function f return integer;
end package;
package p1 is
  constant a : integer := work.r.h(4) + work.p0.f;
end package;
package body p0 is
  function f return integer is
  begin
    return 1 + work.p1.a;
  end function;
end package body;

package q0 is
  constant d : integer;
  function g return integer;
end package;
package q1 is
  constant e : integer;
end package;
package body q0 is
  constant d : integer := work.q1.e + 1;
  function g return integer is
  begin
    return d;
  end function;
end package body;
package body q1 is
  constant e : integer := work.q0.g + 1;
end package body;

entity leaf is
  generic (n : integer);
end entity;
architecture a of leaf is
begin
end architecture;

entity top is
end entity;
architecture a of top is
  constant early : integer := work.p1.a;
  constant deferred : integer := work.q0.d;
begin
  u : entity work.leaf generic map (n => early);
end architecture;
