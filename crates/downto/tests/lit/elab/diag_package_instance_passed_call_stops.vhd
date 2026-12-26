-- A call that runs in the block of a passed package instance and reads a
-- signal there has no value during elaboration; those after it have theirs
-- (LRM 6.5.6.2, 14.3.3.4).
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: u: work.leaf(a)
-- CHECK: constant c1 : integer = 15
-- CHECK-NEXT: constant c2 : ?
-- CHECK-NEXT: constant c3 : integer = 17
-- CHECK-NEXT: constant c4 : integer = 117
-- FILE: t.vhd
package h is
  generic (impure function fn (x : integer) return integer);
  impure function g (x : integer) return integer;
end package;
package body h is
  impure function g (x : integer) return integer is
  begin
    return fn(x);
  end function;
end package body;
entity leaf is
  generic (package p is new work.h generic map (<>));
end entity;
architecture a of leaf is
  constant c1 : integer := p.g(5);
  constant c2 : integer := p.g(-1);
  constant c3 : integer := p.g(7);
  constant c4 : integer := p.g(107);
begin
end architecture;
entity top is
end entity;
architecture a of top is
  constant d : integer := 10;
  signal s : integer := 3;
  impure function lf (x : integer) return integer is
    variable v : integer := x;
  begin
    if x < 0 then
      v := s;
    end if;
    return v + d;
  end function;
  package l is new work.h generic map (fn => lf);
begin
  u : entity work.leaf generic map (p => l);
end architecture;
