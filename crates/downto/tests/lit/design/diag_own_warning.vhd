-- What the tool gives up on is unsupported, also where the unknown depends
-- on something else that has an error: a deferred constant without a value,
-- read in place (a) or in a function called (b), a package instance without
-- end (c), a limit of evaluation (d), a generic without a value (e, f), a
-- package instance of a function called by a constant of a package (g).
-- The error in h is in a statement no call reaches (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: what generic type t denotes: unsupported, DT0600 at
-- CHECK-NEXT: unknown 1: the subtype of port a: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (deferred-constant)
-- CHECK-NEXT: unknown 2: the subtype of port b: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (deferred-constant)
-- CHECK-NEXT: unknown 3: the subtype of port c: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (endless-instance)
-- CHECK-NEXT: unknown 4: the subtype of port d: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (limit)
-- CHECK-NEXT: unknown 5: the subtype of port e: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (generic)
-- CHECK-NEXT: unknown 6: the subtype of port f: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (generic)
-- CHECK-NEXT: unknown 7: the subtype of port g: unsupported, DT0600 at
-- CHECK-SAME: is not evaluated (local-instance)
-- CHECK: error[DT0302]
-- CHECK-NOT: error[
-- FILE: t.vhd
package late is
  constant d : natural;
end package;
package r is
  constant bad : bit := 5;
  function h (n : natural) return natural;
  function g return natural;
  function deep (n : natural) return natural;
end package;
package body r is
  function h (n : natural) return natural is
  begin
    if n = 9 then
      return bit'pos(bad);
    end if;
    return n;
  end function;
  function g return natural is
  begin
    return work.late.d;
  end function;
  function deep (n : natural) return natural is
  begin
    return deep(n);
  end function;
end package body;
package a is
  generic (w : natural);
  constant k : natural;
end package;
package b is
  generic (w : natural);
  constant k : natural;
end package;
package body a is
  package ib is new work.b generic map (w => w + 1);
  constant k : natural := ib.k;
end package body;
package body b is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
package s is new work.a generic map (w => 1);
package p is
  constant direct : natural := work.r.h(1) + work.late.d;
  constant called : natural := work.r.h(1) + work.r.g;
  constant endless : natural := work.r.h(1) + work.s.k;
  constant steps : natural := work.r.h(1) + work.r.deep(1);
end package;
package mapped is
  generic (
    w : natural);
  generic map (w => 1);
  constant k : natural := work.r.h(1) + w;
end package;
package g is
  generic (w : natural);
  constant k : natural := w + 2;
end package;
package zz is
  constant o : natural;
end package;
package body zz is
  constant o : natural := 5;
end package body;
package l is
  function f return natural;
end package;
package body l is
  function f return natural is
    constant z : natural := work.zz.o + 1;
    package q is new work.g generic map (w => z);
  begin
    return work.r.h(1) + q.k;
  end function;
end package body;
package c is
  constant k : natural := work.l.f;
end package;
entity top is
  generic (
    type t);
  port (
    a : in bit_vector(work.p.direct downto 0);
    b : in bit_vector(work.p.called downto 0);
    c : in bit_vector(work.p.endless downto 0);
    d : in bit_vector(work.p.steps downto 0);
    e : in t;
    f : in bit_vector(work.mapped.k downto 0);
    g : in bit_vector(work.c.k downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
