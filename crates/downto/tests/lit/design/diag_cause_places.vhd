-- An error is found in the body of a function that is called, in the generic
-- map of a package instance that is a library unit, in the name of its
-- uninstantiated package, and in the clauses before a package declaration for a
-- name in the package body (DS-12, LRM 4.9, 12.4).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of port a: error, DT0206 at t.vhd:{{[0-9.]+}}: actual is not declared
-- CHECK-NEXT: unknown 1: the subtype of port b: error, DT0202 at t.vhd:{{[0-9.]+}}: no design unit work.uninstantiated
-- CHECK-NEXT: unknown 2: the subtype of port c: error, DT0206 at t.vhd:{{[0-9.]+}}: operand is not declared
-- CHECK-NEXT: unknown 3: the subtype of port d: error, DT0202 at t.vhd:{{[0-9.]+}}: no design unit work.imported
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package g is
  generic (w : natural);
  subtype t is bit_vector(w downto 0);
end package;
package i is new work.g generic map (w => actual);
package j is new work.uninstantiated generic map (w => 1);
package p is
  function f (n : natural) return natural;
end package;
package body p is
  function f (n : natural) return natural is
  begin
    return n + operand;
  end function;
end package body;
use work.imported.all;
package q is
  constant c : natural;
end package;
package body q is
  constant c : natural := member;
end package body;
entity top is
  port (
    a : in work.i.t;
    b : in work.j.t;
    c : in bit_vector(work.p.f(1) downto 0);
    d : in bit_vector(work.q.c downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
