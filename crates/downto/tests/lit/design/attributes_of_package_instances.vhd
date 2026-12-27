-- What a generic package decorates is of each instance, with the values of its
-- generics (DS-3, DS-5, LRM 4.9): an attribute declared in the package, the
-- package itself, and what its body and an instance in it declare.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.top(rtl).p.n of work.top(rtl).p : type 0 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).p.first of signal s of work.top(rtl).p : type 0 = 7 at
-- CHECK-NEXT: attribute work.top(rtl).p.n of constant k of work.top(rtl).p.one : type 0 = 11 at
-- CHECK-NEXT: attribute work.top(rtl).p.n of constant c of work.top(rtl).p(body) : type 0 = 6 at
-- CHECK-NEXT: attribute work.top(rtl).q.n of work.top(rtl).q : type 0 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).q.first of signal s of work.top(rtl).q : type 1 = '1' at
-- CHECK-NEXT: attribute work.top(rtl).q.n of constant k of work.top(rtl).q.one : type 0 = 21 at
-- CHECK-NEXT: attribute work.top(rtl).q.n of constant c of work.top(rtl).q(body) : type 0 = 7 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
package gen is
  generic (w : integer; type t; init : t);
  attribute n : integer;
  attribute first : t;
  attribute n of gen : package is 3;
  signal s : bit;
  attribute first of s : signal is init;
  package part is
    generic (z : integer);
    constant k : integer := z;
    attribute n of k : constant is k + 1;
  end package;
  package one is new part generic map (z => w * 10);
  function f return integer;
end package;
package body gen is
  constant c : integer := w;
  attribute n of c : constant is c + 5;
  function f return integer is
  begin
    return c;
  end function;
end package body;
entity top is
end entity;
architecture rtl of top is
  package p is new work.gen generic map (1, integer, 7);
  package q is new work.gen generic map (2, bit, '1');
begin
end architecture;
