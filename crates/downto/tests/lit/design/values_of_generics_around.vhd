-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: rt = std.standard.integer range 3 to 13
-- CHECK-NEXT: type 4: rt = std.standard.integer range 3 to 23
-- CHECK-NEXT: type 5: rt = std.standard.integer range 5 to 15
-- CHECK-NEXT: type 6: rt = std.standard.integer range 5 to 25
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).pi : type 1 = 3 at
-- CHECK-NEXT: constant v of work.top(rtl).pi(body).q : type 1 = 23 at
-- CHECK-NEXT: constant w of work.top(rtl).pj : type 1 = 5 at
-- CHECK-NEXT: constant v of work.top(rtl).pj(body).q : type 1 = 25 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= (subprogram 0(i) + subprogram 1(i)) : type 2
-- CHECK-NEXT: subprogram 0: function work.top(rtl).pi.f[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant v of work.top(rtl).pi(body).f[std.standard.integer return std.standard.integer].l : type 1 = 13 at
-- CHECK-NEXT: variable x : type 3 = n at
-- CHECK-NEXT: variable y : type 4 = n at
-- CHECK-NEXT: return value (((x + y) + 13) + 23) : type 2
-- CHECK-NEXT: subprogram 1: function work.top(rtl).pj.f[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant v of work.top(rtl).pj(body).f[std.standard.integer return std.standard.integer].l : type 1 = 15 at
-- CHECK-NEXT: variable x : type 5 = n at
-- CHECK-NEXT: variable y : type 6 = n at
-- CHECK-NEXT: return value (((x + y) + 15) + 25) : type 2
-- CHECK-NOT: warning

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package gp is
    generic (w : natural);
    package gq is
      generic (v : natural);
      subtype rt is integer range w to v;
    end package;
    function f(n : integer) return integer;
  end package;
  package body gp is
    -- Declared in the declaration of gp, instantiated in its body.
    package q is new gq generic map (v => w + 20);
    function f(n : integer) return integer is
      package l is new gq generic map (v => w + 10);
      variable x : l.rt := n;
      variable y : q.rt := n;
    begin
      return x + y + l.v + q.rt'high;
    end;
  end package body;
  package pi is new gp generic map (w => 3);
  package pj is new gp generic map (w => 5);
begin
  o <= pi.f(i) + pj.f(i);
end architecture;
