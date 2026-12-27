-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).pi : type 1 = 3 at
-- CHECK-NEXT: constant a of work.top(rtl).pi(body).x : type 1 = 13 at
-- CHECK-NEXT: constant w of work.top(rtl).pj : type 1 = 5 at
-- CHECK-NEXT: constant a of work.top(rtl).pj(body).x : type 1 = 15 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= (subprogram 0(i) + subprogram 1(i)) : type 2
-- CHECK-NEXT: subprogram 0: function work.top(rtl).pi.f[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant b of work.top(rtl).pi(body).f[std.standard.integer return std.standard.integer].y : type 1 = 100 at
-- CHECK-NEXT: constant c of work.top(rtl).pi(body).f[std.standard.integer return std.standard.integer].y : type 1 = 116 at
-- CHECK-NEXT: return value (n + 116) : type 2
-- CHECK-NEXT: subprogram 1: function work.top(rtl).pj.f[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant b of work.top(rtl).pj(body).f[std.standard.integer return std.standard.integer].y : type 1 = 100 at
-- CHECK-NEXT: constant c of work.top(rtl).pj(body).f[std.standard.integer return std.standard.integer].y : type 1 = 120 at
-- CHECK-NEXT: return value (n + 120) : type 2
-- CHECK-NOT: warning

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package gp is
    generic (w : natural);
    function f(n : integer) return integer;
  end package;
  package body gp is
    package ga is
      generic (a : natural);
      package gb is
        generic (b : natural);
        constant c : natural := a + b + w;
      end package;
    end package;
    package x is new ga generic map (a => w + 10);
    function f(n : integer) return integer is
      package y is new x.gb generic map (b => 100);
    begin
      return n + y.c;
    end;
  end package body;
  package pi is new gp generic map (w => 3);
  package pj is new gp generic map (w => 5);
begin
  o <= pi.f(i) + pj.f(i);
end architecture;
