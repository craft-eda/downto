-- An alias in a generic package denotes an instance that the package around it
-- declares. Seen through ni, made of the nested package of pi, it is the
-- instance of pi (LRM 4.9, 6.6.1): its constant is 1 + 3, and its type is that
-- of work.pi.i.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant r : integer = 4
-- CHECK-NEXT:   constant l : integer = 6
-- CHECK-NEXT:   signal s : t
-- CHECK-NEXT:   signal x : t
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  generic (g : integer);
  package h is
    generic (k : integer);
    constant c : integer := k + g;
    type t is (a, b);
  end package;
  package i is new h generic map (k => 1);
  package n is
    generic (m : integer);
    alias al is i;
  end package;
end package;
package pi is new work.p generic map (g => 3);
package ni is new work.pi.n generic map (m => 6);
entity top is end entity;
architecture a of top is
  package li is new work.p generic map (g => 5);
  package ln is new li.n generic map (m => 7);
  constant r : integer := work.ni.al.c;
  constant l : integer := ln.al.c;
  signal s : work.pi.i.t := work.ni.al.b;
  signal x : li.i.t := ln.al.b;
begin
end architecture;
