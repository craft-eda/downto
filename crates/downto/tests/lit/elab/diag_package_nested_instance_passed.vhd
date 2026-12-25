-- A package instance declared in another instance of the design entity, l.i,
-- is the actual of a generic package. Its constants have their values, w * 2
-- with w = 3 and in the nested design entity 101. Its subprograms may call
-- those associated with its generics, which belong to l, a name that means
-- another package in the design entity that instantiates itself: they are not
-- called, with the warning DT0470. Those of the actual l itself are called:
-- own(1) = 1 * w, i.g(1) = own(1) + 2 * w = 9 and z.v(1) = 1 + w = 4 with w
-- = 3, whatever l means there (LRM 6.5.5, 14.3.3.5).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     generic p : ?
-- CHECK-NEXT:     generic q : ?
-- CHECK-NEXT:     generic n : natural = 1
-- CHECK-NEXT:     constant c : natural = 6
-- CHECK-NEXT:     constant d : ?
-- CHECK-NEXT:     constant e : natural = 9
-- CHECK-NEXT:     constant f : natural = 4
-- CHECK-NEXT:     r: if generate, alternative 1
-- CHECK-NEXT:       u: work.leaf(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic q : ?
-- CHECK-NEXT:         generic n : natural = 0
-- CHECK-NEXT:         constant c : natural = 202
-- CHECK-NEXT:         constant d : ?
-- CHECK-NEXT:         constant e : natural = 303
-- CHECK-NEXT:         constant f : natural = 102
-- CHECK-NEXT:         r: if generate, no block
-- CHECK-NEXT:       v: work.leaf(a)
-- CHECK-NEXT:         generic p : ?
-- CHECK-NEXT:         generic q : ?
-- CHECK-NEXT:         generic n : natural = 0
-- CHECK-NEXT:         constant c : natural = 6
-- CHECK-NEXT:         constant d : ?
-- CHECK-NEXT:         constant e : natural = 9
-- CHECK-NEXT:         constant f : natural = 4
-- CHECK-NEXT:         r: if generate, no block
-- CHECK-NEXT: t.vhd:1137..1143: warning[DT0470]: g is not called: it belongs to a package instance whose subprograms need the block that declares the instance, so the value is not known (in instance :top:u)
-- CHECK-NEXT: t.vhd:1137..1143: warning[DT0470]: g is not called: it belongs to a package instance whose subprograms need the block that declares the instance, so the value is not known (in instance :top:u:r:u)
-- CHECK-NEXT: t.vhd:1137..1143: warning[DT0470]: g is not called: it belongs to a package instance whose subprograms need the block that declares the instance, so the value is not known (in instance :top:u:r:v)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package h is
  generic (w : natural; function fn(x : natural) return natural);
  constant k : natural := w * 2;
  function g(x : natural) return natural;
end package;
package body h is
  function g(x : natural) return natural is
  begin
    return fn(x) + k;
  end function;
end package body;
package o is
  generic (w : natural);
  function own(x : natural) return natural;
  package i is new work.h generic map (w => w, fn => own);
  package y is
    generic (u : natural);
    function v(x : natural) return natural;
  end package;
  package z is new y generic map (u => 1);
end package;
package body o is
  function own(x : natural) return natural is
  begin
    return x * w;
  end function;
  package body y is
    function v(x : natural) return natural is
    begin
      return x * u + w;
    end function;
  end package body;
end package body;
entity leaf is
  generic (package p is new work.h generic map (<>);
           package q is new work.o generic map (<>); n : natural);
end entity;
architecture a of leaf is
  package l is new work.o generic map (w => 100 + n);
  constant c : natural := p.k;
  constant d : natural := p.g(1);
  constant e : natural := q.i.g(1);
  constant f : natural := q.z.v(1);
begin
  r : if n > 0 generate
    u : entity work.leaf generic map (p => l.i, q => l, n => n - 1);
    v : entity work.leaf generic map (p => p, q => q, n => n - 1);
  end generate;
end architecture;
entity top is
  generic (n : natural := 3);
end entity;
architecture a of top is
  package l is new work.o generic map (w => n);
begin
  u : entity work.leaf generic map (p => l.i, q => l, n => 1);
end architecture;
